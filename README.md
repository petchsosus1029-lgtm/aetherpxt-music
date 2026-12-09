# AetherPtxh Music Beta

Cross-platform music player — **Tauri v2 + Svelte 5**, Liquid Glass (iOS 26) aesthetic. Local files, Spotify (PKCE), Last.fm. Global media keys, system tray, background playback.

## Status

**Android debug APK**: [v0.1.0-android-debug](https://github.com/petchsosus1029-lgtm/aetherpxt-music/releases/tag/v0.1.0-android-debug) — `app-universal-debug.apk` (865 MB, ARM64 + ARMv7)

## Quick Start

```bash
# Prereqs: Rust 1.75+, Node 20+, Tauri CLI v2
git clone https://github.com/petchsosus1029-lgtm/aetherpxt-music
cd aetherpxt-music

# Frontend
cd src/frontend && npm install

# Desktop dev (2 terminals)
cd ../rust
cargo tauri dev          # Terminal 1
cd ../frontend && npm run dev   # Terminal 2
```

## Android Build (D: drive only)

All toolchains **must** live on `D:\` — no C: writes.

```bash
# One-click (sets every env var)
D:\tools\tauri_android_build.bat

# Output: src/rust/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
```

**Required on D:\**:
- JDK 17 → `D:\tools\jdk17.0.21_1`
- Android SDK → `D:\tools\android-sdk` (Gradle auto-installs)
- NDK 26.1.10909125 → `D:\tools\android-sdk\ndk\26.1.10909125`
- Gradle cache → `D:\tools\gradle`
- Rust → `D:\rustup`, `D:\cargo` (GNU toolchain: `stable-x86_64-pc-windows-gnu`)
- Android targets: `rustup target add aarch64-linux-android armv7-linux-androideabi`

## Config

| File | Purpose |
|------|---------|
| `src/rust/.cargo/config.toml` | NDK clang linkers for 4 Android targets |
| `src/rust/gen/android/app/build.gradle.kts` | `abiFilters = ["arm64-v8a", "armeabi-v7a"]` in `defaultConfig` |
| `src/rust/gen/android/gradle.properties` | `-Djava.net.preferIPv4Stack=true` (fixes Gradle IPv6) |
| `src/rust/Cargo.toml` | `[lib]` + `[[bin]]` feature split (Android vs desktop) |

## Features

- **Sources**: Local (MP3/FLAC/M4A/OGG/WAV/AAC), Spotify PKCE, Last.fm
- **UI**: Liquid Glass — backdrop blur, depth layers, glass tokens in `tokens.css`
- **Playback**: Rodio + CPAL, gapless via rubato, queue/shuffle/repeat
- **Shortcuts**: Media keys + customizable (`Space`, `Ctrl+Arrow`, etc.)
- **Tray**: Minimize to tray, background playback
- **Database**: Sled (embedded), library indexing, playlists
- **Scrobble**: Last.fm now-playing + scrobble history

## Tech Stack

| Layer | Tech |
|-------|------|
| Frontend | Svelte 5, Vite, TypeScript |
| Backend | Tauri v2, Rust 2021 |
| Audio | Rodio (CPAL) |
| Database | Sled |
| Async | Tokio |
| Auth | Spotify PKCE, Last.fm API |

## License

MIT — see [LICENSE](LICENSE)