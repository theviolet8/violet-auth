# Encrypted vault prototype — M4

Status: Rust AEAD envelope prototype committed; Android Keystore wrapping and persistent vault storage are not implemented.

## Implemented

- XChaCha20-Poly1305 authenticated encryption with 256-bit caller-provided DEK.
- Fresh 192-bit nonce obtained from the operating system CSPRNG for every seal.
- Versioned envelope: 8-byte magic, version byte, nonce, ciphertext and 128-bit authentication tag.
- Magic/version are authenticated as associated data.
- Strict 1 MiB plaintext/envelope bounds before allocation/decryption.
- Fail-closed decryption: plaintext is returned only after AEAD authentication succeeds.
- Unit tests for round trip, distinct nonces, wrong key, tampering, invalid header, truncation and oversized payload.
- Parsed OTP seed Vec is zeroized when OtpAccount is dropped, using the zeroize crate.

## API

- `vault::seal(plaintext, &dek)` encrypts and returns a versioned envelope.
- `vault::open(&envelope, &dek)` authenticates and decrypts.
- Caller owns the 32-byte DEK. The module does not store, derive, wrap or persist it.

## Security boundaries / remaining work

- Do not generate a DEK from a constant, password hash, timestamp or app identifier. Use an OS CSPRNG.
- The caller must protect and zeroize DEK memory. Rust's zeroization is best-effort and cannot guarantee erasure of compiler/runtime copies.
- Android Keystore AES-GCM wrapping bridge is not implemented.
- Atomic app-private file storage, schema serialization, migration and process-lock lifecycle are not implemented.
- This is a cryptographic primitive prototype, not a complete secure vault and not independently audited.
- Backup Argon2id flow is not implemented.
- Add platform integration tests on API 26, 36 and 37 after Keystore bridge exists.


## Superseding implementation update — M7.11

The original M4 status above is historical and no longer describes the whole repository. Later milestones added Android Keystore DEK wrapping, a JNI key-provider adapter, encrypted file storage, and a secure vault lifecycle module with create/load/save operations and fail-closed behavior. Host tests cover normal persistence and several failure cases; Actions run #154 passed the host test job and Android build. Device execution and independent security review remain outstanding.
