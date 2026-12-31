# Violet Auth — Progress & Agent Handoff

This file is the source of truth for the next contributor. Update and commit it at every meaningful milestone.

## Current checkpoint

- Milestone: M3 — Android packaging hardening and encrypted-vault design
- Status: Gradle shell and adaptive launcher resources committed; vault design proposal committed; build validation still pending
- Date: 2026-12-31
- Repository: https://github.com/theviolet8/violet-auth
- Product name: Violet Auth. Visual brand: emerald green with restrained gold accents.
- The supplied VA artwork remains the source of truth for the final mark. The Android adaptive icon currently uses a vector approximation, not the exact uploaded raster crop.

## Product direction

- Android-first, offline-first authenticator.
- Rust for OTP, domain, cryptography, and storage logic.
- Slint is the initial UI, pending CI and device validation.
- MVP: secure local TOTP flow; HOTP follows after core validation.
- Android 16 is API 36; Android 17 is API 37. Initial stable build lane targets API 36.
- No telemetry, cloud sync, account system, or INTERNET permission in MVP.
- Brand palette: deep emerald backgrounds, emerald action colors, gold VA identity accent. No violet UI accent.

## Completed implementation and design

- [x] Rust cdylib crate with Slint Android backend entry point.
- [x] Android NativeActivity manifest.
- [x] Android Gradle settings, root plugin config, app module config and Gradle properties.
- [x] Android emerald launch theme.
- [x] Adaptive launcher icon resources with deep emerald background and gold VA-inspired vector mark.
- [x] Manifest wired to adaptive launcher icon and emerald theme.
- [x] arm64-v8a GitHub Actions build workflow.
- [x] HOTP RFC 4226 and TOTP RFC 6238 core using HMAC-SHA-1/SHA-256/SHA-512.
- [x] RFC known-answer tests authored.
- [x] Strict core otpauth:// TOTP/HOTP parser with Base32 decoding and redacted Debug output.
- [x] CI workflow runs cargo test --lib before Android packaging.
- [x] Emerald/gold design tokens and brand/motion specification.
- [x] Slint splash-to-home transition authored (~2.1s intro, ambient pulse and fade).
- [x] Encrypted vault threat model, envelope proposal, key roles, backup/recovery and test plan documented.
- [x] replica/build-log.md added.

## Pending validation and implementation

- [ ] GitHub Actions build and Rust unit tests must execute successfully.
- [ ] Verify splash and launcher icon on Android 16 and 17.
- [ ] Replace vector approximation with the exact supplied VA monogram crop if binary asset upload is available.
- [ ] Connect add-account flow to URI parser and OTP core.
- [ ] Validate Android Keystore integration and JNI bridge.
- [ ] Implement vault only after reviewing the design and benchmarking KDF parameters.
- [ ] Secret zeroization/lifetime review.
- [ ] Account persistence, QR scanning, biometric unlock and user-facing TOTP countdown.

## Toolchain baseline (proposed; CI confirmation pending)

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
| M1 | Rust + Slint Android scaffold | Scaffold committed; build pending |
| M2 | HOTP/TOTP core and otpauth parser | Implemented; test execution pending |
| M2.1 | Emerald brand and animated splash | UI/tokens committed; device validation pending |
| M3 | Android packaging hardening and vault design | Gradle shell and vault proposal committed; validation pending |
| M4 | Secure vault prototype and Android Keystore bridge | Pending |
| M5 | Add account → encrypted persistence → live TOTP → copy | Pending |
| M6 | QR, edit/delete, accessibility, themes, auto-lock | Pending |
| M7 | Encrypted backup/restore, CI hardening, signed APK and security review | Pending |

## Security gates

Never claim production readiness without independent review. Use maintained, vetted crates and platform APIs. Document KDF, AEAD, nonce, key lifecycle, backup, and recovery decisions. Never log secrets or commit real OTP seeds, vaults, signing keys, or passwords. Debug APKs must not be presented as production releases.

## Current limitations

- No successful GitHub Actions build or test run is confirmed.
- Splash code has been authored but not compiled or run on device.
- Android 17 API 37 runtime compatibility remains unverified.
- Launcher icon is a vector approximation of the supplied monogram, not the exact image.
- OTP and URI parser are not connected to UI or persistence.
- Vault design is a proposal; no vault encryption/storage code is implemented.
- Keystore/JNI, secret zeroization, QR and biometric authentication are not implemented.

## Next actions

1. Inspect GitHub Actions and fix build/test errors from actual logs.
2. Confirm Gradle plugin/toolchain versions resolve in CI.
3. Validate the Slint NativeActivity app launches and splash transitions on API 36, then API 37.
4. Prototype Android Keystore wrap/unwrap through a minimal JNI bridge and integration test it.
5. Independently review the vault envelope and only then implement persistence.

## Handoff reading order

1. README.md
2. PROGRESS.md
3. docs/research.md
4. replica/recon.md
5. docs/architecture.md
6. docs/security-model.md
7. docs/android-build-spike.md
8. docs/otp-core.md
9. docs/vault-design.md
10. replica/design/tokens.json
11. replica/design/brand-system.md
12. replica/build-log.md
13. docs/handoff.md

At every checkpoint, record completed work, files changed, commands and test results, blockers, commit SHA, and the exact next action.
