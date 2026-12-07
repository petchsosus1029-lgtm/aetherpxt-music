//! Tauri Invoke Handlers - Frontend ↔ Backend IPC Commands
//!
//! All commands are registered in main.rs invoke_handler

use std::sync::Arc;
use tauri::{AppHandle, State, Window};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, ShortcutState};
use tracing::{error, info, warn};

use crate::{
    audio::AudioEngine,
    sources::SourceManager,
    library::LibraryManager,
    settings::SettingsManager,
    database::Database,
    auth::AuthManager,
    AppState,
};
use crate::shared::types::*;

// Re-export for main.rs
pub use self::audio::*;
pub use self::source::*;
pub use self::auth::*;
pub use self::library::*;
pub use self::settings::*;
pub use self::playlist::*;
pub use self::scrobble::*;
pub use self::utility::*;

mod audio {
    use super::*;

    #[tauri::command]
    pub async fn play(
        state: State<'_, AppState>,
        track: Track,
        source_url: String,
        queue: Option<Vec<Track>>,
        start_position: Option<u64>,
    ) -> Result<(), String> {
        state.audio.play(track, source_url, queue, start_position).await
            .map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn pause(state: State<'_, AppState>) -> Result<(), String> {
        state.audio.pause().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn stop(state: State<'_, AppState>) -> Result<(), String> {
        state.audio.stop().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn seek(state: State<'_, AppState>, position: u64) -> Result<(), String> {
        state.audio.seek(position).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn set_volume(state: State<'_, AppState>, volume: f32) -> Result<(), String> {
        state.audio.set_volume(volume).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn set_muted(state: State<'_, AppState>, muted: bool) -> Result<(), String> {
        state.audio.set_muted(muted).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn next_track(state: State<'_, AppState>) -> Result<(), String> {
        state.audio.next().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn previous_track(state: State<'_, AppState>) -> Result<(), String> {
        state.audio.previous().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn set_repeat_mode(state: State<'_, AppState>, mode: RepeatMode) -> Result<(), String> {
        state.audio.set_repeat_mode(mode).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn set_shuffle(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
        state.audio.set_shuffle(enabled).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn set_crossfade(state: State<'_, AppState>, duration: u64) -> Result<(), String> {
        state.audio.set_crossfade(duration).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn set_equalizer(
        state: State<'_, AppState>,
        enabled: bool,
        bands: Option<Vec<f32>>,
        preset: Option<EqualizerPreset>,
    ) -> Result<(), String> {
        state.audio.set_equalizer(enabled, bands, preset).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_player_state(state: State<'_, AppState>) -> Result<PlayerState, String> {
        state.audio.get_state().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_queue(state: State<'_, AppState>) -> Result<Vec<Track>, String> {
        state.audio.get_queue().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn add_to_queue(state: State<'_, AppState>, track: Track) -> Result<(), String> {
        state.audio.add_to_queue(track).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn remove_from_queue(state: State<'_, AppState>, index: usize) -> Result<(), String> {
        state.audio.remove_from_queue(index).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn clear_queue(state: State<'_, AppState>) -> Result<(), String> {
        state.audio.clear_queue().await.map_err(|e| e.to_string())
    }
}

mod source {
    use super::*;

    #[tauri::command]
    pub async fn search(
        state: State<'_, AppState>,
        query: String,
        types: Vec<SearchType>,
        limit: usize,
        offset: usize,
        sources: Option<Vec<SourceId>>,
    ) -> Result<SearchResult, String> {
        let search_query = SearchQuery {
            query,
            types,
            limit,
            offset,
            sources,
        };
        state.sources.search(search_query).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_track(
        state: State<'_, AppState>,
        source: SourceId,
        id: String,
    ) -> Result<Option<Track>, String> {
        state.sources.get_track(source, &id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_album(
        state: State<'_, AppState>,
        source: SourceId,
        id: String,
    ) -> Result<Option<Album>, String> {
        state.sources.get_album(source, &id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_artist(
        state: State<'_, AppState>,
        source: SourceId,
        id: String,
    ) -> Result<Option<Artist>, String> {
        state.sources.get_artist(source, &id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_playlist(
        state: State<'_, AppState>,
        source: SourceId,
        id: String,
    ) -> Result<Option<Playlist>, String> {
        state.sources.get_playlist(source, &id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_recommendations(
        state: State<'_, AppState>,
        seed_tracks: Vec<String>,
        seed_artists: Vec<String>,
        seed_genres: Vec<String>,
        limit: usize,
    ) -> Result<Vec<Track>, String> {
        state.sources.get_recommendations(seed_tracks, seed_artists, seed_genres, limit).await
            .map_err(|e| e.to_string())
    }
}

mod auth {
    use super::*;

    #[tauri::command]
    pub async fn connect_source(
        state: State<'_, AppState>,
        source: SourceId,
    ) -> Result<(), String> {
        state.auth.connect(source).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn disconnect_source(
        state: State<'_, AppState>,
        source: SourceId,
    ) -> Result<(), String> {
        state.auth.disconnect(source).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn refresh_auth(
        state: State<'_, AppState>,
        source: SourceId,
    ) -> Result<(), String> {
        state.auth.refresh(source).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_auth_state(
        state: State<'_, AppState>,
        source: SourceId,
    ) -> Result<AuthState, String> {
        state.auth.get_state(source).await.map_err(|e| e.to_string())
    }
}

mod library {
    use super::*;

    #[tauri::command]
    pub async fn scan_folder(
        state: State<'_, AppState>,
        folder_id: String,
        action: ScanAction,
    ) -> Result<(), String> {
        state.library.scan_folder(&folder_id, action).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn add_library_folder(
        state: State<'_, AppState>,
        folder: LibraryFolder,
    ) -> Result<(), String> {
        state.library.add_folder(folder).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn remove_library_folder(
        state: State<'_, AppState>,
        folder_id: String,
    ) -> Result<(), String> {
        state.library.remove_folder(&folder_id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn enable_library_folder(
        state: State<'_, AppState>,
        folder_id: String,
    ) -> Result<(), String> {
        state.library.enable_folder(&folder_id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn disable_library_folder(
        state: State<'_, AppState>,
        folder_id: String,
    ) -> Result<(), String> {
        state.library.disable_folder(&folder_id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_library_folders(state: State<'_, AppState>) -> Result<Vec<LibraryFolder>, String> {
        state.library.get_folders().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_local_tracks(
        state: State<'_, AppState>,
        query: Option<String>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Track>, String> {
        state.library.get_tracks(query, limit, offset).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_local_albums(
        state: State<'_, AppState>,
        query: Option<String>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Album>, String> {
        state.library.get_albums(query, limit, offset).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_local_artists(
        state: State<'_, AppState>,
        query: Option<String>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Artist>, String> {
        state.library.get_artists(query, limit, offset).await.map_err(|e| e.to_string())
    }
}

mod settings {
    use super::*;

    #[tauri::command]
    pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
        state.settings.get().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn update_settings(
        state: State<'_, AppState>,
        settings: PartialAppSettings,
    ) -> Result<(), String> {
        state.settings.update(settings).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn reset_settings(state: State<'_, AppState>) -> Result<(), String> {
        state.settings.reset().await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn update_hotkeys(
        state: State<'_, AppState>,
        hotkeys: HotkeyConfig,
        app_handle: AppHandle,
    ) -> Result<(), String> {
        state.settings.update_hotkeys(hotkeys).await?;
        // Re-register global shortcuts
        let new_shortcuts = state.settings.get().await.hotkeys.clone();
        setup_global_shortcuts(app_handle, state.inner().clone(), new_shortcuts).await
            .map_err(|e| e.to_string())
    }

    async fn setup_global_shortcuts(
        app_handle: AppHandle,
        state: AppState,
        shortcuts: HotkeyConfig,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let global_shortcut = app_handle.global_shortcut();

        // Unregister all existing
        global_shortcut.unregister_all()?;

        // Play/Pause
        if let Ok(shortcut) = parse_shortcut(&shortcuts.play_pause) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, _state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.toggle_play_pause().await;
                });
            })?;
        }

        // Next track
        if let Ok(shortcut) = parse_shortcut(&shortcuts.next) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, _state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.next().await;
                });
            })?;
        }

        // Previous track
        if let Ok(shortcut) = parse_shortcut(&shortcuts.previous) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, _state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.previous().await;
                });
            })?;
        }

        // Seek forward
        if let Ok(shortcut) = parse_shortcut(&shortcuts.seek_forward) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.seek_relative(10000).await; // 10 seconds
                });
            })?;
        }

        // Seek backward
        if let Ok(shortcut) = parse_shortcut(&shortcuts.seek_backward) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.seek_relative(-10000).await;
                });
            })?;
        }

        // Volume up
        if let Ok(shortcut) = parse_shortcut(&shortcuts.volume_up) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.adjust_volume(0.1).await;
                });
            })?;
        }

        // Volume down
        if let Ok(shortcut) = parse_shortcut(&shortcuts.volume_down) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.adjust_volume(-0.1).await;
                });
            })?;
        }

        // Mute
        if let Ok(shortcut) = parse_shortcut(&shortcuts.mute) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = audio.toggle_mute().await;
                });
            })?;
        }

        // Toggle shuffle
        if let Ok(shortcut) = parse_shortcut(&shortcuts.toggle_shuffle) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let current = audio.get_state().await.unwrap_or_default();
                    let _ = audio.set_shuffle(!current.shuffle).await;
                });
            })?;
        }

        // Toggle repeat
        if let Ok(shortcut) = parse_shortcut(&shortcuts.toggle_repeat) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
                let audio = state.audio.clone();
                tauri::async_runtime::spawn(async move {
                    let current = audio.get_state().await.unwrap_or_default();
                    let next = match current.repeat {
                        RepeatMode::Off => RepeatMode::Queue,
                        RepeatMode::Queue => RepeatMode::Track,
                        RepeatMode::Track => RepeatMode::Off,
                    };
                    let _ = audio.set_repeat_mode(next).await;
                });
            })?;
        }

        // Open search
        if let Ok(shortcut) = parse_shortcut(&shortcuts.open_search) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |app, _shortcut, _state| {
                let window = app.get_webview_window("main").unwrap();
                let _ = window.show();
                let _ = window.set_focus();
                let _ = window.emit("open-search", ());
            })?;
        }

        // Toggle mini player
        if let Ok(shortcut) = parse_shortcut(&shortcuts.toggle_mini_player) {
            global_shortcut.register(shortcut)?;
            global_shortcut.on_shortcut(shortcut, move |app, _shortcut, _state| {
                let window = app.get_webview_window("main").unwrap();
                let _ = window.emit("toggle-mini-player", ());
            })?;
        }

        Ok(())
    }

    fn parse_shortcut(shortcut_str: &str) -> Result<tauri_plugin_global_shortcut::Shortcut, Box<dyn std::error::Error>> {
        let parts: Vec<&str> = shortcut_str.split('+').collect();
        let mut modifiers = Modifiers::empty();
        let mut code = None;

        for part in parts {
            match part.trim().to_lowercase().as_str() {
                "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
                "alt" | "option" => modifiers |= Modifiers::ALT,
                "shift" => modifiers |= Modifiers::SHIFT,
                "meta" | "cmd" | "command" | "super" => modifiers |= Modifiers::SUPER,
                key => {
                    code = Some(Code::from(key));
                }
            }
        }

        Ok(tauri_plugin_global_shortcut::Shortcut::new(modifiers, code.unwrap_or(Code::KeyK)))
    }
}

mod playlist {
    use super::*;

    #[tauri::command]
    pub async fn create_playlist(
        state: State<'_, AppState>,
        name: String,
        description: Option<String>,
    ) -> Result<Playlist, String> {
        state.library.create_playlist(name, description).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn delete_playlist(
        state: State<'_, AppState>,
        playlist_id: String,
    ) -> Result<(), String> {
        state.library.delete_playlist(&playlist_id).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn add_to_playlist(
        state: State<'_, AppState>,
        playlist_id: String,
        track_ids: Vec<String>,
    ) -> Result<(), String> {
        state.library.add_to_playlist(&playlist_id, track_ids).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn remove_from_playlist(
        state: State<'_, AppState>,
        playlist_id: String,
        track_ids: Vec<String>,
    ) -> Result<(), String> {
        state.library.remove_from_playlist(&playlist_id, track_ids).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn get_playlists(state: State<'_, AppState>) -> Result<Vec<Playlist>, String> {
        state.library.get_playlists().await.map_err(|e| e.to_string())
    }
}

mod scrobble {
    use super::*;

    #[tauri::command]
    pub async fn scrobble_track(
        state: State<'_, AppState>,
        track: Track,
        timestamp: u64,
    ) -> Result<(), String> {
        state.sources.scrobble(track, timestamp).await.map_err(|e| e.to_string())
    }
}

mod utility {
    use super::*;

    #[tauri::command]
    pub async fn open_external(url: String) -> Result<(), String> {
        tauri::plugin_opener::open_url(url, None::<String>).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn show_in_folder(path: String) -> Result<(), String> {
        tauri::plugin_shell::open(path, None::<String>).await.map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn minimize_to_tray(window: Window) -> Result<(), String> {
        window.hide().map_err(|e| e.to_string())
    }

    #[tauri::command]
    pub async fn quit_app(app_handle: AppHandle) -> Result<(), String> {
        app_handle.exit(0);
        Ok(())
    }
}

// Additional types needed for commands
#[derive(serde::Deserialize, serde::Serialize, Clone, Debug, Default)]
pub struct PartialAppSettings {
    pub language: Option<String>,
    pub theme: Option<String>,
    pub start_minimized: Option<bool>,
    pub minimize_to_tray: Option<bool>,
    pub close_to_tray: Option<bool>,
    pub default_volume: Option<f32>,
    pub crossfade_duration: Option<u64>,
    pub gapless_playback: Option<bool>,
    pub normalize_volume: Option<bool>,
    pub equalizer_enabled: Option<bool>,
    pub equalizer_preset: Option<EqualizerPreset>,
    pub equalizer_bands: Option<Vec<f32>>,
    pub spotify_enabled: Option<bool>,
    pub lastfm_enabled: Option<bool>,
    pub lastfm_api_key: Option<String>,
    pub local_folders: Option<Vec<LibraryFolder>>,
    pub reduced_motion: Option<bool>,
    pub reduced_transparency: Option<bool>,
    pub high_contrast: Option<bool>,
    pub compact_mode: Option<bool>,
    pub show_mini_player: Option<bool>,
    pub desktop_notifications: Option<bool>,
    pub scrobble_notifications: Option<bool>,
    pub hotkeys: Option<HotkeyConfig>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
#[serde(tag = "type")]
pub enum AuthState {
    Spotify(SpotifyAuthState),
    LastFm(LastFmAuthState),
    Local,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct SpotifyAuthState {
    pub connected: bool,
    pub tokens: Option<AuthTokens>,
    pub user: Option<SpotifyUser>,
    pub error: Option<String>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct SpotifyUser {
    pub id: String,
    pub display_name: String,
    pub email: String,
    pub images: Vec<Image>,
    pub country: String,
    pub product: String,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct Image {
    pub url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct LastFmAuthState {
    pub connected: bool,
    pub api_key: Option<String>,
    pub session_key: Option<String>,
    pub user: Option<LastFmUser>,
    pub error: Option<String>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct LastFmUser {
    pub name: String,
    pub real_name: Option<String>,
    pub image: Vec<LastFmImage>,
    pub url: String,
    pub playcount: u64,
    pub registered: LastFmRegistered,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct LastFmImage {
    #[serde(rename = "#text")]
    pub text: String,
    pub size: String,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
pub struct LastFmRegistered {
    #[serde(rename = "#text")]
    pub text: String,
    pub unixtime: String,
}

#[derive(serde::Deserialize, serde::Serialize, Clone, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ScanAction {
    Start,
    Stop,
    Refresh,
}