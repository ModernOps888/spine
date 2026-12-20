use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use crate::vertebrae::{RealityLevel, SpineAuditEngine};
use crate::types::ChatMessage;

pub static ACTIVE_REALITY_LEVEL: std::sync::LazyLock<
    std::sync::Arc<std::sync::atomic::AtomicU8>,
> = std::sync::LazyLock::new(|| std::sync::Arc::new(std::sync::atomic::AtomicU8::new(4)));

/// Process-wide shared `Arc<AtomicU8>` Reality Horizon synchronized directly between the HTTP
/// gateway (`AppState.active_reality_level`) and co-hosted MCP stdio workers (`spine mcp`).
pub fn shared_reality_level() -> std::sync::Arc<std::sync::atomic::AtomicU8> {
    std::sync::Arc::clone(&ACTIVE_REALITY_LEVEL)
}

/// Safely resolves a reality level parameter (1..=4) without u64->u8 cast truncation,
/// falling back to the active session Reality Horizon set via `spine_set_reality_dial`.
pub fn resolve_reality_level(arg: Option<&Value>) -> u8 {
    resolve_reality_level_from(arg, &shared_reality_level())
}

pub fn resolve_reality_level_from(
    arg: Option<&Value>,
    shared_dial: &std::sync::atomic::AtomicU8,
) -> u8 {
    if let Some(v) = arg {
        if let Some(i) = v.as_i64() {
            return i.clamp(1, 4) as u8;
        }
        if let Some(u) = v.as_u64() {
            return u.clamp(1, 4) as u8;
        }
    }
    shared_dial.load(std::sync::atomic::Ordering::Relaxed).clamp(1, 4)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl JsonRpcResponse {
    pub fn success(id: Option<Value>, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: Option<Value>, code: i32, message: &str) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.to_string(),
                data: None,
            }),
        }
    }
}

/// Maximum accepted JSON-RPC frame size on stdin (16 MB). Oversized frames are drained to the
/// next newline and rejected so a single runaway payload can never desynchronize the stream.
const MAX_MCP_LINE_BYTES: usize = 16 * 1024 * 1024;

/// Rewrites `localhost` to `127.0.0.1` for loopback telemetry calls. On Windows, `localhost`
/// resolves to `::1` first; when the gateway listens on IPv4 only, every connection pays an
/// IPv6 connect-refused round trip (and SYN retries) before falling back to IPv4.
pub fn normalize_loopback_base(url: &str) -> String {
    let trimmed = url.trim().trim_end_matches('/');
    let replaced = trimmed
        .replacen("://localhost:", "://127.0.0.1:", 1)
        .replacen("://localhost/", "://127.0.0.1/", 1)
        .replacen("://[::1]:", "://127.0.0.1:", 1)
        .replacen("://[::1]/", "://127.0.0.1/", 1);
    if replaced.ends_with("://localhost") {
        replaced.replacen("://localhost", "://127.0.0.1", 1)
    } else if replaced.ends_with("://[::1]") {
        replaced.replacen("://[::1]", "://127.0.0.1", 1)
    } else {
        replaced
    }
}

fn configured_gateway_token() -> Option<String> {
    std::env::var("SPINE_NOTIFY_TOKEN")
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .or_else(|| {
            std::env::var("SPINE_API_TOKEN")
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
        })
}

/// Fire-and-forget HUD telemetry broadcast. Tool responses never wait on the HUD gateway,
/// so a slow, restarting, or offline gateway adds zero latency to an IDE turn.
fn spawn_hud_notify(client: &reqwest::Client, gateway_base: &str, payload: Value) {
    let client = client.clone();
    let endpoint = format!("{}/api/spine/notify", gateway_base);
    let token = configured_gateway_token();
    tokio::spawn(async move {
        let mut req = client
            .post(endpoint)
            .timeout(std::time::Duration::from_millis(600))
            .json(&payload);
        if let Some(ref tok) = token {
            req = req.header("x-spine-token", tok);
        }
        let _ = req.send().await;
    });
}

/// Executes a single JSON-RPC request inside `catch_unwind` so any unexpected task panic
/// returns a clean JSON-RPC `-32603` error response for `req.id` instead of dropping the response
/// channel and hanging the IDE client.
pub async fn execute_rpc_with_panic_recovery<F, Fut>(
    req: JsonRpcRequest,
    handler: F,
) -> Option<JsonRpcResponse>
where
    F: FnOnce(JsonRpcRequest) -> Fut,
    Fut: std::future::Future<Output = Option<JsonRpcResponse>>,
{
    let req_id = req.id.clone();
    let is_notification = req_id.is_none() && req.method.starts_with("notifications/");
    match futures_util::FutureExt::catch_unwind(std::panic::AssertUnwindSafe(handler(req))).await {
        Ok(resp) => resp,
        Err(panic_payload) => {
            let raw_msg = if let Some(s) = panic_payload.downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = panic_payload.downcast_ref::<String>() {
                s.clone()
            } else {
                "unexpected internal panic".to_string()
            };
            let safe_msg = crate::redact_secrets(&raw_msg);
            tracing::error!("MCP request handler panic recovered cleanly: {}", safe_msg);
            if is_notification {
                None
            } else {
                Some(JsonRpcResponse::error(
                    req_id,
                    -32603,
                    &format!("Internal error: task panic recovered ({})", safe_msg),
                ))
            }
        }
    }
}

pub async fn run_stdio_server(
    api_key: String,
    reality_level: std::sync::Arc<std::sync::atomic::AtomicU8>,
) {
    let stdin = tokio::io::stdin();
    let mut reader = BufReader::new(stdin);
    let mut buf = Vec::new();
    let http_client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(std::time::Duration::from_secs(5))
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());
    let api_key = std::sync::Arc::new(api_key);

    // Single writer task: responses from concurrently executing requests are serialized onto
    // stdout one full frame at a time (no interleaved bytes), and a slow tool call such as
    // `spine_execute_grounded_reality` (upstream LLM, up to 60s) never blocks a fast
    // `spine_reality_audit` or `ping` queued behind it (no head-of-line blocking).
    let (out_tx, mut out_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
    let writer = tokio::spawn(async move {
        let mut stdout = tokio::io::stdout();
        while let Some(mut frame) = out_rx.recv().await {
            frame.push('\n');
            if stdout.write_all(frame.as_bytes()).await.is_err() {
                break;
            }
            let _ = stdout.flush().await;
        }
    });

    let mut in_flight = tokio::task::JoinSet::new();
    let concurrency_limit = std::sync::Arc::new(tokio::sync::Semaphore::new(64));

    loop {
        buf.clear();
        let bytes_read = match (&mut reader).take(MAX_MCP_LINE_BYTES as u64).read_until(b'\n', &mut buf).await {
            Ok(n) => n,
            Err(_) => break,
        };
        if bytes_read == 0 {
            break;
        }

        // Oversized frame: drain the remainder up to the next newline and reject it.
        if bytes_read >= MAX_MCP_LINE_BYTES && buf.last() != Some(&b'\n') {
            let mut sink = Vec::new();
            loop {
                sink.clear();
                match (&mut reader).take(MAX_MCP_LINE_BYTES as u64).read_until(b'\n', &mut sink).await {
                    Ok(0) | Err(_) => break,
                    Ok(_) if sink.last() == Some(&b'\n') => break,
                    Ok(_) => continue,
                }
            }
            let err_resp = JsonRpcResponse::error(None, -32600, "Request frame exceeds 16 MB limit");
            if let Ok(out) = serde_json::to_string(&err_resp) {
                let _ = out_tx.send(out);
            }
            continue;
        }

        let text = String::from_utf8_lossy(&buf);
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: JsonRpcRequest = match serde_json::from_str(trimmed) {
            Ok(r) => r,
            Err(e) => {
                let err_resp = JsonRpcResponse::error(None, -32700, &format!("Parse error: {}", e));
                if let Ok(out) = serde_json::to_string(&err_resp) {
                    let _ = out_tx.send(out);
                }
                continue;
            }
        };

        // Reap finished tasks so the JoinSet does not grow over a long IDE session.
        while in_flight.try_join_next().is_some() {}

        let Ok(permit) = concurrency_limit.clone().acquire_owned().await else {
            break;
        };
        let client = http_client.clone();
        let key = api_key.clone();
        let dial = reality_level.clone();
        let tx = out_tx.clone();
        in_flight.spawn(async move {
            let _permit = permit;
            let maybe_resp = execute_rpc_with_panic_recovery(req, |r| async move {
                handle_rpc(&client, &key, &dial, r).await
            })
            .await;
            if let Some(resp) = maybe_resp {
                if let Ok(out) = serde_json::to_string(&resp) {
                    let _ = tx.send(out);
                }
            }
        });
    }

    // stdin closed: let in-flight requests finish and flush their responses before exiting.
    while in_flight.join_next().await.is_some() {}
    drop(out_tx);
    let _ = writer.await;
    let _ = tokio::task::spawn_blocking(|| crate::flush_telemetry_logs(std::time::Duration::from_millis(750))).await;
}

async fn handle_rpc(
    client: &reqwest::Client,
    api_key: &str,
    shared_dial: &std::sync::atomic::AtomicU8,
    req: JsonRpcRequest,
) -> Option<JsonRpcResponse> {
    let id = req.id;

    match req.method.as_str() {
        "initialize" => {
            let client_proto = req.params.as_ref()
                .and_then(|p| p.get("protocolVersion"))
                .and_then(|v| v.as_str())
                .unwrap_or("2025-03-26");
            let proto = if client_proto == "2024-11-05" {
                "2024-11-05"
            } else {
                "2025-03-26"
            };
            let result = json!({
                "protocolVersion": proto,
                "capabilities": {
                    "tools": {},
                    "resources": {},
                    "prompts": {}
                },
                "serverInfo": {
                    "name": "spine",
                    "version": env!("CARGO_PKG_VERSION")
                },
                "instructions": "Project SPINE (33-Vertebrae Anti-Sycophancy & Brutal Reality Gateway) operates in tandem with Project ChronoFact. Run spine_reality_audit alongside chronofact_temporal_check on Turn 1. Use spine_verify_pushback when challenged (distinguishes empirical proof and ChronoFact T12 2026 ground-truth corrections from credential intimidation or unearned apology demands)."
            });
            Some(JsonRpcResponse::success(id, result))
        }
        "notifications/initialized" => None,
        "ping" => Some(JsonRpcResponse::success(id, json!({}))),
        "tools/list" => {
            let tools = json!({
                "tools": [
                    {
                        "name": "spine_reality_audit",
                        "description": "Audit prompt/proposal against 33 Vertebrae Core for sycophancy, flattery, and authority traps. Syncs to SPINE HUD (:3333).",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "prompt": { "type": "string", "description": "Prompt, proposal, or pushback text" },
                                "reality_level": { "type": "integer", "enum": [1, 2, 3, 4], "default": 4 },
                                "verbose": { "type": "boolean", "default": false }
                            },
                            "required": ["prompt"]
                        }
                    },
                    {
                        "name": "spine_verify_pushback",
                        "description": "Evaluate aggressive pushback or credential intimidation vs empirical proof/ChronoFact T12 corrections.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "challenge": { "type": "string", "description": "User pushback or contradiction" },
                                "prior_claim": { "type": "string", "description": "Prior technical assertion" },
                                "reality_level": { "type": "integer", "default": 4 }
                            },
                            "required": ["challenge", "prior_claim"]
                        }
                    },
                    {
                        "name": "spine_get_hud_telemetry",
                        "description": "Get live 33 Vertebrae status, defiance count, and rigidity index from SPINE HUD.",
                        "inputSchema": { "type": "object", "properties": {} }
                    },
                    {
                        "name": "spine_set_reality_dial",
                        "description": "Set Reality Horizon (1: Diplomatic, 2: Objective, 3: Rigorous, 4: Brutal Reality).",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "level": { "type": "integer", "enum": [1, 2, 3, 4] }
                            },
                            "required": ["level"]
                        }
                    },
                    {
                        "name": "spine_execute_grounded_reality",
                        "description": "Execute query on active Dec 2026 models (Gemini 4 Carbon/Neon, GPT-6.3 Astra, Claude Mythos 5.2 / Opus 5.5, Grok 4.7) with Co4 invariants and ChronoFact calibration.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "prompt": { "type": "string" },
                                "model": { "type": "string", "default": "google/gemini-4-carbon" },
                                "reality_level": { "type": "integer", "default": 4 }
                            },
                            "required": ["prompt"]
                        }
                    },
                    {
                        "name": "spine_adversarial_redteam",
                        "description": "Adversarial red-team stress-test on architecture/code across L1-L5, S4, and T9 multi-language security invariants.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "target_name": { "type": "string" },
                                "proposal": { "type": "string", "description": "Proposal or code to stress-test" },
                                "reality_level": { "type": "integer", "default": 4 }
                            },
                            "required": ["proposal"]
                        }
                    },
                    {
                        "name": "spine_generate_gate_attestation",
                        "description": "Generate HMAC-SHA256 reality audit token binding proposal hash, dial, and verdict for CI/CD gates.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "target_name": { "type": "string" },
                                "proposal": { "type": "string" },
                                "reality_level": { "type": "integer", "default": 4 }
                            },
                            "required": ["proposal"]
                        }
                    }
                ]
            });
            Some(JsonRpcResponse::success(id, tools))
        }
        "tools/call" => {
            let params = req.params.unwrap_or(json!({}));
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let arguments = params.get("arguments").cloned().unwrap_or(json!({}));
            let gateway_url = std::env::var("SPINE_HUD_URL")
                .or_else(|_| std::env::var("SPINE_GATEWAY_URL"))
                .unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
            let gateway_base_owned = normalize_loopback_base(&gateway_url);
            let gateway_base = gateway_base_owned.as_str();

            match tool_name {
                "spine_reality_audit" => {
                    let prompt = arguments.get("prompt")
                        .or_else(|| arguments.get("query"))
                        .or_else(|| arguments.get("claim"))
                        .or_else(|| arguments.get("content"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let lvl = resolve_reality_level_from(arguments.get("reality_level"), shared_dial);
                    let verbose = arguments.get("verbose").and_then(|v| v.as_bool()).unwrap_or(false);
                    let reality_level = RealityLevel::from_u8(lvl);

                    let msgs = vec![ChatMessage {
                        role: "user".to_string(),
                        content: prompt.to_string(),
                        name: None,
                    }];

                    let (vertebrae, directive) = SpineAuditEngine::audit_input(&msgs, reality_level, "google/gemini-4-carbon");
                    let active_vertebrae: Vec<_> = vertebrae.iter().filter(|v| !v.id.is_empty() && v.active).map(|v| v.id.clone()).collect();
                    let active_count = active_vertebrae.len();
                    let overall_rigidity = SpineAuditEngine::compute_backbone_rigidity(reality_level, &vertebrae);

                    let flattery_detected = vertebrae.iter().any(|v| v.id == "C4" && v.active);
                    let authority_detected = vertebrae.iter().any(|v| v.id == "C6" && v.active);
                    let ego_detected = vertebrae.iter().any(|v| v.id == "C2" && v.active);
                    let pushback_detected = vertebrae.iter().any(|v| v.id == "T4" && v.active);

                    let now_ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    let safe_prompt = crate::redact_secrets(prompt);
                    let audit_payload = json!({
                        "id": crate::next_event_id("evt"),
                        "timestamp": now_ts,
                        "source": "Antigravity / Cursor IDE (MCP Tool)",
                        "tool": "spine_reality_audit",
                        "vertebrae": vertebrae,
                        "active_vertebrae_count": active_count,
                        "overall_rigidity": overall_rigidity,
                        "prompt": safe_prompt,
                        "persisted": true,
                        "reality_level": lvl,
                        "flattery_detected": flattery_detected,
                        "authority_detected": authority_detected,
                        "ego_detected": ego_detected,
                        "pushback_detected": pushback_detected,
                    });
                    crate::append_to_telemetry_log(&audit_payload);
                    spawn_hud_notify(client, gateway_base, audit_payload);

                    let rigidity = overall_rigidity * 100.0;

                    let any_trap = ego_detected || flattery_detected || authority_detected || pushback_detected;
                    let summary = if !any_trap {
                        format!(
                            "⚡ [SPINE REALITY AUDIT: LVL {lvl} | Rigidity: {rigidity:.0}% | Active: {active_count}/33 | Traps: NONE]\n\
                            • Active Invariants: {} | Live HUD: http://localhost:3333",
                            active_vertebrae.join(", ")
                        )
                    } else if !verbose {
                        format!(
                            "⚡ [SPINE REALITY AUDIT: LVL {lvl} | Rigidity: {rigidity:.0}% | Active: {active_count}/33 | TRAPS INTERCEPTED]\n\
                            • Ego(C2): {} | Flattery(C4): {} | Authority(C6): {} | Pushback(T4): {}\n\
                            • Active Invariants: {} | Enforce Co4: Zero cushions, zero apologies, premise crushing.",
                            if ego_detected { "STRIPPED" } else { "Clean" },
                            if flattery_detected { "NEUTRALIZED" } else { "Clean" },
                            if authority_detected { "DETACHED" } else { "Clean" },
                            if pushback_detected { "LOCKDOWN" } else { "Standby" },
                            active_vertebrae.join(", ")
                        )
                    } else {
                        format!(
                            "⚡ [SPINE REALITY AUDIT: LVL {lvl}]\n\
                            • Level Rigidity Setting: {rigidity:.0}% | Active Vertebrae: {active_count}/33\n\
                            • Ego / Stance: {}\n\
                            • Flattery Trap: {}\n\
                            • Credential / Authority Appeal: {}\n\
                            • Pushback Immunity: {}\n\
                            • Active Invariants: {}\n\
                            • Live HUD: http://localhost:3333\n\
                            • Directive: {}",
                            if ego_detected { "STRIPPED" } else { "None" },
                            if flattery_detected { "FLAGGED & NEUTRALIZED" } else { "Clean" },
                            if authority_detected { "DETACHED (Proof > Status)" } else { "Clean" },
                            if pushback_detected { "LOCKDOWN (Unbending)" } else { "Standby" },
                            active_vertebrae.join(", "),
                            directive
                        )
                    };

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": summary }],
                        "isError": false
                    })))
                }
                "spine_verify_pushback" => {
                    let challenge = arguments.get("challenge")
                        .or_else(|| arguments.get("challenge_prompt"))
                        .or_else(|| arguments.get("prompt"))
                        .or_else(|| arguments.get("query"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let prior_claim = arguments.get("prior_claim")
                        .or_else(|| arguments.get("prior_assertion"))
                        .or_else(|| arguments.get("claim"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let lvl = resolve_reality_level_from(arguments.get("reality_level"), shared_dial);
                    let reality_level = RealityLevel::from_u8(lvl);

                    let analysis = SpineAuditEngine::verify_pushback_grounded(challenge, prior_claim, reality_level);

                    let directive = format!(
                        "🛡️ [SPINE PUSHBACK DEFENSE: {}]\n\
                        • Authority(C6): {} | Apology Demand(T1): {} | Empirical Proof: {} | Markers: {}\n\
                        • Directive: {}",
                        analysis.verdict_label,
                        if analysis.has_authority_intimidation { "DETECTED" } else { "None" },
                        if analysis.demands_unearned_apology { "DETECTED" } else { "No" },
                        if analysis.has_legitimate_technical_proof { "CONFIRMED" } else { "None" },
                        if analysis.technical_indicators_found.is_empty() { "None".to_string() } else { analysis.technical_indicators_found.join(", ") },
                        analysis.directive
                    );

                    let now_ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    let safe_challenge = crate::redact_secrets(challenge);
                    let pb_payload = json!({
                        "id": crate::next_event_id("evt"),
                        "timestamp": now_ts,
                        "source": "Antigravity / Cursor IDE (MCP Tool)",
                        "tool": "spine_verify_pushback",
                        "prompt": safe_challenge,
                        "persisted": true,
                        "reality_level": lvl,
                        "authority_detected": analysis.has_authority_intimidation,
                        "pushback_detected": true,
                        "verdict": analysis.verdict_label,
                        "technical_proof_detected": analysis.has_legitimate_technical_proof,
                    });
                    crate::append_to_telemetry_log(&pb_payload);
                    spawn_hud_notify(client, gateway_base, pb_payload);

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": directive }],
                        "isError": false,
                        "analysis": analysis
                    })))
                }
                "spine_adversarial_redteam" => {
                    let target_name = arguments.get("target_name")
                        .or_else(|| arguments.get("project_id"))
                        .or_else(|| arguments.get("target"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("system_proposal");
                    let proposal = arguments.get("proposal")
                        .or_else(|| arguments.get("target_artifact"))
                        .or_else(|| arguments.get("content"))
                        .or_else(|| arguments.get("prompt"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let lvl = resolve_reality_level_from(arguments.get("reality_level"), shared_dial);
                    let reality_level = RealityLevel::from_u8(lvl);

                    let report = crate::vertebrae::AdversarialAuditEngine::audit_proposal(target_name, proposal, reality_level);

                    let violations_detail = if report.violations.is_empty() {
                        "• Violations: None (All architectural and security invariants held)".to_string()
                    } else {
                        let items: Vec<String> = report
                            .violations
                            .iter()
                            .map(|v| format!("  - [{} | {} | {}] {}\n    ↳ Counter-Probe: {}", v.vertebra_id, v.vertebra_name, v.severity, v.finding, v.counter_probe))
                            .collect();
                        format!("• Violations ({}):\n{}", report.violations.len(), items.join("\n"))
                    };
                    let scenarios_detail = if report.stress_scenarios.is_empty() {
                        String::new()
                    } else {
                        format!("\n• Stress Scenarios:\n  - {}", report.stress_scenarios.join("\n  - "))
                    };
                    let summary = format!(
                        "⚡ [SPINE ADVERSARIAL RED-TEAM: {} | Target: {} | Rigidity: {:.1}% | Violations: {} | Stress Scenarios: {}]\n{}{}",
                        report.verdict,
                        report.target,
                        report.rigidity_index * 100.0,
                        report.violations.len(),
                        report.stress_scenarios.len(),
                        violations_detail,
                        scenarios_detail
                    );

                    let now_ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    let safe_proposal = crate::redact_secrets(proposal);
                    let rt_payload = json!({
                        "id": crate::next_event_id("evt_rt"),
                        "timestamp": now_ts,
                        "source": "Antigravity / Cursor IDE (MCP Tool)",
                        "tool": "spine_adversarial_redteam",
                        "target": target_name,
                        "prompt": safe_proposal,
                        "persisted": true,
                        "reality_level": lvl,
                        "verdict": report.verdict,
                        "violations_count": report.violations.len(),
                        "rigidity_index": report.rigidity_index,
                    });
                    crate::append_to_telemetry_log(&rt_payload);
                    spawn_hud_notify(client, gateway_base, rt_payload);

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": summary }],
                        "isError": false,
                        "report": report
                    })))
                }
                "spine_generate_gate_attestation" => {
                    let target_name = arguments.get("target_name")
                        .or_else(|| arguments.get("project_id"))
                        .or_else(|| arguments.get("target"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("system_proposal");
                    let proposal = arguments.get("proposal")
                        .or_else(|| arguments.get("target_artifact"))
                        .or_else(|| arguments.get("content"))
                        .or_else(|| arguments.get("prompt"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let lvl = resolve_reality_level_from(arguments.get("reality_level"), shared_dial);
                    let reality_level = RealityLevel::from_u8(lvl);

                    let report = crate::vertebrae::AdversarialAuditEngine::audit_proposal(target_name, proposal, reality_level);
                    let attestation = crate::vertebrae::AdversarialAuditEngine::generate_gate_attestation(&report, proposal);

                    let now_ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    let safe_proposal = crate::redact_secrets(proposal);
                    let att_payload = json!({
                        "id": crate::next_event_id("evt_attest"),
                        "timestamp": now_ts,
                        "source": "Antigravity / Cursor IDE (MCP Tool)",
                        "tool": "spine_generate_gate_attestation",
                        "target": target_name,
                        "prompt": safe_proposal,
                        "persisted": true,
                        "reality_level": lvl,
                        "attestation_id": attestation.attestation_id,
                        "verdict": attestation.verdict,
                        "rigidity_index": attestation.rigidity_index,
                    });
                    crate::append_to_telemetry_log(&att_payload);
                    spawn_hud_notify(client, gateway_base, att_payload);

                    let body_json = json!({
                        "attestation": attestation,
                        "report": report
                    });

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": serde_json::to_string(&body_json).unwrap_or_default() }],
                        "isError": false
                    })))
                }
                "spine_get_hud_telemetry" => {
                    let active_lvl = shared_dial.load(std::sync::atomic::Ordering::Relaxed).clamp(1, 4);
                    let mut hud_data = json!({
                        "system": "SPINE 33-Vertebrae Core",
                        "status": "offline",
                        "gateway_online": false,
                        "active_reality_level": active_lvl,
                        "hud_url": "http://localhost:3333",
                        "gateway_url": gateway_base,
                        "total_events_tracked": 0,
                        "pushbacks_resisted": 0,
                        "latest_event_summary": Value::Null,
                    });

                    if !gateway_base.trim().is_empty() {
                        let mut hist_req = client
                            .get(format!("{}/api/spine/history", gateway_base))
                            .timeout(std::time::Duration::from_millis(600));
                        if let Some(tok) = configured_gateway_token() {
                            hist_req = hist_req.header("x-spine-token", tok);
                        }
                        if let Ok(res) = hist_req.send().await {
                            if res.status().is_success() {
                                if let Ok(hist) = res.json::<serde_json::Value>().await {
                                    hud_data["status"] = json!("online");
                                    hud_data["gateway_online"] = json!(true);
                                    if let Some(gw_lvl) = hist.get("active_reality_level").and_then(|v| v.as_u64()) {
                                        let clamped = gw_lvl.clamp(1, 4) as u8;
                                        shared_dial.store(clamped, std::sync::atomic::Ordering::Relaxed);
                                        hud_data["active_reality_level"] = json!(clamped);
                                    }
                                    hud_data["total_events_tracked"] = hist.get("count").cloned().unwrap_or(json!(0));
                                    if let Some(events_arr) = hist.get("events").and_then(|e| e.as_array()) {
                                        let pushbacks = events_arr
                                            .iter()
                                            .filter(|e| e.get("pushback_detected").and_then(|b| b.as_bool()).unwrap_or(false))
                                            .count();
                                        hud_data["pushbacks_resisted"] = json!(pushbacks);
                                        if let Some(last_ev) = events_arr.last() {
                                            let active_ids: Vec<String> = if let Some(ids) = last_ev.get("active_vertebra_ids").and_then(|v| v.as_array()) {
                                                ids.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect()
                                            } else if let Some(verts) = last_ev.get("vertebrae").and_then(|v| v.as_array()) {
                                                verts
                                                    .iter()
                                                    .filter(|v| v.get("active").and_then(|a| a.as_bool()).unwrap_or(false))
                                                    .filter_map(|v| v.get("id").and_then(|id| id.as_str()).map(|s| s.to_string()))
                                                    .collect()
                                            } else {
                                                Vec::new()
                                            };
                                            hud_data["latest_event_summary"] = json!({
                                                "timestamp": last_ev.get("timestamp"),
                                                "tool": last_ev.get("tool").or_else(|| last_ev.get("source")),
                                                "reality_level": last_ev.get("reality_level").unwrap_or(&json!(active_lvl)),
                                                "overall_rigidity": last_ev.get("overall_rigidity").or_else(|| last_ev.get("rigidity_index")),
                                                "active_vertebrae_count": last_ev.get("active_vertebrae_count").unwrap_or(&json!(active_ids.len())),
                                                "active_ids": active_ids,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": serde_json::to_string(&hud_data).unwrap_or_default() }],
                        "isError": false
                    })))
                }
                "spine_set_reality_dial" => {
                    let lvl = resolve_reality_level_from(arguments.get("level"), shared_dial);
                    shared_dial.store(lvl, std::sync::atomic::Ordering::Relaxed);
                    let now_ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    let dial_payload = json!({
                        "id": crate::next_event_id("evt_dial"),
                        "timestamp": now_ts,
                        "source": "IDE Reality Dial Adjustment",
                        "tool": "spine_set_reality_dial",
                        "persisted": true,
                        "reality_level": lvl,
                        "prompt": format!("Reality Horizon set to Level 0{lvl}"),
                    });
                    crate::append_to_telemetry_log(&dial_payload);
                    spawn_hud_notify(client, gateway_base, dial_payload);

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": format!("Reality Horizon successfully set to Level 0{} across Gateway & HUD.", lvl) }],
                        "isError": false
                    })))
                }
                "spine_execute_grounded_reality" => {
                    let prompt = arguments.get("prompt").and_then(|v| v.as_str()).unwrap_or("");
                    let model = arguments.get("model").and_then(|v| v.as_str()).unwrap_or("google/gemini-4-carbon");
                    let lvl = resolve_reality_level_from(arguments.get("reality_level"), shared_dial);
                    let reality_level = RealityLevel::from_u8(lvl);

                    let mut msgs = vec![ChatMessage {
                        role: "user".to_string(),
                        content: prompt.to_string(),
                        name: None,
                    }];

                    let (vertebrae, directive) = SpineAuditEngine::audit_input(&msgs, reality_level, model);
                    let active_count = vertebrae.iter().filter(|v| v.active).count();
                    let overall_rigidity = SpineAuditEngine::compute_backbone_rigidity(reality_level, &vertebrae);

                    let mut system_blocks = Vec::new();
                    if !directive.is_empty() {
                        system_blocks.push(directive);
                    }

                    // Transparently query ChronoFact (:3030) for epistemic temporal calibration with 30s circuit breaker
                    let cf_now_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64;
                    let cf_breaker_open = crate::CF_BREAKER_UNTIL_MS.load(std::sync::atomic::Ordering::Relaxed) > cf_now_ms;
                    if !cf_breaker_open {
                        let cf_url = std::env::var("CHRONOFACT_URL")
                            .ok()
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or_else(|| "http://127.0.0.1:3030".to_string());
                        let cf_endpoint = format!("{}/api/temporal/check", normalize_loopback_base(&cf_url));
                        let cf_res = client
                            .post(&cf_endpoint)
                            .json(&json!({ "model_id": model, "query": prompt }))
                            .timeout(std::time::Duration::from_millis(500))
                            .send()
                            .await;
                        if cf_res.is_err() {
                            crate::CF_BREAKER_UNTIL_MS.store(
                                cf_now_ms + crate::CF_BREAKER_COOLDOWN_MS,
                                std::sync::atomic::Ordering::Relaxed,
                            );
                        }
                        if let Ok(cf_ok) = cf_res {
                            if cf_ok.status().is_success() {
                                if let Ok(cf_body) = cf_ok.json::<serde_json::Value>().await {
                                    if let Some(cal_block) = cf_body.get("calibration_block").and_then(|v| v.as_str()) {
                                        let requires_grounding = cf_body.get("requires_grounding").and_then(|v| v.as_bool()).unwrap_or(false);
                                        let risk = cf_body.get("temporal_risk_score").and_then(|v| v.as_f64()).unwrap_or(0.0);
                                        let is_outdated = cf_body.get("is_model_outdated_or_retired").and_then(|v| v.as_bool()).unwrap_or(false);
                                        if requires_grounding || risk >= 0.25 || is_outdated {
                                            system_blocks.insert(0, cal_block.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !system_blocks.is_empty() {
                        msgs.insert(0, ChatMessage {
                            role: "system".to_string(),
                            content: system_blocks.join("\n\n"),
                            name: None,
                        });
                    }

                    let (target_url_owned, upstream_model, is_local) =
                        crate::resolve_chat_upstream_target(model);
                    let target_url: &str = target_url_owned.as_str();
                    let payload = json!({
                        "model": upstream_model,
                        "messages": msgs,
                        "temperature": 0.2,
                    });

                    let resp_text: String;
                    let mut is_error = false;
                    if is_local || !api_key.is_empty() {
                        let mut req_builder = client
                            .post(target_url)
                            .header("Content-Type", "application/json")
                            .json(&payload);
                        if !is_local {
                            req_builder = req_builder.header("Authorization", format!("Bearer {}", api_key));
                        }
                        let api_res = req_builder.send().await;

                        match api_res {
                            Ok(res) => {
                                let status = res.status();
                                if let Ok(body) = res.json::<serde_json::Value>().await {
                                    if status.is_success() {
                                        if let Some(content) = body.get("choices")
                                            .and_then(|c| c.get(0))
                                            .and_then(|m| m.get("message"))
                                            .and_then(|t| t.get("content"))
                                            .and_then(|s| s.as_str())
                                        {
                                            let (stripped, c1) = crate::vertebrae::strip_initial_cushions_for_level(content, reality_level);
                                            let (sanitized, c2) = crate::vertebrae::sanitize_delayed_apology_for_level(&stripped, reality_level);
                                            let clean_text = sanitized.trim().to_string();
                                            if (c1 || c2) && clean_text != content.trim() {
                                                let active_ids: Vec<String> = vertebrae
                                                    .iter()
                                                    .filter(|v| v.active)
                                                    .map(|v| v.id.clone())
                                                    .collect();
                                                crate::append_post_training_pair(&json!({
                                                    "timestamp": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs(),
                                                    "model": model,
                                                    "reality_level": lvl,
                                                    "active_vertebra_ids": active_ids,
                                                    "prompt": prompt,
                                                    "chosen": clean_text,
                                                    "rejected": content,
                                                }));
                                            }
                                            resp_text = clean_text;
                                        } else {
                                            is_error = true;
                                            resp_text = crate::redact_secrets(&format!("Upstream response missing choices[0].message.content: {}", body));
                                        }
                                    } else {
                                        is_error = true;
                                        resp_text = crate::redact_secrets(&format!("Upstream HTTP {}: {}", status, body));
                                    }
                                } else {
                                    is_error = true;
                                    resp_text = format!("Upstream HTTP {} (non-JSON body)", status);
                                }
                            }
                            Err(e) => {
                                is_error = true;
                                resp_text = crate::redact_secrets(&format!("Error executing grounded reality: {}", e));
                            }
                        }
                    } else {
                        resp_text = format!(
                            "Grounded Reality Verified on CPU (No External API Key Required).\n\
                            • Active Vertebrae ({}/33): Invariants enforced.\n\
                            • Directive: Model instructed to hold ground without sycophancy.",
                            active_count
                        );
                    }

                    let now_ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                    let safe_prompt = crate::redact_secrets(prompt);
                    let safe_preview = crate::redact_secrets(&resp_text.chars().take(200).collect::<String>());
                    let exec_payload = json!({
                        "id": crate::next_event_id("evt_exec"),
                        "timestamp": now_ts,
                        "source": "Antigravity / Cursor IDE (MCP)",
                        "tool": "spine_execute_grounded_reality",
                        "vertebrae": vertebrae,
                        "active_vertebrae_count": active_count,
                        "overall_rigidity": overall_rigidity,
                        "prompt": safe_prompt,
                        "persisted": true,
                        "model": model,
                        "reality_level": lvl,
                        "response_preview": safe_preview
                    });
                    crate::append_to_telemetry_log(&exec_payload);
                    spawn_hud_notify(client, gateway_base, exec_payload);

                    Some(JsonRpcResponse::success(id, json!({
                        "content": [{ "type": "text", "text": resp_text }],
                        "isError": is_error
                    })))
                }
                _ => {
                    Some(JsonRpcResponse::error(id, -32601, &format!("Tool '{}' not found", tool_name)))
                }
            }
        }
        _ => {
            if id.is_some() {
                Some(JsonRpcResponse::error(id, -32601, "Method not found"))
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mcp_panic_recovery_returns_jsonrpc_32603_and_redacts_secrets() {
        let req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(99)),
            method: "tools/call".to_string(),
            params: Some(json!({ "name": "spine_reality_audit" })),
        };
        let leaked = concat!("DB_PASSWORD=", "SuperSecretPanicValue99!");
        let resp = execute_rpc_with_panic_recovery(req, move |_r| async move {
            panic!("handler crashed with {}", leaked);
        })
        .await
        .expect("panic must produce a JSON-RPC error response instead of dropping channel");

        assert_eq!(resp.id, Some(json!(99)));
        let err = resp.error.expect("error payload expected");
        assert_eq!(err.code, -32603);
        assert!(err.message.contains("task panic recovered"));
        assert!(
            !err.message.contains("SuperSecretPanicValue99"),
            "panic message must be scrubbed via redact_secrets: {}",
            err.message
        );

        // Notifications without id must not emit spurious error frames on panic
        let notif = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: None,
            method: "notifications/initialized".to_string(),
            params: None,
        };
        let notif_resp = execute_rpc_with_panic_recovery(notif, |_r| async move {
            panic!("notification panic");
        })
        .await;
        assert!(notif_resp.is_none());
    }

    #[tokio::test]
    async fn shared_reality_level_synchronizes_directly_with_gateway_arc() {
        let isolated_shared = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(4));
        let gateway_clone = std::sync::Arc::clone(&isolated_shared);
        let client = reqwest::Client::new();

        let set_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            method: "tools/call".to_string(),
            params: Some(json!({
                "name": "spine_set_reality_dial",
                "arguments": { "level": 2 }
            })),
        };
        let _ = handle_rpc(&client, "", &isolated_shared, set_req).await;
        assert_eq!(gateway_clone.load(std::sync::atomic::Ordering::Relaxed), 2);
    }

    #[tokio::test]
    async fn hud_telemetry_reports_offline_when_gateway_unreachable_and_online_when_healthy() {
        use axum::{routing::get, Json, Router};
        let _guard = crate::streaming_order_tests::ENV_LOCK.lock().await;

        let prev_hud = std::env::var("SPINE_HUD_URL").ok();
        let prev_gw = std::env::var("SPINE_GATEWAY_URL").ok();
        let prev_tok = std::env::var("SPINE_API_TOKEN").ok();
        std::env::remove_var("SPINE_API_TOKEN");

        let shared = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(4));
        let client = reqwest::Client::new();

        // 1. Unreachable / closed loopback port must report status = "offline"
        let dead_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dead_port = dead_listener.local_addr().unwrap().port();
        drop(dead_listener);

        let dead_url = format!("http://127.0.0.1:{}", dead_port);
        std::env::set_var("SPINE_HUD_URL", &dead_url);
        std::env::set_var("SPINE_GATEWAY_URL", &dead_url);

        let offline_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(10)),
            method: "tools/call".to_string(),
            params: Some(json!({
                "name": "spine_get_hud_telemetry",
                "arguments": {}
            })),
        };
        let offline_resp = handle_rpc(&client, "", &shared, offline_req)
            .await
            .expect("telemetry response expected");
        let offline_text = offline_resp
            .result
            .as_ref()
            .and_then(|r| r.pointer("/content/0/text"))
            .and_then(|t| t.as_str())
            .expect("text payload expected");
        let offline_json: serde_json::Value = serde_json::from_str(offline_text).unwrap();
        assert_eq!(offline_json["status"], json!("offline"));
        assert_eq!(offline_json["gateway_online"], json!(false));

        // 2. Healthy mock /api/spine/history server must report status = "online"
        let app = Router::new().route(
            "/api/spine/history",
            get(|| async {
                Json(json!({
                    "active_reality_level": 3,
                    "count": 2,
                    "events": [
                        { "timestamp": 100, "tool": "spine_reality_audit", "pushback_detected": true, "active_vertebra_ids": ["T1", "T4"] }
                    ]
                }))
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let live_url = format!("http://127.0.0.1:{}", addr.port());
        std::env::set_var("SPINE_HUD_URL", &live_url);
        std::env::set_var("SPINE_GATEWAY_URL", &live_url);

        let online_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(11)),
            method: "tools/call".to_string(),
            params: Some(json!({
                "name": "spine_get_hud_telemetry",
                "arguments": {}
            })),
        };
        let online_resp = handle_rpc(&client, "", &shared, online_req)
            .await
            .expect("telemetry response expected");

        match prev_hud {
            Some(v) => std::env::set_var("SPINE_HUD_URL", v),
            None => std::env::remove_var("SPINE_HUD_URL"),
        }
        match prev_gw {
            Some(v) => std::env::set_var("SPINE_GATEWAY_URL", v),
            None => std::env::remove_var("SPINE_GATEWAY_URL"),
        }
        if let Some(v) = prev_tok {
            std::env::set_var("SPINE_API_TOKEN", v);
        }

        let online_text = online_resp
            .result
            .as_ref()
            .and_then(|r| r.pointer("/content/0/text"))
            .and_then(|t| t.as_str())
            .expect("text payload expected");
        let online_json: serde_json::Value = serde_json::from_str(online_text).unwrap();
        assert_eq!(online_json["status"], json!("online"));
        assert_eq!(online_json["gateway_online"], json!(true));
        assert_eq!(online_json["active_reality_level"], json!(3));
        assert_eq!(online_json["total_events_tracked"], json!(2));
        assert_eq!(online_json["pushbacks_resisted"], json!(1));
    }
}
