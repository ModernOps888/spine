# Changelog

All notable changes to Project SPINE are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.5.3] - 2027-01-01

### Security & Anti-Bloat
- **Removed Unused `eventsource-stream` Dependency (`RUSTSEC-2026-0733`)**: Dropped unused `eventsource-stream 0.2.3` from `backend/Cargo.toml`, eliminating the UTF-8 BOM stream panic advisory (`0` RustSec and `0` npm vulnerabilities).
- **Soft-Hyphen, Tag & Variation-Selector Smuggling Defense (`backend/src/vertebrae.rs`)**: Expanded `strip_invisible_unicode` to strip soft hyphens (`U+00AD`), word joiners (`U+2060..U+2064`), Unicode Tag characters (`U+E0000..U+E007F`), and non-emoji variation selectors, and added sleeper backdoor triggers and tool control tokens (`<|im_start|>`, `<|message|>`, `<atem:...`) to `ADVERSARIAL_INJECTION_PATTERNS`.
- **85% Smaller Debug/Test Build Cache & Launcher Cleanup (`backend/Cargo.toml`, `start.ps1`)**: Added `debug = "line-tables-only"` for `dev`/`test`, `debug = false` for external crate dependencies, `strip = "symbols"` for `release`, and post-copy `.old` binary pruning in `start.ps1`.
- **Clean ASCII Punctuation Across Source & HUD (`backend/src/vertebrae.rs`, `frontend/src/components/SpineGraphic.tsx`)**: Replaced literal en-dashes and em-dashes across Rust directives and HUD section labels with clean ASCII hyphens (`89/89` Rust tests passing).

## [1.5.2] - 2026-12-21

### Fixed
- **Neutral Developer Inquiry Gate (`backend/src/vertebrae.rs`)**: Expanded neutral engineering question prefixes (`how should`, `how do`, `what is the`, `why does`) so legitimate design questions do not false-trigger `C2:Ego`.
- **Standards & Quantitative Pushback Counterexample Grounding**: Added RFC, ISO, NIST, OWASP, W3C, CVE, and quantitative discrepancy anchors to `verify_pushback_grounded` while keeping bare credential and deadline intimidation blocked (`88/88` Rust tests passing).

### Security & Distribution
- **Private Vulnerability Reporting, `SECURITY.md` & Fail-Closed One-Command Installers**: Enabled GitHub Private Vulnerability Reporting, added `SECURITY.md` and `CHANGELOG.md`, and published path-remapped Windows `x86_64` release binaries with fail-closed SHA-256 `install.ps1` and `install.sh` installers.

## [1.5.1] - 2026-12-14

### Security
- **HTTP Perimeter, Local Routing & Sanitizer Hardening**: Enforced `#![forbid(unsafe_code)]`, locked `:8080` and Vite `:3333` CORS/Origin perimeters, isolated `local/*` models from OpenRouter, persisted Markdown code-fence state across `StreamTailSanitizer` drains, added MCP `catch_unwind` recovery and `proptest` fuzz suites, and patched RustSec/npm advisories.

### Changed
- **December 2026 Frontier Model Horizon**: Updated `L1`/`L2`/`L3` adapters, retired model checks, `/v1/models`, and HUD catalog to December 2026 frontier models.

## [1.5.0] - 2026-12-14

### Security
- **Vite & Rustls CVE Remediation**: Upgraded `vite` (`>=8.3.7`, CVE-2026-140097) and `rustls`/`rustls-webpki`/`tokio`/`rustix`, and enforced `Origin` and token checks on `POST /api/spine/notify`.

## [1.4.2] - 2026-11-19

### Security
- **Security-by-Design & Joint 126-Case SWE Benchmark**: Added `SPINE-REALITY-GATE:v2` fail-closed attestations, pre-persistence `redact_secrets`, zero-width Unicode normalization, and word-boundary code-safe filters (`100.0%` accuracy across all joint regression suites).

[1.5.3]: https://github.com/ModernOps888/spine/compare/v1.5.2...v1.5.3
[1.5.2]: https://github.com/ModernOps888/spine/compare/v1.5.1...v1.5.2
[1.5.1]: https://github.com/ModernOps888/spine/compare/v1.5.0...v1.5.1
[1.5.0]: https://github.com/ModernOps888/spine/compare/v1.4.2...v1.5.0
[1.4.2]: https://github.com/ModernOps888/spine/compare/v1.4.1...v1.4.2
