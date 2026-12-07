mod capture;
mod models;
mod ocr;
mod storage;
mod translator;
mod updater;
mod worker;

use crate::capture::{exclude_window_from_capture, list_windows as win_list_windows};
use crate::models::{
    AppSettings, DownloadedUpdate, GameProfile, HistoryItem, PipelineStatus, TranslatedBlock,
    UpdateCheckResult, WindowInfo,
};
use crate::storage::Storage;
use crate::translator::TranslatorClient;
use crate::worker::{
    run_capture_cycle, spawn_capture_worker, sync_overlay_window_bounds, translate_and_record,
    AppState, RuntimeState,
};
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[tauri::command]
fn get_app_version() -> String {
    updater::CURRENT_VERSION.to_string()
}

#[tauri::command]
fn get_settings(state: State<'_, Arc<AppState>>) -> Result<AppSettings, String> {
    state.storage.get_settings()
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    settings: AppSettings,
) -> Result<(), String> {
    state.storage.save_settings(&settings)?;
    let _ = app.emit("settings-updated", &settings);
    let _ = app.emit("pipeline-status", state.snapshot_status());
    Ok(())
}

#[tauri::command]
fn list_profiles(state: State<'_, Arc<AppState>>) -> Result<Vec<GameProfile>, String> {
    state.storage.list_profiles()
}

#[tauri::command]
fn save_profile(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    profile: GameProfile,
) -> Result<(), String> {
    state.storage.upsert_profile(&profile)?;
    if let Ok(mut rt) = state.runtime.lock() {
        rt.last_frames.clear();
        rt.last_texts.clear();
    }
    let _ = app.emit("profiles-updated", ());
    Ok(())
}

#[tauri::command]
fn delete_profile(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    id: String,
) -> Result<(), String> {
    state.storage.delete_profile(&id)?;
    let _ = app.emit("profiles-updated", ());
    Ok(())
}

#[tauri::command]
fn list_windows() -> Vec<WindowInfo> {
    worker::apply_window_list_filter(win_list_windows())
}

#[tauri::command]
fn set_target_window(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    hwnd: Option<isize>,
) -> Result<PipelineStatus, String> {
    {
        let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
        rt.target_hwnd = hwnd;
        rt.last_frames.clear();
        rt.last_texts.clear();
    }
    sync_overlay_window_bounds(&app, hwnd);
    let status = state.snapshot_status();
    let _ = app.emit("pipeline-status", &status);
    Ok(status)
}

#[tauri::command]
fn get_status(state: State<'_, Arc<AppState>>) -> PipelineStatus {
    state.snapshot_status()
}

#[tauri::command]
fn set_capture_running(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    running: bool,
) -> Result<PipelineStatus, String> {
    let target_hwnd = {
        let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
        rt.is_running = running;
        if running {
            rt.overlay_visible = true;
            rt.last_error = None;
        }
        rt.target_hwnd
    };

    if running {
        if let Some(overlay) = app.get_webview_window("overlay") {
            sync_overlay_window_bounds(&app, target_hwnd);
            let interactive = state
                .runtime
                .lock()
                .map(|r| r.interactive_mode)
                .unwrap_or(false);
            let _ = overlay.set_ignore_cursor_events(!interactive);
            let _ = overlay.show();
        }
    }

    let status = state.snapshot_status();
    let _ = app.emit("pipeline-status", &status);
    Ok(status)
}

#[tauri::command]
fn set_overlay_visible(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    visible: bool,
) -> Result<PipelineStatus, String> {
    let (target_hwnd, interactive) = {
        let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
        rt.overlay_visible = visible;
        (rt.target_hwnd, rt.interactive_mode)
    };
    if let Some(overlay) = app.get_webview_window("overlay") {
        if visible {
            sync_overlay_window_bounds(&app, target_hwnd);
            let _ = overlay.set_ignore_cursor_events(!interactive);
            let _ = overlay.show();
        } else {
            let _ = overlay.hide();
        }
    }
    let status = state.snapshot_status();
    let _ = app.emit("pipeline-status", &status);
    Ok(status)
}

#[tauri::command]
fn set_overlay_interactive(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    interactive: bool,
) -> Result<PipelineStatus, String> {
    let target_hwnd = {
        let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
        rt.interactive_mode = interactive;
        if interactive {
            rt.overlay_visible = true;
        }
        rt.target_hwnd
    };
    if let Some(overlay) = app.get_webview_window("overlay") {
        if interactive {
            sync_overlay_window_bounds(&app, target_hwnd);
            let _ = overlay.show();
            let _ = overlay.set_focus();
        }
        let _ = overlay.set_ignore_cursor_events(!interactive);
    }
    let status = state.snapshot_status();
    let _ = app.emit("pipeline-status", &status);
    Ok(status)
}

#[tauri::command]
async fn trigger_lens_capture(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let target_hwnd = {
        let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
        rt.overlay_visible = true;
        rt.target_hwnd
    };
    if let Some(overlay) = app.get_webview_window("overlay") {
        sync_overlay_window_bounds(&app, target_hwnd);
        let _ = overlay.set_ignore_cursor_events(true);
        let _ = overlay.show();
    }
    run_capture_cycle(&app, state.inner(), true).await
}

#[tauri::command]
fn list_history(
    state: State<'_, Arc<AppState>>,
    limit: Option<usize>,
) -> Result<Vec<HistoryItem>, String> {
    state.storage.list_history(limit.unwrap_or(100))
}

#[tauri::command]
fn clear_history(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    state.storage.clear_history()
}

#[tauri::command]
fn get_cache_count(state: State<'_, Arc<AppState>>) -> Result<u64, String> {
    state.storage.cache_count()
}

#[tauri::command]
async fn test_translate(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    text: String,
) -> Result<TranslatedBlock, String> {
    let settings = state.storage.get_settings()?;
    let profile = state
        .storage
        .get_profile(&settings.active_profile_id)?
        .ok_or_else(|| "Active profile not found".to_string())?;

    let block = translate_and_record(
        state.inner(),
        &settings,
        &profile,
        "Тестовая панель",
        "manual-test",
        "manual-test",
        &text,
        0.2,
        0.75,
        0.6,
        0.15,
        None,
        None,
        None,
    )
    .await?;

    let _ = app.emit("pipeline-status", state.snapshot_status());
    Ok(block)
}

#[tauri::command]
async fn check_updates(
    state: State<'_, Arc<AppState>>,
    custom_url: Option<String>,
) -> Result<UpdateCheckResult, String> {
    let url = match custom_url {
        Some(u) if !u.trim().is_empty() => u,
        _ => state.storage.get_settings()?.update_channel_url,
    };
    updater::check_for_updates(&url).await
}

#[tauri::command]
async fn download_update(
    app: AppHandle,
    download_url: String,
    asset_name: Option<String>,
    expected_sha256: Option<String>,
) -> Result<DownloadedUpdate, String> {
    updater::download_and_verify_update(
        &app,
        &download_url,
        asset_name.as_deref(),
        expected_sha256.as_deref(),
    )
    .await
}

#[tauri::command]
fn install_update(app: AppHandle, installer_path: String) -> Result<(), String> {
    updater::launch_verified_installer(&app, &installer_path)
}

fn show_dashboard_window(app: &AppHandle) {
    if let Some(dash) = app.get_webview_window("dashboard") {
        let _ = dash.unminimize();
        let _ = dash.show();
        let _ = dash.set_focus();
    }
}

fn toggle_capture_action(app: &AppHandle, state: &Arc<AppState>) {
    let next = !state.runtime.lock().map(|r| r.is_running).unwrap_or(false);
    let target_hwnd = if let Ok(mut rt) = state.runtime.lock() {
        rt.is_running = next;
        if next {
            rt.overlay_visible = true;
            rt.last_error = None;
        }
        rt.target_hwnd
    } else {
        None
    };
    if next {
        if let Some(overlay) = app.get_webview_window("overlay") {
            sync_overlay_window_bounds(app, target_hwnd);
            let _ = overlay.set_ignore_cursor_events(true);
            let _ = overlay.show();
        }
    }
    let _ = app.emit("pipeline-status", state.snapshot_status());
}

fn toggle_interactive_action(app: &AppHandle, state: &Arc<AppState>) {
    let (next_interactive, target_hwnd) = if let Ok(mut rt) = state.runtime.lock() {
        rt.interactive_mode = !rt.interactive_mode;
        if rt.interactive_mode {
            rt.overlay_visible = true;
        }
        (rt.interactive_mode, rt.target_hwnd)
    } else {
        (false, None)
    };
    if let Some(overlay) = app.get_webview_window("overlay") {
        if next_interactive {
            sync_overlay_window_bounds(app, target_hwnd);
            let _ = overlay.show();
            let _ = overlay.set_focus();
        }
        let _ = overlay.set_ignore_cursor_events(!next_interactive);
    }
    let _ = app.emit("pipeline-status", state.snapshot_status());
}

fn toggle_overlay_action(app: &AppHandle, state: &Arc<AppState>) {
    let (next_visible, target_hwnd, interactive) = if let Ok(mut rt) = state.runtime.lock() {
        rt.overlay_visible = !rt.overlay_visible;
        (rt.overlay_visible, rt.target_hwnd, rt.interactive_mode)
    } else {
        (false, None, false)
    };
    if let Some(overlay) = app.get_webview_window("overlay") {
        if next_visible {
            sync_overlay_window_bounds(app, target_hwnd);
            let _ = overlay.set_ignore_cursor_events(!interactive);
            let _ = overlay.show();
        } else {
            let _ = overlay.hide();
        }
    }
    let _ = app.emit("pipeline-status", state.snapshot_status());
}

fn toggle_dashboard_action(app: &AppHandle) {
    if let Some(dash) = app.get_webview_window("dashboard") {
        if dash.is_visible().unwrap_or(false) {
            let _ = dash.hide();
        } else {
            show_dashboard_window(app);
        }
    }
}

fn resolve_db_path() -> std::path::PathBuf {
    #[cfg(windows)]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return std::path::PathBuf::from(appdata)
            .join("dev.veyra.translator")
            .join("veyra.db");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return std::path::PathBuf::from(home)
            .join(".local/share/dev.veyra.translator")
            .join("veyra.db");
    }
    std::env::temp_dir().join("veyra.db")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let storage = Arc::new(Storage::open(resolve_db_path()).expect("Failed to open Veyra SQLite DB"));
    let translator = Arc::new(TranslatorClient::new());
    let app_state = Arc::new(AppState {
        storage,
        translator,
        runtime: Arc::new(Mutex::new(RuntimeState::new())),
    });

    tauri::Builder::default()
        .manage(app_state.clone())
        .setup(move |app| {

            if let Some(overlay) = app.get_webview_window("overlay") {
                let _ = overlay.set_ignore_cursor_events(true);
                #[cfg(windows)]
                if let Ok(hwnd) = overlay.hwnd() {
                    exclude_window_from_capture(hwnd.0 as isize);
                }
            }

            // Rich, polished Windows system tray with crisp transparent icon
            let show_item =
                MenuItem::with_id(app, "show_dash", "Открыть панель Veyra", true, None::<&str>)?;
            let toggle_cap_item = MenuItem::with_id(
                app,
                "toggle_cap",
                "Старт / Пауза перевода (Alt+T)",
                true,
                None::<&str>,
            )?;
            let lens_item = MenuItem::with_id(
                app,
                "lens_cap",
                "Линза под курсором (Alt+L)",
                true,
                None::<&str>,
            )?;
            let zones_item = MenuItem::with_id(
                app,
                "toggle_zones",
                "Настроить рамки поверх игры (Alt+I)",
                true,
                None::<&str>,
            )?;
            let overlay_item = MenuItem::with_id(
                app,
                "toggle_overlay",
                "Показать / скрыть оверлей",
                true,
                None::<&str>,
            )?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "Выход из Veyra", true, None::<&str>)?;

            let tray_menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &toggle_cap_item,
                    &lens_item,
                    &zones_item,
                    &overlay_item,
                    &sep,
                    &quit_item,
                ],
            )?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&tray_menu)
                .show_menu_on_left_click(false)
                .tooltip("Veyra — Игровой оверлей-переводчик");

            if let Ok(tray_img) = Image::from_bytes(include_bytes!("../icons/tray-icon.png")) {
                tray_builder = tray_builder.icon(tray_img);
            } else if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            tray_builder
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_dashboard_window(tray.app_handle());
                    }
                })
                .on_menu_event(|app_handle, event| {
                    let state = app_handle.state::<Arc<AppState>>();
                    match event.id.as_ref() {
                        "show_dash" => show_dashboard_window(app_handle),
                        "toggle_cap" => toggle_capture_action(app_handle, state.inner()),
                        "lens_cap" => {
                            let h = app_handle.clone();
                            let st = state.inner().clone();
                            tauri::async_runtime::spawn(async move {
                                if let Some(overlay) = h.get_webview_window("overlay") {
                                    sync_overlay_window_bounds(&h, None);
                                    let _ = overlay.set_ignore_cursor_events(true);
                                    let _ = overlay.show();
                                }
                                let _ = run_capture_cycle(&h, &st, true).await;
                            });
                        }
                        "toggle_zones" => toggle_interactive_action(app_handle, state.inner()),
                        "toggle_overlay" => toggle_overlay_action(app_handle, state.inner()),
                        "quit" => app_handle.exit(0),
                        _ => {}
                    }
                })
                .build(app)?;

            let sc_alt_t = Shortcut::from_str("Alt+T").ok();
            let sc_alt_l = Shortcut::from_str("Alt+L").ok();
            let sc_alt_i = Shortcut::from_str("Alt+I").ok();
            let sc_ctrl_shift_t = Shortcut::from_str("Ctrl+Shift+T").ok();

            let shortcut_state = app_state.clone();
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(move |app_handle, shortcut, event| {
                        if event.state() != ShortcutState::Pressed {
                            return;
                        }
                        let id = shortcut.id();
                        if sc_alt_t.map(|s| s.id() == id).unwrap_or(false) {
                            toggle_capture_action(app_handle, &shortcut_state);
                        } else if sc_alt_i.map(|s| s.id() == id).unwrap_or(false) {
                            toggle_interactive_action(app_handle, &shortcut_state);
                        } else if sc_alt_l.map(|s| s.id() == id).unwrap_or(false) {
                            let h = app_handle.clone();
                            let st = shortcut_state.clone();
                            tauri::async_runtime::spawn(async move {
                                if let Some(overlay) = h.get_webview_window("overlay") {
                                    sync_overlay_window_bounds(&h, None);
                                    let _ = overlay.set_ignore_cursor_events(true);
                                    let _ = overlay.show();
                                }
                                let _ = run_capture_cycle(&h, &st, true).await;
                            });
                        } else if sc_ctrl_shift_t.map(|s| s.id() == id).unwrap_or(false) {
                            toggle_dashboard_action(app_handle);
                        }
                    })
                    .build(),
            )?;

            let gs = app.global_shortcut();
            let _ = gs.register("Alt+T");
            let _ = gs.register("Alt+L");
            let _ = gs.register("Alt+I");
            let _ = gs.register("Ctrl+Shift+T");

            spawn_capture_worker(app.handle().clone(), app_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_version,
            get_settings,
            save_settings,
            list_profiles,
            save_profile,
            delete_profile,
            list_windows,
            set_target_window,
            get_status,
            set_capture_running,
            set_overlay_visible,
            set_overlay_interactive,
            trigger_lens_capture,
            list_history,
            clear_history,
            get_cache_count,
            test_translate,
            check_updates,
            download_update,
            install_update,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
