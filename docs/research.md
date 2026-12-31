# Public Reference Research

Research date: 2026-12-31. This is product/architecture research, not a security audit. No code is copied.

## Aegis Authenticator

Repository: https://github.com/beemdevelopment/Aegis

Android-first authenticator used as a reference for local account management, encrypted-vault UX, lock protection, backup/restore, and import/export. Its repository identifies GPL-3.0. Violet Auth will not reuse its code or assets; any future code reuse would require a separate license review.

## Ghost Auth

Repository: https://github.com/KestrelAS/ghost-auth

Publicly described as a Rust backend with Tauri 2 and Svelte 5. Its feature documentation discusses TOTP algorithms SHA-1/SHA-256/SHA-512, configurable digits and period, QR/manual entry, imports, encrypted storage, biometric/PIN protection, and encrypted backups. Use as a checklist and architecture reference, not as proof that any implementation is secure. Its repository identifies GPLv3; no code is copied.

## Secura

Repository: https://github.com/jesperrichert/Secura

Publicly described as a Rust/Tauri-oriented authenticator with local encrypted account storage, QR/manual entry, and export. Its README describes a beta-stage project. It is a supplementary architecture reference, not a production security benchmark. Its repository identifies GPL-3.0; no code is copied.

## Conclusions

1. Start with a narrow offline TOTP MVP rather than broad feature parity.
2. Support SHA-1 for compatibility; add SHA-256/SHA-512 with correct URI parsing and test vectors.
3. Secret protection and key lifecycle are more important than visual polish.
4. Add import/export only after vault design is stable.
5. Keep network access, telemetry, and cloud sync out of MVP unless justified and reviewed.
6. Maintain a threat model and explicit security gates before beta.

## Standards and platform references

- RFC 4226 (HOTP): https://www.rfc-editor.org/rfc/rfc4226
- RFC 6238 (TOTP): https://www.rfc-editor.org/rfc/rfc6238
- Google Authenticator Key URI format: https://github.com/google/google-authenticator/wiki/Key-Uri-Format
- Android Keystore: https://developer.android.com/privacy-and-security/keystore
- Slint Android guide: https://docs.slint.dev/latest/docs/slint/guide/platforms/android/


## Implementation follow-through — 2026-12-31

The project has progressed from initial research to M7.11 implementation. OTP/URI parsing, encrypted local vault prototypes, Android Keystore/JNI integration, and basic account operations have been implemented. Reference projects remain research-only; Violet Auth continues as a clean-room implementation. Current gaps and validation evidence are tracked in `PROGRESS.md`.
