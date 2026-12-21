# Security Policy

## Supported Versions

Only the latest release branch receives security updates. Users running `v1.5.1` or earlier should upgrade to `v1.5.2` or newer.

| Version | Supported |
| ------- | --------- |
| 1.5.2+  | Yes       |
| <= 1.5.1 | No       |

## Reporting a Vulnerability

Please do **not** report undisclosed security vulnerabilities in public GitHub issues, discussions, or pull requests.

Use **GitHub Private Vulnerability Reporting** on this repository:

1. Navigate to [https://github.com/ModernOps888/spine/security/advisories/new](https://github.com/ModernOps888/spine/security/advisories/new) (or open the **Security** tab and click **Report a vulnerability**).
2. Include the affected SPINE version or commit hash, deployment mode (MCP stdio vs `:8080` HTTP proxy), reproduction steps or regression tests, and impact assessment (with any API keys redacted).

We review private advisory submissions promptly, coordinate fixes and regression tests inside the private GitHub Security Advisory workspace, and credit reporters upon publication unless anonymity is requested.

## Security Boundary Scope

Project SPINE enforces the following gateway, MCP, and HUD security controls:

- `#![forbid(unsafe_code)]` across the entire Rust backend (`spine-gateway`)
- Strict `:8080` and `:3333` HTTP perimeter enforcement (`Sec-Fetch-Site`, exact loopback `Origin`/`Referer` validation including IPv6 `[::1]`, constant-time `SPINE_API_TOKEN` and `SPINE_NOTIFY_TOKEN` checks, `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`)
- Pre-broadcast and pre-persistence secret redaction (`redact_secrets`) across SSE streams, memory buffers, `telemetry.jsonl`, and `post_training_pairs.jsonl` with `0700`/`0600` Unix log permissions and `10 MB` bounded log rotation
- Isolated `~/.spine/.env` credential loading outside git repositories, strict local inference isolation (`local/*`, `harness/*` never routed to external APIs), bounded `16 MiB` MCP stdio frames with `64`-permit concurrency semaphore and `catch_unwind` panic recovery, and fail-closed `SPINE-REALITY-GATE:v2` HMAC-SHA256 attestations
