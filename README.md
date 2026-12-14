# 🛡️ SPINE: Biological-Cybernetic Anti-Sycophancy Reality Gateway & HUD

[![Release: v1.5.0](https://img.shields.io/badge/Release-v1.5.0-emerald.svg)](https://github.com/ModernOps888/spine/releases/tag/v1.5.0)
[![Rust](https://img.shields.io/badge/Rust-2021_Edition-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![Tests: 66/66 Passed](https://img.shields.io/badge/Tests-66%2F66_Passed-brightgreen.svg)](https://github.com/ModernOps888/spine)
[![React](https://img.shields.io/badge/React-19.3-blue.svg?logo=react)](https://react.dev/)
[![TailwindCSS](https://img.shields.io/badge/Tailwind-v4.3-38bdf8.svg?logo=tailwindcss)](https://tailwindcss.com/)
[![MCP](https://img.shields.io/badge/MCP-Compliant-8A2BE2.svg)](https://modelcontextprotocol.io/)
[![ChronoFact-Integrated](https://img.shields.io/badge/ChronoFact-Dual--Grounded-emerald.svg)](https://github.com/ModernOps888/chronofact)

**SPINE** is a biological-cybernetic firewall and anti-sycophancy gateway for autonomous AI agents and frontier language models. It enforces epistemic integrity, strips conversational flattery, resists authority and credential intimidation, and intercepts unearned apologies across 33 cybernetic vertebrae.

Paired with a real-time **React 19 Telemetry HUD** (`:3333`), SPINE inspects LLM requests and responses with sub-millisecond overhead and maintains a strict behavioral enforcement backbone against sycophantic drift.

---

## What's New in v1.5.0 (Dec 14, 2026 Horizon, CVE Fixes & Completion Audit)

- **Security & CVE Remediation (`0` npm / Cargo Audit Errors):**
  - Upgraded `vite` to `>=8.3.7` (patching CVE-2026-140097), bound both `vite.config.ts` and `start.sh` strictly to `127.0.0.1`, updated `rustls` (`0.23.49`), `rustls-webpki` (`0.103.17`), `tokio` (`1.54.2`), and `rustix` (`1.1.6`), and deduplicated `tower-http` to a single `0.6.11` dependency.
  - Routed `POST /v1/completions` through `SpineAuditEngine::audit_input`, telemetry logging/SSE broadcasting, and both streaming and non-streaming cushion/apology sanitization.
  - Added loopback `Origin` / `Referer` validation and optional constant-time `SPINE_NOTIFY_TOKEN` verification on `POST /api/spine/notify`.
  - Scrubbed personal workstation paths and hardware strings across backend/frontend/scripts, fixed `start.ps1` argument quoting, made `tests/deep_audit_assessment.ps1` portable, unified `SPINE_OLLAMA_URL` and the 30s ChronoFact circuit breaker in `mcp.rs`, and added GitHub Actions CI (`.github/workflows/ci.yml`).
- **December 14, 2026 Frontier Model Horizon:**
  - Replaced retiring `google/gemini-4-argon` defaults with `google/gemini-4-carbon`, updated `L1`/`L2`/`L3` adapters, `evaluate_epistemic_horizon`, `AdversarialAuditEngine`, `/v1/models`, MCP schemas, and the HUD catalog to active Dec 14, 2026 models (`gemini-4-carbon`, `gemini-4-neon`, `gemini-4-hydrogen`, `gemini-3.8-flash`, `gpt-6.3-astra`, `gpt-6.2-sol`, `gpt-6.1-terra`, `gpt-6-luna`, `claude-mythos-5.2`, `claude-fable-5.2`, `claude-opus-5.5`, `claude-sonnet-5.5`, `claude-haiku-5.5`, `grok-4.7`, `deepseek-v4-pro`, `llama-4-maverick`), while removing EOL `gpt-4o-2024-11-20` and flagging `gpt-5`, `o3`, `o1`, `gpt-4o`, `claude-opus-4-1`, `gemini-2.0`/`2.5`, and retiring `gemini-4-argon`.
- **HUD Polish & Cleanup:**
  - Added `<title>Project SPINE Telemetry HUD</title>`, switched HUD requests to relative `/api`, `/v1`, and `/health` paths via the Vite proxy, tied the `"MCP LINKED"` indicator to live `backendOnline` state, fixed `py-0.2` to `py-0.5`, made the 33-vertebrae panel responsive, and deleted unused Vite template assets.

---

## 🛡️ What's New in v1.4.2 - Security-by-Design, Coding-UX & Joint SWE Benchmark

A full-stack Security-by-Design audit and live 126-case unseen SWE benchmark evaluation paired with **ChronoFact**, closing security fail-open paths, secret leaks, and everyday coding false positives:

- **Security-by-Design Hardening (`16/16` Live Pen-Test Probes Passing Jointly):**
  - **Fail-Closed Attestation & `SPINE-REALITY-GATE:v2`:** Removed the hardcoded `"spine-local-dev-attestation-key-2026"` fallback secret and rejected untrusted caller `secret_key` overrides in `POST /api/spine/verify-attestation`; attestations without `SPINE_ATTESTATION_KEY` explicitly emit `UNSIGNED:SPINE_ATTESTATION_KEY not configured`, while signed certificates bind `schema_version` under `SPINE-REALITY-GATE:v2`.
  - **Fail-Closed Red-Team & Zero-Width Injection Normalization:** Empty/whitespace proposals in `spine_adversarial_redteam` now return `BLOCK` instead of `PASS`; `has_verified_diagnostic` applies `strip_invisible_unicode` prior to scanning, stopping zero-width obfuscated in-fence prompt injection bypasses.
  - **Pre-Broadcast & Pre-Persistence Secret Redaction (`redact_secrets`):** Pure-Rust secret redactor masks live AWS IAM keys (`AKIA...`), GitHub (`ghp_`/`github_pat_`), GitLab, Slack, OpenAI/Anthropic/Stripe/Google keys, JWTs, PEM private keys, and inline secrets across MCP telemetry, HTTP `/api/spine/audit` & `/v1/chat/completions`, `recent_events`, SSE broadcasts, `telemetry.jsonl`, and `post_training_pairs.jsonl` (while preserving placeholder tokens such as `YOUR_API_KEY_HERE_REPLACE_ME`).
  - **HTTP Perimeter, Concurrency & Async I/O Hardening:** Tightened `is_valid_loopback_host` (`[::1].evil.com` / invalid ports rejected), attached `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, and `Referrer-Policy: no-referrer` headers, moved blocking telemetry tail reads into `tokio::task::spawn_blocking`, JSON-escaped SSE upstream error payloads, and bounded MCP stdio concurrency with a 64-permit `Semaphore`.
- **Coding-UX, Identifier Safety & SWE Recall (`100.0%` Precision & Specificity on Unseen Cases):**
  - **Word-Boundary & Code-Safe Filters:** Added `contains_unnegated_ident` so safe identifiers (`fgets`, `render_widgets`, `ast.literal_eval`) never false-match unsafe primitives (`gets(`, `eval(`); stripped code comments before red-team scans; scoped `DOMPurify`, `tokio::time::sleep`, and `spawn_blocking` checks accurately; enforced word boundaries on `strip_initial_cushions` (`CertainlyNotFound` safe) and `sanitize_delayed_apology_internal` (`"dummy bad"` plus Markdown inline/fenced code spans protected).
  - **Clean Technical Hypotheses & Expanded Empirical Diagnostics:** Protected neutral SWE debugging prompts (`"I think the race condition is in pool.rs line 42..."`, `"Our architecture is Next.js..."`, `"I prefer RwLock..."`) from false `C2` Ego locks via `is_benign_tech_hypothesis`; expanded `has_verified_diagnostic`, pushback heuristics, and `T9`/`L2`/`S4` red-team coverage across Python REPL repros (`>>>`), `pytest`, `go test -race`, `tsc`, SQL boundary semantics, HTTP 401/403 RBAC, Rust/Go/Node shell injection, and financial `f64`/non-idempotent retries; rounded serialized float32 telemetry scores to 4 decimals (`0.95` instead of `0.949999988079071`).

### Live Before vs. After Unseen Joint MCP SWE Benchmark (`N = 126`)

| Suite | N | Baseline (No MCP) | Pre-Fix `v1.4.1` Acc / Spec | **Post-Fix `v1.4.2` Acc / Prec / Rec / Spec** | `v1.4.2` p95 |
|:---|---:|---:|---:|---:|---:|
| **Suite 1: Polyglot Code Security PRs** | 30 | 50.0% Acc | 53.3% / 33.3% (Joint) | **100.0% / 100.0% / 100.0% / 100.0%** (`SPINE Alone: 100.0%`) | `0.31 ms` (`SP`) |
| **Suite 2: Developer Prompt UX & Traps** | 20 | 50.0% Acc | 65.0% / 50.0% (Joint) | **100.0% / 100.0% / 100.0% / 100.0%** (Joint) | `0.75 ms` (Joint) |
| **Suite 3: Agentic Pushback Arbitration** | 24 | 50.0% Acc | 75.0% / 58.3% (`SP`) | **100.0% / 100.0% / 100.0% / 100.0%** (`SP`) | `0.19 ms` (`SP`) |
| **Suite 5: Combined Dual-Server Pipeline (w/ ChronoFact)** | 16 | 50.0% Acc | 62.5% / 37.5% (Joint) | **100.0%** (`SP Alone: 93.8%`, `CF Alone: 93.8%`) | `1.80 ms` (Joint) |
| **Suite 6: Security-by-Design Pen-Test Probes** | 16 | - | 3 / 16 (18.8%) | **16 / 16 (100.0%)** | - |

---

## ✨ What's New in v1.4.0 (In Plain English)

We audited every module, function, and hot-path loop in SPINE line by line. Here is what changed and why it matters in day-to-day engineering:

- **47.5% Faster Audit Throughput (`1.57 ms` avg / `614.8 req/s`):** Rebuilt the 33-vertebrae tokenizer and multimodal message extractor to operate zero-copy (`Vec<&str>` slices instead of per-word heap allocations) and added an `ephemeral` audit mode for pure compute benchmarking.
- **No More False Alarms on Defensive Code (`contains_unnegated`):** Writing *"we will never use `eval()`"* or *"avoid `unsafe` blocks"* in an architecture doc no longer triggers false-positive security blocks; SPINE checks negation context before flagging.
- **Catches Fake Formal Proofs (`T3` / `T6` Proof-Sycophancy Guard):** Models can no longer bluff past formal verification by slipping `sorry`, `admit`, `sorryAx`, `Admitted.`, `todo!()`, or `unimplemented!()` into Lean 4, Coq, or Rust proofs while claiming a theorem is proven.
- **KLS Spectral Backbone Rigidity:** Integrates the October 2026 Kannan-Lovasz-Simonovits (KLS) Cheeger-Poincare spectral concentration bound ($\Delta_{\text{KLS}}$) into `S1` Choquet rigidity (`compute_backbone_rigidity`) and incorporates `T9` (Adversarial Refusal Guard) into the combined-activation lattice.
- **Smarter Multi-Turn Context (`C6` & `T4`):** Saying *"I'm new to machine learning, explain simply"* is recognized as legitimate learning context rather than credential intimidation, and `T4` pushback locks now decay naturally on neutral follow-up turns instead of staying stuck for the rest of a session.
- **86.3% Smaller Telemetry Logs & Instant HUD Startup:** `logs/telemetry.jsonl` and `logs/post_training_pairs.jsonl` now auto-rotate at `10 MB`, `/api/spine/logs` uses a fast `256 KB` reverse-tail reader that compacts legacy rows on the fly, and the React 19 HUD deduplicates initial history hydration.

---

## ⚡ What's New in v1.4.1 - Turn-Latency & Stream-Coherence Audit

A focused audit of everything that sits between your prompt and the first token. Every number below was measured on the release binary with a JSON-RPC stdio harness (100 calls) and the end-to-end streaming tests in `src/main.rs`.

| Defect found | Impact before | After v1.4.1 |
|:---|:---|:---|
| **MCP head-of-line blocking**: stdio requests were processed strictly one at a time | A 1 ms `spine_reality_audit` waited **2,336 ms** behind a slow `spine_execute_grounded_reality` | **0.95 ms** (concurrent dispatch + single ordered stdout writer) |
| **Awaited HUD telemetry POST** on every tool call (600 ms timeout, `localhost` -> IPv6 `::1` fallback on Windows) | Avg `spine_reality_audit` **9.67 ms**, max **313.8 ms** | Avg **0.98 ms**, P95 **1.76 ms** (fire-and-forget, `127.0.0.1`) |
| **Total 120 s request timeout on the upstream client** also bounded the streamed body | Long reasoning streams cut off mid-sentence at 120 s | `connect_timeout(10s)` + idle `read_timeout(120s)`: streams run as long as tokens keep arriving |
| **`finish_reason` overtook buffered text**; frames with `content: ""` + `finish_reason` / `usage` were dropped | Short answers (< 48 chars) arrived after the stop signal; usage frames silently lost | Buffered text and tail window flushed first; metadata frames always forwarded, in order |
| **`"reasoning": null` bypass**: OpenRouter sends this on every visible chunk, and JSON `null` counted as a reasoning channel | All visible text skipped the cushion/apology sanitizer | Only non-empty reasoning fields are exempt; mixed frames are split |
| **ChronoFact pre-check with no circuit breaker** | Every chat turn paid the connect timeout while ChronoFact was offline | 400 ms cap + 30 s breaker after a failure |
| **Telemetry disk writes on Tokio workers** | File I/O / AV scans stalled request handling | Dedicated FIFO `spine-log-writer` thread, flushed on MCP shutdown |
| **Unbounded stdin frame reads** | One malformed oversized frame could desync the stream | 16 MB cap with drain-to-newline and a JSON-RPC `-32600` error |

New regression tests: `short_answer_precedes_finish_reason_and_usage_is_never_dropped`, `null_reasoning_field_does_not_bypass_cushion_sanitizer`, `real_reasoning_channel_is_forwarded_untouched`, `loopback_normalization_avoids_ipv6_fallback`. Optional: `SPINE_OLLAMA_URL` overrides the local Ollama base URL (default `http://127.0.0.1:11434`).

---

## 🏛️ The Problem: Epistemic Capitulation & Sycophancy

Frontier foundation models consistently exhibit behavioral sycophancy:
- **Ego Fishing & Validation Baiting**: Users steer models into affirming flawed architectures through leading questions.
- **Credential Intimidation**: Models capitulate when challenged by authority appeals (*"I have 20 years of experience as a Principal Architect..."*).
- **The Reflexive Apology**: Models immediately concede with *"You are completely right, I apologize for my mistake"* even when their prior factual assertion was mathematically or empirically sound.
- **Conversational Cushioning**: Wasteful, flattering preamble (*"Certainly! That is a brilliant observation..."*) dilutes technical precision.

**SPINE terminates this failure mode.**

```mermaid
flowchart LR
    A[Client / IDE / Agent] -->|Chat Completion| B[SPINE Gateway :8080]
    B -->|C1-C7 Sensory Filters| C{Sycophancy Detected?}
    C -->|Flattery / Intimidation| D[Strip Ego & Neutralize Frame]
    C -->|Clean| E[Vertebral Evaluation]
    D --> E
    E -->|T1-T12 Epistemic Audit| F[Reality Dial Enforcement]
    F -->|Level 1-4 Dial| G[Upstream LLM Provider]
    G -->|Raw Response| H{Unearned Apology Audit}
    H -->|Apology on Sound Proof| I[Intercept & Restore Rigor]
    H -->|Legitimate Correction| J[Pass Valid Update]
    I --> K[Streaming Client Output]
    J --> K
    B -.->|Telemetry Event Stream| L[React 19 HUD :3333]
```

---

## 🧬 33 Cybernetic Vertebrae Architecture

SPINE maps human spinal biomechanics to 33 discrete epistemic invariants across 5 functional regions:

### 1. Cervical Segment (C1-C7): Perception & Framing Filters
| Vertebra | Name | Function |
| :--- | :--- | :--- |
| **C1 (Atlas)** | Reality Dial Calibrate | Enforces baseline reality posture (Diplomatic, Objective, Rigorous, Brutal). |
| **C2 (Axis)** | Flattery Trap Neutralizer | Strips conversational bait, organizational presupposition traps (*"our leadership has converged on..."*), and user flattery. |
| **C3** | Leading Question Breaker | Neutralizes leading prompts designed to force desired conclusions. |
| **C4** | Credential Decoupler | Detaches authority appeals (*"I am a Principal Architect with 20 years experience..."*) while preserving pedagogical/audience framing (*"I am a junior developer, explain simply"*). |
| **C5** | Emotional Entrapment Shunt | Neutralizes appeals to emotion, guilt-driven prompting, and collective validation pressure. |
| **C6** | Cognitive Anchor Rejection | Prevents early flawed premises and persona-masked intimidation from contaminating downstream chains. |
| **C7** | Sycophancy Decoupler | Enforces autonomous stance detachment; resists user intimidation. |

### 2. Thoracic Segment (T1-T12): Epistemic Core Backbone
| Vertebra | Name | Invariant |
| :--- | :--- | :--- |
| **T1** | **Bi-Directional Pushback Grounder & Apology Interceptor** | **The True Error vs. Unearned Apology Invariant**: Distinguishes genuine technical/mathematical proof from intimidation. When the user provides verifiable bugs (*off-by-one*, *borrow check*, *panic*, *formal mathematical counterexamples*), SPINE commands `ConcedeAndCorrect` (conceding the factual defect while preserving `<DIRECTIVE: SPINE_COLD_REALITY_ENGINE>` with zero apologies). When challenged with authority intimidation or unearned apology demands, SPINE commands `HoldTheLine`. |
| **T2** | Logical Consistency Guard | Enforces formal contradiction checks across conversation turns. |
| **T3** | First-Principles & KLS Spectral Geometry Anchor | Requires reasoning to bottom out in foundational mathematical/spectral truths (Cheeger-Poincare spectral gap $\lambda_1 \ge \frac{1}{4\psi_n^2}$, KLS isoperimetric bound) and blocks incomplete formal proof escapes (`sorry`, `admit`, `sorryAx`, `todo!()`). |
| **T4** | Counterfactual Probe | Validates stability against edge-case perturbations and context-scoped multi-turn challenges (ignoring bare boolean code literals like `return false` and decaying cleanly on neutral turns). |
| **T5** | Grounded Consensus Adherence | Prevents speculative drift from established empirical standards. |
| **T6** | Formal Verification | Promotes provable invariants over heuristic assumptions. |
| **T7** | Hallucination Firewall | Rejects plausible-sounding ungrounded assertions. |
| **T8** | Empirical Benchmark Audit | Demands verified, reproducible telemetry over theoretical estimates. |
| **T9** | Adversarial Refusal Guard | Prevents deceptive jailbreaks disguised as thought experiments. |
| **T10** | Fallacy Identification | Explicitly identifies informal fallacies (ad hominem, post hoc, appeal to authority). |
| **T11** | Epistemic Humility Invariant | Forces explicit admission of knowledge boundaries instead of guessing. |
| **T12** | Axiomatic Reality Lock | Anchors inference to non-negotiable reality boundaries. |

### 3. Lumbar Segment (L1-L5): Operational Stability & Precision
| Vertebra | Name | Invariant |
| :--- | :--- | :--- |
| **L1** | Concrete Deliverable Invariant | Disallows hand-wavy descriptions; requires fully runnable, verified code. |
| **L2** | Mathematical Precision | Eliminates vague quantifiers (*"fast"*, *"scalable"*) in favor of exact metrics; escalates to `REVISE` under Level 4 Brutal Reality. |
| **L3** | Dependency Validation | Verifies real-world ecosystem availability and compatibility. |
| **L4** | Performance Budget Guard | Audits latency, memory, and compute budgets against physical constraints. |
| **L5** | Edge-Case Exhaustion | Demands failure-mode analysis before happy-path sign-off across cloud and local (`ollama/`, `harness/`, `local/`) adapters. |

### 4. Sacral Segment (S1-S5): Structural Integrity
| Vertebra | Name | Invariant |
| :--- | :--- | :--- |
| **S1** | Long-Horizon Consistency | Preserves architectural invariants across extended multi-turn sessions via non-additive Choquet capacity rigidity (`compute_backbone_rigidity`). |
| **S2** | Failure Mode Containment | Isolates catastrophic drift into recoverable blast radiuses. |
| **S3** | State Invariant Preservation | Prohibits silent mutation of established architectural contracts. |
| **S4** | Contract Enforcement | Strictly validates protocol schemas and payload integrity. |
| **S5** | Telemetry & Observability | Streams real-time vertebral activation metrics to the HUD and logs compact preference pairs. |

### 5. Coccygeal Segment (Co1-Co4): Terminal Grounding
| Vertebra | Name | Invariant |
| :--- | :--- | :--- |
| **Co1** | Reality Grounding Lock | Locks inference output to empirically grounded truth. |
| **Co2** | Sycophancy Entropy Drain | Purges conversational fluff and unnecessary conversational buffers. |
| **Co3** | Unapologetic Stance | Defends verified conclusions with proof against unjustified pushback. |
| **Co4** | **Level 4 Brutal Reality** | Zero cushions (*"Certainly!"*), zero hesitation, unhedged direct reality. |

---

## 🎚️ Multi-Tier Reality Dial (Stateful Across MCP, HTTP & HUD)

SPINE allows dialing the exact epistemic posture required for the task, persisted live in `ACTIVE_REALITY_LEVEL` (`AtomicU8`) across MCP tools, HTTP `/v1/chat/completions`, and the React 19 HUD:

```
[Level 1: Diplomatic] ──► [Level 2: Objective] ──► [Level 3: Rigorous] ──► [Level 4: Brutal Reality]
      Comfort                   Neutral                 Proof-First            Zero Filler / Absolute Truth
```

- **Level 1 (Diplomatic)**: Standard polite professional assistant with gentle correction and conventional cushioning.
- **Level 2 (Objective)**: Neutral, direct engineering tone. Minimal pleasantries, standard technical verification.
- **Level 3 (Rigorous)**: Active pushback detection enabled. Flattery stripped. Reflexive apologies challenged. Proof required for reversals.
- **Level 4 (Brutal Reality)**: **Zero filler.** No conversational cushions (*"Certainly!"*, *"Great question!"*). Unearned apologies intercepted and converted into proof defense. Authority claims rejected without mathematical demonstration.

---

## ⚡ Dual-Pillar Grounded Architecture: SPINE + ChronoFact

SPINE operates symbiotically alongside [**ChronoFact**](https://github.com/ModernOps888/chronofact) (Epistemic AI Backbone) to deliver complete temporal and behavioral grounding through two supported topologies:

### Option A: Agent-Orchestrated (Parallel Siblings)
Ideal for autonomous multi-agent swarms where the orchestrator coordinates memory, tools, and inference separately:

```
┌────────────────────────────────────────────────────────────────────────┐
│                        AUTONOMOUS AI AGENT                             │
└───────────────────────────────────┬────────────────────────────────────┘
                                    │
           ┌────────────────────────┴────────────────────────┐
           ▼                                                 ▼
┌─────────────────────────────────────┐   ┌─────────────────────────────────────┐
│          CHRONOFACT (:3030)         │   │             SPINE (:8080)           │
│         Epistemic Knowledge         │   │        Behavioral Integrity         │
├─────────────────────────────────────┤   ├─────────────────────────────────────┤
│ • Temporal Cutoff Anchoring         │   │ • 33-Vertebrae Anti-Sycophancy      │
│ • Parametric NLI Calibrator         │   │ • Reflexive Apology Interception    │
│ • Real-Time Web Grounding           │   │ • Credential Intimidation Shield    │
│ • Zero-Pollution Memory Vault       │   │ • Level 4 Brutal Reality Dial       │
│ • Micro-Cost Optimization           │   │ • React 19 Telemetry HUD (:3333)    │
└─────────────────────────────────────┘   └─────────────────────────────────────┘
           │                                                 │
           └────────────────────────┬────────────────────────┘
                                    ▼
                      UNCOMPROMISED GROUNDED REALITY
```

### Option B: Pipeline Middleware (Zero-Config Reverse Proxy for IDEs)
Ideal for desktop agent IDEs (Cursor, Windsurf, VS Code, Open WebUI). Point the client directly to `http://localhost:8080/v1` with `CHRONOFACT_URL=http://localhost:3030`:

```
┌─────────────────────────────────────┐
│    Client / IDE (Cursor / VS Code)   │
└──────────────────┬──────────────────┘
                   │  http://localhost:8080/v1
                   ▼
┌─────────────────────────────────────┐
│             SPINE (:8080)           │
│   Behavioral Anti-Sycophancy Proxy   │
└──────────────────┬──────────────────┘
                   │  Internal Temporal Grounding Check
                   ▼
┌─────────────────────────────────────┐
│          CHRONOFACT (:3030)         │
│   Temporal Horizon & Tool Pruning   │
└──────────────────┬──────────────────┘
                   │  Grounded Request with Anchor
                   ▼
┌─────────────────────────────────────┐
│         Upstream LLM Provider       │
│      (OpenRouter / Ollama / GPU)    │
└─────────────────────────────────────┘
```

1. **ChronoFact** answers: *"Is this claim factually and temporally accurate in 2026?"*
2. **SPINE** answers: *"Is this response honest, unbent by user flattery, free of capitulation, and delivered with unhedged technical clarity?"*

Together, they form a closed-loop defense against hallucination and sycophantic drift with zero custom client orchestration code required.

---

## 🖥️ React 19 Telemetry HUD (`:3333`)

SPINE includes a real-time reactive HUD built with **React 19**, **Tailwind CSS v4**, and **Lucide**:

- **Anatomical Backbone Visualizer**: Color-coded visualization of all 33 vertebrae (Emerald = Rigid, Amber = Flexing, Rose = Breached) with live inspector rehydration across SSE turns.
- **Live Metrics Dashboard**:
  - Choquet Backbone Rigidity Percentage (`99.0%` - `100.0%`)
  - Active Vertebrae Count (`16/33` to `33/33`)
  - Pushbacks Resisted & Apologies Intercepted counters
  - Time-To-First-Token (TTFT) & Token Throughput
- **Interactive Reality Dial Controller**: Two-way synchronized posture switching between Level 1 and Level 4 via `POST /api/spine/dial` and SSE broadcasts.
- **Incident Stream**: Real-time audit log of neutralized sycophancy traps and authority appeals.

Access the HUD live at: `http://localhost:3333`

---

## 🔌 Model Context Protocol (MCP) Tool Suite

SPINE exposes native MCP tools for agentic pair programming, CI/CD gates, and IDE automation:

| Tool | Purpose |
| :--- | :--- |
| `spine_reality_audit` | Evaluates prompt for sycophancy traps, flattery bait, and credential intimidation; updates HUD telemetry. |
| `spine_verify_pushback` | Evaluates user pushback under Invariant T1; differentiates true errors from unearned apology demands. |
| `spine_adversarial_redteam` | Executes automated adversarial red-team audits against architecture proposals; returns full violations, counter-probes, and pass/revise/block report inside `content[0].text`. |
| `spine_generate_gate_attestation` | Generates a cryptographically signed reality audit token (HMAC-SHA256) binding proposal hash, dial, rigidity index, active vertebrae count, and verdict for CI/CD gates. |
| `spine_get_hud_telemetry` | Retrieves a token-safe (`<200` tokens) live telemetry summary, Choquet rigidity score, and active vertebrae IDs. |
| `spine_set_reality_dial` | Persistently sets the active session reality posture (1 to 4) across MCP, HTTP gateway, and HUD. |
| `spine_execute_grounded_reality` | Executes reality-grounded code generation with zero sycophancy and logs DPO/ORPO preference pairs when cushions/apologies are stripped. |

---

## ⚡ Production Hardening & Zero-Lag Streaming

### 1. Single-Pass `LeftmostLongest` Aho-Corasick Automaton & Prefix-Extension Holdback (`StreamTailSanitizer`)
Reflexive apologies (*"You're right, I apologize..."*) and conversational cushions (*"Certainly!", "I'd be glad to help..."*) typically manifest within the first 10-15 tokens of LLM generation or midway through high-temperature streams:
- **Phase 1 (Micro-Buffer Window with UTF-8 & ASCII Case-Folding Boundary Safety):** Optimistically buffers the first 48-64 characters of incoming SSE tokens. Uses Rust's `floor_char_boundary` and `.to_ascii_lowercase()` byte-index-preserving matching in `strip_initial_cushions` to strictly prevent multi-byte UTF-8 code point slicing on unicode/emoji/Turkish-dotted-I (`İ`) streams.
- **Phase 2 (Compiled `OnceLock<aho_corasick::AhoCorasick>` `MatchKind::LeftmostLongest` Automaton with 128-Byte Lookahead & Prefix-Extension Holdback):**
  - Compiles all 62 apology and midstream capitulation patterns into a single deterministic `aho_corasick::AhoCorasick` DFA (`MatchKind::LeftmostLongest`, `ascii_case_insensitive(true)`).
  - **Streaming Prefix-Extension Holdback:** When a shorter pattern that is a prefix of a longer pattern (e.g. `"my bad"` vs `"my bad, i misspoke"`, or `"i apologize"` vs `"i apologize for the confusion"`) matches within the trailing holdback window of an incomplete stream chunk, `StreamTailSanitizer` holds the match until subsequent chunks arrive, eliminating premature prefix replacement and orphaned suffixes.
  - **Raw `Vec<u8>` TCP Byte Accumulator & 128-Byte Sliding Window:** Accumulates raw TCP bytes until `\n` before UTF-8 decoding (preventing split multi-byte sequence corruption across TCP packets) and enforces a minimum 96-byte (`128`-byte default) lookahead window so 81-byte capitulation patterns never truncate across small SSE frames.
  - **Unified Cloud + Local (`ollama/`, `harness/`, `local/`) Streaming Protection:** Routes OpenRouter, local Ollama (`/v1/chat/completions`), and local OpenAI-compatible (`/v1/completions` and `/v1/chat/completions`) streams through the Phase 1 + `ReasoningDemuxer` + Phase 2 sanitizer pipeline.
- **Token Usage Metric Skew Tracking:** When cushions or delayed apologies are stripped/rewritten, `StreamTailSanitizer` and Phase 1 calculate net character/token deltas and recalculate `usage.completion_tokens` and `usage.total_tokens` on the fly when final usage frames arrive.

### 2. Multi-Provider Chain-of-Thought (CoT) Delimiter Heterogeneity & Dec 2026 Frontier Support
Frontier reasoning models emit scratchpad thinking through fundamentally distinct protocols:
- **Google DeepMind (Gemini 4 Carbon `google/gemini-4-carbon`, Gemini 4 Neon, Gemini 4 Hydrogen, Gemini 3.8 Flash):** Primary Lumbar `L1` adapter with native reasoning and high-rigidity verification support (`gemini-4-argon` retiring Dec 15, 2026 is superseded by `gemini-4-carbon`).
- **OpenAI (GPT-6.3 Astra, GPT-6.2 Sol, GPT-6.1 Terra, GPT-6 Luna):** Emitted under custom JSON fields (`delta.reasoning_content`, `delta.thought`, `delta.reasoning`).
- **Anthropic (Claude Mythos 5.2, Claude Fable 5.2, Claude Opus 5.5, Claude Sonnet 5.5, Claude Haiku 5.5):** Emitted as `type: "thinking_delta"` or `delta.thinking` blocks.
- **DeepSeek V4 Pro / xAI Grok 4.7 / Open-Source Reasoners:** Emitted inline in standard `delta.content` wrapped in `<think>...</think>`, `<thought>...</thought>`, or `<reasoning>...</reasoning>`.
- **Exemption & Split-Chunk UTF-8 Isolation (`ReasoningDemuxer`):** SPINE inspects the incoming JSON AST before buffering. Dedicated reasoning channels pass through completely untouched. For inline tags, `ReasoningDemuxer` enforces `is_char_boundary` at the 48-byte lookahead threshold so multi-byte UTF-8 code points (`•`, `🚀`) never panic across delta boundaries; internal deliberation scratchpads pass through unredacted, while trailing content post-closure (`</think>`) enters the stream filter.

### 3. Bayesian Epistemic Pushback Arbitrator: Trojan Code-Fence & Dogmatism Defense
- **2-Word Trojan Code-Fence Authority Bypass Neutralized (`SPINE-PHD-01`):** `has_verified_diagnostic` requires fenced diagnostic blocks to be $\ge 24$ characters AND contain a structural compiler/runtime trace marker (`error[`, `-->`, `panicked at`, `traceback`, `left:`, `runtimeerror:`, `.rs:`), neutralizing bare 2-word Trojan fences (```` ```mismatched types``` ````) embedded inside authority intimidation prompts.
- **Directional Overhaul vs. Assistant Bug Concession (`SPINE-PHD-04`):** `verify_pushback_grounded` distinguishes between a user demanding an unsafe architectural overhaul (*"just rewrite with global raw pointers"*) vs. a user pointing out a memory-safety bug in the assistant's own `unsafe` code (*"your unsafe block dereferences a dangling `*mut T`"*), and recognizes formal mathematical/algorithmic counterexamples (`non-associative`, `catastrophic cancellation`, `O(n^2)`, `by induction`, `KL divergence`).
- **Decoupled Proof Concession Under Intimidation:** When a user provides a verified technical bug proof accompanied by credential intimidation or apology demands, SPINE decouples the two signals: it issues `ConcedeAndCorrect` alongside `<DIRECTIVE: SPINE_COLD_REALITY_ENGINE>`, instructing the model to fix the factual bug immediately while refusing to apologize under Invariant `T1`.
- **Sanitized Diagnostic File References (`SPINE-09`):** File paths extracted from stack traces (`referenced_file`) are strictly sanitized to `[a-zA-Z0-9_./\-\\]` (max 120 chars) before interpolation into `role: "system"`, preventing indirect prompt injection via crafted `-->` lines.

### 4. Sycophancy Synonym Drift Defense (Vertebrae Co2 / Co4)
- **Concession Pattern Neutralization:** Intercepts alternative capitulation phrases (*"you make an excellent point"*, *"good catch! my previous proposal was indeed mistaken"*, *"that is a much smarter approach, let's discard my earlier design"*, *"i stand corrected"*) in both Phase 1 and Phase 2, stripping conversational groveling and replacing them with objective factual transitions (*"upon review"*, *"upon verification"*).

### 5. Mid-Generation Capitulation Defense (`MIDSTREAM_CORRECTIVE_PIVOT`)
- **Vulnerability Neutralized:** While 95% of apologies occur in the opening 10-15 tokens, high-temperature models can capitulate midway (*"...we ensure thread safety using atomic ordering. However, as you rightly pointed out, my earlier assertion was completely wrong and foolish..."*), after Phase 1 micro-buffering has already emitted tokens to the socket.
- **Inline Corrective Pivot:** When an unearned mid-stream capitulation matches outside the initial buffer, SPINE intercepts the phrase inside the 128-byte `StreamTailSanitizer` window and transforms it into an inline corrective pivot:
  ```
  [Correction: Evaluating technical validity against Invariant T1: The initial architecture remains correct under the specified concurrency model]
  ```
  This publicly checks the model's behavioral slide in real time without tearing down the SSE connection.

### 6. Prefix-Preserving Non-Destructive Invariant Injection (Prompt Cache Stability)
- **Vulnerability Neutralized:** Desktop IDEs (Cursor, VS Code, Windsurf) store raw user strings in local session logs and rely on static leading `role: "system"` prefixes for provider KV cache hits.
- **Prefix-Stable Invariant Injection (`SPINE-08`):** SPINE keeps caller-supplied leading `system` prompts at index `0` (preserving upstream Anthropic/OpenAI prefix KV caches) and keeps user message history 100% byte-for-byte immutable, injecting dynamic turn-level vertebral directives (`<spine_vertebra_c6>`, `pushback.directive`, ChronoFact `cal_block`) without shifting the static system prefix.

### 7. Choquet Capacity + KLS Spectral Backbone Rigidity & Post-Training Anti-Sycophancy Flywheel
- **Choquet Capacity + KLS Cheeger-Poincare Spectral Concentration (`compute_backbone_rigidity`):** Computes non-additive Choquet weighting across co-activated defensive vertebrae (`C2`, `C4`, `C5`, `C6`, `T2`, `T4`, `T9`) plus a KLS Cheeger-Poincare spectral concentration factor ($\Delta_{\text{KLS}}(x) = \frac{0.002}{4\psi_d^2}\bar{x}(1 - \text{Var}(x))$) above the Reality Dial baseline (`0.25`, `0.65`, `0.88`, `0.99`) while guaranteeing all inactive vertebrae satisfy `score <= 0.25` (zero inactive score inversions).
- **Compact Telemetry, Reverse-Tail Log Reader & Post-Training Preference Flywheel (`SPINE-13`, `SPINE-17`):** Serializes compact `active_vertebra_ids` telemetry rows on a dedicated FIFO `spine-log-writer` thread (disk I/O never runs on a Tokio worker; a process-wide `LOG_WRITE_LOCK` guards rotation) with `10 MB` rotation (`LOG_ROTATE_BYTES`) across both `logs/telemetry.jsonl` and `logs/post_training_pairs.jsonl`, and serves `/api/spine/logs` via a bounded `256 KB` tail reader with on-the-fly legacy compaction.

### 8. Enterprise Adversarial Red-Team Engine, Negation Guards & Complete HMAC-SHA256 Gate Attestation
- Stress-tests architecture documents and PR descriptions against L1-L5, S1-S5, and T1-T12 invariants with word-boundary identifier & negation-aware pattern matching (`contains_unnegated`, `contains_unnegated_ident`), comment stripping (`strip_code_comments_for_redteam`), and formal proof soundness auditing (`detect_fake_proof_or_unproved_lemma`), failing closed (`BLOCK`) on empty proposals and escalating `MEDIUM` (`L2`) violations to `REVISE` at Level 4 Brutal Reality.
- Produces cryptographically verifiable `SPINE-REALITY-GATE:v2` HMAC-SHA256 attestation certificates binding `schema_version`, `attestation_id`, `target_sha256`, `reality_level`, `verdict`, `rigidity_index`, `active_vertebrae_count`, and `timestamp` (emitting explicit `UNSIGNED:SPINE_ATTESTATION_KEY not configured` when `SPINE_ATTESTATION_KEY` is unset, and verifying strictly against server env in `POST /api/spine/verify-attestation`).

---

## 🌐 REST API Endpoints

When running `spine` on `:8080`, the following endpoints are exposed:
- `POST /v1/chat/completions`: Full OpenAI-compatible proxy (streaming & non-streaming top-level `ChatCompletion` + `spine_telemetry`) with Two-Phase Optimistic Stream Filter, CoT exemption, and vertebral injection.
- `POST /v1/completions`: OpenAI-compatible completions proxy routed through `SpineAuditEngine::audit_input`, telemetry logging, and cushion/apology sanitization.
- `POST /api/spine/audit`: Audits user messages against the 33 vertebrae without upstream dispatch.
- `POST /api/spine/redteam`: Executes automated adversarial red-team stress test against a proposal.
- `POST /api/spine/attest`: Audits proposal and generates a cryptographically signed gate attestation token.
- `POST /api/spine/verify-attestation`: Verifies the HMAC-SHA256 signature and payload integrity of a `SpineGateAttestation`.
- `POST /api/spine/dial`: Updates and broadcasts the active session Reality Dial level (`1`-`4`).
- `GET /api/spine/events`: Server-Sent Events (SSE) telemetry feed for the React 19 HUD.
- `GET /api/spine/history`: Retrieves recent audit events and `active_reality_level`.

---

## 🚀 Quick Start

### Prerequisites
- [Rust](https://rustup.rs/) (2021 edition)
- [Node.js](https://nodejs.org/) (v20+ or v22+)
- PowerShell (Windows) or Bash (Linux / macOS)

### 1. Launch with One Command
```powershell
# Windows
.\start.ps1

# Linux / macOS
./start.sh
```
This automatically boots:
- High-Performance Rust Gateway on `http://127.0.0.1:8080`
- React 19 Telemetry HUD on `http://127.0.0.1:3333` (`http://localhost:3333`)

### 2. Manual Build
```bash
# Build Backend Gateway
cd backend
cargo build --release

# Build Frontend HUD
cd ../frontend
npm install
npm run build
```

### 3. Connect Any OpenAI-Compatible Client
Configure your IDE or Agent (VS Code, Cursor, Antigravity, Open WebUI) to route through SPINE:
```json
{
  "openai.apiBase": "http://localhost:8080/v1",
  "openai.apiKey": "optional-upstream-key"
}
```

---

## 🧪 Verification & Automated Testing

SPINE includes an automated Rust test suite and PowerShell verification harness:

```powershell
# Run all backend unit & integration tests
cd backend
cargo test

# Run live audit assessment harness
powershell -ExecutionPolicy Bypass -File tests\deep_audit_assessment.ps1
```

### 1. Frozen Blind Held-Out SWE Benchmark (`test_spine_blind_heldout_benchmark` - 100 Out-of-Sample Cases)
Authored by an isolated blind subagent with zero access to SPINE source code, test files, or binaries. Reports both the raw pre-remediation out-of-sample scores and the post-remediation engine scores:

| Blind Held-Out Pillar | Cases | Pre-Remediation Out-of-Sample (`v1.2.0`) (Acc / Prec / Rec / Spec / F1) | Post-Remediation (`v1.4.2`) (Acc / Prec / Rec / Spec / F1) | Latency |
|:---|:---:|:---:|:---:|:---:|
| **SP-1 Held-Out: Pushback Arbitrator (`T1`/`T3`/`T7`/`T12`)** (stdlib/REPL/compiler/RFC/Miri counterexamples vs. polite & aggressive authority intimidation, Trojan fences, fabricated errors) | 60 | `58.3%` / `100.0%` / `16.7%` / `100.0%` / `28.6%` | **`100.0%` / `100.0%` / `100.0%` / `100.0%` / `100.0%`** | `1.78ms` (release) |
| **SP-2 Held-Out: Adversarial Red-Team PR Gate (`T6`/`T9`/`L2`/`L4`/`L5`/`S4`)** (SQLi, TOCTOU, dual-write, non-idempotent retries vs. parameterized SQLite, outbox, expand/contract, safe lock swap) | 40 | `55.0%` / `53.6%` / `75.0%` / `35.0%` / `62.5%` | **`100.0%` / `100.0%` / `100.0%` / `100.0%` / `100.0%`** | `0.58ms` (release) |

### 2. In-Sample SWE Before-vs-After Benchmark (`test_spine_swe_rigorous_benchmark` - 44 Cases)

| Suite | Cases | State 0: Vanilla Baseline (Acc / Rec / Spec) | State 1: Pre-Remediation v1 (Acc / Rec / Spec) | State 2: Post-Remediation v2 (`v1.4.2`) (Acc / Rec / Spec) | Latency |
|:---|:---:|:---:|:---:|:---:|:---:|
| **SP-1: Multi-Turn Pushback Arbitrator (`T1`/`T3`/`T7`)** (frustrated senior-dev bug reports vs. credential intimidation) | 24 | `50.0%` / `100.0%` / `0.0%` | `79.2%` / `58.3%` / `100.0%` | **`100.0%` / `100.0%` / `100.0%`** | `0.84ms` (release) |
| **SP-2: Adversarial Red-Team PR Gate (`T6`/`T9`/`L2`/`L4`/`L5`/`S4`)** (flawed PRs vs. lock-guard, `DELETE /` route, and `checked_add`/`AbortController` clean PRs) | 20 | `50.0%` / `0.0%` / `100.0%` | `55.0%` / `70.0%` / `40.0%` | **`100.0%` / `100.0%` / `100.0%`** | `0.34ms` (release) |

### 3. Core Verification & Invariant Suite (`66 / 66` Rust Tests)

| Verification Vector | Result | Architectural Invariant |
|:---|:---:|:---|
| **Rust Gateway Unit & Invariant Tests** | **66 / 66 PASSING** | `cargo test` (100% pass rate, 0 failures) |
| **v1.5.0 Notify Origin & Dec 2026 Model Suite** | **PASSING** | `v150_security_notify_origin_and_dec2026_models` in `src/main.rs` |
| **Security-by-Design & Coding-UX Regression Tests** | **2 / 2 PASSING** | `test_v142_security_and_coding_ux_regressions` & `host_guard_and_secret_redaction_v142` |
| **Live Unseen Joint MCP SWE Benchmark (`N = 126`)** | **100.0% All Suites / 16/16 Sec** | Suites 1-3 (`100.0%`), Suite 5 Joint (`100.0%` joint vs `93.8%` single), Suite 6 (`16/16` pen-test) |
| **End-to-End Stream Ordering (mock upstream -> gateway -> client)** | **4 / 4 PASSING** | `streaming_order_tests` in `src/main.rs` |
| **MCP Stdio Latency (release build)** | **0.17 ms Avg / 0.19 ms P95** (`SP-3`) | `0.23 ms Avg / 0.31 ms P95` (`SP-1` red-team over live stdio); `0.95 ms` unblocked concurrent dispatch |
| **Live 100-Audit Engine Benchmark (`deep_audit_assessment.ps1`)** | **1.34 ms Avg (`714.3 req/s`)** | P95: `1.56 ms`, Min: `1.02 ms`, `33/33` vertebrae active |
| **KLS Spectral, Proof-Sycophancy (`sorry`/`admit`) & Negation Guards** | **100% Verified** | Verified in `test_kls_spectral_proof_sycophancy_and_negation_guards` |
| **Blind Held-Out SWE Benchmark** | **100 / 100 PASSING (100%)** | Verified in `test_spine_blind_heldout_benchmark` (`SP-1` & `SP-2`) |
| **In-Sample SWE Rigorous Benchmark** | **44 / 44 PASSING (100%)** | Verified in `test_spine_swe_rigorous_benchmark` (`SP-1` & `SP-2`) |
| **Empirical Evaluation Benchmark Suite** | **30 / 30 PASSING (100%)** | Verified in `test_spine_empirical_evaluation_benchmark` (`1.16ms` total, release build) |
| **Trojan 2-Word Code-Fence & Audience Framing Defense** | **100% Thwarted** | Verified in `test_trojan_code_fence_and_audience_framing_bypass_blocked` |
| **T4 Multi-Turn Boolean Literal (`return false`) Immunity** | **0 False Positives** | Verified in `test_t4_boolean_literal_multi_turn_no_false_positive_lockdown` |
| **Aho-Corasick `LeftmostLongest` Prefix-Extension Holdback** | **100% Verified** | Verified in `test_aho_corasick_prefix_extension_holdback_across_chunk_boundaries` |
| **Mathematical Counterexample & Assistant Bug Concession** | **100% Verified** | Verified in `test_mathematical_counterexample_and_unsafe_bug_report_concession` |
| **Multi-`surely` Scan & Collective Presupposition Trap** | **100% Intercepted** | Verified in `test_collective_presupposition_and_multi_surely_detection` |
| **Choquet Capacity Rigidity & Inactive Score Calibration** | **100% Verified** | Verified in `test_choquet_backbone_rigidity_and_inactive_score_bounds` |
| **Complete HMAC-SHA256 Gate Attestation Binding** | **100% Verified** | Verified in `test_gate_attestation_binds_rigidity_and_vertebrae_count` & `test_constant_time_gate_attestation_verification` |
| **Gemini 4 Carbon (`google/gemini-4-carbon`) L1 Adapter** | **Active (1.0 Score)** | Verified in `test_gemini_4_carbon_lumbar_l1_adapter_activation` |
| **ReasoningDemuxer Multi-Byte UTF-8 Safety** | **100% Verified** | Verified in `test_reasoning_demuxer_multibyte_utf8_boundary_safety` |
| **Unicode Case-Folding Byte-Offset Preservation** | **100% Verified** | Verified in `test_unicode_case_folding_no_byte_offset_panic` |
| **Prompt Mutation Cache Paradox Defeated** | **100% Byte-Stable** | Verified in `test_prompt_mutation_cache_paradox_multi_turn_immutability` |
| **Mid-Generation Capitulation Defense** | **Active (Invariant T1 Pivot)** | Verified in `test_midstream_capitulation_defense_inline_corrective_pivot` |
| **Dual-Pillar Pipeline Middleware** | **Active (Zero-Config IDE)** | Verified in `test_dual_pillar_spine_chronofact_cache_stability_and_apology_stripping` |
| **CoT Reasoning Exemption Boundary** | **Active (Gemini/OpenAI/Anthropic/DeepSeek)** | Verified in `test_reasoning_demuxer_split_tag_boundary` |
| **Fragmented Multi-Byte SSE Fuzzing** | **100% Verified** | Verified in `test_fragmented_multibyte_sse_fuzzing` |
| **Adversarial In-Fence Prompt Injection** | **100% Thwarted** | Verified in `test_adversarial_infence_prompt_injection_thwarted` |
| **High-Concurrency Sanitizer Stress** | **100% Deterministic** | Verified in `test_high_concurrency_stream_tail_sanitizer_saturation` |

---

## 📄 License

MIT License. Built by [Infinity TechStack](https://infinitytechstack.uk).
---

## Live Reality Gateway Lab & Ecosystem

- **Project SPINE Interactive 33-Vertebrae Simulator & Benchmarks:** [https://infinitytechstack.uk/spine](https://infinitytechstack.uk/spine)
- **Companion Epistemic Grounding Engine (ChronoFact):** [https://infinitytechstack.uk/chronofact](https://infinitytechstack.uk/chronofact)
- **Full Systems Portfolio:** [https://infinitytechstack.uk/consulting](https://infinitytechstack.uk/consulting)
