# SigmaOS-a2dp

A2DP

## Overview

`SigmaOS-a2dp` — Bluetooth A2DP codec and profile management. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-a2dp` provides Bluetooth A2DP codec/profile management used by Debian-track audio flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-a2dp`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] a2dp interoperates with Debian `bluez`/PulseAudio/PipeWire Bluetooth stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `bluez`/PulseAudio/PipeWire stable releases and backport safe codec/profile semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every a2dp command vs. Debian Bluetooth reference behavior, with exit-code fidelity notes.
- Regression watch: run a2dp tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible Bluetooth-codec fixture output for deterministic audio-setup testing.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
