# Violet Auth — Progress & Agent Handoff

This file is the source of truth for the next contributor. Update and commit it at every meaningful milestone.

## Current checkpoint

- Milestone: **M7.11 — account-card projection and issuer-aware rename API foundation**
- Status: Latest verified GitHub Actions run #154 passed all three jobs: Rust formatting, Rust host tests, and Android ARM64 build/package. A debug APK and AndroidTest APK were produced. AndroidTest was packaged only; no emulator/physical-device execution or launch verification is recorded.
- Date: 2026-12-31
- Repository: https://github.com/theviolet8/violet-auth
- Latest implementation commit: `4d8723e1da831becfc3885e963708859ecd66d2c6686b7e61ac59147cf0588cf`
- Latest verified workflow: https://github.com/theviolet8/violet-auth/actions/runs/52980485089
- Product name: Violet Auth. Visual brand: emerald green with restrained gold accents.
- User-approved compatibility requirement: Android 8.0 (API 26) minimum; support later Android versions.

## Android compatibility policy

- minSdk = 26 (Android 8.0 Oreo).
- compileSdk = 36 (API 37 package was unavailable in the CI SDK index during this build; revisit when available).
- targetSdk = 36 (revisit API 37 target behavior after the platform package is available).
- Android 8.0–17 compatibility is a product requirement, not yet a verified runtime result.
- New Android APIs must be guarded; features unavailable on API 26 need a safe fallback or must be disabled.
- Current native ABI lane: arm64-v8a only.
- Runtime validation: API 26 plus representative newer Android versions; no dedicated Android 17 target-chasing requirement.
- Large-screen/resizable behavior must be validated for Android 17 target behavior.

## Product direction

- Android-first, offline-first authenticator.
- Rust for OTP, domain, cryptography, and storage logic.
- Slint is the initial UI; CI compilation/packaging is green, device validation remains pending.
- MVP: secure local TOTP flow; HOTP follows after core validation.
- No telemetry, cloud sync, account system, or INTERNET permission in MVP.
- Brand palette: deep emerald backgrounds, emerald action colors, gold VA identity accent. No violet UI accent.

## Completed implementation and design

- [x] Rust cdylib crate with Slint Android backend entry point.
- [x] Android NativeActivity manifest and Gradle project configuration.
- [x] Android app minSdk 26, compileSdk 36, targetSdk 36 (API 37 SDK package availability is a follow-up).
- [x] CI SDK installation pinned to available Android platform 36; API 37 remains a required compatibility validation target.
- [x] Android emerald launch theme and adaptive VA-inspired launcher icon.
- [x] arm64-v8a GitHub Actions build workflow.
- [x] HOTP RFC 4226 and TOTP RFC 6238 core using HMAC-SHA-1/SHA-256/SHA-512.
- [x] RFC known-answer tests authored.
- [x] Strict core otpauth:// TOTP/HOTP parser with Base32 decoding.
- [x] OtpAccount Debug output redacts seed bytes.
- [x] OtpAccount drop path zeroizes decoded seed Vec best-effort.
- [x] Versioned XChaCha20-Poly1305 encrypted envelope prototype.
- [x] OS CSPRNG nonce generation (192-bit) for every vault seal.
- [x] AEAD authenticates magic/version header; strict 1 MiB bounds.
- [x] Vault tests authored for round-trip, nonce uniqueness, wrong key, tampering, bad header, truncation and oversized payload.
- [x] Android 8–17 compatibility policy and runtime test matrix documented.
- [x] docs/vault-prototype.md documents implementation and security boundaries.
- [x] Encrypted vault threat model and key-role proposal documented.
- [x] Bounded account payload codec for TOTP/HOTP metadata and secret bytes.
- [x] Atomic encrypted-file persistence prototype with size limits and authenticated load.
- [x] Store tests authored for account round-trip, secret redaction, malformed payload, trailing bytes, encrypted file round-trip, wrong-key rejection and ciphertext tampering.

## Pending validation and implementation

- [x] SHA-256 checkout works; independent Rust host-test job passed in Actions run #67. [ ] Verify Android build after explicit Android platform environment fix.
- [ ] Complete the manual/device cases in replica/test-plan.md; the automated Rust unit tests ran (18 passed) in Actions #69.
- [ ] Install and launch debug APK on a physical ARM64 device; then validate Android 8/API 26 through Android 17/API 37, including intermediate APIs.
- [ ] Add x86_64 native build lane if emulator CI is required; current packaging is arm64-v8a only.
- [~] Java Android Keystore AES-256-GCM DEK wrapper and instrumentation tests authored; JNI/Rust integration and device execution remain pending.
- [ ] Verify atomic file behavior and permissions on Android app-private storage; host unit tests passed, Android runtime storage validation remains pending.
- [ ] Implement DEK generation and key lifecycle through Android Keystore-backed design.
- [ ] Add atomic app-private encrypted file storage and vault serialization.
- [ ] Connect add-account flow to URI parser, OTP core and vault.
- [ ] QR scanning, biometric unlock, clipboard policy and user-facing countdown.
- [ ] Independent security review before production release.

## Toolchain baseline (pending CI confirmation)

- Slint: 1.19.x (backend-android-activity-06, Skia renderer)
- Rust target: aarch64-linux-android
- Android NDK: r30 (30.0.16248370)
- compileSdk / targetSdk: 36 (API 37 package unavailable in CI at this checkpoint)
- minSdk: 26
- Java: 17
- Android Gradle Plugin: 9.4.0 / Gradle 9.6.0

## Planned milestones

| Milestone | Scope | Status |
|---|---|---|
| M0 | Repo docs, research, recon, architecture, security model | Complete |
| M1 | Rust + Slint Android scaffold | CI debug ARM64 APK built; device validation pending |
| M2 | HOTP/TOTP core and otpauth parser | 18 Rust unit tests passed in CI |
| M2.1 | Emerald brand and animated splash | UI/tokens committed; device validation pending |
| M3 | Android packaging and vault threat model | Debug ARM64 APK packaged in CI; device validation pending |
| M4 | Android 8–17 policy and Rust AEAD vault prototype | CI compilation passed; Android runtime validation pending |
| M5 | Bounded account serialization and encrypted file-store prototype | Host tests passed; Android runtime validation pending |
| M5 | Android Keystore bridge and encrypted persistence | Pending |
| M5.3 | Independent Rust host-test CI job and QA plan | CI job green; 18 tests passed |
| M6 | Add account → encrypted persistence → live TOTP → copy | Pending |
| M7 | QR, edit/delete, accessibility, themes, auto-lock | Pending |
| M8 | Encrypted backup/restore, CI hardening, signed APK and security review | Pending |\n| M7.1 | Android Keystore Java DEK wrapper + instrumentation test source | Implemented; CI/device validation pending |\n| M7.2 | JNI bridge + Rust key-provider abstraction + vault integration | Pending |

## Security gates

Never claim production readiness without independent review. Use maintained, vetted crates and platform APIs. Never log secrets or commit real OTP seeds, vaults, signing keys, or passwords. Debug APKs must not be presented as production releases. Zeroization is best-effort, not a guarantee that every memory copy has been erased.

## Current limitations

- GitHub Actions run #69 successfully built and uploaded a debug ARM64 APK; this is not a release build or device validation.
- Android 8–17 compatibility is configured but not verified on physical devices/emulators.
- Only arm64-v8a is currently packaged.
- Splash code has been authored but not device-tested.
- Launcher icon is a vector approximation of the supplied monogram, not the exact raster artwork.
- Vault AEAD/store prototypes accept a caller-owned key; they do not yet wrap/store that key in Android Keystore.
- Android Keystore bridge, persistent vault file, biometric authentication and backup are not implemented.
- OTP/parser/vault are not yet connected to the app UI.

## Next actions

1. Verify the Android native build after exporting ANDROID_JAR and ANDROID_PLATFORM; inspect the next Actions log.
2. Keep the green Rust host-test lane and add formatting/lint checks where compatible.
3. Implement and test Android Keystore AES-GCM wrap/unwrap bridge per `docs/android-keystore-bridge.md`, keeping the DEK out of persistent plaintext storage.
4. Verify atomic encrypted file persistence on Android app-private storage.
5. Build the add-account UI flow and connect parser → OTP → vault.

## Handoff reading order

1. README.md
2. PROGRESS.md
3. docs/research.md
4. replica/recon.md
5. docs/architecture.md
6. docs/security-model.md
7. docs/android-build-spike.md
8. docs/otp-core.md
9. docs/vault-design.md
10. docs/vault-prototype.md
11. replica/design/tokens.json
12. replica/design/brand-system.md
13. replica/build-log.md
14. docs/handoff.md

At every checkpoint, record completed work, files changed, commands and test results, blockers, commit SHA, and the exact next action.


## 2026-12-31 — CI checkout diagnosis and correction

Inspected workflow run 52930487593 (run 47). The job failed in `actions/checkout` before any Rust/Android steps: `fatal: couldn't find remote ref 742603b38196c5df4434eaa12656fa17ac72873e00564e5dde9f97f38e84c072`. Updated `.github/workflows/android.yml` to explicitly checkout `main`, so validation targets the branch ref rather than the event SHA. This is a diagnostic workaround; if `main` itself cannot be fetched, repository branch/ref configuration must be repaired. No test or APK success is claimed.


## 2026-12-31 — M5.1 encrypted-store test coverage

Added unit tests in `src/store.rs` for encrypted file save/load round-trip, wrong-key rejection, and ciphertext tampering. These tests are authored only; they have not yet executed because the previous Actions run failed in checkout before reaching Rust. `.github/workflows/android.yml` now explicitly checks out `main`; a successful follow-up run is still required before considering validation complete.


## 2026-12-31 — M5.2 Android Keystore bridge contract

Added `docs/android-keystore-bridge.md`. It specifies a Kotlin AndroidKeyStore AES-GCM adapter and narrow JNI boundary to wrap the random vault DEK, versioned envelope/AAD requirements, API 26/36/37 verification, StrongBox optional fallback, fail-closed key-loss behavior, and instrumentation/security tests. This is a design contract only; no Keystore/JNI implementation or device test is claimed. The workflow's explicit `ref: main` fix is present, but no subsequent workflow run is visible yet, so CI remains blocked/unverified.


## 2026-12-31 — M5.3 independent test lane and QA plan

- Updated .github/workflows/android.yml with a dedicated rust-host-tests job (stable Rust + cargo test --lib), independent of Android SDK/NDK and Gradle packaging. Removed the duplicate test invocation from the Android packaging job so host tests have their own result.
- Added replica/test-plan.md with explicit happy-path, edge, negative and security cases for URI parsing, OTP generation, payload codec, encrypted persistence, future Keystore integration and Android compatibility.
- Static repository review confirms Android Gradle project is under android/; no Gradle wrapper files were found at the expected wrapper path. Workflow currently installs Gradle directly.
- Verification: fetched latest GitHub Actions runs for commit a81b3cb05d88b1e43d2a61b18332f13b8a16eb1d60ab696e3702d276cb094385 (push); returned zero runs. No tests were executed by this session and no APK is available.
- Commits: 9bbda84b9964016600e032927fa9669234c64c5d422b6139fb79ed0cdff59ba5 (CI split); a81b3cb05d88b1e43d2a61b18332f13b8a16eb1d60ab696e3702d276cb094385 (QA plan).
- Next: resolve why GitHub Actions is not creating runs for pushes; then execute host tests. After that implement the Android Keystore adapter/JNI bridge and instrument it on API 26/36/37.


## 2026-12-31 — M5.4 CI root-cause diagnosis and SHA-256 checkout fix

- User-provided GitHub notification screenshots showed repeated "Run failed" emails for workflow run #56 (commit 30e4dee). These are GitHub Actions failure notifications, not app crash reports or emails generated by Violet Auth.
- Inspected run 52931964414 and both failed job logs. Both jobs failed in actions/checkout before any Rust/Android setup or compilation. Exact root cause: `fatal: mismatched algorithms: client sha1; server sha256`. The previous workaround setting `ref: main` did not solve the repository object-format mismatch.
- Updated .github/workflows/android.yml to initialize the runner repository explicitly with `git init --object-format=sha256`, then authenticate and fetch `main`. Applied to both host-test and Android build jobs. This avoids actions/checkout's SHA-1 initialized working tree for this SHA-256 repository.
- Verification status: workflow change committed; follow-up run has not yet been inspected. No claim that Rust tests or APK build pass. If checkout succeeds, subsequent build/test errors (if any) will be diagnosed separately.
- CI fix commit: b4e9f3013f9bc95fbda48b5b39f9efed372725431f2c9be11f36ea11baaf2307.


## 2026-12-31 — M5.5 CI follow-up diagnosis and environment fix

- Inspected completed GitHub Actions run #57 (run ID 52932519270), prompted by the user's screenshots.
- Confirmed the custom SHA-256 checkout succeeds in rust-host-tests. The Rust job then reached Cargo compilation and failed in yeslogic-fontconfig-sys because the Ubuntu runner lacked the system Fontconfig development package (`fontconfig.pc`); exit code 101. This is a CI host dependency failure, not a Rust test assertion failure.
- Confirmed Android job still used actions/checkout@v4 and failed with the same `mismatched algorithms: client sha1; server sha256` before all Android setup steps.
- Updated .github/workflows/android.yml: both jobs now use the explicit SHA-256 Git initialization/fetch; Rust host-test job installs `pkg-config` and `libfontconfig1-dev` before Cargo.
- Verification: change committed as b7f022f3d4d89efa94aec6bebcbf68d57f57516a0b1a37b6dc113c544e6ce28a. No workflow run was returned yet for this commit at time of writing. Therefore Rust tests and Android APK build remain unverified.
- Next: inspect the new workflow run. If host build exposes additional missing native dependencies, add only dependencies evidenced by logs. Once CI advances, fix any real compiler/test failures, then complete Android Keystore adapter.


## 2026-12-31 — M5.6 CI diagnosis and compatibility fixes

- Inspected GitHub Actions run #60 (run ID 52933413889) and both job logs.
- SHA-256 checkout now succeeds in both jobs. Fontconfig dependency installation also succeeds.
- Rust host job progressed into compilation and exposed a Slint 1.19 compile-time requirement: feature `compat-1-18` must be enabled. Added that feature to the Slint dependency in Cargo.toml.
- Android job failed inside `android-actions/setup-android@v3` because that older action requested the obsolete Android SDK package `tools`, which Google no longer publishes. Updated the action to `android-actions/setup-android@v4`, whose current default package list excludes the obsolete package.
- Commits: Cargo.toml `899f5c13f53bca6afe597f2f337455c02f82e4b704c2ae1e1e098114d86ec42c`; workflow `6ccd4b609216d45f5f0b76271570b33f510b4ea319b9dbd3e1d42afa9f495b47`.
- No workflow result for the latest workflow commit was visible at checkpoint time. Rust tests, Android native build, APK packaging, and device compatibility are still unverified.
- Next: inspect the new CI run. Resolve actual compiler/build failures based on logs; do not mark APK ready until the artifact exists.


## 2026-12-31 — M5.7 follow-up CI failures diagnosed and corrected

- Inspected workflow run #63 (52934020518), including both job logs.
- SHA-256 checkout now succeeds. The prior Slint compatibility-feature error is gone and compilation reaches the app crate.
- Rust host compilation then fails parsing Slint color tokens such as `#13845e` and `#8eaa9c` as malformed numeric exponents. Replaced all six-digit hex color tokens in `src/lib.rs` with explicit `rgb(r, g, b)` constructors to avoid ambiguous lexer parsing.
- Android setup action v4 succeeds. The SDK package installation then fails because `platforms;android-37` is not present in the runner's SDK package index (`Failed to find package 'platforms;android-37'`). Updated Android compileSdk/targetSdk and CI platform installation to API 36, which is available in the runner.
- Compatibility clarification: minSdk remains 26 (Android 8). API 37 / Android 17 remains a required runtime test target; targetSdk 36 does not prevent installation on Android 17, but API 37 behavior still needs device/emulator verification. We will only raise compile/target SDK after the corresponding platform package is actually available.
- Commits: `899f5c13...` (Slint feature), `6ccd4b6...` (SDK setup v4), `32fe4cea...` (diagnosis); current corrective commits are recorded in Git history.
- No green CI run or APK is claimed yet. Next step is to inspect the next Actions run and fix only errors shown by its logs.


## 2026-12-31 — M5.8 Rust host tests green; Android SDK discovery diagnosed

- Inspected GitHub Actions run #67 (run ID 52934814913), commit 2b925b20372413c37d8abdc60999e96bcea37b1d99666c2c240910e69c7284c6.
- SHA-256 checkout succeeded. The independent `rust-host-tests` job completed successfully, including `cargo test --lib`.
- Android SDK setup and package installation succeeded, as did Rust target setup and cargo-ndk installation. Android native compilation failed in `i-slint-backend-android-activity` build.rs with the exact error `No Android platforms found`; Gradle/APK steps were skipped as a consequence.
- Updated `.github/workflows/android.yml` to verify the installed API 36 `android.jar` and export `ANDROID_HOME`, `ANDROID_SDK_ROOT`, `ANDROID_PLATFORM=36`, and `ANDROID_JAR` before invoking Cargo. This targets Slint's documented build-script environment variables rather than changing the product's Android 8 minimum.
- Fix commit: 18b0cbe25c232621bbbd67d601b5e70c718de9504b3f17611fa9fef591cb36fd. Follow-up workflow has not yet been inspected; Android build remains unverified and no APK is claimed.


## 2026-12-31 — M6.0 first successful Android ARM64 debug APK

- Inspected GitHub Actions run #69 (run ID 52935367888), source commit `f6c8d3bbbce07861318aa18fdb314b199499fca9184e1e3a4b6e59874dc63a30`.
- Overall workflow conclusion: success. Both `rust-host-tests` and `android-arm64` jobs completed successfully.
- Rust host test step `cargo test --lib`: success.
- Android job steps verified successful: SHA-256 checkout, stable Rust setup, Java 17, Android SDK/NDK setup, Android platform 36 environment export, cargo-ndk installation, Rust native library build, Gradle setup, `gradle assembleDebug`, and artifact upload.
- GitHub Actions artifact `violet-auth-debug-arm64` (artifact ID 18317781072) uploaded; ZIP size 7,143,726 bytes. GitHub-reported artifact ZIP SHA-256: `3311ceb61c587f749d09f3e38c2f2e1c22af403e061fc9a54b00dc3a8823a33a`. Download page: https://github.com/theviolet8/violet-auth/actions/runs/52935367888/artifacts/18317781072.
- Added `docs/android-ci-validation.md` with the exact verified toolchain, artifact metadata, and explicit limits. Documentation commit: 7651e54f049524f381046a75df06e716fb1de4b8791b5d611657eb563999416b.
- Important: successful CI packaging is not proof of app launch or runtime compatibility. No physical-device/emulator test has run. This is a debug APK, not a signed release. Android Keystore/JNI and real account-to-vault UI integration remain unimplemented.
- Corrected this progress file's configuration statements: actual Android module uses minSdk 26, compileSdk 36, targetSdk 36. API 37 was not available in the runner's SDK package index at this checkpoint; Android 17 remains a required runtime compatibility target and SDK levels must be revisited when API 37 is available.


## 2026-12-31 — M6.1 CI hygiene after first APK

- Reviewed the full Rust host-test log from run #69: 18 tests passed, 0 failed. This includes RFC 4226/6238 vectors for SHA-1/SHA-256/SHA-512, parser validation, vault AEAD tests, account codec tests, wrong-key rejection, and ciphertext tamper rejection.
- The compiler reported two non-fatal warnings: Slint macro language edition was implicit, and one local file binding used unnecessary `mut`. Updated `src/lib.rs` to declare Slint edition 1.19 and removed the unnecessary mutability in `src/store.rs`.
- Added `cargo fmt --all -- --check` to the independent host CI lane before tests. This formatting gate is committed but has not yet been verified by a subsequent Actions run.
- Commits: Slint edition `837dc265b22fb1daa5c7a4bebffa75f0b077a0a11292c76dd752ba916ed3d8a4`; store warning cleanup `ca0bb044a3ab4861a1c5f3e21db89bccca492161b528cc4d6660f1614bc02271`; formatting gate `eb852634805d497a5ac747a573314f3c785bf1a5d400fc37aff2cdddfb55909e`.
- No new run is yet verified for the formatting-gate commit. Keep run #69 as the known-good build baseline.

## 2026-12-31 — M6.2 Rust formatting gate diagnosis and test visibility

- Re-inspected GitHub Actions run #74 (run ID 52936659249), triggered by formatting-gate commit `eb852634805d497a5ac747a573314f3c785bf1a5d400fc37aff2cdddfb55909e`.
- The Android ARM64 job passed all steps again, including native Rust compilation, Gradle `assembleDebug`, and APK artifact upload.
- The Rust host job failed specifically at `cargo fmt --all -- --check`. The formatter reported style-only diffs in `src/lib.rs`, `src/otp.rs`, `src/otpauth.rs`, `src/store.rs`, and `src/vault.rs`. Because the formatting step failed, `cargo test --lib` was skipped in run #74. This is not evidence of a Rust test failure; the tests did not execute in that run.
- Updated the workflow so the host unit-test step still runs after the formatting check has executed, even if rustfmt reports differences. The formatting gate remains blocking and visible; this change does not pretend the source is formatted.
- Workflow change commit: `30570aff720fc01343cf946a2bdb87d26d302e5b90d1c74bdb6f91ef608a7bf9`.
- Verification: follow-up workflow for this commit has not yet been inspected. No claim that the formatter is clean or that the follow-up unit tests passed.
- Next: use the next run's formatter output and test results to produce a real source formatting patch for the five Rust modules, then require both `cargo fmt --all -- --check` and `cargo test --lib` to pass before advancing app functionality.

## 2026-12-31 — M6.3 CI runs #74–#77 audit and Android support scope clarification

- Audited available GitHub Actions records for runs #74, #75, and #76, including job summaries and full host-test logs.
- Run #74 (ID 52936659249): Android ARM64 job succeeded through Gradle `assembleDebug` and artifact upload. Rust host job failed at `cargo fmt --all -- --check`; unit tests were skipped.
- Run #75 (ID 52936683001): same result as #74. Android ARM64 succeeded; Rust formatting gate failed; host unit tests were skipped.
- Run #76 (ID 52938010020): Android ARM64 job succeeded. Rust formatting gate still failed, but the workflow change successfully allowed `cargo test --lib` to run anyway; full log confirms 18 passed, 0 failed. Overall run therefore remains failed because rustfmt is still red.
- The available connector query returned no workflow run associated with the latest documentation-only commit `93508e2bff673a035e9867a3adc9bd01d2821e0d720d034012a5d385790f52bd`; therefore run #77 could not be independently located/verified in the current GitHub Actions data. Do not infer its status from run #76.
- User clarified the Android requirement: Android 8 (API 26) is the minimum. The product should work normally on later Android versions, but the project does not need to chase the newest Android release/API target or maintain a dedicated Android 17 compatibility campaign. Prior notes treating API 37/Android 17 as a mandatory target are superseded.
- Keep `minSdk=26`. Choose compile/target SDK pragmatically for stable toolchain and Play policy when distribution is planned; do not raise target SDK merely to match newest Android. Validate behavior on representative newer Android versions as practical, prioritizing real functionality and bug-free operation over chasing API numbers.
- No new product feature or Android 17-specific work was started during this audit. Current blocker is still source formatting: the rustfmt diff touches `src/lib.rs`, `src/otp.rs`, `src/otpauth.rs`, `src/store.rs`, and `src/vault.rs`. The next code change must apply rustfmt's output to source and then require both formatting and all host tests to pass.


## 2026-12-31 — M6.4 automated rustfmt correction pipeline

- Inspected the latest failed host-job log (run #78). The failure remained `cargo fmt --all -- --check`; Android ARM64 packaging succeeded and the host test log showed 18 passed, 0 failed.
- The formatter diff affected `src/lib.rs`, `src/otp.rs`, `src/otpauth.rs`, `src/store.rs`, and `src/vault.rs`. Rather than weakening or removing the formatting gate, updated `.github/workflows/android.yml` to run `cargo fmt --all` in a dedicated first job on pushes/manual runs, commit only actual Rust source formatting changes, and pass that exact formatted commit to both independent validation jobs. Pull requests remain check-only and do not receive automated commits.
- Both validation jobs now check out the formatter job's exact commit. The Rust lane runs `cargo fmt --all -- --check` and `cargo test --lib`; Android ARM64 continues its existing build and debug APK packaging.
- Workflow change committed as `532b64c005618a8b90f9845043f74044e63946df47efe48d3fcecfde1bf63787`.
- Verification is pending: this commit has just been pushed. Do not mark formatting, tests, or Android build as green until the new workflow run completes. The formatter job requires repository Actions token permission to write contents; if that permission is unavailable, its logs will identify the blocker.
- Android support scope remains minSdk 26 (Android 8); no Android 17/API 37 targeting work is required.


- Follow-up run #79 confirmed `cargo fmt --all` successfully formatted all five Rust source files (5 files changed, 253 insertions, 67 deletions). The formatter commit push was rejected because a concurrent documentation commit had advanced `main` after the formatter job's checkout. Updated the formatter step to fetch the latest `main`, rebase its formatting commit, and then push. This is a CI race-condition correction; the dependent validation jobs were correctly skipped because the formatting commit was not published. Awaiting the next run to verify the rebase/push and downstream checks.


## 2026-12-31 — M6.5 CI green after Rust formatting correction

- Inspected GitHub Actions run #81 (ID `52940349659`). The formatter job completed successfully. The Rust host job passed `cargo fmt --all -- --check` and `cargo test --lib`; the test log confirms 18 passed, 0 failed. The Android ARM64 job also completed successfully through native Rust compilation, Gradle `assembleDebug`, and debug APK artifact upload.
- Overall workflow run #81 conclusion: success. This resolves the formatting gate failure observed in runs #74–#79. The earlier run #79 formatter commit hit a non-fast-forward race; the updated workflow now fetches and rebases on the latest `main` before pushing. Run #81 verified the corrected pipeline end-to-end.
- This validates formatting, host unit tests, and Android ARM64 debug packaging only. It does not establish physical-device launch, Android 8–newer runtime compatibility, Keystore integration, or production release readiness.
- Android minimum remains API 26 (Android 8); compile/target SDK remain practical CI values and Android 17 is not a special project target.
- Next implementation gate: inspect current Android module/JNI structure and implement the Android Keystore DEK-wrapping bridge with focused tests before connecting vault persistence to the UI.


## 2026-12-31 — M7.1 Android Keystore adapter implementation

- Audited the current Android module and Rust vault. The Android app uses Slint NativeActivity; there was no Kotlin/Java source set, JNI registration layer, or Rust key-provider abstraction. The Rust vault still accepts a caller-owned 32-byte DEK.
- Added `android/app/src/main/java/app/violet/auth/crypto/VaultKeyStore.java`: AndroidKeyStore AES-256 key generation, AES/GCM/NoPadding DEK wrapping with provider-generated 96-bit IV and 128-bit tag, fixed AAD, strict 66-byte versioned envelope validation, missing-key fail-closed behavior, and explicit key deletion.
- Added Android instrumentation test source covering wrap/unwrap, tamper rejection, malformed/unsupported envelopes, missing-key behavior, and invalid DEK length.
- Updated both Groovy and Kotlin DSL app build files with AndroidX instrumentation dependencies and runner configuration because both build-script variants exist in the repository.
- Updated CI to run `assembleDebug assembleAndroidTest` and upload the instrumentation-test APK separately. This compiles the test APK but does not execute it on an emulator/device.
- Rewrote `docs/android-keystore-bridge.md` to accurately describe the Java adapter and the still-missing JNI/Rust integration boundary.
- Android minSdk remains 26; no Internet permission or biometric requirement was added. StrongBox is not required.
- Commits: adapter `f3a580213ddfbc6fb912459b2497f33c13c37aa6b2803c2f1076317712174e0f`; instrumentation tests `d1b13bc2ffa50cd9bf8abfe59467ab6983f6f77bdc9c2b9482473d32cca01474`; Gradle config `fb50097922d9d24c2d74a09fb6599c75fd53c3438ddb59c0c4e0b70968999947` and `fbb2fba2a697645b7a1a21b6389f8867cd8fd9667438e11972654420e919a1b3`; docs `87beed468e66262405c9bd147e706ef7548d47d30f4a666bacb919f9ff77fab7`; workflow `275752ad01bcd25defe8af9b3e1aff69263019909eb2c160b92da4d04eae290f`.
- Validation status: awaiting Actions run for the workflow change. No claim yet that Java compiles, instrumentation tests execute, or Keystore works on Android 8/newer devices.
- Next: inspect the new Actions run and fix compile issues from logs. After CI is green, implement a narrow JNI bridge and Rust key-provider abstraction; only then connect DEK lifecycle to encrypted vault persistence.


## 2026-12-31 — M7.1 CI workflow correction and test refinement

- The first workflow edit for the Android instrumentation artifact contained literal escaped newline characters in the YAML. Actions runs #90 and #91 therefore failed before creating jobs; these were workflow-definition failures, not Java compilation or test failures.
- Corrected the workflow YAML in commit `2532345ce38f951fd9bf766ea8fd69b43f4a8083faabe52ecac0fb1f847fdcf7`. Follow-up Actions run #92 (ID `52955850257`) was observed entering the formatter job; Android build/test compilation is not yet verified.
- Refined the unsupported-version instrumentation case to use a structurally valid envelope header with an unsupported version, rather than failing earlier on an invalid magic value. Test update commit: `c4ce4c8a60d07a7b315cd0c0e1810762aad456220b3f59cee1b5345b3fd6b9fe`.
- Next: inspect the corrected workflow run and the subsequent run for the test refinement; resolve any actual Gradle/Java compile errors before claiming M7.1 CI validation.


## 2026-12-31 — M7.2 Rust/Java JNI provider bridge authored

- Added the platform-neutral `DekKeyProvider` trait and coarse error model in `src/key_provider.rs`, plus host contract tests using a deliberately test-only fake provider. The fake XOR transform is not used for production encryption.
- Added Android-only `AndroidKeyProvider`: captures the JavaVM from the custom NativeActivity initialization callback, attaches Rust threads as needed, and calls the Java Keystore adapter's static create/wrap/unwrap/delete methods. Rust validates the unwrapped key is exactly 32 bytes and zeroizes its temporary vector after copying.
- Added Java bridge entry points in `VaultKeyStore.java`; the bridge clears the Java DEK input array after wrapping and clears the Java unwrapped-DEK return array after Rust conversion.
- Added `VioletAuthActivity` subclass of Android NativeActivity, initializes the JNI bridge after `super.onCreate`, and changed the manifest activity name while preserving the Slint native library metadata.
- Added `jni = 0.21` to Cargo dependencies and exposed `key_provider` from the Rust crate.
- Updated `docs/android-keystore-bridge.md` to document the current JNI boundary, envelope format, zeroization limits and outstanding integration work.
- Commits: Cargo JNI dependency `ae4c5f7d...`; core module declaration `77056cad...`; provider implementation `2942306b...`; Java static bridge `b0f82a0b...`; NativeActivity `c6bf861c...`; manifest activity `95637ff1...`; JNI array clearing `531508ef...`; warning cleanup `2ed7a45c...`; JNI handle correction `ca6891ff...`; security docs `db504056...`.
- CI run #96 failed at the formatter step because the module declaration commit was pushed just before the new module file existed (commit sequencing race); its log explicitly says `src/key_provider.rs` did not exist at that commit. Later commits include the module file. Runs #97–#104 were observed queued/in progress at the time of this update; no Android cross-compile or APK success is claimed yet.
- Current limitations: Rust store save/load still accept a caller-supplied DEK; the wrapped-DEK envelope is not yet persisted with the vault, and no device/emulator instrumentation test has executed. The Android Keystore bridge is implemented as an adapter, not yet the full vault lifecycle.
- Next: inspect the latest CI run's Android cross-compilation and Gradle output; fix any compiler issues; then add the wrapped-DEK persistence/lifecycle layer and device validation. Keep minSdk 26.


## 2026-12-31 — M7.2 audit and M7.3 secure vault lifecycle implementation

- Re-audited the latest M7.2 baseline. GitHub Actions run #105 (commit `aacea3e2...`) completed successfully: formatter, Rust host tests, Android ARM64 native build, Gradle debug APK assembly, and Android instrumentation APK artifact packaging all passed. This is build/host-test evidence only; Android instrumentation tests have not executed on a device or emulator.
- M7.2 code audit found the JNI unwrapped-DEK Java byte array was cleared only after successful JNI byte-array conversion. Changed the bridge to attempt Java-side clearing even when conversion reports an error. JNI/ART transient copies remain outside guaranteed zeroization control.
- Added `src/secure_store.rs` (M7.3 first implementation): a single-file container stores a bounded wrapped-DEK envelope alongside the authenticated encrypted vault payload. Create uses a random 256-bit DEK, Android provider wrapping, and no-clobber hard-link publication; update preserves the existing wrapped DEK and atomically replaces the container; load unwraps the DEK and authenticates/decrypts before decoding accounts.
- Failure behavior: create refuses an existing vault path; malformed containers, absent/invalidated Keystore keys, unwrap failures, wrong keys, and ciphertext corruption fail closed. Load/save do not recreate a missing wrapping key. The existing vault file is not replaced if unwrap or encryption fails. Temporary DEKs and plaintext account payload buffers are explicitly zeroized on the implemented success/error paths.
- Added host tests for create/load/update, duplicate create refusal, missing wrapping key, corrupt container, and wrong wrapping key preserving the original file. The host fake provider is test-only and uses a reversible XOR transform; it is not production cryptography.
- Added the `secure_store` module to the Rust crate. Updated JNI clearing behavior.
- Important audit boundary: the secure lifecycle is currently a Rust module API and is not yet connected to the Slint account UI or invoked by the Android app. Android Keystore runtime behavior and instrumentation tests still require emulator/device execution. No claim of end-to-end production vault protection or release readiness.
- Android minimum remains API 26 (Android 8). No network permission, cloud sync, or biometric dependency added.
- Changes are committed in the M7.3 implementation sequence beginning with `865dea2c...`; CI verification is pending. Next gate: inspect and fix every formatter, host-test, Android cross-build, and Gradle result before expanding functionality; then connect this lifecycle to app account flows and execute instrumentation/device tests.


## 2026-12-31 — M7.3 CI failure diagnosis and corrections

- Inspected failed GitHub Actions runs #107–#112 rather than treating them as generic workflow failures.
- Root cause in #110–#112 Rust host tests and Android ARM64 native compilation: `src/secure_store.rs` used `?` on `vault::seal/open` results, but `SecureStoreError` did not implement `From<VaultError>`. Added an explicit `Vault(VaultError)` variant and conversion. Removed an unnecessary mutable file binding.
- M7.2 JNI audit follow-up: the current source had regressed to clearing the Java plaintext DEK byte array only after successful JNI conversion. Updated `src/key_provider.rs` to attempt Java-side clearing on both success and conversion failure, clearing a pending JNI exception before the cleanup call and clearing any cleanup exception. This remains best-effort; ART/JNI transient copies cannot be guaranteed erased.
- Run #106 passed but predates the secure-store module being wired into the crate; it is not evidence that M7.3 compiled. Runs #107–#109 had formatter sequencing/commit failures. Runs #110–#112 passed formatting but failed both host and Android compilation on the missing `From<VaultError>` conversion. The exact failure has been corrected in subsequent commits.
- New corrective commits: `b16c92e6...` (vault error conversion) and `cdaca2f4...` (JNI plaintext cleanup).
- M7.3 remains **not validated** until a workflow containing both corrections completes with all three jobs green. No Android runtime test has been run. Do not wire this module into account UI or claim end-to-end protection until CI and the subsequent integration/device gates pass.


## 2026-12-31 — M7.3 verification and M7.4 initial app integration

- Rechecked GitHub Actions runs #116 and #117 after the secure-store hardening changes. Both runs completed successfully: formatter, Rust host unit tests, Android ARM64 native compilation, Gradle debug APK assembly, Android instrumentation APK packaging, and artifact upload all passed.
- M7.3 hardening in commits `89fe10b...` and `f93d431...` passed CI. The changes include create-order adjustment, checked file-size conversion, secure-store lifecycle regression tests, ciphertext-tamper rejection, and zeroization of partial account serialization buffers.
- Started M7.4 integration: added `src/app_vault.rs` with a `VaultSession` that opens an existing secure vault or creates an empty vault only when the vault file is absent; imports `otpauth://` entries; rejects duplicate issuer/account labels; persists before success; rolls back in-memory additions on save failure; and creates display-only OTP summaries.
- Android now initializes the app context for the JNI bridge and exposes the app-private `getNoBackupFilesDir()/vault.dat` path. Rust waits briefly for NativeActivity's JavaVM initialization callback before using the bridge.
- Connected Android startup to open/create the secure vault and connected the manual `otpauth://` import control to persist accounts. Existing-but-unreadable vaults show an unavailable state and are not automatically recreated or overwritten.
- This is an initial source integration only. The M7.4 changes have not yet passed CI at the time of this note; formatter, host tests, Android ARM64 build, and Gradle packaging must be inspected before claiming validation.
- Runtime testing on Android 8/API 26 and newer, including Keystore behavior, NativeActivity/JNI startup ordering, process restart, and manual import, remains outstanding. No instrumentation tests have been executed on a device/emulator.


## 2026-12-31 — M7.4 CI diagnosis and corrective follow-up

- Inspected the M7.4 GitHub Actions failures rather than treating them as generic failures. Runs #118–#122 exposed malformed literal newline escapes introduced while editing Rust module/import declarations; these were corrected in subsequent commits. Run #126 also hit a formatter rebase conflict because multiple concurrent commits modified `src/app_vault.rs`; the latest formatter run #127 completed successfully.
- Run #123 host tests executed 27 tests: 26 passed and one new display-summary assertion failed. The test initially expected an RFC TOTP value while using a different Base32 secret, and a subsequent six-digit expectation was also not consistent with that seed. Corrected the test to use the RFC 6238 secret `GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ`, for which the six-digit value at Unix time 59 is `287082`.
- Removed an unnecessary mutable binding in `src/secure_store.rs` after the compiler warning.
- Latest workflow #127 (commit `c60f0acdd9a2...`) has a green formatter job. At the time of this note, its Rust host test and Android ARM64 native build jobs are still running; do not claim M7.4 CI green until both finish successfully.
- M7.4 remains initial integration only. No emulator or physical-device runtime validation has been performed; Keystore access, NativeActivity/JNI class-loader behavior, app restart, and manual URI import still require device testing.


## 2026-12-31 — M7.4 CI green and M7.5 JNI class-loader hardening

- Inspected GitHub Actions run #128 (ID `52962201714`, commit `7a4e7c81148b...`). All three jobs passed: Rust formatting, Rust host unit tests, and Android ARM64 native build plus Gradle debug APK and Android instrumentation APK packaging. This closes the M7.4 CI gate; it still does not prove Android runtime behavior.
- M7.5 audit identified a JNI class-loader hazard: `FindClass` invoked from a Rust thread attached to ART may resolve through the system class loader and fail to find the app's `VaultKeyStore` class.
- Updated `src/key_provider.rs` to resolve `VaultKeyStore` during the Java-originated `nativeInitialize` callback, retain a JNI global class reference, and create local references from that cached class for later static bridge calls. This avoids relying on `FindClass` from attached worker threads.
- M7.5 source commit: `7699b48589906268d7bb682c9b751eb4f8a2d894955f040672e839dbdff9dd47`. Its workflow result has not yet appeared; do not claim the JNI hardening compiles until the associated run completes.
- Next: validate this JNI change in CI; then add one-second TOTP refresh and code-copy/HOTP interaction with focused host tests. Android Keystore/JNI startup still needs emulator/device validation, including Android 8/API 26.


## 2026-12-31 — M7.5 JNI class-loader fix verified; M7.6 OTP refresh and HOTP counter

- Rechecked the JNI class-loader correction after the first attempt exposed Android-only compiler errors. The required `JNIEnv` mutability and local JNI class-reference lifetime were corrected in commit `9c3d39f70530a532e30ac6c488a0f4d6dbc601dc24ea4ba690b2e27a1ceecedc`.
- GitHub Actions run #131 (ID `52963348358`) completed successfully: Rust formatting, host tests, Android ARM64 native build, Gradle debug APK assembly, and Android instrumentation APK packaging all passed. This verifies compilation/packaging, not runtime execution on a device.
- M7.6 added `VaultSession::advance_hotp`: it advances only a uniquely named HOTP account, rejects missing/ambiguous/TOTP accounts, checks counter overflow, persists the updated counter, and rolls back the in-memory counter if persistence fails.
- Added host tests for HOTP counter advancement, persistence across reopening, and invalid account/type requests. GitHub Actions run #132 (ID `52968310787`) passed all three jobs.
- Added one-second refresh of the account summary so TOTP values are recalculated as time advances; HOTP values remain unchanged until explicitly advanced. The first integration passed run #133 (ID `52968316739`), but review caught that the timer was scoped inside the vault-open branch and would be dropped before the UI event loop.
- Moved the repeated timer to the Android entry-point scope so it remains alive for the full UI event loop. Final verification: GitHub Actions run #134 (ID `52968715546`) completed successfully across formatter, Rust host tests, Android ARM64 native build, Gradle debug APK assembly, and Android instrumentation APK packaging.
- Current limitations: the UI does not yet expose HOTP advance or clipboard-copy controls; QR scanning, account search, backup/export/import, biometric unlock, and auto-lock remain outstanding. No Android emulator/physical-device runtime test has been executed. Android 8/API 26 and newer compatibility is still a declared target plus build configuration, not verified device coverage.
- Next milestone: implement per-account UI rows and safe clipboard copy, wire an explicit HOTP advance control to the persisted session method, then add focused UI/logic tests. Keep clipboard data out of logs and clear copied OTP values only where the Android clipboard API permits; do not promise that external clipboard managers cannot retain them.


## 2026-12-31 — M7.8 TOTP expiry countdown

- Added `totp_remaining_seconds(unix_time, period)` in `src/otp.rs`. It rejects a zero period and reports a full period at an exact time-step boundary, then counts down to the next TOTP rotation.
- Added deterministic boundary tests at 0, 1, 29, 30, 59, and 60 seconds, plus the zero-period negative case.
- Updated `VaultSession::display_summary` so TOTP account summaries include an expiry indicator (for example, “expires in 12s”). HOTP summaries do not show a time-based expiry because HOTP is counter-driven.
- The existing Android one-second refresh timer updates the displayed countdown without adding another timer.
- CI evidence before these changes: run #141 (ID `52973127872`) passed formatter, Rust host tests, Android ARM64 native build, Gradle debug APK assembly, and AndroidTest APK packaging. This does not validate the new M7.8 commits; their own workflow run must be inspected.
- No Android emulator or physical-device tests have been performed. QR scanning, editable per-account cards, search, delete, backup/restore, biometric unlock, and auto-lock remain outstanding.
- Next: inspect CI for M7.8, then build a real per-account list/selection UX and add focused tests for account operations before proceeding to QR scanning.


## 2026-12-31 — M7.9 local account management foundation

- Added case-insensitive, local-only account filtering across issuer and account label. The display projection returns only issuer/name, current OTP and TOTP expiry; it never includes secret material. Empty vaults and searches with no matches have distinct states.
- Added safe account removal by exact issuer/account identity. If issuer is omitted, duplicate account labels are rejected as ambiguous rather than deleting an arbitrary entry.
- Removal persists the encrypted vault before reporting success and restores the in-memory account at its original position if persistence fails. Dropping a removed OtpAccount invokes its existing secret zeroization behavior.
- Added host tests for case-insensitive issuer/name search, no-match state, secret non-disclosure, ambiguous deletion, exact issuer deletion, and persistence across reopening.
- Initial implementation commit: 0b3405380139f84fae09106ee58ccd6fb9bde21235e47c5a2e78c9e6871ec0e8. CI for this commit is pending inspection; do not mark M7.9 validated until formatter, host tests and Android build jobs pass.
- UI limitation: the current screen still renders a single multiline summary and does not yet expose search input, per-account cards, or a delete confirmation flow. Those are the next UI integration step; account removal is currently a tested vault-session API, not a user-accessible control.
- M7.8 validation was confirmed separately: run #146 (ID 52974160578, commit 2f26e549...) completed successfully across all three jobs after the newline correction.
- No Android emulator or physical-device runtime testing has been performed. Minimum Android target remains API 26 (Android 8); compatibility still requires real device/emulator coverage.


## 2026-12-31 — M7.10 Android account-management UI integration

- Double-checked the three red workflow runs (#147, #148, #149). All three had the same root cause in the new removal test: `reopened` was immutable while the test called the mutating `remove_account` method. Formatter and Android build jobs passed; the Rust host-test job failed with E0596. This was one underlying source defect repeated across three commits, not three independent Android/build failures.
- Fixed the test binding to `let mut reopened`. Follow-up run #150 (commit 851cdb6a...) passed all three jobs: formatter, Rust host tests, Android ARM64 build/Gradle APK and AndroidTest APK packaging.
- Wired local case-insensitive search into the Android screen and refresh loop. The displayed account list now respects the active search query while TOTP values and expiry continue refreshing.
- Added a two-step delete confirmation UI. The selected account name is passed to the safe unique-name removal API; ambiguous names are rejected rather than deleting an arbitrary account. Successful removal refreshes the encrypted-vault summary and clears the selection field.
- UI integration commit: 7e5cd8d6...; refresh-query cleanup commit: c7efdfdc.... CI for these M7.10 commits must be checked before calling this milestone green.
- Limitation: the account display remains a multiline summary rather than independent visual account cards; issuer selection for duplicate account names and edit-account flow are not yet exposed. No Android emulator or physical-device runtime test has been performed. Minimum supported Android remains API 26.


## 2026-12-31 — M7.11 account-card projection and issuer-aware editing foundation

- Rechecked M7.10 GitHub Actions runs #152 (ID `52979427465`) and #153 (ID `52979447358`): both completed successfully with all three jobs green (Rust formatter, Rust host unit tests, Android ARM64 build + Gradle debug APK + Android instrumentation APK packaging). The formatter auto-commit is now the current `main` head.
- M7.11 adds a secret-free `AccountCard` projection with issuer, account name, current OTP, OTP type, and TOTP expiry/HOTP counter metadata kept as separate fields. Search filters cards locally by issuer or account name, and duplicate account names remain distinct by issuer.
- Added issuer-aware `rename_account`: caller must identify the exact current issuer/name pair; the operation rejects blank new names and duplicate destination issuer/name pairs; OTP algorithm, digits, counter/period, and secret remain unchanged. It persists encrypted state before success and rolls back labels if persistence fails.
- Added host regression tests for duplicate-name card identity, issuer filtering, secret redaction, exact-issuer rename, duplicate destination rejection, and persistence after reopening.
- This milestone is currently API/model foundation only: the Slint screen has not yet been converted to repeated visual cards or wired to issuer-aware selection/edit controls. CI for commit `4d8723e1da831becfc3885e963708859ecd66d2c6686b7e61ac59147cf0588cf` must pass before marking the change verified.
- Android runtime/emulator tests remain unexecuted; packaging the Android instrumentation APK is not the same as running its tests.


## M7.11 current implementation and validation summary

This checkpoint supersedes older milestone status text where it conflicts with the current repository state; historical notes remain as history.

- Current Android build settings: minSdk 26, compileSdk 36, targetSdk 36; arm64-v8a native ABI only.
- Implemented Rust functionality includes HOTP/TOTP (SHA-1/256/512), otpauth parsing, encrypted local store/vault lifecycle prototypes, Android Keystore DEK wrapping through JNI, manual account import, code summaries, TOTP countdown, HOTP advancement, search, deletion, issuer-aware rename API, and secret-free account-card projections.
- Slint UI remains summary-oriented. Repeated account cards and issuer-aware selection/edit UI are not complete.
- Run #154 passed formatter, Rust host tests, and Android ARM64 build/package. Instrumentation tests were packaged but not executed.
- No physical-device/emulator launch or runtime validation is recorded. Android 8–17 compatibility remains a requirement, not a verified result.
- Backup/restore, complete unlock/auto-lock/biometric UX, QR scanning, and independent security review remain outstanding. The project is not production-ready.
