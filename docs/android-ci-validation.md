# Android CI build validation

Date: 2026-12-31

## Verified GitHub Actions result

- Workflow: Android build, run #69.
- Run URL: https://github.com/theviolet8/violet-auth/actions/runs/52935367888
- Source branch: `main`.
- Source commit: `f6c8d3bbbce07861318aa18fdb314b199499fca9184e1e3a4b6e59874dc63a30`.
- Overall conclusion: `success`.
- `rust-host-tests`: success; `cargo test --lib` step completed.
- `android-arm64`: success; Android SDK/NDK setup, Rust native library build, Gradle `assembleDebug`, and artifact upload all completed.
- Artifact: `violet-auth-debug-arm64`, Actions artifact ID `18317781072`, 7,143,726 bytes (ZIP).
- Artifact ZIP SHA-256 reported by GitHub Actions: `3311ceb61c587f749d09f3e38c2f2e1c22af403e061fc9a54b00dc3a8823a33a`.
- Artifact download page: https://github.com/theviolet8/violet-auth/actions/runs/52935367888/artifacts/18317781072
- Artifact expiration reported by GitHub: 2027-03-31.

## Build configuration actually used

- Rust: stable 1.101.0.
- Rust target: `aarch64-linux-android`.
- Java: Temurin 17.
- Android SDK platform installed: API 36.
- Android NDK: 30.0.16248370.
- Gradle: 9.6.0.
- Android module: `android/app`.
- App module config: `minSdk 26`, `compileSdk 36`, `targetSdk 36`.
- ABI packaged: `arm64-v8a`.

## What this proves — and what it does not

This is the first confirmed successful CI compilation and packaging of a **debug ARM64 APK**. The Rust host-test job and Android build job both passed on the same commit.

It does not prove that the APK launches or behaves correctly on a physical device/emulator. It does not prove runtime compatibility on Android 8/API 26 or Android 17/API 37, because no emulator/device matrix ran. It is not a signed production/release APK. The Keystore wrapping adapter, JNI integration, biometric unlock, QR scanning, and account-to-vault UI flow are not implemented yet.

The repository's product requirement remains Android 8.0/API 26 minimum through Android 17/API 37. The current compile/target SDK are API 36 because API 37 was not available in the CI package index during the diagnosed build; API 37 runtime validation remains a required follow-up, and the SDK levels must be revisited when API 37 is available in the build environment.

## Next verification gates

1. Download the debug artifact and install it on a physical ARM64 Android device.
2. Verify launch, splash completion, screen rendering, rotation/background lifecycle, and clean process restart.
3. Run at least API 26 and API 37 emulator/device checks; add API 28, 31 and 36 as available.
4. Implement Android Keystore DEK wrapping and the narrow platform bridge, then test failure and key-loss cases.
5. Build the real add-account → OTP display → encrypted persistence flow before calling this an MVP.
