# Agent Handoff

Read `PROGRESS.md` first; it is authoritative.

## Contributor rules

1. Implement clean-room from public standards and product patterns; do not copy source, assets, screenshots, branding, or private APIs.
2. Never claim a build/test passed unless it was run and recorded.
3. Update `PROGRESS.md` in every meaningful milestone commit.
4. Keep cryptographic design explicit and reviewed; do not improvise a vault.
5. Prefer small, tested vertical slices.
6. Never commit signing keys, passwords, OTP secrets, or real account exports.

## Immediate next task

Build a minimal Rust + Slint Android app and validate the actual toolchain. Record host OS, Rust/Slint versions, Android SDK/NDK versions, compileSdk/targetSdk/minSdk, emulator/device launch result, APK artifact path, and checksum.

If Slint is not stable on the target Android setup, evaluate a Kotlin shell with Rust core through JNI before expanding UI implementation.

## Checkpoint template

For every milestone record: date, completed and pending items, files changed, commands and test results, risks/blockers, commit SHA, and the exact next action.


## Updated next actions — M7.11

The minimal Android build spike has progressed beyond the original handoff task. Actions run #154 passed formatter, Rust host tests, and ARM64 debug APK packaging. Next priorities: finish repeated account-card UI and issuer-aware edit/delete selection; add robust UI/lifecycle tests; implement reviewed backup/restore and authentication/auto-lock; then execute install/launch tests on Android API 26 and representative newer versions. Keep runtime-validation caveats explicit until tests are actually run.
