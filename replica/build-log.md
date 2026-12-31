# Violet Auth build log

| Area | Status | Notes |
|---|---|---|
| Android shell | Partial | Gradle project settings and app module added; CI build still pending. |
| Launcher icon | Partial | Adaptive Android vector icon now uses emerald background and gold VA-inspired monogram; exact supplied raster crop is not wired yet. |
| Splash | Partial | Slint timed splash is authored; no emulator/device verification yet. |
| OTP engine | Partial | HOTP/TOTP code and RFC vectors authored; tests await CI execution. |
| otpauth import | Partial | Core URI parser and Base32 decoding authored; compatibility tests await CI execution. |
| Encrypted vault | Planned | Threat model and envelope proposal are documented; no encryption/storage code yet. |

## 2026-12-31 — Android shell and brand integration

Added the missing Gradle settings/root/app configuration, an emerald Android theme, and adaptive launcher icon resources. Updated the manifest to reference the icon and theme. Build remains unverified because no GitHub Actions run is available yet.

## 2026-12-31 — Vault design

Recorded a proposed envelope, key roles, threat model, backup/recovery behavior, and integration test plan. Implementation is intentionally blocked on validating Android Keystore behavior and selecting a reviewed JNI bridge.


## 2026-12-31 — M5 encrypted account-store prototype

Added `src/store.rs` with a bounded binary codec for TOTP/HOTP account metadata and secret bytes, strict decoding limits, and atomic encrypted-file replacement. Store operations call the existing AEAD envelope; the caller remains responsible for obtaining a DEK from Android Keystore and supplying an app-private path. Tests were authored for account round-trip, secret redaction, malformed payload and trailing bytes. No Rust test or Android build result is confirmed: the current session could not reach GitHub from the local shell, and GitHub Actions has not reported a run for the latest push.


## 2026-12-31 — M7.11 verified build and app-vault progress

The status table above is historical; current implementation includes an encrypted local vault lifecycle prototype, Android Keystore AES-GCM DEK wrapping through JNI, account import/search/delete/HOTP actions, TOTP countdown, clipboard bridge, and secret-free account-card projections. Issuer-aware rename API is present, but repeated account-card UI and issuer-aware edit selection are not complete. Actions run #154 passed all jobs and produced a debug ARM64 APK plus an AndroidTest APK; instrumentation tests were packaged but not executed. No physical-device launch is verified.
