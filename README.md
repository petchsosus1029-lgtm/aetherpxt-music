# aetherpxt-music

A cross-platform music player built with **Tauri v2** and **Svelte 5**, featuring a Liquid Glass (iOS 26) aesthetic. Supports Spotify (PKCE auth), Last.fm, and local file playback with global media key shortcuts.

## ✨ Features

- **Multi-source playback**: Local files, Spotify (OAuth PKCE), Last.fm
- **Liquid Glass UI**: iOS 26-inspired glass morphism with backdrop blur, depth layering
- **Global shortcuts**: Media key support via `tauri-plugin-global-shortcut`
- **System tray**: Minimize to tray, background playback
- **Cross-platform**: Windows, macOS, Linux (Tauri v2)
- **Svelte 5 runes**: Reactive state with `$state`, `$derived`, `$effect`
- **Embedded database**: Sled for local library indexing

## 🏗 Architecture

```
aetherpxt-music/
├── src/
│   ├── shared/
│   │   └── types.ts          # Single source of truth for all types
│   ├── rust/                 # Tauri v2 backend (Rust)
│   │   ├── Cargo.toml
│   │   ├── tauri.conf.json
│   │   ├── build.rs
│   │   └── src/
│   │       ├── main.rs       # App entry, window/tray setup, global shortcuts
│   │       ├── state.rs      # AppState: AudioEngine, SourceManager, LibraryManager, SettingsManager, Database, AuthManager
│   │       ├── settings.rs   # Settings persistence (Sled)
│   │       ├── sources.rs    # Spotify/Last.fm/Local source implementations
│   │       ├── audio.rs      # Rodio-based audio engine
│   │       ├── library.rs    # Library scanning & indexing
│   │       ├── auth.rs       # Spotify PKCE, Last.fm auth
│   │       ├── scrobble.rs   # Last.fm scrobbling
│   │       └── commands.rs   # 60+ Tauri invoke handlers
│   └── frontend/             # Svelte 5 + Vite frontend
│       ├── package.json
│       ├── vite.config.ts
│       ├── index.html
│       └── src/
│           ├── main.ts
│           ├── App.svelte
│           ├── lib/
│           │   ├── components/
│           │   │   ├── Sidebar.svelte
│           │   │   ├── PlayerControls.svelte
│           │   │   ├── LibraryView.svelte
│           │   │   ├── SearchView.svelte
│           │   │   ├── PlaylistView.svelte
│           │   │   ├── SettingsView.svelte
│           │   │   └── NowPlayingView.svelte
│           │   └── styles/
│           │       ├── tokens.css      # Liquid Glass design tokens (CSS variables)
│           │       └── global.css      # Global glass utility classes
```

## 🚀 Getting Started

### Prerequisites

- **Rust** 1.75+ (`rustup`)
- **Node.js** 20+ (`nvm` recommended)
- **Tauri CLI** v2: `cargo install tauri-cli`
- **Windows**: Visual Studio Build Tools / WebView2 Runtime
- **Linux**: `webkit2gtk`, `libayatana-appindicator`, `librsvg`
- **macOS**: Xcode Command Line Tools

### Android Prerequisites (D: drive only — no C: writes)

- **JDK 17** → `D:\tools\jdk17.0.21_1`
- **Android SDK** → `D:\tools\android-sdk` (auto-installed by Gradle)
- **NDK 26.1.10909125** → `D:\tools\android-sdk\ndk\26.1.10909125`
- **Gradle** → `D:\tools\gradle` (user home cache)
- **Rust toolchains** → `D:\rustup` (rustup), `D:\cargo` (cargo)
- **GNU toolchain** (for host linking): `rustup toolchain install stable-x86_64-pc-windows-gnu`
- **Android targets**: `rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`

> **Hard constraint**: All toolchains, SDKs, NDK, JDK, caches, and programs MUST live on D: drive. No C: writes allowed.

### Installation

```bash
# Clone to D:\Project Claude (drive D only!)
cd D:\Project Claude
git clone <your-repo> aetherpxt-music
cd aetherpxt-music

# Install frontend dependencies
cd src/frontend
npm install

# Build Rust backend (first run downloads deps)
cd ../rust
cargo build
```

### Development

```bash
# Terminal 1: Frontend dev server (Vite)
cd src/frontend
npm run dev

# Terminal 2: Tauri dev (hot reload)
cd src/rust
cargo tauri dev
```

### Build for Production

```bash
cd src/rust
cargo tauri build
# Output: src/rust/target/release/bundle/
```

### Build for Android (Debug APK)

Run the provided D:-only build script — it sets every env var so nothing leaks to C::

```bash
# From project root
D:\tools\tauri_android_build.bat

# Or manually (what the .bat does):
set "JAVA_HOME=D:\tools\jdk17.0.21_1"
set "ANDROID_HOME=D:\tools\android-sdk"
set "ANDROID_NDK_HOME=D:\tools\android-sdk\ndk\26.1.10909125"
set "NDK_HOME=%ANDROID_NDK_HOME%"
set "GRADLE_USER_HOME=D:\tools\gradle"
set "NPM_CONFIG_CACHE=D:\tools\npm-cache"
set "RUSTUP_HOME=D:\rustup"
set "CARGO_HOME=D:\cargo"
set "RUSTUP_TOOLCHAIN=stable-x86_64-pc-windows-gnu"
set "PATH=%JAVA_HOME%\bin;%PATH%"
cd /d D:\projects\aetherpxt-music\src\rust
cargo tauri android build --debug
```

**Output**: `src/rust/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk` (~865 MB, ARM64 + ARMv7 only — x86 ABIs excluded via `abiFilters`)

#### Key Android Build Config

- **`src/rust/.cargo/config.toml`** — NDK clang linkers for all 4 Android targets (cross-compile link)
- **`src/rust/gen/android/app/build.gradle.kts`** — `abiFilters = ["arm64-v8a", "armeabi-v7a"]` inside `defaultConfig` (AGP 9.x requirement)
- **`src/rust/gen/android/gradle.properties`** — `-Djava.net.preferIPv4Stack=true` fixes Gradle IPv6/network failures
- **`src/rust/Cargo.toml`** — `[lib]` with `required-features = ["target_os_android"]` + `[[bin]]` with `required-features = ["target_os_desktop"]` splits lib vs binary per target

## 🔐 Configuration

### Spotify (PKCE)

1. Create app at [Spotify Developer Dashboard](https://developer.spotify.com/dashboard)
2. Set Redirect URI: `aetherpxt://callback`
3. Add `Client ID` to settings

### Last.fm

1. Get API key at [Last.fm API](https://www.last.fm/api/account/create)
2. Add `API Key` and `Shared Secret` to settings

### Local Files

- Add folders in Settings → Library
- Supported formats: MP3, FLAC, M4A, OGG, WAV, AAC

## ⌨️ Global Shortcuts (Default)

| Action | Shortcut |
|--------|----------|
| Play/Pause | `MediaPlayPause` / `Space` |
| Next Track | `MediaNextTrack` / `Ctrl+Right` |
| Previous Track | `MediaPreviousTrack` / `Ctrl+Left` |
| Volume Up | `MediaVolumeUp` / `Ctrl+Up` |
| Volume Down | `MediaVolumeDown` / `Ctrl+Down` |
| Toggle Shuffle | `Ctrl+S` |
| Toggle Repeat | `Ctrl+R` |

*Customizable in Settings → Shortcuts*

## 🎨 Liquid Glass Design System

CSS variables in `src/frontend/src/lib/styles/tokens.css`:

```css
:root {
  /* Base */
  --glass-bg-base: #0a0a0c;
  --glass-bg-glass: rgba(255, 255, 255, 0.08);
  --glass-bg-glass-strong: rgba(255, 255, 255, 0.12);
  --glass-border: rgba(255, 255, 255, 0.1);

  /* Text */
  --glass-text-primary: #ffffff;
  --glass-text-secondary: rgba(255, 255, 255, 0.7);
  --glass-text-tertiary: rgba(255, 255, 255, 0.4);

  /* Accent */
  --glass-accent: #00d4aa;
  --glass-accent-hover: #00e8bb;
  --glass-accent-glow: rgba(0, 212, 170, 0.4);

  /* Blur */
  --glass-blur: blur(20px);
  --glass-blur-strong: blur(40px);

  /* Shadows */
  --glass-shadow-sm: 0 1px 2px rgba(0, 0, 0, 0.3);
  --glass-shadow-md: 0 4px 12px rgba(0, 0, 0, 0.4);
  --glass-shadow-lg: 0 8px 24px rgba(0, 0, 0, 0.5);
  --glass-shadow-xl: 0 16px 48px rgba(0, 0, 0, 0.6);

  /* Radii */
  --glass-radius-sm: 8px;
  --glass-radius-md: 12px;
  --glass-radius-lg: 16px;
  --glass-radius-xl: 24px;
  --glass-radius-full: 9999px;

  /* Transitions */
  --glass-duration-fast: 120ms;
  --glass-duration-base: 200ms;
  --glass-duration-slow: 350ms;
  --glass-ease-out: cubic-bezier(0.25, 0.46, 0.45, 0.94);
  --glass-ease-spring: cubic-bezier(0.34, 1.56, 0.64, 1);
}
```

Utility classes in `global.css`:
- `.glass-pane` — Base glass panel
- `.glass-pane-subtle` — Subtle glass panel
- `.glass-pane-strong` — Strong glass panel
- `.glass-btn`, `.glass-btn-primary`, `.glass-btn-ghost` — Buttons
- `.glass-input` — Input fields
- `.glass-slider` — Range sliders
- `.glass-toggle` — Toggle switches

## 📦 Tech Stack

| Layer | Technology |
|-------|------------|
| **Frontend** | Svelte 5, Vite, TypeScript |
| **Backend** | Tauri v2, Rust 2021 |
| **Audio** | Rodio (CPAL backend) |
| **Database** | Sled (embedded) |
| **Async** | Tokio |
| **Auth** | Spotify PKCE, Last.fm API |
| **Shortcuts** | tauri-plugin-global-shortcut |
| **Tray** | tauri-plugin-tray-icon (built-in feature) |

## 🛠 Project Structure Details

### Shared Types (`src/shared/types.ts`)

Single source of truth for:
- `Track`, `Album`, `Artist`, `Playlist`
- `PlaybackState`, `EqualizerState`
- `SourceId` ('local' | 'spotify' | 'lastfm')
- `Quality` ('low' | 'medium' | 'high' | 'lossless')
- `AppSettings`

### Backend Commands (`src/rust/src/commands.rs`)

60+ invoke handlers across 7 modules:

**Audio**: `play`, `pause`, `stop`, `seek`, `set_volume`, `set_shuffle`, `set_repeat`, `get_playback_state`, `get_queue`, `add_to_queue`, `remove_from_queue`, `reorder_queue`, `next_track`, `previous_track`

**Source**: `get_sources`, `get_source_status`, `connect_source`, `disconnect_source`, `browse_source`, `search_source`

**Auth**: `start_spotify_auth`, `complete_spotify_auth`, `get_spotify_auth_status`, `start_lastfm_auth`, `complete_lastfm_auth`, `get_lastfm_auth_status`, `logout_source`

**Library**: `scan_library`, `get_library_tracks`, `get_library_albums`, `get_library_artists`, `get_library_stats`, `add_library_folder`, `remove_library_folder`, `get_library_folders`

**Settings**: `get_settings`, `update_settings`, `reset_settings`, `get_cache_size`, `clear_cache`

**Playlist**: `get_playlists`, `create_playlist`, `update_playlist`, `delete_playlist`, `get_playlist_tracks`, `add_tracks_to_playlist`, `remove_tracks_from_playlist`, `reorder_playlist_tracks`

**Scrobble**: `scrobble_track`, `update_now_playing`, `get_scrobble_history`, `enable_scrobbling`, `disable_scrobbling`

**Utility**: `open_external_url`, `show_in_folder`, `select_folder`, `get_app_version`, `check_for_updates`

## 🧪 Testing

```bash
# Frontend tests
cd src/frontend
npm run test

# Backend tests
cd src/rust
cargo test

# E2E (requires built app)
cd src/rust
cargo tauri build
# Run built binary
```

## 📄 License

MIT License — see [LICENSE](LICENSE) for details.

## 🤝 Contributing

1. Fork the repository
2. Create feature branch (`git checkout -b feature/amazing-feature`)
3. Commit changes (`git commit -m 'feat: add amazing feature'`)
4. Push to branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 🙏 Acknowledgments

- [Tauri](https://tauri.app/) — Cross-platform desktop framework
- [Svelte](https://svelte.dev/) — Reactive UI framework
- [Rodio](https://github.com/RustAudio/rodio) — Audio playback
- [Sled](https://github.com/spacejam/sled) — Embedded database
- Liquid Glass design inspired by iOS 26
