# Initial Technical Architecture

Status: proposal. Validate with an Android vertical slice before expanding implementation.

## Stack proposal

- Rust workspace for OTP algorithms, URI parsing, domain logic, cryptography, and storage.
- Slint as the initial lightweight UI candidate. First prove Android build, lifecycle, accessibility, camera integration, and packaging. Kotlin shell + Rust core/JNI is the fallback.
- Android platform adapter for Keystore, biometric prompt, camera/QR, clipboard, and lifecycle.
- Storage format is undecided until the encrypted-vault model is prototyped. A single encrypted payload may suit a small account collection; SQLite is an option if migrations and queries justify it.
- GitHub Actions for Rust checks, Android builds, APK artifacts, and releases.

## Workspace boundaries

- violet-otp: RFC 4226/6238 algorithms and test vectors; platform independent.
- violet-uri: strict otpauth URI parsing, validation, and serialization.
- violet-vault: encrypted payload, key wrapping interfaces, schema versioning and migration.
- violet-app: domain model and application use-cases.
- Android app: UI and platform adapters; final directory layout follows the UI spike.

## Data flow

1. Manual or QR input enters a strict parser.
2. Validate scheme, type, label, secret, algorithm, digits, and period.
3. Convert to validated domain account.
4. Encrypt serialized records before persistence.
5. On unlock, decrypt only as needed and minimize secret lifetime in memory.
6. Generate OTP from secret and current time/counter.
7. Display code and timer; clipboard copy requires explicit action.

## Cryptographic principles

- No custom cryptographic primitives.
- Use maintained, vetted crates.
- Choose KDF and AEAD only after threat-model review and device benchmarking.
- Authenticate vault metadata as associated data where appropriate.
- Enforce nonce uniqueness for the selected AEAD.
- Document recovery trade-offs: forgotten passphrase, device migration, biometric enrollment changes, and loss of Keystore key.
- No secrets in logs, analytics, crash reports, debug formatting, or plaintext backups.
- A PIN is not strong encryption by itself; KDF and rate-limit choices need careful review.

## MVP vertical slice

Create vault → unlock → manually add TOTP → encrypted persistence → RFC-correct live code → countdown → explicit copy → lock/unlock and verify no plaintext persistence.

## Build sequence

M0 docs and repository.
M1 minimal Rust + UI Android build spike.
M2 OTP and URI crates with RFC test vectors.
M3 vault design, prototype, review, persistence tests.
M4 vertical slice and Android adapters.
M5 QR, edit/delete, accessibility, themes, auto-lock.
M6 encrypted backup/restore and selective imports.
M7 release hardening, signed APK, device matrix, security review.

## Android versions

Do not infer API levels from marketing version names. Verify Android 16/17 API levels, SDK packages, NDK/Gradle compatibility, and UI toolkit support in CI. Record compileSdk, targetSdk, and minSdk only after a successful build on the chosen toolchain.

## CI/release

PR checks: fmt, clippy with warnings denied, tests, dependency audit. Android workflow produces clearly labeled test/debug APK artifacts. Signed release only with owner-provided signing secrets; never commit keystores or passwords. Publish checksums and provenance where practical.


## Implementation status update — 2026-12-31

This document began as an architecture proposal. The current implementation is a Rust core with Slint UI and an Android NativeActivity/Java platform bridge. Implemented slices include OTP/URI parsing, encrypted storage/vault lifecycle prototypes, Android Keystore DEK wrapping via JNI, app-level import/search/delete/HOTP operations, and code projection. The architecture is not complete: repeated account-card UI and issuer-aware edit selection, backup/restore, complete lock/authentication lifecycle, QR scanning, and full device validation remain open. See `PROGRESS.md` for the authoritative checkpoint.
