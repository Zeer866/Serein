# Android port

## Product decision

The Android edition targets a touch-first phone interface while reusing Serein's Rust application logic, Discord protocol crates, persistence model and egui UI wherever the platform permits. The goal is feature parity with the desktop client, not a WebView wrapper or a second Discord implementation.

This document is the implementation checklist and evidence ledger. A feature is not complete merely because its Rust code compiles: it must be usable on a physical Android device and pass the relevant tests.

## Current status

**Android foundation is partially separated; there is still no Android application or APK.** The workspace-level `eframe` dependency now enables only portable renderer/font features, while `apps/desktop` opts into its desktop integrations explicitly. This avoids forcing desktop-only eframe features onto a future Android package. `.github/workflows/android.yml` provisions Java, Android SDK/NDK and the pinned Rust Android target, then cross-checks `client-core`, Discord API/gateway, UI and `platform` for arm64-v8a. This is a portability gate only: it does not create an Android entry point, prove runtime compatibility or produce an APK. The existing release workflow and published platform-support statement target Windows, macOS and Linux. The current app package is `apps/desktop`; it is not an Android package.

The workspace currently has desktop-specific assumptions that must be separated before an Android target can build:

- `apps/desktop/Cargo.toml` still unconditionally depends on desktop audio, clipboard, windowing, credential, file-dialog and system-font integrations. The eframe renderer feature split is complete, but the app dependency graph itself is not yet portable.
- `crates/platform/Cargo.toml` includes desktop integrations such as global hotkeys, OS keyrings, native file dialogs and platform notification/window facilities. Linux, macOS and Windows implementations are selected with target cfgs, but Android has no equivalent implementation yet.
- `crates/platform/src/lib.rs` exposes desktop-oriented login, credential, process, tray and window APIs. Android needs explicit implementations or capability-gated alternatives rather than falling through to an unrelated desktop cfg branch.
- The login handoff currently relies on native desktop webview implementations. Android needs a secure browser/custom-tab handoff with strict redirect/origin validation; it must not scrape credentials or weaken the existing handoff boundary.
- Voice and video rely on native audio devices, codecs, capture, permissions and lifecycle behavior. Android audio focus, runtime permissions, foreground-service policy, camera capture and screen capture require dedicated implementations and device testing.

## Architecture direction

1. Keep `model`, `client-core`, `discord-protocol`, `discord-api` and `discord-gateway` platform-neutral.
2. Keep the egui UI and adapt navigation, density, hit targets, keyboard behavior, safe areas, rotation and multi-window assumptions for touch.
3. Introduce an Android application entry point and Android-specific platform adapter. Do not make the desktop binary pretend to be Android.
4. Make platform capabilities explicit (secure credential storage, login handoff, notifications, clipboard, file picking, audio input/output, camera and screen capture). Unsupported capabilities must be reported honestly and hidden/disabled in the UI.
5. Build arm64-v8a first; add other Android ABIs only after dependency and native-library support is verified.
6. Keep secrets in Android Keystore-backed storage and preserve account isolation, logout sanitization and bounded local caches.

## Delivery phases and acceptance criteria

### A. Android build foundation
- [ ] Add a dedicated Android app/package and manifest; leave desktop packaging unchanged.
- [x] Split portable eframe renderer/font features from desktop-only eframe integrations.
- [x] Add a GitHub Actions ARM64 foundation job that installs Android SDK/NDK and the Rust Android target on a hosted runner.
- [ ] Pin and document the final Android app build toolchain and packaging tooling.
- [ ] Resolve target-specific dependencies and native libraries for arm64-v8a.
- [x] Extend the ARM64 Rust portability check to include the `platform` crate (the result must still be verified after the latest workflow change).
- [ ] Produce a debug APK from CI and install/launch it on an emulator and physical device.
- [ ] Add reproducible build instructions and artifact retention.

### B. Touch-first core client
- [ ] Responsive mobile navigation for servers, channels, DMs and settings.
- [ ] Touch-sized controls, long-press/context actions, gesture-safe scrolling and IME-aware message composer.
- [ ] Login handoff, account switching, secure token persistence and logout.
- [ ] Gateway connection, reconnect/resume, channel history, send/edit/delete/react, threads, search and typing.
- [ ] Attachments, image/GIF/emoji/sticker pickers, downloads and uploads through Android document/photo pickers.
- [ ] Android notifications with channel controls and tap-through navigation.
- [ ] SQLite cache, offline/error states, lifecycle-safe backgrounding and process recreation.

### C. Feature parity
- [ ] Server administration, roles, moderation, invites, profiles, forums, polls and other desktop feature surfaces.
- [ ] Extensions and themes with the existing permission review and sandbox constraints.
- [ ] Deep links, share intents, clipboard and Android system integrations.
- [ ] Audio playback, voice messages, voice calls, push-to-talk alternatives and audio focus.
- [ ] Camera/video calls and screen sharing, subject to Android APIs, runtime permissions and foreground-service rules.
- [ ] Accessibility, localization, large text, dark/light themes and rotation/tablet layouts.

### D. Verification and release
- [ ] Unit/integration tests for Android-specific adapters and existing platform-neutral behavior.
- [ ] CI builds and signs a release APK/AAB using repository-managed secrets; never commit signing keys.
- [ ] Physical-device matrix covering supported Android versions, arm64 devices, permissions, background/foreground transitions, audio routes and notifications.
- [ ] Verify every item in the feature matrix; label any platform limitation rather than claiming full parity.
- [ ] Publish checksums, versioning and installation/release notes.

## Definition of done

Android is complete only when the release artifact installs and launches on the declared Android support matrix, all desktop feature-matrix entries are either verified on Android or explicitly documented as unavailable with an agreed alternative, security boundaries remain intact, and the end-to-end checks pass. A successful Cargo cross-compile alone is not acceptance evidence.

## Platform and policy notes

Serein is an unofficial third-party Discord client. The upstream README warns that using a normal Discord user account through unofficial clients may violate Discord's Terms of Service and risks account termination. Android work must not add credential extraction, CAPTCHA/challenge bypass, or other authentication circumvention. Review the upstream authentication and compatibility documentation before enabling live account use.

## Android application package (bring-up)

The repository now includes `apps/android`, a separate Rust `cdylib` using
Android `NativeActivity` through `android-activity` and eframe's Android
backend. It is registered in the Cargo workspace and has cargo-apk metadata for
an ARM64 APK, including network permissions.

The package currently launches a diagnostic bring-up screen. It deliberately
does not claim to be a usable Discord client: authentication, session persistence,
the desktop command/event adapter replacement, touch-first navigation, Android
credential storage, notifications, uploads, media permissions and voice routing
are still outstanding.

The Android workflow now attempts to package and upload an ARM64 APK after its
portable-crate cross-check. A successful artifact is not proof of Discord account
interoperability or feature parity; both require device-level validation.
