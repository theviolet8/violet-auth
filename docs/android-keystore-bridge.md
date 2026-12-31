# Android Keystore DEK wrapper and JNI bridge

Status: **M7.2 build-validated; M7.3 secure file lifecycle implemented as a Rust module, not yet connected to the app UI or device-validated.**

## Trust boundary

Rust encrypts vault contents with XChaCha20-Poly1305 and a random 256-bit data-encryption key (DEK). Android Keystore protects that DEK at rest using a non-exportable AES key. The on-disk secure container stores the wrapped-DEK envelope and encrypted vault payload together; it never stores a plaintext DEK.

The Android bridge uses Java platform APIs and JNI. It adds no network permission or network dependency. Minimum supported Android version remains Android 8/API 26.

## Android Keystore adapter

Source: `android/app/src/main/java/app/violet/auth/crypto/VaultKeyStore.java`

- `createWrappingKey()`: creates an AES-256 key in AndroidKeyStore for a new vault; validates an existing alias rather than silently replacing it.
- `wrapDek(dek)`: requires an existing key and exactly 32 bytes; AES/GCM/NoPadding with provider-generated 96-bit IV and 128-bit tag.
- `unwrapDek(envelope)`: validates the fixed 66-byte versioned envelope, requires the existing key, authenticates AAD and returns exactly 32 bytes.
- `deleteWrappingKey()`: explicit reset operation only; never call during recovery from a missing key.

The key uses KeyGenParameterSpec, AES-256, GCM, no padding and randomized encryption. No biometric or StrongBox requirement is imposed in this first slice.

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

- `VioletAuthActivity` subclasses Android `NativeActivity`; the manifest selects this subclass while retaining Slint's native library metadata.
- After `super.onCreate`, the activity calls `nativeInitialize()` to capture the JavaVM.
- Rust exposes `AndroidKeyProvider` implementing the platform-neutral `DekKeyProvider` trait.
- Rust calls Java static methods for create, wrap, unwrap and explicit delete.
- Java clears the DEK input array after wrapping. Rust clears the temporary unwrapped byte vector after copying into a fixed 32-byte array. Rust also asks Java to clear the returned plaintext byte array after conversion, including when conversion reports an error.
- JNI/ART can create transient copies that cannot be reliably zeroized. This is best-effort clearing, not a guarantee of perfect memory erasure.
- Java/Keystore exceptions are reduced to coarse Rust errors; key material and provider exception details are not returned to application UI.

## M7.3 secure vault file lifecycle

Source: `src/secure_store.rs`.

The secure container is one file with a bounded header, wrapped-DEK envelope, and encrypted vault envelope. Keeping both values in one file avoids split-file consistency problems.

- `create(path, accounts, provider)`: refuses to replace an existing path; creates/uses the Android wrapping key, generates a random 32-byte DEK, wraps it, encrypts the account payload, then publishes the complete container without clobbering an existing file.
- `load(path, provider)`: reads bounded input, validates the container, unwraps the DEK, authenticates/decrypts the payload, then decodes accounts.
- `save(path, accounts, provider)`: unwraps the existing DEK and atomically replaces the container while preserving the existing wrapped-DEK envelope.
- Missing or invalidated keys, malformed containers, wrong wrapping keys, and AEAD failures fail closed. No recovery path silently creates a replacement key or overwrites the vault.
- DEK and plaintext account payload buffers are explicitly zeroized on implemented success/error paths. Rust allocator/JNI/ART/compiler transient copies cannot be guaranteed erased.
- The Rust host test provider is test-only and deliberately not cryptographically secure.

**Integration boundary:** these APIs are implemented but are not yet called from the Slint account UI or app lifecycle. The app must not be described as fully using the Keystore-protected vault until the account create/import/open/update flows are wired to these APIs and exercised.

## Tests and validation

Instrumentation source: `android/app/src/androidTest/java/app/violet/auth/crypto/VaultKeyStoreTest.java`.

Coverage authored includes wrap/unwrap, tamper rejection, malformed/unsupported envelope, missing key fail-closed, and invalid DEK length. CI compiles the instrumentation APK but does not execute it on an emulator/device.

Host secure-store tests cover create/load/update, duplicate create refusal, missing key, corrupt container, and wrong wrapping key preserving existing bytes. These tests use a test-only fake provider.

## Required device validation

1. Android 8/API 26: create, wrap, unwrap, update, process restart and explicit reset.
2. Representative newer Android versions.
3. Wrong AAD, IV, ciphertext/tag tampering and malformed envelope fail closed.
4. Missing/invalidation key never overwrites existing vault data.
5. Process death and app-data restore scenarios.
6. No secret values in logcat, crash text or debug formatting.
7. Confirm NativeActivity/JNI initialization on a real Android runtime.

Successful CI build or test-APK compilation is not proof of runtime Keystore behavior. Device/emulator execution and independent security review remain release gates.


## M7.4 application vault integration

- Added `VaultSession` in `src/app_vault.rs` to own the loaded account collection and persist imports through `secure_store`.
- Android supplies the vault file path from `Context.getNoBackupFilesDir()`; the vault is stored as `vault.dat` in app-private, non-backed-up storage.
- The NativeActivity initializes the application context before publishing the JNI VM. Rust waits briefly for this callback because NativeActivity may start its native thread while `onCreate` is still completing.
- On startup, the app opens an existing vault or creates an empty one only when the file is absent. An existing corrupt vault, missing Keystore key, or unwrap failure is surfaced as unavailable and is never reset automatically.
- Manual `otpauth://` import is connected to the session; account changes are persisted before the UI reports success. Duplicate issuer/account labels are rejected.
- This is initial integration, not device validation. Android Keystore, JNI startup ordering, and UI behavior still require Android 8/API 26 and newer runtime tests. The host fake provider is test-only.


## Updated integration status — M7.11

The Java AndroidKeyStore AES-GCM wrapper is bridged to Rust through JNI. `VioletAuthActivity` initializes the bridge; Java-originated initialization resolves and retains the class reference for worker-thread calls. Rust exposes a key-provider abstraction and Android implementation. The secure vault lifecycle uses the wrapped-DEK envelope with the encrypted account payload. This integration compiled in Actions run #154, but no device/emulator runtime test is recorded. Transient Java/Rust memory copies cannot all be guaranteed erased; zeroization is best-effort.
