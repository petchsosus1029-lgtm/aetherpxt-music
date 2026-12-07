//! Liquid Glass Player - Tauri v2 Application Entry Point
//!
//! Cross-platform music player with Liquid Glass (iOS 26) aesthetics.
//! Supports Spotify, Last.fm, and local file playback.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    Manager, Runtime, WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, ShortcutState};
use tauri_plugin_log::{Target, TargetKind};
use tauri_plugin_positioner::{Position, WindowExt};
use tracing::{error, info, warn};

mod commands;
mod audio;
mod sources;
mod library;
mod settings;
mod database;
mod auth;

use commands::*;
use audio::AudioEngine;
use sources::SourceManager;
use library::LibraryManager;
use settings::SettingsManager;
use database::Database;
use auth::AuthManager;

/// Application state shared across all components
#[derive(Clone)]
pub struct AppState {
    pub audio: Arc<AudioEngine>,
    pub sources: Arc<SourceManager>,
    pub library: Arc<LibraryManager>,
    pub settings: Arc<SettingsManager>,
    pub database: Arc<Database>,
    pub auth: Arc<AuthManager>,
}

impl AppState {
    pub async fn new(app_handle: tauri::AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let database = Arc::new(Database::new(&app_handle).await?);
        let settings = Arc::new(SettingsManager::new(database.clone()).await?);
        let audio = Arc::new(AudioEngine::new(settings.clone()).await?);
        let auth = Arc::new(AuthManager::new(database.clone(), settings.clone()).await?);
        let sources = Arc::new(SourceManager::new(auth.clone(), settings.clone()).await?);
        let library = Arc::new(LibraryManager::new(database.clone(), settings.clone()).await?);

        // Initialize sources
        sources.initialize().await?;

        // Start background tasks
        start_background_tasks(app_handle.clone(), sources.clone(), library.clone(), audio.clone()).await?;

        Ok(Self {
            audio,
            sources,
            library,
            settings,
            database,
            auth,
        })
    }
}

async fn start_background_tasks(
    app_handle: tauri::AppHandle,
    sources: Arc<SourceManager>,
    library: Arc<LibraryManager>,
    audio: Arc<AudioEngine>,
) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle_clone = app_handle.clone();

    // Periodic playback position updates
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(500));
        loop {
            interval.tick().await;
            if let Ok(state) = audio.get_state().await {
                let _ = app_handle_clone.emit("playback-position", serde_json::json!({
                    "position": state.position,
                    "duration": state.duration
                }));
            }
        }
    });

    // Token refresh for Spotify
    let auth_manager = sources.auth_manager();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(300)); // 5 min
        loop {
            interval.tick().await;
            if let Err(e) = auth_manager.refresh_if_needed().await {
                warn!("Token refresh failed: {}", e);
            }
        }
    });

    // Library scanning
    let library_clone = library.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(3600)); // 1 hour
        loop {
            interval.tick().await;
            if let Err(e) = library_clone.scan_enabled_folders().await {
                warn!("Library scan failed: {}", e);
            }
        }
    });

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tauri=warn,wgpu=warn".into()),
        )
        .with_target(false)
        .compact()
        .init();

    info!("Starting Liquid Glass Player v{}", env!("CARGO_PKG_VERSION"));

    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new()
            .targets([
                Target::new(TargetKind::Stdout),
                Target::new(TargetKind::LogDir { file_name: Some("app.log".to_string()) }),
                Target::new(TargetKind::Webview),
            ])
            .level(log::LevelFilter::Info)
            .build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_tray_icon::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_deep_link::init())
        .setup(|app| {
            let app_handle = app.handle().clone();

            // Create application state
            let state = tauri::async_runtime::block_on(async {
                AppState::new(app_handle.clone()).await
            })?;

            app.manage(state.clone());

            // Setup system tray
            setup_tray(app_handle.clone(), state.clone())?;

            // Setup global shortcuts
            setup_global_shortcuts(app_handle.clone(), state.clone())?;

            // Setup main window
            setup_main_window(app_handle.clone())?;

            // Set activation policy on macOS
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Regular);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Audio commands
            play,
            pause,
            stop,
            seek,
            set_volume,
            set_muted,
            next_track,
            previous_track,
            set_repeat_mode,
            set_shuffle,
            set_crossfade,
            set_equalizer,
            get_player_state,
            get_queue,
            add_to_queue,
            remove_from_queue,
            clear_queue,
            // Source commands
            search,
            get_track,
            get_album,
            get_artist,
            get_playlist,
            get_recommendations,
            // Auth commands
            connect_source,
            disconnect_source,
            refresh_auth,
            get_auth_state,
            // Library commands
            scan_folder,
            add_library_folder,
            remove_library_folder,
            enable_library_folder,
            disable_library_folder,
            get_library_folders,
            get_local_tracks,
            get_local_albums,
            get_local_artists,
            // Settings commands
            get_settings,
            update_settings,
            reset_settings,
            // Playlist commands
            create_playlist,
            delete_playlist,
            add_to_playlist,
            remove_from_playlist,
            get_playlists,
            // Scrobbling
            scrobble_track,
            // Utilities
            open_external,
            show_in_folder,
            minimize_to_tray,
            quit_app,
        ])
        .on_window_event(|window, event| {
            match event {
                tauri::WindowEvent::CloseRequested { api, .. } => {
                    let settings = window.state::<Arc<SettingsManager>>();
                    let minimize_to_tray = tauri::async_runtime::block_on(async {
                        settings.get().await.minimize_to_tray
                    });
                    if minimize_to_tray {
                        window.hide().unwrap();
                        api.prevent_close();
                    }
                }
                tauri::WindowEvent::Focused(focused) => {
                    if focused {
                        window.emit("window-focused", ()).unwrap();
                    }
                }
                _ => {}
            }
        })
        .run(tauri::generate_context!())
        .expect("Error running Tauri application");
}

fn setup_tray(app_handle: tauri::AppHandle, state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let show_item = MenuItem::with_id(app_handle, "show", "Show Player", true, None::<&str>)?;
    let play_pause_item = MenuItem::with_id(app_handle, "play_pause", "Play/Pause", true, None::<&str>)?;
    let next_item = MenuItem::with_id(app_handle, "next", "Next", true, None::<&str>)?;
    let prev_item = MenuItem::with_id(app_handle, "prev", "Previous", true, None::<&str>)?;
    let separator = MenuItem::separator(app_handle)?;
    let quit_item = MenuItem::with_id(app_handle, "quit", "Quit", true, None::<&str>)?;

    let menu = Menu::with_items(app_handle, &[
        &show_item,
        &separator,
        &play_pause_item,
        &next_item,
        &prev_item,
        &separator,
        &quit_item,
    ])?;

    TrayIconBuilder::with_id("main")
        .icon(app_handle.default_window_icon().cloned().unwrap())
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_tray_icon_event(move |tray, event| {
            match event {
                TrayIconEvent::Click { button: tauri::tray::MouseButton::Left, .. } => {
                    let window = tray.app_handle().get_webview_window("main").unwrap();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                TrayIconEvent::DoubleClick { .. } => {
                    let window = tray.app_handle().get_webview_window("main").unwrap();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                _ => {}
            }
        })
        .on_menu_event(move |app, event| {
            match event.id.as_ref() {
                "show" => {
                    let window = app.get_webview_window("main").unwrap();
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                "play_pause" => {
                    let state = app.state::<AppState>();
                    let audio = state.audio.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = audio.toggle_play_pause().await;
                    });
                }
                "next" => {
                    let state = app.state::<AppState>();
                    let audio = state.audio.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = audio.next().await;
                    });
                }
                "prev" => {
                    let state = app.state::<AppState>();
                    let audio = state.audio.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = audio.previous().await;
                    });
                }
                "quit" => {
                    app.exit(0);
                }
                _ => {}
            }
        })
        .build(app_handle)?;

    Ok(())
}

fn setup_global_shortcuts(app_handle: tauri::AppHandle, state: AppState) -> Result<(), Box<dyn std::error::Error>> {
    let shortcuts = state.settings.get_blocking().hotkeys.clone();

    let global_shortcut = app_handle.global_shortcut();

    // Play/Pause
    if let Ok(shortcut) = parse_shortcut(&shortcuts.play_pause) {
        global_shortcut.register(shortcut)?;
        global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
            let audio = state.audio.clone();
            tauri::async_runtime::spawn(async move {
                let _ = audio.toggle_play_pause().await;
            });
        })?;
    }

    // Next track
    if let Ok(shortcut) = parse_shortcut(&shortcuts.next) {
        global_shortcut.register(shortcut)?;
        global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
            let audio = state.audio.clone();
            tauri::async_runtime::spawn(async move {
                let _ = audio.next().await;
            });
        })?;
    }

    // Previous track
    if let Ok(shortcut) = parse_shortcut(&shortcuts.previous) {
        global_shortcut.register(shortcut)?;
        global_shortcut.on_shortcut(shortcut, move |_app, _shortcut, state| {
            let audio = state.audio.clone();
            tauri::async_runtime::spawn(async move {
                let _ = audio.previous().await;
            });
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

fn setup_main_window(app_handle: tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let window = WebviewWindowBuilder::new(
        &app_handle,
        "main",
        tauri::WebviewUrl::App("index.html".into()),
    )
    .title("Liquid Glass Player")
    .inner_size(1200.0, 800.0)
    .min_inner_size(900.0, 600.0)
    .decorations(false)
    .transparent(true)
    .shadow(true)
    .resizable(true)
    .maximizable(true)
    .minimizable(true)
    .closable(true)
    .focused(true)
    .visible(true)
    .build()?;

    // Center window on screen
    let _ = window.center();

    Ok(())
}