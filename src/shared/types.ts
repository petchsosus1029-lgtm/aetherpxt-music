/**
 * Shared types between frontend and Rust backend
 * Single source of truth for all cross-boundary data structures
 */

// ============================================================================
// Core Music Types
// ============================================================================

export interface Track {
  id: string;
  source: SourceId;
  title: string;
  artist: string;
  album?: string;
  albumId?: string;
  artistId?: string;
  duration: number; // milliseconds
  trackNumber?: number;
  discNumber?: number;
  year?: number;
  genre?: string;
  isrc?: string;
  artworkUrl?: string;
  previewUrl?: string;
  streamUrl?: string;
  quality?: Quality;
  explicit?: boolean;
  popularity?: number;
  addedAt?: number; // timestamp
}

export interface Metadata {
  track: Track;
  lyrics?: Lyrics;
  credits?: Credit[];
  similarTracks?: Track[];
  artistBio?: string;
  albumReviews?: Review[];
}

export interface Lyrics {
  synced: SyncedLine[];
  plain: string;
  language?: string;
  provider: 'lastfm' | 'local' | 'synced' | 'unsynced';
}

export interface SyncedLine {
  time: number; // milliseconds
  text: string;
}

export interface Credit {
  role: string;
  name: string;
  type: 'artist' | 'producer' | 'writer' | 'other';
}

export interface Review {
  author: string;
  source: string;
  rating?: number;
  summary: string;
  url: string;
  date: number;
}

// ============================================================================
// Source Types
// ============================================================================

export type SourceId = 'spotify' | 'lastfm' | 'local';

export interface Source {
  id: SourceId;
  name: string;
  auth: AuthFlow;
  capabilities: SourceCapabilities;
}

export type AuthFlow = 'pkce' | 'apikey' | 'none';

export interface SourceCapabilities {
  search: boolean;
  playback: boolean;
  scrobble: boolean;
  metadata: boolean;
  quality: Quality[];
  offline: boolean;
}

export type Quality = 'low' | 'medium' | 'high' | 'lossless' | 'hires';

export const QUALITY_BITRATES: Record<Quality, number> = {
  low: 96,
  medium: 160,
  high: 320,
  lossless: 1411,
  hires: 4608,
};

// ============================================================================
// Search & Results
// ============================================================================

export interface SearchQuery {
  query: string;
  types: SearchType[];
  limit: number;
  offset: number;
  sources?: SourceId[];
}

export type SearchType = 'track' | 'album' | 'artist' | 'playlist';

export interface SearchResult {
  tracks: Track[];
  albums: Album[];
  artists: Artist[];
  playlists: Playlist[];
  total: number;
  took: number; // ms
}

export interface Album {
  id: string;
  source: SourceId;
  title: string;
  artist: string;
  artistId: string;
  artworkUrl?: string;
  year?: number;
  trackCount: number;
  type: 'album' | 'single' | 'ep' | 'compilation';
  explicit?: boolean;
}

export interface Artist {
  id: string;
  source: SourceId;
  name: string;
  artworkUrl?: string;
  genres: string[];
  popularity?: number;
  followerCount?: number;
  bio?: string;
}

export interface Playlist {
  id: string;
  source: SourceId;
  name: string;
  description?: string;
  artworkUrl?: string;
  owner: string;
  ownerId: string;
  trackCount: number;
  isPublic: boolean;
  collaborative: boolean;
  tracks?: Track[];
}

// ============================================================================
// Playback State
// ============================================================================

export type PlaybackState = 'stopped' | 'playing' | 'paused' | 'buffering' | 'error';

export interface PlayerState {
  state: PlaybackState;
  currentTrack?: Track;
  queue: Track[];
  history: Track[];
  position: number; // milliseconds
  duration: number; // milliseconds
  volume: number; // 0-1
  muted: boolean;
  repeat: RepeatMode;
  shuffle: boolean;
  crossfade: number; // milliseconds
  equalizer: EqualizerState;
  error?: string;
}

export type RepeatMode = 'off' | 'track' | 'queue';

export interface EqualizerState {
  enabled: boolean;
  bands: number[]; // 10 bands, -12 to +12 dB
  preset?: EqualizerPreset;
}

export type EqualizerPreset =
  | 'flat'
  | 'bass-boost'
  | 'treble-boost'
  | 'vocal'
  | 'rock'
  | 'electronic'
  | 'classical'
  | 'jazz'
  | 'hip-hop'
  | 'custom';

// ============================================================================
// Local Library
// ============================================================================

export interface LibraryFolder {
  id: string;
  path: string;
  name: string;
  enabled: boolean;
  lastScanned: number;
  trackCount: number;
  size: number; // bytes
}

export interface ScanProgress {
  stage: 'idle' | 'scanning' | 'extracting' | 'indexing' | 'complete' | 'error';
  processed: number;
  total: number;
  currentFile?: string;
  error?: string;
}

// ============================================================================
// Auth & Tokens
// ============================================================================

export interface AuthTokens {
  accessToken: string;
  refreshToken?: string;
  expiresAt: number; // timestamp
  scope: string[];
  tokenType: 'Bearer';
}

export interface SpotifyAuthState {
  connected: boolean;
  tokens?: AuthTokens;
  user?: SpotifyUser;
  error?: string;
}

export interface SpotifyUser {
  id: string;
  displayName: string;
  email: string;
  images: { url: string; height: number; width: number }[];
  country: string;
  product: 'free' | 'premium' | 'family' | 'duo' | 'student';
}

export interface LastFmAuthState {
  connected: boolean;
  apiKey?: string;
  sessionKey?: string;
  user?: LastFmUser;
  error?: string;
}

export interface LastFmUser {
  name: string;
  realName?: string;
  image: { '#text': string; size: string }[];
  url: string;
  playcount: number;
  registered: { '#text': string; unixtime: string };
}

// ============================================================================
// Settings & Preferences
// ============================================================================

export interface AppSettings {
  // General
  language: string;
  theme: 'system' | 'light' | 'dark';
  startMinimized: boolean;
  minimizeToTray: boolean;
  closeToTray: boolean;

  // Playback
  defaultVolume: number;
  crossfadeDuration: number;
  gaplessPlayback: boolean;
  normalizeVolume: boolean;
  equalizerEnabled: boolean;
  equalizerPreset: EqualizerPreset;
  equalizerBands: number[];

  // Sources
  spotifyEnabled: boolean;
  lastfmEnabled: boolean;
  lastfmApiKey?: string;
  localFolders: LibraryFolder[];

  // UI
  reducedMotion: boolean;
  reducedTransparency: boolean;
  highContrast: boolean;
  compactMode: boolean;
  showMiniPlayer: boolean;

  // Notifications
  desktopNotifications: boolean;
  scrobbleNotifications: boolean;

  // Hotkeys
  hotkeys: HotkeyConfig;
}

export interface HotkeyConfig {
  playPause: string;
  next: string;
  previous: string;
  seekForward: string;
  seekBackward: string;
  volumeUp: string;
  volumeDown: string;
  mute: string;
  toggleShuffle: string;
  toggleRepeat: string;
  openSearch: string;
  toggleMiniPlayer: string;
}

// ============================================================================
// IPC Commands (Frontend → Rust)
// ============================================================================

export interface TauriCommand<T = unknown> {
  name: string;
  payload: T;
}

export interface TauriResponse<T = unknown> {
  success: boolean;
  data?: T;
  error?: string;
}

// Audio commands
export interface PlayCommand {
  track: Track;
  sourceUrl: string;
  queue?: Track[];
  startPosition?: number;
}

export interface SeekCommand {
  position: number;
}

export interface VolumeCommand {
  volume: number;
}

export interface EqualizerCommand {
  enabled: boolean;
  bands?: number[];
  preset?: EqualizerPreset;
}

// Source commands
export interface SearchCommand {
  query: string;
  types: SearchType[];
  limit: number;
  sources?: SourceId[];
}

export interface AuthCommand {
  source: SourceId;
  action: 'connect' | 'disconnect' | 'refresh';
  payload?: Record<string, unknown>;
}

// Local library commands
export interface ScanCommand {
  folderId: string;
  action: 'start' | 'stop' | 'refresh';
}

export interface FolderCommand {
  action: 'add' | 'remove' | 'enable' | 'disable';
  folder?: LibraryFolder;
}

// Settings commands
export interface SettingsCommand {
  action: 'get' | 'set' | 'reset';
  settings?: Partial<AppSettings>;
}

// ============================================================================
// Events (Rust → Frontend)
// ============================================================================

export type TauriEvent =
  | { type: 'playback-state'; payload: PlayerState }
  | { type: 'playback-position'; payload: { position: number; duration: number } }
  | { type: 'track-change'; payload: Track }
  | { type: 'queue-change'; payload: Track[] }
  | { type: 'scan-progress'; payload: ScanProgress }
  | { type: 'auth-change'; payload: { source: SourceId; connected: boolean } }
  | { type: 'settings-change'; payload: AppSettings }
  | { type: 'error'; payload: { code: string; message: string } }
  | { type: 'notification'; payload: { title: string; body: string; icon?: string } };

// ============================================================================
// Utility Types
// ============================================================================

export type DeepPartial<T> = {
  [P in keyof T]?: T[P] extends object ? DeepPartial<T[P]> : T[P];
};

export type RequireAtLeastOne<T, Keys extends keyof T = keyof T> = Pick<T, Exclude<keyof T, Keys>> &
  { [K in Keys]-?: Required<Pick<T, K>> & Partial<Pick<T, Exclude<Keys, K>>> }[Keys];

export type ValueOf<T> = T[keyof T];

// ============================================================================
// Constants
// ============================================================================

export const DEFAULT_SETTINGS: AppSettings = {
  language: 'en',
  theme: 'system',
  startMinimized: false,
  minimizeToTray: true,
  closeToTray: false,
  defaultVolume: 0.8,
  crossfadeDuration: 5000,
  gaplessPlayback: true,
  normalizeVolume: true,
  equalizerEnabled: false,
  equalizerPreset: 'flat',
  equalizerBands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  spotifyEnabled: true,
  lastfmEnabled: true,
  localFolders: [],
  reducedMotion: false,
  reducedTransparency: false,
  highContrast: false,
  compactMode: false,
  showMiniPlayer: true,
  desktopNotifications: true,
  scrobbleNotifications: false,
  hotkeys: {
    playPause: 'Space',
    next: 'MediaNextTrack',
    previous: 'MediaPreviousTrack',
    seekForward: 'ArrowRight',
    seekBackward: 'ArrowLeft',
    volumeUp: 'ArrowUp',
    volumeDown: 'ArrowDown',
    mute: 'KeyM',
    toggleShuffle: 'KeyS',
    toggleRepeat: 'KeyR',
    openSearch: 'KeyK',
    toggleMiniPlayer: 'KeyP',
  },
};

export const SOURCES: Source[] = [
  {
    id: 'spotify',
    name: 'Spotify',
    auth: 'pkce',
    capabilities: {
      search: true,
      playback: true,
      scrobble: false,
      metadata: true,
      quality: ['low', 'medium', 'high', 'lossless'],
      offline: false,
    },
  },
  {
    id: 'lastfm',
    name: 'Last.fm',
    auth: 'apikey',
    capabilities: {
      search: true,
      playback: false,
      scrobble: true,
      metadata: true,
      quality: [],
      offline: false,
    },
  },
  {
    id: 'local',
    name: 'Local Files',
    auth: 'none',
    capabilities: {
      search: true,
      playback: true,
      scrobble: true,
      metadata: true,
      quality: ['high', 'lossless', 'hires'],
      offline: true,
    },
  },
];

export const EQUALIZER_PRESETS: Record<EqualizerPreset, number[]> = {
  flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  'bass-boost': [4, 3, 2, 1, 0, 0, 0, 0, 0, 0],
  'treble-boost': [0, 0, 0, 0, 0, 1, 2, 3, 4, 4],
  vocal: [0, 0, 1, 2, 3, 2, 1, 0, 0, 0],
  rock: [3, 2, 1, 0, 0, 0, 1, 2, 3, 3],
  electronic: [2, 2, 1, 0, 0, 0, 1, 2, 3, 3],
  classical: [1, 1, 1, 1, 0, 0, 0, 1, 2, 2],
  jazz: [2, 1, 1, 0, 0, 0, 1, 2, 1, 1],
  'hip-hop': [4, 3, 2, 1, 0, 0, 0, 1, 2, 2],
  custom: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
};

export const EQUALIZER_FREQUENCIES = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]; // Hz