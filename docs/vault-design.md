# Violet Auth — encrypted vault design (M3 proposal)

Status: design proposal; not yet implemented or independently reviewed.

## Goals

- Keep OTP seeds encrypted at rest on the Android device.
- Keep the device wrapping key non-exportable inside Android Keystore.
- Keep cryptographic primitives and vault format testable in Rust.
- Support an explicit encrypted export path that can be restored on another device.
- Fail closed on authentication, integrity, format, and migration errors.
- Keep the MVP local-only: no account, telemetry, sync service, or network permission.

## Data flow

1. Generate a random 256-bit vault data-encryption key (DEK) using the operating system CSPRNG.
2. Encrypt the serialized vault payload with XChaCha20-Poly1305 using a fresh 192-bit nonce per write.
3. Bind the format version and non-secret header fields as AEAD associated data.
4. Ask Android Keystore to wrap the DEK with an AES-256-GCM key that is non-exportable and scoped to this app installation.
5. Persist only the encrypted payload, nonce, authenticated header, and wrapped DEK.
6. On unlock, Android Keystore unwraps the DEK; Rust authenticates and decrypts the payload. Any authentication failure aborts the load and must not return partial account data.

This separates bulk-data encryption from platform key custody. The Rust process must not attempt to export or persist the Android Keystore wrapping key.

## Key roles

| Key | Purpose | Storage |
|---|---|---|
| Android Keystore wrapping key | Wrap/unwrap the random DEK | Non-exportable Android Keystore key |
| Vault DEK | Encrypt/decrypt vault payload | Memory only while unlocked; wrapped copy in vault file |
| Backup-derived key | Encrypt portable backup | Derived from user passphrase with Argon2id; memory only |

The exact Keystore authentication policy (device credential, biometric, or both) is a product decision that must be validated against Android API behavior. A biometric enrollment change or key invalidation must produce a clear recovery path, not silent data loss.

## Algorithms and format proposal

- Vault payload AEAD: XChaCha20-Poly1305 (256-bit key, 192-bit nonce).
- Device DEK wrapping: Android Keystore AES-256-GCM (12-byte nonce, 128-bit tag).
- Backup key derivation: Argon2id with per-backup random salt and stored, bounded parameters.
- Randomness: operating-system CSPRNG only.
- Secret lifetime: zeroize temporary key/seed buffers where feasible; minimize copies and never log secrets.

The final Argon2id memory/time parameters must be benchmarked on representative low-end Android hardware and encoded in the backup header. The parser must enforce strict upper bounds before allocating memory to avoid malicious KDF parameters.

## On-disk envelope (version 1 proposal)

The envelope is a versioned binary or canonical CBOR structure with:
- magic bytes and format version;
- KDF/wrapping algorithm identifiers;
- nonce(s) and salt(s);
- bounded KDF parameters;
- wrapped DEK;
- encrypted payload and authentication tag.

Associated data must include the magic, version, and algorithm identifiers. Unknown major versions are rejected. Unknown critical fields are rejected. Parsing is length-bounded before allocation.

The plaintext payload contains account metadata and OTP seed bytes. It must never be written to logs, crash reports, analytics, clipboard, or temporary plaintext files.

## Backup and recovery

- Export is a separate user-initiated operation.
- Backup uses a user-supplied passphrase and Argon2id-derived key; it must not rely on the source device's Keystore key.
- Import verifies AEAD authentication before accepting any account data.
- Wrong passphrase and corrupted backup produce indistinguishable generic authentication errors where practical.
- The UI must explain that losing both the device key and backup passphrase means the vault cannot be recovered.
- No cloud upload is performed by the app.

## Threat model

In scope:
- copied app-private storage / offline file theft;
- modified or truncated vault files;
- malformed backup files and KDF denial-of-service parameters;
- accidental secret disclosure through logs, debug output, clipboard, screenshots, or crash reporting;
- app process termination while the vault is unlocked;
- device key invalidation and interrupted writes.

Out of scope for the initial MVP:
- a fully compromised/rooted OS while the vault is unlocked;
- malware with accessibility or screen-capture privileges;
- physical coercion;
- hardware/firmware compromise;
- protection against a user voluntarily exporting an unencrypted seed.

## Required safeguards

- Atomic write: write a new encrypted file, fsync where supported, then replace the previous file; retain a recoverable last-good copy only if its lifecycle is well-defined.
- Strict parser limits for file size, account count, string lengths, KDF memory and iterations.
- Clear the in-memory DEK and decoded seed buffers on lock/background timeout where feasible.
- Never put OTP seeds in UI model debug formatting.
- Clipboard copy must have an explicit user action and a short expiry/clear policy where Android permits.
- Disable Android backup for private app data unless a reviewed encrypted-backup flow is explicitly implemented.
- Do not request INTERNET permission for the MVP.

## Decisions still requiring validation

1. Whether XChaCha20-Poly1305 is the preferred payload AEAD versus AES-GCM for all encryption; benchmark and review dependency maintenance.
2. Exact Android Keystore alias lifecycle, auth-bound key policy, and behavior after biometric enrollment changes.
3. JNI boundary for Keystore operations from Slint NativeActivity.
4. Argon2id parameters on low-end devices and backup file versioning.
5. Memory zeroization guarantees and crash/ANR handling.
6. Independent security review before a production release.

## Test plan

- Published AEAD known-answer vectors and tamper tests.
- Wrong-key, wrong-nonce, altered-header, truncated-file, and oversized-input tests.
- Backup KDF parameter boundary and denial-of-service tests.
- Keystore wrap/unwrap integration tests on API 36 and API 37.
- Process-death, interrupted-write, key-invalidation, and biometric-enrollment-change tests.
- Verify logs and crash output contain no seed, DEK, or passphrase material.

No production vault encryption is implemented by this document alone.


## Implementation status — M7.11

The design has progressed into a working prototype: XChaCha20-Poly1305 payload encryption, Android Keystore AES-GCM DEK wrapping, JNI key-provider integration, bounded encrypted-container persistence, and Rust create/load/save lifecycle operations are present. The implementation is covered by host tests and compiled in Actions run #154. This does not mean the design is production-approved: backup/restore, authentication/auto-lock, migration/recovery hardening, device tests, and independent cryptographic review are still required.
