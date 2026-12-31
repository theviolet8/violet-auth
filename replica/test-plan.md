# Violet Auth — QA test plan

Status: cases below are not marked executed unless explicitly recorded. GitHub Actions run #141 (2026-12-31) passed formatter, Rust host tests, Android ARM64 native build, Gradle debug APK assembly, and AndroidTest APK packaging. This is CI evidence only; no emulator or physical-device session is recorded.

## Test scope and environments

- Rust host unit tests: OTP/HOTP/TOTP, otpauth parser, encrypted envelope, account codec and encrypted store.
- Android package: API 26 (minimum), API 28, API 31, API 36; arm64-v8a device/emulator lane. API 37 is a future compatibility check, not the current compile/target SDK.
- Security: no real OTP seeds in fixtures, logs, screenshots or committed files.
- UI tests are blocked until the Add account surface is interactive and the native app can be built/installed.

## F01 — Parse and add an authenticator account

- F01-H1: Parse valid TOTP otpauth URI; verify normalized metadata and secret bytes.
- F01-H2: Parse valid HOTP URI and preserve initial counter.
- F01-E1: Reject empty/missing secret, malformed percent encoding, invalid Base32 and unsupported algorithm.
- F01-E2: Reject unsupported digit counts and zero/invalid period.
- F01-E3: Parse Unicode issuer/account labels and preserve valid UTF-8.
- F01-E4: Reject oversized URI/label/secret input without unbounded allocation.
- F01-N1: Never include decoded seed bytes in Debug output or error messages.

## F02 — Generate one-time codes

- F02-H1: Verify RFC 4226 HOTP known-answer vectors.
- F02-H2: Verify RFC 6238 TOTP vectors for SHA1, SHA256 and SHA512.
- F02-E1: Verify digit formatting preserves leading zeroes.
- F02-E2: Verify TOTP period boundary and remaining-time calculation around rollover.
- F02-E3: Reject unsupported digits, zero period and invalid/overflowing counters.
- F02-E4: Check timestamps around Unix epoch and large values for overflow behavior.
- F02-N1: Ensure generated codes are not persisted or logged.

## F03 — Encode and decode vault account payload

- F03-H1: Round-trip TOTP metadata and secret.
- F03-H2: Round-trip HOTP metadata and counter.
- F03-E1: Reject truncated payload at every field boundary.
- F03-E2: Reject trailing bytes, unknown enum values, invalid UTF-8 and invalid digit/period values.
- F03-E3: Reject more than 1,000 accounts, labels over 4 KiB, secrets over 128 bytes and payloads over 1 MiB.
- F03-N1: Debug formatting must redact secret bytes.

## F04 — Encrypt, persist and open vault

- F04-H1: Seal/open payload with same 256-bit DEK; verify fresh nonce for separate seals.
- F04-H2: Save encrypted vault to app-private storage, close process, reopen and load.
- F04-E1: Reject wrong DEK, modified ciphertext/tag, invalid header/version, truncation and oversized envelope.
- F04-E2: Simulate write interruption before rename; existing vault must remain intact.
- F04-E3: Simulate missing/unreadable file and insufficient storage; surface safe error without replacing data.
- F04-N1: Vault file must not contain known plaintext account labels or seed bytes.
- F04-N2: Temporary files must be removed after failed writes; file and directory permissions must be private.

## F05 — Android Keystore wrapping (implementation present; runtime tests pending)

- F05-H1: API 26, 36 and 37 create non-exportable AES wrapping key and wrap/unwrap random 256-bit DEK.
- F05-E1: Wrong AAD, IV, ciphertext, tag and malformed envelope all fail closed.
- F05-E2: Existing vault with missing/invalidated Keystore key remains untouched and reports locked/recovery state.
- F05-E3: StrongBox unavailable falls back only to ordinary Android Keystore; never to plaintext DEK storage.
- F05-N1: No key bytes, plaintext DEK, OTP seed or vault plaintext in logcat/crash output.

## F06 — UI and Android compatibility (APK builds; device/UI validation pending)

- F06-H1: Install and launch on API 26 and API 37; splash completes and main screen renders.
- F06-H2: Install/launch on API 28, 31 and 36.
- F06-E1: Rotate, background/foreground, process recreation and font/display scaling do not expose secrets or crash.
- F06-E2: Back navigation and interrupted unlock/add flows preserve vault integrity.
- F06-E3: Keyboard-only, TalkBack, large text, contrast and touch target checks.
- F06-N1: App requests no INTERNET permission in offline-first MVP.
- F06-N2: Confirm minSdk=26, compileSdk=36, targetSdk=36 and arm64-v8a packaging in built APK.

## Execution record

| Date | Environment | Cases run | Result | Evidence |
|---|---|---:|---|---|
| 2026-12-31 | GitHub Actions run #141 | Rust host suite executed (count reported by CI); Android test APK packaged, not executed | CI build/test jobs passed | https://github.com/theviolet8/violet-auth/actions/runs/52973127872 |

## Exit criteria

- All host unit tests pass in a clean CI run.
- Android debug APK builds and installs on API 26 and API 37.
- Keystore instrumentation tests pass on API 26, 36 and 37.
- No open S1/S2 security or data-loss defects.
- Every claimed result links to a CI run or device test record.


## M7.8 countdown coverage (authored; pending CI execution)

- F02-E5: Verify TOTP remaining seconds at the start, middle, and final second of a period, including exact rollover boundaries and rejection of a zero period.
- F06-H3: Verify the account summary updates the TOTP expiry indicator once per second while HOTP remains counter-based and has no time-expiry label.


## Latest validation checkpoint — 2026-12-31 (M7.11)

Replace the older run #141 reference above with the latest verified [Actions run #154](https://github.com/theviolet8/violet-auth/actions/runs/52980485089), commit `4d8723e1da831becfc3885e963708859ecd66d2c6686b7e61ac59147cf0588cf`. All three CI jobs passed: formatter, Rust host tests, Android ARM64 native build and Gradle debug packaging. AndroidTest APK packaging succeeded, but instrumentation tests were not executed. The app has not been verified on a physical device or emulator. The API 26 and newer test matrix remains planned, not completed evidence.
