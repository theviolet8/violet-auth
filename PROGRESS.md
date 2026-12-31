# Violet Auth — Progress & Agent Handoff

This file is the source of truth for the next contributor. Update and commit it at every meaningful milestone.

## Current checkpoint

- Milestone: M2.1 — Brand integration and animated splash
- Status: emerald design system and timed splash transition committed; Android build validation pending
- Date: 2026-12-31
- Repository: https://github.com/theviolet8/violet-auth
- Product name remains Violet Auth; the visual brand is emerald green with restrained gold accents.
- The supplied VA monogram is the intended app mark. An icon-only cropped asset was generated for handoff; it is not yet wired into Android resources.

## Product direction

- Android-first, offline-first authenticator.
- Rust for OTP, domain, cryptography, and storage logic.
- Slint is the initial UI, pending CI and device validation.
- MVP: secure local TOTP flow; HOTP follows after core validation.
- Android 16 is API 36; Android 17 is API 37. Initial stable CI baseline compiles against API 36.
- No telemetry, cloud sync, or account system in MVP.
- Brand palette: deep emerald backgrounds, emerald action colors, gold VA identity accent. No violet UI accent.

## Completed implementation

- [x] Rust cdylib crate with Slint Android backend entry point.
- [x] Android NativeActivity manifest and Gradle packaging project.
- [x] arm64-v8a GitHub Actions build workflow.
- [x] HOTP RFC 4226 and TOTP RFC 6238 core using HMAC-SHA-1/SHA-256/SHA-512.
- [x] RFC known-answer tests authored.
- [x] Strict core otpauth:// TOTP/HOTP parser with Base32 decoding and redacted Debug output.
- [x] CI workflow runs cargo test --lib before Android packaging.
- [x] Emerald/gold design tokens in replica/design/tokens.json.
- [x] Brand and motion specification in replica/design/brand-system.md.
- [x] Slint splash-to-home transition with a ~2.1 second intro, ambient pulse and fade.
- [x] README updated to reflect implementation and brand direction.
- [x] Icon-only crop generated from supplied artwork at /mnt/data/violet-auth-app-icon.png (1024x1024); available in this conversation, not yet committed into Android resources.

## Pending validation and implementation

- [ ] Run GitHub Actions build and unit tests; no successful run is confirmed.
- [ ] Verify splash and home transition on Android 16 and 17.
- [ ] Wire the original monogram crop into Android launcher icon and splash image resources.
- [ ] Connect add-account flow to URI parser and OTP core.
- [ ] Secret zeroization/lifetime review and secure vault design.
- [ ] Android Keystore integration and biometric unlock.
- [ ] Account persistence, QR scanning and user-facing TOTP countdown.
- [ ] Contrast validation on actual rendered text/background combinations.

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
| M1 | Android Rust + Slint scaffold and CI build spike | Scaffold committed; build pending |
| M2 | HOTP/TOTP core and otpauth parser | Implemented; test execution pending |
| M2.1 | Emerald brand, app mark derivative, animated splash | UI and tokens committed; icon wiring pending |
| M3 | Vault threat model, cryptographic prototype and review | Pending |
| M4 | Add account → encrypted persistence → live TOTP → copy | Pending |
| M5 | QR, edit/delete, accessibility, themes, auto-lock | Pending |
| M6 | Encrypted backup/restore and selected imports | Pending |
| M7 | CI hardening, signed APK release and security review | Pending |

## Security gates

Never claim production readiness without independent review. Use maintained, vetted crates; document KDF, AEAD, nonce, key lifecycle, backup, and recovery decisions. Never log secrets or commit real OTP seeds, vaults, signing keys, or passwords. Debug APKs must not be presented as production releases.

## Current limitations

- Rust tests and Android build have not been confirmed by CI.
- Splash code has been authored but not compiled or run on device yet.
- Android 17 API 37 runtime compatibility remains unverified.
- The app mark crop is generated but not yet part of the Android resource tree.
- OTP and URI parser are not yet connected to UI or persistence.
- Secret zeroization, encrypted vault, QR and biometric authentication are not implemented.

## Next actions

1. Trigger/inspect GitHub Actions and fix compile/packaging errors from real logs.
2. Add the icon-only VA asset to Android mipmap resources and reference it from the manifest.
3. Verify splash animation respects Android reduced-motion setting and transitions correctly.
4. Design and review encrypted vault, KDF, AEAD, nonce, and Android Keystore key lifecycle before persisting OTP secrets.

## Handoff reading order

1. README.md
2. PROGRESS.md
3. docs/research.md
4. replica/recon.md
5. docs/architecture.md
6. docs/security-model.md
7. docs/android-build-spike.md
8. docs/otp-core.md
9. replica/design/tokens.json
10. replica/design/brand-system.md
11. docs/handoff.md

At every checkpoint, record completed work, files changed, commands and test results, blockers, commit SHA, and the exact next action.
