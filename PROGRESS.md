# Violet Auth — Progress & Agent Handoff

This file is the source of truth for the next contributor. Update and commit it at every meaningful milestone.

## Current checkpoint

- Milestone: M2 — OTP core and otpauth URI parser
- Status: implementation and RFC/parser tests committed; execution pending CI
- Date: 2026-12-31
- Repository: https://github.com/theviolet8/violet-auth
- Android scaffold and build workflow are committed; no successful APK build is confirmed.
- Slint remains the selected UI candidate pending Android CI and device validation.

## Product direction

- Android-first, offline-first authenticator.
- Rust for OTP, domain, cryptography, and storage logic.
- Slint is the initial UI; the Android vertical slice is being validated before production feature work.
- MVP: secure local TOTP flow. HOTP and broad import support follow after the core is stable.
- Android 16 is API 36; Android 17 is API 37. Initial stable CI baseline compiles against API 36.
- No telemetry, cloud sync, or account system in MVP.

## Completed implementation

- [x] Rust cdylib crate with Slint 1.19 Android backend entry point.
- [x] Minimal Violet Auth placeholder screen.
- [x] Android NativeActivity manifest and Gradle packaging project.
- [x] arm64-v8a GitHub Actions build workflow.
- [x] Android SDK/NDK/API decisions recorded in docs/android-build-spike.md.
- [x] HOTP RFC 4226 core using HMAC-SHA-1/SHA-256/SHA-512.
- [x] TOTP RFC 6238 core using HMAC-SHA-1/SHA-256/SHA-512.
- [x] RFC 4226 and RFC 6238 known-answer tests authored.
- [x] Strict core otpauth:// TOTP/HOTP URI parser with Base32 decoding.
- [x] Parser checks duplicate/unknown parameters, issuer consistency, digits, algorithm, period and HOTP counter.
- [x] OtpAccount Debug output redacts secret bytes.
- [x] CI workflow runs cargo test --lib before Android packaging.

## Pending validation and implementation

- [ ] GitHub Actions build and unit-test run (no run visible for the latest commits).
- [ ] Android 16 (API 36) and Android 17 (API 37) emulator/device smoke tests.
- [ ] Additional parser compatibility tests against real-world vendor URI samples.
- [ ] Secret zeroization/lifetime review and secure vault design.
- [ ] Android Keystore integration and biometric unlock.
- [ ] Account persistence, QR scanning and user-facing TOTP countdown.

## Toolchain baseline

- Slint: 1.19.x (backend-android-activity-06, Skia renderer)
- Rust target: aarch64-linux-android
- Android NDK: r30 (30.0.16248370)
- compileSdk / targetSdk: 36
- minSdk: 26
- Java: 17
- Android Gradle Plugin: 9.4.0 / Gradle 9.6.0

## Planned milestones

| Milestone | Scope | Status |
|---|---|---|
| M0 | Repo docs, research, recon, architecture, security model | Complete |
| M1 | Rust + Slint Android scaffold and CI build spike | Scaffold committed; build pending |
| M2 | HOTP/TOTP core and otpauth URI parser | Implemented; test execution pending |
| M3 | Vault threat model, cryptographic prototype and review | Pending |
| M4 | Add account → encrypted persistence → live TOTP → copy | Pending |
| M5 | QR, edit/delete, accessibility, themes, auto-lock | Pending |
| M6 | Encrypted backup/restore and selected imports | Pending |
| M7 | CI hardening, signed APK release and security review | Pending |

## Security gates

Never claim production readiness without independent review. Do not invent cryptography. Use maintained, vetted crates; document KDF, AEAD, nonce, key lifecycle, backup, and recovery decisions. Never log secrets or commit real OTP seeds, vaults, signing keys, or passwords. Debug APKs must be clearly labeled and must not be presented as production releases.

## Current limitations

- Tests are committed but have not run locally (Rust/Cargo unavailable in this environment).
- GitHub Actions workflow is active, but no run is visible for the latest commits; build and test status are unknown.
- Android 17 API 37 is documented, but the initial stable build lane targets API 36. Runtime compatibility must be verified on API 37.
- OTP and URI parser are not yet connected to the UI or a persistence layer.
- Secret zeroization, encrypted vault, QR and biometric authentication are not implemented.

## Next actions

1. Confirm GitHub Actions is enabled for the repository and trigger the committed Android workflow; fix errors from real logs.
2. Execute the RFC and URI parser unit tests and confirm every vector/case passes.
3. Review secret lifetime/zeroization and define the vault threat model, KDF, AEAD, nonce and key lifecycle.
4. Only after security design review, connect account creation and storage to the UI.

## Handoff reading order

1. README.md
2. PROGRESS.md
3. docs/research.md
4. replica/recon.md
5. docs/architecture.md
6. docs/security-model.md
7. docs/android-build-spike.md
8. docs/otp-core.md
9. docs/handoff.md

At every checkpoint, record completed work, files changed, commands and test results, blockers, commit SHA, and the exact next action.
