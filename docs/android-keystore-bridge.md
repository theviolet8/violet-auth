# Android Keystore bridge contract

Status: design contract only; no JNI/Kotlin implementation or device validation is claimed.

## Goal

Protect a random 256-bit data-encryption key (DEK) used by the Rust XChaCha20-Poly1305 vault. Android Keystore protects the DEK at rest; the vault file contains only ciphertext and a wrapped DEK envelope. The DEK must never be persisted as plaintext.

## Proposed Android boundary

Implement the platform adapter in Kotlin first, using AndroidX Security only if its current maintenance and API 26 behavior are verified. Prefer direct Android Keystore APIs where possible.

Minimal interface exposed to Rust through a narrow JNI bridge:

- `createOrGetWrappingKey(alias)`: create an AES key in AndroidKeyStore if absent; never export key material.
- `wrapDek(alias, dekBytes, aad)`: AES/GCM/NoPadding, fresh 96-bit IV, return versioned {iv, ciphertext+tag}.
- `unwrapDek(alias, wrapped, aad)`: authenticate and return DEK bytes only for the duration required by Rust.
- `deleteWrappingKey(alias)`: explicit vault reset only, after user confirmation.

Use AES-256-GCM only when the device/provider reports support. On API 26, verify key size, GCM parameters, tag behavior and StrongBox availability; StrongBox is optional and must have a software-backed Keystore fallback. Do not require biometrics for initial vault access.

## AAD and envelope

AAD must bind the wrapped key to a stable app identifier, vault format version, and key purpose. Do not bind to mutable account labels. The wrapped-key record must include a format version and IV; reject unknown versions, malformed lengths, empty tags, and oversized records before invoking crypto.

## Lifecycle and failure behavior

- A missing key with an existing vault is a recovery/error state, not permission to silently create a replacement key.
- Keystore invalidation, app restore to a different device, and OS/provider errors must produce a clear locked-vault state.
- Never fall back to storing the DEK unencrypted.
- Do not log key bytes, plaintext vault payloads, IV+tag envelopes, or JNI arguments.
- Avoid long-lived DEK copies; zeroize Rust buffers best-effort after use. JNI/ART copies mean zeroization is not a guarantee.
- Serialize vault operations with a process-level mutex and write encrypted files atomically in app-private no-backup storage.

## Required tests before integration is accepted

1. API 26 emulator/device: create key, wrap, unwrap, delete.
2. API 36 and 37: same matrix; verify behavior changes and provider selection.
3. Wrong AAD, wrong IV, altered ciphertext/tag, malformed envelope all fail closed.
4. Key loss/invalidation does not overwrite or reset existing vault data.
5. Process death between temp-file write and rename leaves either old or new valid vault, never partial plaintext.
6. No secret values appear in logcat, crash messages, or debug formatting.

## Implementation order

1. Add Kotlin Keystore adapter and unit/instrumentation tests.
2. Add JNI bridge with fixed-size input validation and explicit error mapping.
3. Add Rust key-provider trait so host tests can inject a deterministic test provider.
4. Integrate DEK wrap/unwrap into vault open/create.
5. Validate on API 26, 36, and 37 before marking Android Keystore complete.
