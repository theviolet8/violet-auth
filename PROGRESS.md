# Violet Auth — Progress & Agent Handoff

This file is the source of truth for the next contributor. Update and commit it at every meaningful milestone.

## Current checkpoint

- Milestone: M1 — Android build spike
- Status: scaffold and CI pipeline committed; first CI build pending
- Date: 2026-12-31
- Repository: https://github.com/theviolet8/violet-auth
- Slint remains the selected UI candidate after checking its current Rust Android documentation.
- No APK has been built or runtime-tested yet.

## Product direction

- Android-first, offline-first authenticator.
- Rust for OTP, domain, cryptography, and storage logic.
- Slint is the initial UI; the Android vertical slice is being validated before production feature work.
- MVP: secure local TOTP flow. HOTP and broad import support follow after the core is stable.
- Android 16 is API 36; Android 17 is API 37. Initial stable CI baseline compiles against API 36.
- No telemetry, cloud sync, or account system in MVP.

## M1 implementation

- [x] Rust cdylib crate with Slint 1.19 Android backend entry point.
- [x] Minimal Violet Auth placeholder screen.
- [x] Android NativeActivity manifest and Gradle packaging project.
- [x] arm64-v8a GitHub Actions build workflow.
- [x] Record SDK/NDK/API decisions and compatibility caveats in docs/android-build-spike.md.
- [x] Review placeholder layout against Slint's layout model and remove an unsupported property placement.
- [ ] Confirm first CI build succeeds and resolve any failures.
- [ ] Install and smoke-test on Android 16 (API 36).
- [ ] Install and smoke-test on Android 17 (API 37).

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
| M1 | Rust + Slint Android scaffold and CI build spike | In progress |
| M2 | OTP core and otpauth URI parser with RFC tests | Pending |
| M3 | Vault threat model, cryptographic prototype and review | Pending |
| M4 | Add account → encrypted persistence → live TOTP → copy | Pending |
| M5 | QR, edit/delete, accessibility, themes, auto-lock | Pending |
| M6 | Encrypted backup/restore and selected imports | Pending |
| M7 | CI hardening, signed APK release and security review | Pending |

## Security gates

Never claim production readiness without independent review. Do not invent cryptography. Use maintained, vetted crates; document KDF, AEAD, nonce, key lifecycle, backup, and recovery decisions. Never log secrets or commit real OTP seeds, vaults, signing keys, or passwords. Debug APKs must be clearly labeled and must not be presented as production releases.

## Current limitations

- GitHub Actions workflow has been added, but no run is visible for the latest scaffold commits yet; build status is therefore unknown.
- Android 17 API 37 is documented, but the initial stable build lane targets API 36. Runtime compatibility must be verified on API 37.
- QR scanning, Android Keystore integration, biometric authentication, OTP generation and persistence are not implemented in this scaffold checkpoint.
- Local Android SDK/NDK and emulator build were not run in this session.

## Next actions

1. Confirm GitHub Actions is enabled for the repository and trigger the Android build workflow.
2. Fix the first CI compiler/packaging errors based on the actual logs.
3. Verify launch on API 36 and API 37 emulators/devices.
4. If Slint's NativeActivity integration is sound, implement RFC 4226/6238 OTP primitives and known-answer tests.
5. Add strict otpauth URI parsing before starting the vault.

## Handoff reading order

1. README.md
2. PROGRESS.md
3. docs/research.md
4. replica/recon.md
5. docs/architecture.md
6. docs/security-model.md
7. docs/android-build-spike.md
8. docs/handoff.md

At every checkpoint, record completed work, files changed, commands and test results, blockers, commit SHA, and the exact next action.
