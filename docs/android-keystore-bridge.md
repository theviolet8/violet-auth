# Android Keystore DEK wrapper and JNI bridge

Status: **M7.2 JNI/provider bridge authored; vault lifecycle integration and device execution remain pending.**

## Goal and trust boundary

Rust encrypts vault contents with XChaCha20-Poly1305 and a random 256-bit data-encryption key (DEK). Android Keystore protects that DEK at rest using a non-exportable AES key. The vault file must store only encrypted vault data and the wrapped-DEK envelope, never a plaintext DEK.

The Android bridge uses Java platform APIs and JNI. It adds no network dependency or Android permission. The product minimum remains Android 8/API 26.

## Android Keystore adapter

Source: `android/app/src/main/java/app/violet/auth/crypto/VaultKeyStore.java`

- `createWrappingKey()`: creates an AES-256 key in AndroidKeyStore for a new vault; idempotent for a valid existing key.
- `wrapDek(dek)`: requires an existing key and exactly 32 bytes; AES/GCM/NoPadding with provider-generated 96-bit IV and 128-bit tag.
- `unwrapDek(envelope)`: validates the versioned envelope, requires the existing key, authenticates AAD and returns exactly 32 bytes.
- `deleteWrappingKey()`: explicit reset operation only; never call during recovery from a missing key.

The key uses `KeyGenParameterSpec`, AES-256, GCM, no padding and randomized encryption. No biometric or StrongBox requirement is imposed in this first slice.

## Envelope format

Fixed 66-byte binary layout:

| Field | Length |
|---|---:|
| Magic `VAKW` | 4 |
| Format version | 1 |
| IV length (must be 12) | 1 |
| GCM IV | 12 |
| Ciphertext + 128-bit tag | 48 |

AAD: `app.violet.auth|violet-auth-vault|dek-wrap|v1`.

Unknown versions, malformed lengths, wrong keys, tampering, or authentication failures are rejected. A missing key never triggers silent key recreation.

## JNI bridge

- `VioletAuthActivity` subclasses Android `NativeActivity`; the manifest now selects this subclass while retaining the native library metadata required by Slint.
- After `super.onCreate` has loaded the native library, the activity calls `nativeInitialize()`.
- Rust captures the JavaVM and exposes `AndroidKeyProvider` implementing the platform-neutral `DekKeyProvider` trait in `src/key_provider.rs`.
- Rust invokes static bridge methods on `VaultKeyStore` for create, wrap, unwrap and explicit delete operations.
- Java clears the input DEK byte array after wrapping. Rust clears the temporary unwrapped byte vector after copying into a fixed 32-byte array; Java clears the returned array after JNI conversion.
- JNI errors are mapped to coarse `KeyProviderError` values. Keystore exception text and key material are not surfaced to the Rust caller.

JNI/ART may create transient copies that cannot be reliably zeroized. The bridge makes best-effort clearing only; it does not claim perfect memory erasure.

## Current boundary / not yet done

The trait and Android implementation exist, but `store::save_atomic` and `store::load` still accept a caller-supplied DEK. The app does not yet have a complete vault lifecycle that creates, persists, restores and rotates the wrapped-DEK envelope alongside the vault file. Do not describe the full vault as Keystore-protected until that lifecycle is integrated.

## Tests and validation

Instrumentation source: `android/app/src/androidTest/java/app/violet/auth/crypto/VaultKeyStoreTest.java`.

Coverage authored: wrap/unwrap, tamper rejection, malformed/unsupported envelope, missing key fail-closed, and invalid DEK length. Rust provider contract tests use a test-only fake provider. CI runs host tests and compiles the Android instrumentation-test APK; it does not execute tests on a device.

Required runtime matrix:
1. Android 8/API 26: create, wrap, unwrap, delete.
2. Representative newer Android releases.
3. Wrong AAD, IV, ciphertext/tag tampering and malformed envelope fail closed.
4. Missing/invalidation key never overwrites existing vault data.
5. Process death and app-data restore scenarios.
6. No secret values in logcat, crash text or debug formatting.

A successful CI build or test-APK compilation is not proof of runtime Keystore behavior. Device/emulator execution and independent security review remain release gates.
