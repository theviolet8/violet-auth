# Android Keystore DEK wrapper

Status: **M7.1 adapter implemented; JNI/Rust integration and device execution remain pending.**

## Goal and trust boundary

Violet Auth encrypts vault contents in Rust with XChaCha20-Poly1305 and a random 256-bit data-encryption key (DEK). This Android adapter protects that DEK at rest using a non-exportable AES key stored by Android Keystore. The vault file must store only the encrypted vault and the wrapped-DEK envelope, never a plaintext DEK.

The Android adapter is implemented in Java because the current app module has no Kotlin plugin or Kotlin source set. It uses platform APIs directly and introduces no network or cloud dependency.

## Implemented adapter

Source: `android/app/src/main/java/app/violet/auth/crypto/VaultKeyStore.java`

- `createWrappingKey()`: creates an AES-256 key in AndroidKeyStore for a new vault. It is idempotent for a valid existing key. It must not be used to recover a missing key for an existing vault.
- `wrapDek(dek)`: requires an existing key and exactly 32 bytes; encrypts with AES/GCM/NoPadding using a fresh provider-generated 96-bit IV and a 128-bit tag.
- `unwrapDek(envelope)`: validates the versioned envelope before crypto, requires the existing key, authenticates AAD and returns exactly 32 DEK bytes.
- `deleteWrappingKey()`: deletes the key; call only after explicit vault-reset confirmation.

The key is generated with `KeyGenParameterSpec`, AES-256, GCM, no padding, and randomized encryption required. No biometric requirement or StrongBox requirement is imposed in this first slice, preserving API 26 compatibility. The adapter never exports the AES wrapping key.

## Wrapped-DEK envelope

Binary layout, fixed length 66 bytes:

| Field | Length |
|---|---:|
| Magic `VAKW` | 4 bytes |
| Format version | 1 byte |
| IV length (must be 12) | 1 byte |
| GCM IV | 12 bytes |
| Ciphertext + 128-bit tag | 48 bytes |

AAD is the fixed UTF-8 domain string `app.violet.auth|violet-auth-vault|dek-wrap|v1`. It binds the wrapped key to this app, vault purpose and format generation; it does not depend on mutable account labels.

Unknown versions, malformed lengths, wrong key, tampering, or authentication failures are rejected. A missing key during unwrap is an error; the adapter never silently creates a replacement.

## Current integration boundary

The Java adapter is compiled into the Android app module. **It is not yet callable from Rust**: the current application entry point is Slint's NativeActivity backend, and this repository does not yet contain a JNI registration/dispatch layer or a Rust key-provider abstraction. Do not connect vault persistence to this adapter until that boundary is implemented and tested.

The next slice is a narrow JNI bridge and Rust provider abstraction with fixed-size validation, explicit error mapping, serialized vault operations, and best-effort DEK zeroization. JNI/ART copies mean zeroization cannot be guaranteed for every copy.

## Instrumentation tests authored

Source: `android/app/src/androidTest/java/app/violet/auth/crypto/VaultKeyStoreTest.java`

- Create key, wrap and unwrap a random 256-bit DEK.
- Reject altered ciphertext/tag.
- Reject malformed and unsupported envelopes.
- Confirm a missing key fails closed instead of creating a replacement.
- Reject a DEK with the wrong length.

The Android test APK is added to CI compilation via `assembleAndroidTest`. These tests require an Android device/emulator with Android Keystore and have **not** been executed by CI yet.

## Required runtime validation

1. Android 8/API 26 device or emulator: create, wrap, unwrap, delete.
2. Representative newer Android versions: repeat the same matrix.
3. Wrong AAD, IV, altered ciphertext/tag, malformed envelope all fail closed.
4. Key loss/invalidation does not overwrite or reset existing vault data.
5. Verify behavior after process death and app data restore scenarios.
6. Confirm no secret values appear in logcat, crash messages, or debug formatting.

A successful Gradle build or instrumentation-test APK compilation is not proof of runtime Keystore behavior. Production acceptance requires device/emulator execution and independent security review.
