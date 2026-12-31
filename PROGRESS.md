# Violet Auth — Progress & Agent Handoff

This file is the source of truth for the next contributor. Update and commit it at every meaningful milestone.

## Current checkpoint

- Milestone: M0 — repository bootstrap and initial planning
- Status: README committed; research and architecture documents are being added
- Date: 2026-12-31
- Repository: https://github.com/theviolet8/violet-auth
- Last verified commit before this checkpoint: README bootstrap commit (see GitHub history)

## Product direction

- Android-first, offline-first authenticator.
- Rust for OTP, domain, cryptography, and storage logic.
- Slint is the initial lightweight UI candidate; validate with an Android vertical slice before committing to it. Kotlin shell + Rust core/JNI is the fallback.
- MVP: secure local TOTP flow. HOTP and broad import support follow after the core is stable.
- Target Android 16 and 17; verify actual API levels and SDK/toolchain support before pinning values.
- No telemetry, cloud sync, or account system in MVP.

## Research

Read [docs/research.md](docs/research.md). Reference projects:
- Aegis — Android UX and encrypted vault reference.
- Ghost Auth — Rust authenticator architecture reference.
- Secura — supplementary Rust authenticator reference.

Clean-room implementation only. Do not copy source code, branding, assets, screenshots, or private APIs.

## Planned milestones

| Milestone | Scope | Status |
|---|---|---|
| M0 | Repo docs, research, recon, architecture, security model | In progress |
| M1 | Validate Rust + Slint Android build and SDK/NDK matrix | Pending |
| M2 | OTP core and otpauth URI parser with RFC tests | Pending |
| M3 | Vault threat model, cryptographic prototype and review | Pending |
| M4 | Add account → encrypted persistence → live TOTP → copy | Pending |
| M5 | QR, edit/delete, accessibility, themes, auto-lock | Pending |
| M6 | Encrypted backup/restore and selected imports | Pending |
| M7 | CI hardening, signed APK release and security review | Pending |

## Implementation matrix

- [ ] Rust workspace and crate boundaries
- [ ] RFC 4226/6238 OTP tests
- [ ] Strict otpauth URI parsing
- [ ] Encrypted local vault
- [ ] Android Keystore integration
- [ ] Biometric unlock with safe fallback
- [ ] Manual account entry and QR scanning
- [ ] Search, countdown, copy, edit/delete
- [ ] Light/dark/AMOLED themes and accessibility
- [ ] Auto-lock and clipboard cleanup (best effort)
- [ ] Encrypted backup/restore
- [ ] GitHub Actions CI and APK artifacts
- [ ] Signed release workflow

## Security gates

Never claim production readiness without independent review. Do not invent cryptography. Use maintained, vetted crates; document KDF, AEAD, nonce, key lifecycle, backup, and recovery decisions. Never log secrets or commit real OTP seeds, vaults, signing keys, or passwords. Debug APKs must be clearly labeled and must not be presented as production releases.

## Next actions

1. Finish M0 docs and mark the checkpoint complete.
2. Validate the current Slint Android guide and toolchain by building a minimal app.
3. Record exact Rust, Slint, Android SDK, NDK, compileSdk, targetSdk, and minSdk versions based on a successful build.
4. If Slint's Android integration is not reliable, evaluate a Kotlin shell with Rust core through JNI.
5. Implement OTP primitives using RFC test vectors before designing the production vault.

## Handoff reading order

1. README.md
2. PROGRESS.md
3. docs/research.md
4. replica/recon.md
5. docs/architecture.md
6. docs/security-model.md
7. docs/handoff.md

At every checkpoint, record completed work, files changed, commands and test results, blockers, commit SHA, and the exact next action.
