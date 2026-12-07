# Liquid Glass Music Player Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a cross-platform music player with Liquid Glass UI (iOS 26 style), multi-source streaming (Spotify + Last.fm + local files), gapless playback, EQ, and builds to `.exe` and `.apk`.

**Architecture:** Tauri v2 (Rust backend) + Svelte 5 (frontend). Rust handles audio engine (rodio/cpal), auth storage, platform integration, local file scanning. Svelte 5 handles UI state (runes), source adapters, Liquid Glass components (CSS + optional WebGL shaders). IPC via Tauri commands/events.

**Tech Stack:** Tauri v2, Svelte 5, TypeScript, Vite, rodio, cpal, sled/SQLite, lofty, symphonia, notify-debouncer-mini, ring, zeroize.

**Spec:** `docs/superpowers/specs/2026-12-07-liquid-glass-music-player-design.md`

## Global Constraints

- Tauri v2 mobile is beta — APK may have rough edges; pin Tauri version, test monthly
- Spotify Web API requires Premium for playback; free tier = 30s previews only
- Last.fm API key required — user provides own or ship default (rate-limited)
- WebGL shaders optional — fallback to CSS-only on `prefers-reduced-motion`, low-end devices
- Windows WebView2 required (Win10+ has it; Win7 needs installer)
- No Electron, no per-platform native SDKs, no custom audio engine, no cloud sync v1
- Desktop-first; mobile adapts later via Tauri mobile beta

## Review Focus

| Input / Condition | Expected Behavior | Owner Task |
|-------------------|-------------------|------------|
| Spotify auth code exchange fails (network, invalid code) | Clear error UI, retry button, no crash | Task 4 |
| Large local library (50k+ tracks) scan | Incremental background scan, progress UI, no UI freeze | Task 7 |
| WebGL shader compilation fails (driver, integrated GPU) | Silent fallback to CSS-only glass, no console error | Task 3 |
| Audio output device changes mid-playback (Bluetooth connect/disconnect) | Seamless switch or pause with notification, no crash | Task 5 |
| Tauri mobile background audio plugin missing | Graceful degradation: pause on background, resume on foreground | Task 9 |

---

### Task 1: Scaffold Tauri v2 + Svelte 5 Project

**Files:**
- Create: `package.json`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `src/frontend/vite.config.ts`
- Create: `src/frontend/tsconfig.json`
- Create: `src/frontend/src/main.ts`
- Create: `src/frontend/src/App.svelte`
- Create: `src/frontend/src/lib/styles/tokens.css`
- Create: `src/frontend/src/lib/styles/global.css`
- Create: `src/rust/Cargo.toml`
- Create: `src/rust/src/main.rs`
- Create: `src/rust/src/commands.rs`
- Create: `src/rust/tauri.conf.json`
- Create: `src/shared/types.ts`
- Create: `.gitignore`
- Create: `README.md`

**Interfaces:**
- Consumes: None (foundation)
- Produces: Buildable Tauri + Svelte project; `npm run dev` starts frontend; `cargo tauri dev` starts full app

- [ ] **Step 1: Write failing test — project builds and runs**

```bash
# In project root:
npm install
npm run build          # Should produce dist/
cd src/rust && cargo check  # Should compile
```

- [ ] **Step 2: Run to verify it fails (no files exist yet)**

Expected: Commands fail — no package.json, no Cargo.toml

- [ ] **Step 3: Implement scaffold**

**package.json** (root):
```json
{
  "name": "liquid-glass-player",
  "version": "0.1.0",
  "private": true,
  "scripts": {
    "dev": "vite -c src/frontend/vite.config.ts",
    "build": "vite build -c src/frontend/vite.config.ts",
    "preview": "vite preview -c src/frontend/vite.config.ts",
    "tauri": "tauri",
    "check": "svelte-check --tsconfig src/frontend/tsconfig.json"
  },
  "dependencies": {
    "@tauri-apps/api": "^2",
    "svelte": "^5",
    "svelte-runes": "^5"
  },
  "devDependencies": {
    "@sveltejs/vite-plugin-svelte": "^4",
    "@tauri-apps/cli": "^2",
    "svelte-check": "^4",
    "typescript": "^5",
    "vite": "^5"
  }
}
```

**src/frontend/vite.config.ts**:
```ts
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import path from 'path';

export default defineConfig({
  plugins: [sveltekit()],
  resolve: {
    alias: {
      '$lib': path.resolve('./src/frontend/src/lib'),
      '$shared': path.resolve('./src/shared'),
    },
  },
  build: { outDir: '../../dist' },
  server: { port: 1420 },
});
```

**src/rust/Cargo.toml**:
```toml
[package]
name = "liquid-glass-player"
version = "0.1.0"
edition = "2021"

[dependencies]
tauri = { version = "2", features = ["macros", "global-shortcut", "tray-icon", "clipboard"] }
tauri-plugin-store = "2"
tauri-plugin-shell = "2"
tauri-plugin-dialog = "2"
tauri-plugin-fs = "2"
tauri-plugin-notification = "2"
tauri-plugin-updater = "2"
rodio = { version = "0.20", features = ["cpal"] }
cpal = "0.15"
symphonia = { version = "0.5", features = ["default", "vorbis", "mp3", "flac", "aac", "opus"] }
lofty = "0.9"
sled = "0.34"
notify-debouncer-mini = "0.3"
ring = "0.17"
zeroize = "1.8"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
thiserror = "2.0"
tokio = { version = "1", features = ["full"] }
url = "2.5"
base64 = "0.22"
```

**src/rust/tauri.conf.json** — minimal v2 config with identifier, windows, plugins enabled

**src/shared/types.ts** — Track, Metadata, Source, Quality, PlaybackState, etc.

- [ ] **Step 4: Run build to verify**

```bash
npm install && npm run build
cd src/rust && cargo check
```

Expected: Both succeed

- [ ] **Step 5: Commit**

```bash
git add .
git commit -m "chore: scaffold Tauri v2 + Svelte 5 project"
```

---

### Task 2: Liquid Glass CSS Token System & Base Components

**Files:**
- Create: `src/frontend/src/lib/styles/tokens.css` (extend)
- Create: `src/frontend/src/lib/styles/glass.css`
- Create: `src/frontend/src/lib/components/GlassPane.svelte`
- Create: `src/frontend/src/lib/components/GlassButton.svelte`
- Create: `src/frontend/src/lib/components/GlassSidebar.svelte`
- Create: `src/frontend/src/lib/components/GlassNowPlaying.svelte`
- Create: `src/frontend/src/lib/components/GlassMiniPlayer.svelte`
- Create: `src/frontend/src/lib/components/index.ts` (exports)

**Interfaces:**
- Consumes: Task 1 scaffold
- Produces: Reusable glass components with CSS custom properties; depth layering via `z-index` props

- [ ] **Step 1: Write failing test — component renders with glass styles**

```ts
// src/frontend/src/lib/components/__tests__/GlassPane.test.ts
import { render, screen } from '@testing-library/svelte';
import GlassPane from '../GlassPane.svelte';

test('renders with backdrop-filter styles', () => {
  render(GlassPane, { props: { depth: 1 } });
  const pane = screen.getByTestId('glass-pane');
  expect(pane).toHaveStyle('backdrop-filter: saturate(180%) blur(24px)');
});
```

- [ ] **Step 2: Run test to verify it fails**

Expected: Components don't exist

- [ ] **Step 3: Implement tokens.css (extend)**

```css
:root {
  /* Glass tokens */
  --glass-blur-1: 12px;   /* Sidebar */
  --glass-blur-2: 24px;   /* Main content */
  --glass-blur-3: 32px;   /* Now playing */
  --glass-blur-4: 40px;   /* Mini player (topmost) */

  --glass-opacity-1: 0.04;
  --glass-opacity-2: 0.06;
  --glass-opacity-3: 0.08;
  --glass-opacity-4: 0.10;

  --glass-tint: 255, 255, 255;  /* RGB for rgba() */
  --glass-saturation: 180%;

  /* Specular highlight */
  --specular-intensity: 0.15;
  --specular-size: 200px;

  /* Animation */
  --glass-transition: 200ms cubic-bezier(0.25, 0.46, 0.45, 0.94);
  --specular-transition: 150ms ease-out;

  /* Reduced motion */
  @media (prefers-reduced-motion: reduce) {
    --glass-transition: 0ms;
    --specular-transition: 0ms;
  }
}

@media (prefers-color-scheme: dark) {
  :root {
    --glass-tint: 255, 255, 255;
  }
}

@media (prefers-color-scheme: light) {
  :root {
    --glass-tint: 0, 0, 0;
    --glass-opacity-1: 0.06;
    --glass-opacity-2: 0.08;
    --glass-opacity-3: 0.10;
    --glass-opacity-4: 0.12;
  }
}
```

**glass.css** — utility classes for glass panes, specular highlights

**GlassPane.svelte** — base component with `depth` prop (1-4), specular highlight tracking pointer

- [ ] **Step 4: Run test to verify**

```bash
npm run check && npm run build
```

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/styles/ src/frontend/src/lib/components/
git commit -m "feat: Liquid Glass CSS tokens + base components (GlassPane, GlassButton, GlassSidebar, GlassNowPlaying, GlassMiniPlayer)"
```

---

### Task 3: WebGL Liquid Glass Shader (Optional Enhancement Layer)

**Files:**
- Create: `src/frontend/src/lib/shaders/liquid-glass.vert`
- Create: `src/frontend/src/lib/shaders/liquid-glass.frag`
- Create: `src/frontend/src/lib/shaders/ShaderCanvas.svelte`
- Create: `src/frontend/src/lib/shaders/useShader.ts` (composable)
- Create: `src/frontend/src/lib/shaders/deviceCheck.ts`

**Interfaces:**
- Consumes: Task 2 glass components
- Produces: `ShaderCanvas` component that overlays refractive distortion; `deviceCheck.ts` exports `shouldUseShaders()` boolean

- [ ] **Step 1: Write failing test — shader compiles or falls back**

```ts
// src/frontend/src/lib/shaders/__tests__/deviceCheck.test.ts
import { shouldUseShaders } from '../deviceCheck';

test('returns false when prefers-reduced-motion', () => {
  // Mock matchMedia
  vi.stubGlobal('matchMedia', () => ({ matches: true }));
  expect(shouldUseShaders()).toBe(false);
});

test('returns false on low-end device', () => {
  vi.stubGlobal('navigator', { deviceMemory: 2, hardwareConcurrency: 2 });
  expect(shouldUseShaders()).toBe(false);
});
```

- [ ] **Step 2: Run test to verify it fails**

- [ ] **Step 3: Implement shaders**

**liquid-glass.vert** — full-screen quad, pass UV to fragment

**liquid-glass.frag** — sample backdrop via `backdrop-filter` not directly accessible in WebGL; use normal map texture for displacement distortion; animate time uniform for "liquid" flow

**deviceCheck.ts**:
```ts
export function shouldUseShaders(): boolean {
  if (typeof window === 'undefined') return false;
  if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return false;
  if (navigator.deviceMemory && navigator.deviceMemory < 4) return false;
  if (navigator.hardwareConcurrency && navigator.hardwareConcurrency < 4) return false;
  // Quick WebGL context test
  const canvas = document.createElement('canvas');
  const gl = canvas.getContext('webgl2') || canvas.getContext('webgl');
  return !!gl;
}
```

**ShaderCanvas.svelte** — conditionally mounts canvas, passes uniforms (time, pointer, resolution)

- [ ] **Step 4: Run test + build**

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/shaders/
git commit -m "feat: WebGL Liquid Glass shader + device capability gating"
```

---

### Task 4: Spotify Source Adapter + PKCE Auth

**Files:**
- Create: `src/frontend/src/lib/sources/spotify.ts`
- Create: `src/frontend/src/lib/sources/types.ts` (shared adapter interface)
- Create: `src/rust/src/auth.rs`
- Create: `src/rust/src/commands/auth.rs` (Tauri commands)
- Modify: `src/rust/src/commands.rs` (register auth commands)
- Create: `src/frontend/src/lib/stores/auth.svelte.ts`

**Interfaces:**
- Consumes: Task 1 scaffold, Task 2 components (for auth UI)
- Produces: `SpotifySource` implementing `MusicSource`; Tauri commands: `spotify_auth_url`, `spotify_exchange_code`, `spotify_refresh_token`, `spotify_get_token`; Frontend auth store with `connect()`, `disconnect()`, `isConnected`

- [ ] **Step 1: Write failing tests**

```ts
// src/frontend/src/lib/sources/__tests__/spotify.test.ts
import { SpotifySource } from '../spotify';

test('search returns Track[] with required fields', async () => {
  const source = new SpotifySource({ accessToken: 'test' });
  const tracks = await source.search('never gonna give you up');
  expect(tracks.length).toBeGreaterThan(0);
  expect(tracks[0]).toHaveProperty('id');
  expect(tracks[0]).toHaveProperty('title');
  expect(tracks[0]).toHaveProperty('artist');
  expect(tracks[0]).toHaveProperty('album');
  expect(tracks[0]).toHaveProperty('duration');
  expect(tracks[0]).toHaveProperty('artworkUrl');
});

// Rust: auth.rs unit tests for PKCE generation, token encryption
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**src/frontend/src/lib/sources/types.ts**:
```ts
export interface Track {
  id: string;
  source: 'spotify' | 'lastfm' | 'local';
  title: string;
  artist: string;
  album: string;
  duration: number; // ms
  artworkUrl: string;
  streamUrl?: string;
  quality?: Quality[];
  metadata?: Metadata;
}

export interface Metadata {
  lyrics?: string;
  releaseDate?: string;
  genres?: string[];
  bpm?: number;
  key?: string;
}

export type Quality = 'low' | 'medium' | 'high' | 'lossless';

export interface MusicSource {
  id: 'spotify' | 'lastfm' | 'local';
  name: string;
  auth: AuthFlow;
  search(query: string): Promise<Track[]>;
  getStreamUrl(track: Track): Promise<string>;
  getMetadata(track: Track): Promise<Metadata>;
  supportsQuality(): Quality[];
}

export type AuthFlow = 'pkce' | 'api-key' | 'none';
```

**src/rust/src/auth.rs** — PKCE code verifier/challenge generation, token encryption (AES-GCM via `ring`), secure storage (sled with encrypted values), token refresh logic

**src/rust/src/commands/auth.rs** — Tauri commands for auth flow

**src/frontend/src/lib/sources/spotify.ts** — Spotify Web API client: search, getTrack, getStreamUrl (requires premium), getMetadata

**src/frontend/src/lib/stores/auth.svelte.ts** — Svelte 5 runes state for auth status, token, expiry; methods: `connect()`, `disconnect()`, `getValidToken()`

- [ ] **Step 4: Run tests + build**

```bash
npm run check && npm run build
cd src/rust && cargo test
```

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/sources/ src/frontend/src/lib/stores/ src/rust/src/auth.rs src/rust/src/commands/auth.rs
git commit -m "feat: Spotify source adapter + PKCE auth (Rust backend + Svelte frontend)"
```

---

### Task 5: Rust Audio Engine (rodio + cpal)

**Files:**
- Create: `src/rust/src/audio.rs`
- Create: `src/rust/src/audio/engine.rs`
- Create: `src/rust/src/audio/eq.rs`
- Create: `src/rust/src/audio/crossfade.rs`
- Create: `src/rust/src/commands/audio.rs`
- Modify: `src/rust/src/commands.rs` (register audio commands)
- Create: `src/frontend/src/lib/stores/player.svelte.ts`

**Interfaces:**
- Consumes: Task 1 scaffold
- Produces: Tauri commands: `play(url, metadata)`, `pause()`, `seek(position)`, `set_volume(vol)`, `set_eq(bands)`, `next()`, `previous()`, `get_position()`; Events: `position_update`, `track_end`, `track_change`, `error`; Frontend player store with playback state, queue, EQ settings

- [ ] **Step 1: Write failing tests**

```rust
// src/rust/src/audio/engine.rs unit tests
#[test]
fn test_gapless_transition() { /* ... */ }
#[test]
fn test_eq_bands_applied() { /* ... */ }
#[test]
fn test_crossfade_duration() { /* ... */ }
```

```ts
// src/frontend/src/lib/stores/__tests__/player.test.ts
test('play() emits position_update events', async () => {
  const { player } = await import('../player.svelte.ts');
  // Mock Tauri invoke
  // Verify store updates
});
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**audio/engine.rs** — `AudioEngine` struct: `rodio::OutputStream`, `rodio::Sink` for current track, queue `VecDeque<TrackItem>`, EQ `EqFilter` (biquad filters per band), crossfade state; methods: `play(url)`, `pause()`, `seek()`, `next()`, `set_eq()`, `set_volume()`; emits position via channel

**audio/eq.rs** — 10-band EQ (31Hz–16kHz), biquad filters via `biquad` crate or manual implementation; presets (flat, bass, treble, vocal, etc.)

**audio/crossfade.rs** — overlap-add crossfade between tracks; configurable duration (default 5s)

**commands/audio.rs** — Tauri command handlers wrapping engine; serialize position events to frontend

**player.svelte.ts** — Svelte 5 `$state` for queue, currentTrack, position, duration, volume, eq, shuffle, repeat; methods wrapping Tauri commands; event listeners for position/track_end

- [ ] **Step 4: Run tests + build**

```bash
cd src/rust && cargo test
npm run check && npm run build
```

- [ ] **Step 5: Commit**

```bash
git add src/rust/src/audio/ src/rust/src/commands/audio.rs src/frontend/src/lib/stores/player.svelte.ts
git commit -m "feat: Rust audio engine (rodio) + EQ + crossfade + frontend player store"
```

---

### Task 6: Last.fm Source Adapter

**Files:**
- Create: `src/frontend/src/lib/sources/lastfm.ts`
- Create: `src/rust/src/commands/lastfm.rs`
- Modify: `src/rust/src/commands.rs` (register)
- Create: `src/frontend/src/lib/stores/lastfm.svelte.ts`

**Interfaces:**
- Consumes: Task 1 scaffold, Task 4 types
- Produces: `LastFmSource` implementing `MusicSource` (no playback, metadata + scrobble only); Tauri commands: `lastfm_scrobble(track, timestamp)`, `lastfm_now_playing(track)`, `lastfm_get_similar(artist)`; Frontend store for API key, scrobble queue

- [ ] **Step 1: Write failing test**

```ts
test('search returns Last.fm tracks with metadata', async () => {
  const source = new LastFmSource({ apiKey: 'test' });
  const tracks = await source.search('radiohead');
  expect(tracks[0].source).toBe('lastfm');
  expect(tracks[0].metadata).toBeDefined();
});
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**lastfm.ts** — Last.fm API client: `track.search`, `track.getInfo`, `artist.getSimilar`, `track.scrobble`, `track.updateNowPlaying`; handles API key auth; rate limiting

**commands/lastfm.rs** — Tauri commands for scrobbling (called from player store on track end / 50%)

**lastfm.svelte.ts** — Store for API key, scrobble queue (retry on failure), now-playing notification

- [ ] **Step 4: Run tests + build**

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/sources/lastfm.ts src/rust/src/commands/lastfm.rs src/frontend/src/lib/stores/lastfm.svelte.ts
git commit -m "feat: Last.fm source adapter + scrobbling"
```

---

### Task 7: Local File Source + Scanner

**Files:**
- Create: `src/frontend/src/lib/sources/local.ts`
- Create: `src/rust/src/scanner.rs`
- Create: `src/rust/src/commands/scanner.rs`
- Modify: `src/rust/src/commands.rs` (register)
- Create: `src/rust/src/database.rs`
- Create: `src/frontend/src/lib/stores/library.svelte.ts`

**Interfaces:**
- Consumes: Task 1 scaffold, Task 5 audio engine (for playback)
- Produces: `LocalSource` implementing `MusicSource` (direct file playback); Tauri commands: `scan_library(paths)`, `get_library_tracks()`, `watch_library(paths)`; Frontend library store with tracks, playlists, scan progress; Database schema for tracks, playlists, metadata cache

- [ ] **Step 1: Write failing tests**

```rust
// src/rust/src/scanner.rs
#[test]
fn test_scan_extracts_metadata() { /* ... */ }
#[test]
fn test_incremental_scan_only_new_files() { /* ... */ }
```

```ts
test('LocalSource plays file directly', async () => {
  const source = new LocalSource();
  const url = await source.getStreamUrl(localTrack);
  expect(url).toStartWith('file://');
});
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**scanner.rs** — `notify-debouncer-mini` for folder watching; `symphonia` + `lofty` for metadata extraction (tags, artwork, duration); incremental scan (hash/file mtime); writes to `sled` database

**database.rs** — `sled` trees: `tracks`, `playlists`, `metadata_cache`, `settings`; migrations

**local.ts** — search via DB, getStreamUrl returns `file://` URL, getMetadata from DB

**commands/scanner.rs** — Tauri commands for scan, watch, get tracks

**library.svelte.ts** — Store: tracks, playlists, scanProgress, folders; methods: `addFolder()`, `rescan()`, `createPlaylist()`

- [ ] **Step 4: Run tests + build**

```bash
cd src/rust && cargo test
npm run check && npm run build
```

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/sources/local.ts src/rust/src/scanner.rs src/rust/src/database.rs src/rust/src/commands/scanner.rs src/frontend/src/lib/stores/library.svelte.ts
git commit -m "feat: Local file source + folder scanner + sled database"
```

---

### Task 8: Unified Search + Now Playing UI

**Files:**
- Create: `src/frontend/src/lib/components/SearchBar.svelte`
- Create: `src/frontend/src/lib/components/ResultsList.svelte`
- Create: `src/frontend/src/lib/components/TrackRow.svelte`
- Create: `src/frontend/src/lib/components/NowPlaying.svelte` (extend glass)
- Create: `src/frontend/src/lib/components/Queue.svelte`
- Create: `src/frontend/src/lib/components/MiniPlayer.svelte` (extend glass)
- Create: `src/frontend/src/lib/stores/search.svelte.ts`
- Modify: `src/frontend/src/App.svelte` (layout)

**Interfaces:**
- Consumes: Task 2 (glass components), Task 4 (Spotify), Task 6 (Last.fm), Task 7 (Local), Task 5 (player store)
- Produces: Global search debounced across all sources; unified results with source badges; NowPlaying full-screen glass pane; Queue drawer; MiniPlayer persistent bottom bar

- [ ] **Step 1: Write failing test**

```ts
test('search debounces and merges results from all sources', async () => {
  const { searchStore } = await import('../stores/search.svelte.ts');
  searchStore.query = 'test';
  // Wait for debounce
  // Verify merged results
});
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**search.svelte.ts** — `$state` query, results, loading; `$effect` debounce (300ms) → parallel `source.search()` → merge/dedup by (artist, title, album) → sort by relevance

**SearchBar.svelte** — GlassPane wrapper, input, loading spinner, clear button

**ResultsList.svelte** — Virtualized list (optional), TrackRow per result

**TrackRow.svelte** — GlassPane depth 1, track info, play button, source badge, context menu

**NowPlaying.svelte** — Full-screen GlassPane depth 3, large artwork, progress scrubber, controls, lyrics panel (collapsible), queue button

**Queue.svelte** — Slide-over drawer (GlassPane depth 2), reorderable, clear, save as playlist

**MiniPlayer.svelte** — Persistent bottom GlassPane depth 4, compact controls, artwork, expand to NowPlaying

**App.svelte** — Layout: Sidebar (GlassSidebar) | Main (Search + Results) | NowPlaying (overlay) | MiniPlayer (fixed bottom)

- [ ] **Step 4: Run tests + build**

```bash
npm run check && npm run build
```

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/components/ src/frontend/src/lib/stores/search.svelte.ts src/frontend/src/App.svelte
git commit -m "feat: Unified search + NowPlaying + Queue + MiniPlayer UI"
```

---

### Task 9: Platform Integration (Media Session, Tray, Hotkeys, Notifications)

**Files:**
- Create: `src/rust/src/platform.rs`
- Create: `src/rust/src/commands/platform.rs`
- Modify: `src/rust/src/commands.rs` (register)
- Create: `src/frontend/src/lib/stores/platform.svelte.ts`

**Interfaces:**
- Consumes: Task 5 (audio engine events)
- Produces: Tauri commands: `set_media_session(metadata)`, `show_notification(title, body)`, `register_global_hotkey(action)`, `setup_tray()`; Frontend store for hotkey config, notification permission

- [ ] **Step 1: Write failing test**

```rust
// src/rust/src/platform.rs
#[test]
fn test_media_session_metadata_serialization() { /* ... */ }
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**platform.rs** — `tauri-plugin-media-session` (or manual via `tauri::Manager`): set metadata (title, artist, artwork, position), handle media keys (play/pause, next, prev, seek); System tray: icon, menu (play/pause, next, prev, show/hide, quit); Global hotkeys: `MediaPlayPause`, `MediaNextTrack`, `MediaPreviousTrack`, custom (Ctrl+Shift+Space = play/pause); Notifications: track change, scrobble confirmation

**commands/platform.rs** — Tauri command handlers

**platform.svelte.ts** — Store for hotkey settings, notification permission request

- [ ] **Step 4: Run tests + build**

```bash
cd src/rust && cargo test
npm run check && npm run build
```

- [ ] **Step 5: Commit**

```bash
git add src/rust/src/platform.rs src/rust/src/commands/platform.rs src/frontend/src/lib/stores/platform.svelte.ts
git commit -m "feat: Platform integration (media session, tray, hotkeys, notifications)"
```

---

### Task 10: Settings, Themes, Lyrics, Polish

**Files:**
- Create: `src/frontend/src/lib/components/Settings.svelte`
- Create: `src/frontend/src/lib/components/EqPanel.svelte`
- Create: `src/frontend/src/lib/components/LyricsPanel.svelte`
- Create: `src/frontend/src/lib/stores/settings.svelte.ts`
- Modify: `src/frontend/src/lib/styles/tokens.css` (theme variants)
- Create: `src/rust/src/commands/settings.rs`
- Modify: `src/rust/src/database.rs` (settings tree)

**Interfaces:**
- Consumes: All previous tasks
- Produces: Settings modal (GlassPane depth 3): General (startup, minimize to tray), Playback (crossfade, gapless, quality), Appearance (theme: dark/light/system, glass intensity, reduced motion), Sources (Spotify auth, Last.fm API key, local folders), Hotkeys, About; EQ panel with 10 bands + presets; Lyrics panel (Last.fm + local .lrc parsing); Theme persistence

- [ ] **Step 1: Write failing test**

```ts
test('settings persist across restarts', async () => {
  const { settingsStore } = await import('../stores/settings.svelte.ts');
  settingsStore.theme = 'dark';
  // Simulate restart (new store instance)
  // Verify theme === 'dark'
});
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**settings.svelte.ts** — `$state` persisted to Rust `sled` DB via Tauri commands; reactive: theme change → update CSS custom properties; glass intensity → update `--glass-opacity-*`; reduced motion → toggle media query listener

**Settings.svelte** — Tabbed glass modal, each section a GlassPane depth 2

**EqPanel.svelte** — 10 sliders + preset selector, real-time audio engine update

**LyricsPanel.svelte** — Sync timestamps (LRC format), auto-scroll, glass background

**tokens.css** — Add theme variants: `--glass-intensity: 1` (default), `--glass-intensity: 0.5` (subtle), `--glass-intensity: 1.5` (strong)

- [ ] **Step 4: Run tests + build**

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/components/Settings.svelte src/frontend/src/lib/components/EqPanel.svelte src/frontend/src/lib/components/LyricsPanel.svelte src/frontend/src/lib/stores/settings.svelte.ts src/rust/src/commands/settings.rs
git commit -m "feat: Settings, themes, EQ panel, lyrics, polish"
```

---

### Task 11: Build Configuration + CI/CD (.exe, .apk, .app, AppImage)

**Files:**
- Create: `.github/workflows/build.yml`
- Create: `.github/workflows/release.yml`
- Modify: `src/rust/tauri.conf.json` (build config per target)
- Create: `src/rust/build.rs` (if needed for version embedding)
- Create: `scripts/sign-windows.ps1` (optional code signing)
- Create: `scripts/notarize-macos.sh` (optional)

**Interfaces:**
- Consumes: All previous tasks (complete app)
- Produces: GitHub Actions workflows building: Windows `.exe` (NSIS + portable), macOS `.app` + `.dmg`, Linux `AppImage` + `.deb` + `.rpm`, Android `.apk` (debug + release); Release workflow on tag creates GitHub Release with all artifacts

- [ ] **Step 1: Write failing test — workflow syntax valid**

```bash
# Validate YAML
yamllint .github/workflows/build.yml
```

- [ ] **Step 2: Run to verify fail (no workflow yet)**

- [ ] **Step 3: Implement**

**build.yml** — Matrix: ubuntu-latest (Linux + Android), windows-latest (Windows), macos-latest (macOS); Steps: setup Node, Rust, Tauri CLI; `npm ci && npm run build`; `cargo tauri build`; Upload artifacts

**release.yml** — On tag `v*`: same matrix + code signing (if secrets configured) + `gh release create` with all artifacts

**tauri.conf.json** — `bundle` config per target: Windows (NSIS, portable), macOS (DMG, universal), Linux (AppImage, deb, rpm), Android (APK, keystore from secrets)

- [ ] **Step 4: Run — push to test branch, verify CI passes**

- [ ] **Step 5: Commit**

```bash
git add .github/workflows/ src/rust/tauri.conf.json scripts/
git commit -m "ci: Build workflows for .exe, .apk, .app, AppImage + release automation"
```

---

### Task 12: Mobile Adaptations (Tauri v2 Beta)

**Files:**
- Create: `src/frontend/src/lib/components/MobileLayout.svelte`
- Create: `src/frontend/src/lib/hooks/useMobile.ts`
- Modify: `src/rust/tauri.conf.json` (Android config)
- Create: `src/rust/src/commands/mobile.rs` (background audio, permissions)
- Modify: `src/frontend/src/App.svelte` (responsive)

**Interfaces:**
- Consumes: Tasks 1-11
- Produces: Responsive breakpoints (mobile: sidebar → drawer, mini-player → full-width, touch targets 48dp); Android background audio via Tauri plugin (or foreground service); Permission handling (storage, audio); Safe area insets (notches, home indicator)

- [ ] **Step 1: Write failing test**

```ts
test('MobileLayout shows drawer on mobile breakpoint', () => {
  // Resize viewport to 375px
  // Verify sidebar hidden, hamburger shown
});
```

- [ ] **Step 2: Run to verify fail**

- [ ] **Step 3: Implement**

**useMobile.ts** — Svelte 5 rune tracking `window.innerWidth < 768`; `safeAreaInsets` via CSS env()

**MobileLayout.svelte** — Conditional rendering: desktop = sidebar + main; mobile = drawer (slide from left) + main; MiniPlayer full-width on mobile

**tauri.conf.json** — Android: `minSdkVersion`, `permissions`, `backgroundAudio` plugin config

**mobile.rs** — Tauri commands for Android: `request_audio_permission()`, `start_foreground_service()`, `stop_foreground_service()`

**App.svelte** — Use `MobileLayout` wrapper; CSS `@media (max-width: 768px)` for touch targets, spacing

- [ ] **Step 4: Run build for Android**

```bash
npm run tauri android build
```

Expected: `.apk` produced in `src/rust/gen/android/app/build/outputs/apk/`

- [ ] **Step 5: Commit**

```bash
git add src/frontend/src/lib/components/MobileLayout.svelte src/frontend/src/lib/hooks/useMobile.ts src/rust/src/commands/mobile.rs src/rust/tauri.conf.json
git commit -m "feat: Mobile adaptations (responsive, touch, Android background audio)"
```

---

## Execution Recommendation

**Plan complete and saved to `docs/superpowers/plans/2026-12-07-liquid-glass-music-player.md`. Please review the plan. Which execution approach would you prefer?**

- **Subagent-driven** - A fresh subagent implements each task and a fresh reviewer checks it before the next one starts, then a whole-branch review at the end. Most thorough; costs a fresh context per task and per review.
- **Native** - I implement every task myself in this session, the way this harness runs work, then one fresh reviewer on the most capable model checks the whole branch. Cheapest and fastest; no independent review until the end. Runs well with a mid-tier session model, since the plan carries the design.

**For this plan I recommend Native, because** the tasks are highly sequential (each consumes interfaces from the previous), the interfaces are fully specified in the plan, and a single context can hold the architecture. Subagent-driven would add overhead without much benefit since there's little parallelism.

Does the plan capture what you want, and which approach should we use?