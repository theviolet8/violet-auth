# Android build spike and compatibility policy

## Product compatibility requirement

Violet Auth must install and run on Android 8.0 (API 26) and newer, through Android 17 (API 37), including future Android versions where platform compatibility is maintained.

- Minimum supported OS: Android 8.0 Oreo, API 26.
- Compile SDK: Android 17, API 37.
- Target SDK: Android 17, API 37.
- Minimum SDK: API 26.
- Compatibility does not mean every modern platform API is available on API 26. New platform features must be guarded and have a fallback or be omitted on older devices.

Android's official API-level mapping lists Android 8.0 as API 26 and Android 17 as API 37. The manifest minSdk controls the oldest installable platform; targetSdk selects the app's platform behavior contract.

## Toolchain baseline (pending CI confirmation)

| Component | Selected baseline | Notes |
|---|---|---|
| Slint | 1.19.x | Android backend candidate; device validation pending |
| Rust target | aarch64-linux-android | Initial native ABI |
| Android NDK | r30 / 30.0.16248370 | Selected for Slint Skia renderer |
| Android compile SDK | 37 | Android 17 |
| Android target SDK | 37 | Android 17 behavior contract |
| Android min SDK | 26 | Android 8.0 |
| Java | 17 | Gradle toolchain |
| Android Gradle Plugin | 9.4.0 | Must be confirmed by CI |
| Initial ABI | arm64-v8a | 32-bit ABI is not currently packaged |

## Compatibility engineering rules

1. Never call Android APIs newer than API 26 without checking availability or using a supported compatibility path.
2. Android Keystore AES/GCM is available from API 23, but authentication-bound key options and biometric flows differ by platform release. Gate them by API level and provide device-credential or app-passphrase fallback only after security review.
3. QR camera support, clipboard clearing, biometric prompts, splash behavior, edge-to-edge system bars, and window insets require version-aware handling.
4. Use platform-independent Rust for HOTP/TOTP and vault AEAD. Keep Android-specific key custody behind a narrow bridge.
5. Do not assume every Android 8 device has biometric hardware or strong biometric enrollment.
6. Do not require internet permission for the offline-first MVP.
7. Use adaptive/resizable layouts for Android 17 large-screen and desktop-window behavior; avoid hard orientation or fixed aspect-ratio assumptions.

## Required validation matrix

| Test lane | Device/API | Purpose |
|---|---|---|
| Minimum | Android 8.0 / API 26 | Install, launch, Keystore, persistence and OTP flow |
| Early compatibility | Android 9 / API 28 | Runtime permission and lifecycle regressions |
| Mid-range | Android 12 / API 31 | Biometric, clipboard and system UI behavior |
| Modern | Android 16 / API 36 | Current stable regression lane |
| Latest | Android 17 / API 37 | Target-SDK behavior and large-screen/windowing |

Test both clean install and upgrade, process death, background/foreground, rotation/resizing, and corrupted-vault handling. CI compiling against API 37 does not prove runtime compatibility on every API level.

## Current implementation state

- Android Gradle module now declares minSdk 26, compileSdk 37, targetSdk 37.
- CI SDK installation now requests platform 37.
- Only arm64-v8a native binaries are currently built.
- No successful CI build or emulator/device test has been confirmed.
- The API 26–37 compatibility requirement is a target, not a verified result.


## Current selected build configuration — 2026-12-31

The API 37 compile/target values described in the original proposal are not the current CI configuration. Verified build settings are **minSdk 26, compileSdk 36, targetSdk 36**, NDK 30.0.16248370, Java 17, Gradle 9.6.0, ABI arm64-v8a. API 37 remains a future upgrade/validation item. Actions run #154 passed compilation and APK packaging only; runtime compatibility across Android 8–17 is not yet established.
