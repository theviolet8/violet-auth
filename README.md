# Violet Auth

A lightweight, privacy-first Android authenticator with a Rust core.

> **Early development:** not production-ready. Do not store critical accounts until the vault, backup/restore, and release process have been reviewed.

## Goals

- Offline-first TOTP authenticator, with HOTP considered after the MVP.
- Encrypted local storage and Android Keystore-backed key protection.
- Modern, accessible Android UI with light, dark, and AMOLED themes.
- Android 16/17 compatibility, verified against available SDK/toolchain versions.
- Automated CI and APK artifacts through GitHub Actions.
- A continuously updated `PROGRESS.md` for reliable AI-agent handoff.

## Status

Early implementation: Rust OTP core, otpauth parser, Android/Slint scaffold, emerald-green brand system, and animated splash transition are in the repository. CI/device validation and secure vault implementation remain pending. See [PROGRESS.md](PROGRESS.md).

## Clean-room references

- [Aegis](https://github.com/beemdevelopment/Aegis) — Android authenticator UX and vault reference.
- [Ghost Auth](https://github.com/KestrelAS/ghost-auth) — Rust-based authenticator architecture reference.
- [Secura](https://github.com/jesperrichert/Secura) — supplementary Rust authenticator reference.

Violet Auth is an independent clean-room implementation. No source code or assets are copied from these projects.

## Planned stack

Rust workspace for OTP/domain/crypto/storage; Slint as the initial lightweight UI candidate, subject to an Android build spike. A native Kotlin shell with Rust core remains the fallback if platform integration proves more reliable.

## Security

Do not post OTP seeds, recovery codes, passwords, or vault files in issues. See [SECURITY.md](SECURITY.md).

## License

Apache-2.0 is proposed; confirm before the first distributable release.


## Current status — 2026-12-31 (M7.11)

Early development, **not production-ready**. Rust OTP/URI logic, encrypted local vault lifecycle prototype, Android Keystore/JNI integration, and basic account operations are present. GitHub Actions run #154 passed formatting, Rust host tests, and Android ARM64 debug packaging. The APK is arm64-v8a only and has not been verified launching on a physical device or emulator; Android instrumentation tests were packaged but not run. Repeated account-card UI, backup/restore, complete authentication/auto-lock, and independent security review remain outstanding. See [PROGRESS.md](PROGRESS.md).
