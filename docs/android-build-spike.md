# Android build spike (M1)

## Decision
Proceed with a Rust + Slint Android application for the first implementation spike. Slint's current Android backend explicitly supports Rust, uses Android NativeActivity, and documents a cdylib + cargo-ndk + Gradle packaging workflow.

## Validated toolchain targets

| Component | Selected baseline | Rationale |
|---|---|---|
| Slint | 1.19.x | Current documented Android backend; backend-android-activity-06 |
| Rust target | aarch64-linux-android | Primary modern Android ABI |
| Android NDK | r30 / 30.0.16248370 | Slint Android guide requires r30+ for its prebuilt Skia renderer |
| Android compile SDK | 36 | Stable Android 16 API |
| Android target SDK | 36 | Android 16 target; Android 17 compatibility remains a device/preview validation item |
| Android min SDK | 26 | Slint Android guide states API 26 minimum |
| Java | 17 | Android Gradle Plugin toolchain requirement |
| Android Gradle Plugin | 9.4.0 | Supports API 37 per current Android release notes; Gradle 9.6.0 |
| Initial ABI | arm64-v8a | Release-oriented first vertical slice |

## Compatibility notes
Android platform API levels currently identify Android 16 as API 36 and Android 17 as API 37. The first CI build compiles against API 36 to keep the baseline on a stable SDK. This is not a claim that Android 17 has been tested. Before release, add an API 37 compile/test lane when the SDK is available and test on Android 16 and 17 devices/emulators.

Slint requires Android NativeActivity or a subclass for this backend. Its guide documents NDK r30+ because the prebuilt Skia renderer depends on the NDK C++ runtime. Minimum API 26 is retained.

## Spike result
- Architecture choice: Slint remains the selected UI candidate; no Kotlin/JNI fallback yet.
- Scaffold: Rust cdylib, Slint Android entry point, NativeActivity manifest, Gradle packaging and arm64 GitHub Actions workflow added.
- Local build: not run in this environment; CI is the first executable validation.
- Runtime: not tested on a physical device or emulator.
- App functionality: placeholder shell only; no OTP generation, QR scanning, encrypted vault, biometric gate, or persistence implemented.

## Next checks
1. Run the GitHub Actions Android build and fix any compiler/packaging failures.
2. Install the resulting debug APK on API 36 and API 37 devices/emulators.
3. Verify launch, display density, back navigation, process recreation and app background/foreground.
4. If Slint's NativeActivity or Android integration blocks required platform UX, evaluate Kotlin shell + Rust core/JNI before building the OTP flow.
