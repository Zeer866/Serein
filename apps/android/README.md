# Serein for Android

This package is the Android-native entry point for the Serein Rust client.

## Build

Install the Android SDK/NDK, Rust target and cargo-apk, then run:

    rustup target add aarch64-linux-android
    cargo install cargo-apk
    cargo apk build -p serein-android --release

The APK is produced by cargo-apk under target/release/apk/.

## Current status

The Android NativeActivity entry point and eframe/wgpu runtime are in place. The package
links Serein's shared UI, client-core, Discord API and Gateway crates. The current screen
is a runtime bring-up screen, not a completed Discord client. Authentication, account
state wiring, mobile navigation, Android credential storage, notifications, media
permissions and voice integration remain to be implemented and tested on a device.
