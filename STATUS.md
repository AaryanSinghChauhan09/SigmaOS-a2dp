# SigmaOS-a2dp — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-a2dp` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Bluetooth A2DP codec and profile management
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-a2dp` · Version `0.1.0` · Kind `multimedia` · Category `Multimedia`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 632 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **CI Workflows:** `ci.yml`, `component-ci.yml`, `test.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-a2dp.git` · Last Commit: `1c1f53e (2026-12-08) docs: add AI-AGENT-STATUS.md (generated working/connection status + agent rules)` · Dirty Paths: 1

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** sigmaos-a2dp
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present & Clean
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Networking, VPN, Firewall, DNS & Protocols)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** WireGuard (minimalist cryptographic state machine); nftables & Unbound (rule compilation & validating DNS); Caddy & OpenSSH (privilege separation & automatic TLS/ACME).

- Treat all network bytes as untrusted: bound buffer allocations, enforce strict timeouts, and prevent amplification/DoS.
- Separate privileged socket/netlink binding from unprivileged protocol parsing.
- Use zero-copy slices/iterators where practical and avoid blocking async/event-loop threads.
- Test malformed packets, partial reads, connection resets, and TLS/auth failure paths deterministically.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Networking, VPN, Firewall, DNS & Protocols)

1. Harden protocol state machines with strict framing bounds, backpressure, and privilege-separated packet parsing (WireGuard/OpenSSH pattern).
2. Add fuzzing/property-based tests for malformed wire frames, partial reads, and TLS/key-rotation edge cases.
3. Integrate telemetry hooks and automated nftables/firewall policy verification.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-a2dp` provides Bluetooth A2DP codec/profile management used by Debian-track audio flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-a2dp`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] a2dp interoperates with Debian `bluez`/PulseAudio/PipeWire Bluetooth stack on trixie.

### 4.4 Maintenance & R&D (Debian-like stability)

- Track Debian `bluez`/PulseAudio/PipeWire stable releases and backport safe codec/profile semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every a2dp command vs. Debian Bluetooth reference behavior, with exit-code fidelity notes.
- Regression watch: run a2dp tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible Bluetooth-codec fixture output for deterministic audio-setup testing.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** Compiles and passes AAA unit tests
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
