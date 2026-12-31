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
