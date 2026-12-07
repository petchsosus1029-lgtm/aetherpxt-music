# Liquid Glass Music Player — Design Doc

**Date:** 2026-12-07  
**Status:** Approved  
**Size:** Medium project (~3-4 weeks solo)

---

## Intent & Why

A beautiful, native-feeling music player for desktop (Windows/macOS/Linux) with mobile (Android/iOS) on the roadmap. Liquid Glass aesthetic (iOS 26 style) — refractive frosted glass, dynamic highlights, depth layering. Multi-source: Spotify + Last.fm + local files. Single codebase, builds to `.exe` and `.apk`.

---

## Goals

- **Visual:** Liquid Glass UI — `backdrop-filter` base + WebGL refractive shaders (opt-in, gated by device capability)
- **Sources:** Spotify (Web API, PKCE, premium playback), Last.fm (scrobbling, metadata, recommendations), Local files (folder watch, metadata extraction)
- **Player:** Gapless, crossfade, EQ, queue, lyrics, mini-player, global hotkeys, media session integration, system tray
- **Desktop-first:** Native window, native menus, keyboard shortcuts, background playback
- **Mobile later:** Tauri v2 mobile beta — responsive layouts, touch targets, background audio via plugin
- **Build artifacts:** `.exe` (Windows), `.apk` (Android), `.app`/`.dmg` (macOS), `AppImage`/`.deb` (Linux)

---

## Non-Goals (v1)

- YouTube Music, Tidal, Apple Music, Deezer
- Playlist sync across devices / cloud library
- Social features (friend activity, sharing)
- Podcasts / audiobooks
- Custom audio engine (rodio/cpal is sufficient)
- Offline sync / caching (streaming only)

---

## Anti-Goals

- Electron (bundle size, RAM)
- Per-platform native SDKs (maintenance burden)
- Web-only — must build to native binaries
- Compromising desktop UX for mobile parity (mobile adapts later)

---

## Constraints

- **Tauri v2 mobile is beta** — APK may have rough edges (background audio, plugin gaps). Acceptable for v1; file issues upstream.
- **Spotify Web API requires Premium** for playback. Free tier = search/browse only, 30s previews.
- **Last.fm API key required** — user provides own or we ship a default (rate-limited).
- **WebGL shaders optional** — fallback to CSS-only glass on low-end / `prefers-reduced-motion`.
- **Windows WebView2** — must be present (Win10+ has it; Win7 needs installer).

---

## Approaches Considered

| Approach | Desktop | Mobile | Liquid Glass | Streaming | Dev Speed | Verdict |
|----------|---------|--------|--------------|-----------|-----------|---------|
| **Tauri v2 + Svelte 5** | ✅ Mature | ⚠️ Beta | CSS + WebGL | Web APIs | Fastest | **Chosen** |
| Flutter + Shaders | ✅ Native | ✅ Native | Custom shaders | Platform channels | Medium | Mobile-first choice |
| KMP / Compose | ✅ JVM | ✅ Native | Compose shaders | Native SDKs | Slowest | Overkill |
| Electron + Capacitor | ✅ | ✅ | CSS | Web APIs | Fast | Bundle size, RAM |

**Why Tauri v2 + Svelte 5:**
- Desktop is production-ready *today*; mobile beta improving fast
- Single web codebase, hot reload, familiar debugging
- Liquid Glass = CSS `backdrop-filter` + optional WebGL — full control
- Streaming = Web APIs (Spotify, Last.fm) — no native SDK headaches
- Rust backend handles audio (`rodio`), platform integration, secure storage

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Tauri App (Rust)                        │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Audio Engine │  │  Auth Store  │  │  Platform APIs   │  │
│  │  (rodio/cpal)│  │  (encrypted) │  │  (media session, │  │
│  │  + gapless   │  │  + PKCE      │  │   notifications) │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
└─────────────────────────────────────────────────────────────┘
                              ▲
              Tauri IPC (commands/events)
                              ▼
┌─────────────────────────────────────────────────────────────┐
│                    Svelte 5 Frontend                         │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────┐  │
│  │ Source Adapters│  │  UI State    │  │  Liquid Glass    │  │
│  │  (Strategy    │  │  (Signals/   │  │  Components      │  │
│  │   Pattern)    │  │   Runes)     │  │  (Shaders + CSS) │  │
│  └──────────────┘  └──────────────┘  └──────────────────┘  │
│         ▲                ▲                    ▲              │
│         │                │                    │              │
│  ┌──────┴──────┐  ┌─────┴─────┐        ┌─────┴─────┐       │
│  │ Spotify     │  │ Last.fm   │        │ Local     │       │
│  │ Web API     │  │ API       │        │ Files     │       │
│  │ (PKCE)      │  │ (scrobble)│        │ (folder   │       │
│  └─────────────┘  └───────────┘        │  watch)   │       │
│                                         └───────────┘       │
└─────────────────────────────────────────────────────────────┘
```

### Source Adapter Interface

```ts
interface MusicSource {
  id: 'spotify' | 'lastfm' | 'local';
  name: string;
  auth: AuthFlow;                    // PKCE, API key, none
  search(query: string): Promise<Track[]>;
  getStreamUrl(track: Track): Promise<string>;   // direct playable URL
  getMetadata(track: Track): Promise<Metadata>;  // lyrics, album art, etc.
  supportsQuality(): Quality[];                  // 128k, 320k, lossless
}
```

**Spotify:** Web API, PKCE auth, premium required for full playback, 30s previews for free
**Last.fm:** API key auth, scrobbling, metadata enrichment, similar artists, no playback
**Local:** Folder watch (notify-debouncer), metadata via `lofty`/`symphonia`, direct file playback

---

## Liquid Glass Implementation

| Layer | Technique | Fallback |
|-------|-----------|----------|
| **Base glass** | `backdrop-filter: saturate(180%) blur(24px)` + `background: rgba(255,255,255,0.06)` | Solid color with border |
| **Refractive distortion** | WebGL fragment shader sampling backdrop with normal-map displacement | CSS-only (no distortion) |
| **Specular highlights** | Animated radial gradients tracking pointer | Static highlight |
| **Depth layering** | Multiple panes at increasing blur/opacity (Sidebar < Main < Now-Playing < Mini-player) | Flat hierarchy |
| **Material tokens** | CSS custom properties: `--glass-blur`, `--glass-opacity`, `--glass-tint` | Hardcoded values |

**Gating:** `prefers-reduced-motion`, `navigator.deviceMemory < 4`, `navigator.hardwareConcurrency < 4` → disable WebGL shaders

---

## Tech Stack

| Layer | Choice | Version |
|-------|--------|---------|
| **Frontend** | Svelte 5 + TypeScript + Vite | Latest |
| **Backend** | Tauri v2 (Rust) | Latest |
| **Audio** | `rodio` + `cpal` (gapless, EQ, crossfade) | Latest |
| **State** | Svelte 5 runes (`$state`, `$derived`, `$effect`) | Built-in |
| **Styling** | CSS + CSS Modules + `@property` for animations | Native |
| **Shaders** | Raw WebGL (no Three.js — bundle size) | Custom |
| **Local DB** | `sled` or `sqlx` + SQLite (library, playlists, cache) | Latest |
| **Crypto** | `ring` + `zeroize` (token storage) | Latest |
| **FS Watch** | `notify-debouncer-mini` | Latest |
| **Metadata** | `lofty` (tags), `symphonia` (decoding) | Latest |

---

## Project Structure

```
liquid-glass-player/
├── src/
│   ├── frontend/                 # Svelte 5 app
│   │   ├── lib/
│   │   │   ├── components/       # UI components (glass, player, lists)
│   │   │   ├── stores/           # Svelte runes state
│   │   │   ├── sources/          # Adapter implementations
│   │   │   │   ├── spotify.ts
│   │   │   │   ├── lastfm.ts
│   │   │   │   └── local.ts
│   │   │   ├── shaders/          # WebGL shaders (liquid-glass.frag, .vert)
│   │   │   ├── styles/           # CSS tokens, global styles
│   │   │   └── utils/
│   │   ├── routes/               # File-based routing (if needed)
│   │   ├── App.svelte
│   │   └── main.ts
│   ├── rust/                     # Tauri backend
│   │   ├── src/
│   │   │   ├── audio.rs          # rodio engine, EQ, crossfade
│   │   │   ├── auth.rs           # PKCE, token storage, refresh
│   │   │   ├── platform.rs       # Media session, tray, hotkeys
│   │   │   ├── database.rs       # sled/SQLite, migrations
│   │   │   ├── scanner.rs        # Local file scanning, metadata
│   │   │   └── commands.rs       # Tauri invoke handlers
│   │   ├── Cargo.toml
│   │   └── tauri.conf.json
│   └── shared/                   # Shared types (Track, Metadata, etc.)
├── docs/
├── .github/workflows/            # CI: build .exe, .apk, .app, .deb
├── package.json
└── README.md
```

---

## Key Flows

### 1. First Launch → Spotify Auth
```
User clicks "Connect Spotify"
  → Tauri opens system browser to Spotify PKCE auth URL
  → User grants permission
  → Spotify redirects to `liquidglass://callback?code=...`
  → Tauri deep-link handler catches it
  → Rust exchanges code for access+refresh tokens
  → Tokens encrypted + stored (ring + zeroize)
  → Frontend notified → UI updates to "Connected"
```

### 2. Search Across Sources
```
User types in global search
  → Frontend debounces (300ms)
  → Parallel: Spotify.search() + Last.fm.search() + Local.search()
  → Results merged, deduped by (artist, title, album)
  → Rendered in unified results list with source badges
```

### 3. Playback
```
User clicks track
  → Frontend: source.getStreamUrl(track) → direct URL
  → Frontend: invoke Tauri `play(url, trackMetadata)`
  → Rust: rodio loads source, applies EQ/crossfade, starts output
  → Rust: emits `position` events → Frontend updates progress
  → Rust: on track end → `next` event → Frontend advances queue
  → Last.fm: scrobble at 50% or track end
```

---

## Build Targets

| Target | Command | Output |
|--------|---------|--------|
| Windows | `tauri build --target x86_64-pc-windows-msvc` | `.exe` (NSIS installer) + portable `.exe` |
| macOS | `tauri build --target x86_64-apple-darwin` / `aarch64` | `.app` + `.dmg` |
| Linux | `tauri build --target x86_64-unknown-linux-gnu` | `AppImage` + `.deb` + `.rpm` |
| Android | `tauri android build` (beta) | `.apk` (debug/release) |
| iOS | `tauri ios build` (beta) | `.ipa` (requires Apple Dev) |

**CI:** GitHub Actions matrix — builds all desktop targets on push; Android on tag.

---

## Risks & Mitigations

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Tauri mobile beta breaks APK build | Medium | High | Pin Tauri version; test mobile monthly; fallback: Capacitor wrapper for v1 mobile |
| Spotify Web API changes / rate limits | Low | Medium | Cache aggressively; exponential backoff; user-facing error UI |
| WebGL shaders fail on integrated graphics | Medium | Low | Graceful CSS-only fallback; detect via benchmark on first run |
| Local file scanning slow on large libraries | Medium | Medium | Incremental scan (notify-debouncer); background thread; progress UI |
| PKCE tokens expire, refresh fails | Low | High | Auto-refresh on 401; clear UX for re-auth; store refresh token encrypted |

---

## Milestones

| Week | Deliverable |
|------|-------------|
| 1 | Scaffold Tauri + Svelte; Liquid Glass CSS tokens + base components; Rust audio engine (play/pause/seek) |
| 2 | Spotify PKCE auth + search; Last.fm search + scrobble; Local file scanner + metadata |
| 3 | Unified search + results; Now-playing screen (glass); Queue, mini-player, global hotkeys |
| 4 | EQ, crossfade, lyrics (Last.fm + local); System tray, media session, notifications |
| 5 | Polish: animations, reduced-motion, settings, themes; Build `.exe` + `.apk`; CI/CD |
| 6 | Beta testing; bug fixes; v1.0 release |

---

## Approval

- [x] Approach: Tauri v2 + Svelte 5
- [x] Sources: Spotify + Last.fm + Local (no YouTube Music)
- [x] Liquid Glass: CSS base + optional WebGL shaders
- [x] Desktop-first, mobile later
- [x] Build targets: .exe, .apk, .app, AppImage

**Next step:** Invoke `superpowers:writing-plans` to generate implementation plan.