use crate::capture::{
    capture_screen_region, exclude_window_from_capture, frame_diff_ratio, get_cursor_pos,
    get_foreground_window_info, get_primary_screen_size, get_window_rect_by_hwnd,
    is_desktop_or_shell_foreground, sample_box_colors,
};
use crate::models::{
    AppSettings, DisplayMode, GameProfile, PipelineStatus, TranslatedBlock,
    TranslationBatchEvent, WindowInfo,
};
use crate::ocr::{is_meaningful_game_text, merge_ar_lines, recognize_frame};
use crate::storage::Storage;
use crate::translator::TranslatorClient;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};

pub struct RuntimeState {
    pub is_running: bool,
    pub overlay_visible: bool,
    pub interactive_mode: bool,
    pub target_hwnd: Option<isize>,
    pub detected_game_title: Option<String>,
    pub detected_exe_name: Option<String>,
    pub cache_hits: u64,
    pub total_translations: u64,
    pub last_latency_ms: u64,
    pub last_error: Option<String>,
    pub recent_context: VecDeque<String>,
    pub last_frames: HashMap<String, Vec<u8>>,
    pub last_texts: HashMap<String, String>,
}

impl RuntimeState {
    pub fn new() -> Self {
        Self {
            is_running: false,
            overlay_visible: false,
            interactive_mode: false,
            target_hwnd: None,
            detected_game_title: None,
            detected_exe_name: None,
            cache_hits: 0,
            total_translations: 0,
            last_latency_ms: 0,
            last_error: None,
            recent_context: VecDeque::with_capacity(8),
            last_frames: HashMap::new(),
            last_texts: HashMap::new(),
        }
    }
}

pub struct AppState {
    pub storage: Arc<Storage>,
    pub translator: Arc<TranslatorClient>,
    pub runtime: Arc<Mutex<RuntimeState>>,
}

impl AppState {
    pub fn snapshot_status(&self) -> PipelineStatus {
        let settings = self.storage.get_settings().unwrap_or_default();
        let rt = self.runtime.lock().unwrap();
        let target_window = rt.target_hwnd.and_then(get_window_rect_by_hwnd);
        PipelineStatus {
            is_running: rt.is_running,
            overlay_visible: rt.overlay_visible,
            interactive_mode: rt.interactive_mode,
            target_window,
            active_profile_id: settings.active_profile_id,
            detected_game_title: rt.detected_game_title.clone(),
            detected_exe_name: rt.detected_exe_name.clone(),
            cache_hits: rt.cache_hits,
            total_translations: rt.total_translations,
            last_latency_ms: rt.last_latency_ms,
            last_error: rt.last_error.clone(),
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn spawn_capture_worker(app: AppHandle, state: Arc<AppState>) {
    tauri::async_runtime::spawn(async move {
        let mut tick: u64 = 0;
        loop {
            tick = tick.wrapping_add(1);
            let (is_running, poll_ms, auto_detect) = {
                let running = state.runtime.lock().map(|r| r.is_running).unwrap_or(false);
                let settings = state.storage.get_settings().unwrap_or_default();
                let poll = state
                    .storage
                    .get_profile(&settings.active_profile_id)
                    .ok()
                    .flatten()
                    .map(|p| p.poll_interval_ms.clamp(120, 2000))
                    .unwrap_or(280);
                (running, poll, settings.auto_detect_game)
            };

            if auto_detect && tick % 4 == 0 {
                if let Some(fg) = get_foreground_window_info() {
                    let changed = if let Ok(mut rt) = state.runtime.lock() {
                        let prev = rt.detected_exe_name.as_deref().unwrap_or("");
                        if prev != fg.exe_name && !fg.exe_name.is_empty() {
                            rt.detected_exe_name = Some(fg.exe_name.clone());
                            rt.detected_game_title = Some(fg.title.clone());
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    if changed {
                        let _ = app.emit("pipeline-status", state.snapshot_status());
                    }
                }
            }

            if is_running {
                if let Err(err) = run_capture_cycle(&app, &state, false).await {
                    if let Ok(mut rt) = state.runtime.lock() {
                        rt.last_error = Some(err);
                    }
                    let _ = app.emit("pipeline-status", state.snapshot_status());
                }
            }

            tokio::time::sleep(std::time::Duration::from_millis(poll_ms)).await;
        }
    });
}

pub async fn run_capture_cycle(
    app: &AppHandle,
    state: &Arc<AppState>,
    is_lens: bool,
) -> Result<(), String> {
    let mut settings = state.storage.get_settings()?;
    let profiles = state.storage.list_profiles()?;

    if settings.auto_detect_game && !is_lens {
        if let Some(fg) = get_foreground_window_info() {
            if !fg.exe_name.is_empty() {
                if let Ok(mut rt) = state.runtime.lock() {
                    rt.detected_exe_name = Some(fg.exe_name.clone());
                    rt.detected_game_title = Some(fg.title.clone());
                }
                if let Some(matched) = profiles.iter().find(|p| {
                    !p.exe_name.is_empty() && p.exe_name.eq_ignore_ascii_case(&fg.exe_name)
                }) {
                    if matched.id != settings.active_profile_id {
                        settings.active_profile_id = matched.id.clone();
                        let _ = state.storage.save_settings(&settings);
                        let _ = app.emit("settings-updated", &settings);
                    }
                }
            }
        }
    }

    let profile: GameProfile = profiles
        .into_iter()
        .find(|p| p.id == settings.active_profile_id)
        .or_else(|| state.storage.list_profiles().ok().and_then(|mut v| v.pop()))
        .ok_or_else(|| "No game profiles found".to_string())?;

    let (base_x, base_y, base_w, base_h, game_title): (i32, i32, i32, i32, String) = {
        let hwnd_opt = state.runtime.lock().ok().and_then(|r| r.target_hwnd);
        if let Some(win) = hwnd_opt.and_then(get_window_rect_by_hwnd) {
            (win.x, win.y, win.width, win.height, win.title)
        } else if !is_lens && is_desktop_or_shell_foreground() {
            // Never translate Windows Desktop icons / taskbar / Veyra itself, and clear stale AR cards
            let _ = app.emit(
                "translation-batch",
                &TranslationBatchEvent {
                    profile_id: settings.active_profile_id.clone(),
                    display_mode: DisplayMode::Ar,
                    blocks: vec![],
                    is_lens: false,
                },
            );
            return Ok(());
        } else if settings.auto_detect_game {
            if let Some(fg) = get_foreground_window_info() {
                (fg.x, fg.y, fg.width, fg.height, fg.title)
            } else {
                let (sw, sh) = get_primary_screen_size();
                (0, 0, sw, sh, "Весь экран".to_string())
            }
        } else {
            let (sw, sh) = get_primary_screen_size();
            (0, 0, sw, sh, "Весь экран".to_string())
        }
    };

    if is_lens {
        return run_lens_cycle(
            app,
            state,
            &settings,
            &profile,
            base_x,
            base_y,
            base_w,
            base_h,
            &game_title,
        )
        .await;
    }

    let mut speaker_text: Option<String> = None;
    let mut out_blocks: Vec<TranslatedBlock> = Vec::new();
    let mut any_roi_changed = false;

    for roi in &profile.rois {
        let rx = base_x + (roi.x * base_w as f64).round() as i32;
        let ry = base_y + (roi.y * base_h as f64).round() as i32;
        let rw = (roi.width * base_w as f64).round().max(16.0) as i32;
        let rh = (roi.height * base_h as f64).round().max(16.0) as i32;

        let frame = match capture_screen_region(rx, ry, rw, rh) {
            Ok(f) => f,
            Err(_) => continue,
        };

        let changed = {
            let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
            let prev = rt.last_frames.get(&roi.id);
            let ratio = prev.map(|p| frame_diff_ratio(p, &frame.bgra)).unwrap_or(1.0);
            if ratio >= 0.006 {
                rt.last_frames.insert(roi.id.clone(), frame.bgra.clone());
                true
            } else {
                false
            }
        };

        if !changed {
            continue;
        }
        any_roi_changed = true;

        let final_frame = if profile.debounce_ms > 0 {
            tokio::time::sleep(std::time::Duration::from_millis(profile.debounce_ms)).await;
            let f2 = capture_screen_region(rx, ry, rw, rh).unwrap_or(frame);
            if let Ok(mut rt) = state.runtime.lock() {
                rt.last_frames.insert(roi.id.clone(), f2.bgra.clone());
            }
            f2
        } else {
            frame
        };

        let raw_lines = recognize_frame(&final_frame, &profile.source_lang)?;
        let valid_lines: Vec<_> = raw_lines
            .into_iter()
            .filter(|l| is_meaningful_game_text(&l.text, &profile.source_lang, &profile.target_lang))
            .collect();

        if valid_lines.is_empty() {
            continue;
        }

        if roi.role == "speaker" {
            let joined = valid_lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
                .trim()
                .to_string();
            if !joined.is_empty() {
                speaker_text = Some(joined);
            }
            continue;
        }

        match profile.display_mode {
            DisplayMode::Ar => {
                let grouped = merge_ar_lines(valid_lines);
                let mut join_set = tokio::task::JoinSet::new();
                for (idx, line) in grouped.into_iter().take(8).enumerate() {
                    let st = state.clone();
                    let set_clone = settings.clone();
                    let prof_clone = profile.clone();
                    let title_clone = game_title.clone();
                    let id = format!("{}-{}", roi.id, idx);
                    let roi_id = roi.id.clone();
                    let rx = roi.x + line.x * roi.width;
                    let ry = roi.y + line.y * roi.height;
                    let rw = line.width * roi.width;
                    let rh = line.height * roi.height;
                    let (bg_c, fg_c) = sample_box_colors(
                        &final_frame,
                        line.x,
                        line.y,
                        line.width,
                        line.height,
                    );
                    join_set.spawn(async move {
                        translate_and_record(
                            &st,
                            &set_clone,
                            &prof_clone,
                            &title_clone,
                            &id,
                            &roi_id,
                            &line.text,
                            rx,
                            ry,
                            rw,
                            rh,
                            None,
                            Some(bg_c),
                            Some(fg_c),
                        )
                        .await
                    });
                }
                while let Some(res) = join_set.join_next().await {
                    if let Ok(Ok(block)) = res {
                        out_blocks.push(block);
                    }
                }
            }
            DisplayMode::Dock | DisplayMode::Lens => {
                let merged = valid_lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
                    .trim()
                    .to_string();
                if merged.chars().count() < 3 {
                    continue;
                }
                let unchanged_text = {
                    let mut rt = state.runtime.lock().map_err(|e| e.to_string())?;
                    let same = rt.last_texts.get(&roi.id).map(|t| t == &merged).unwrap_or(false);
                    if !same {
                        rt.last_texts.insert(roi.id.clone(), merged.clone());
                    }
                    same
                };
                if unchanged_text {
                    continue;
                }
                let block = translate_and_record(
                    state,
                    &settings,
                    &profile,
                    &game_title,
                    &roi.id,
                    &roi.id,
                    &merged,
                    roi.x,
                    roi.y,
                    roi.width,
                    roi.height,
                    speaker_text.clone(),
                    None,
                    None,
                )
                .await?;
                out_blocks.push(block);
            }
        }
    }

    // Always emit when ROI changed so stale AR cards clear cleanly if text disappeared
    if any_roi_changed {
        let batch = TranslationBatchEvent {
            profile_id: profile.id.clone(),
            display_mode: profile.display_mode.clone(),
            blocks: out_blocks,
            is_lens: false,
        };
        if let Ok(mut rt) = state.runtime.lock() {
            rt.last_error = None;
        }
        let _ = app.emit("translation-batch", &batch);
        let _ = app.emit("pipeline-status", state.snapshot_status());
    }

    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn run_lens_cycle(
    app: &AppHandle,
    state: &Arc<AppState>,
    settings: &AppSettings,
    profile: &GameProfile,
    base_x: i32,
    base_y: i32,
    base_w: i32,
    base_h: i32,
    game_title: &str,
) -> Result<(), String> {
    let (cx, cy) = get_cursor_pos();
    let lens_w = 540.min(base_w.max(200));
    let lens_h = 240.min(base_h.max(120));
    let rx = (cx - lens_w / 2).clamp(base_x, (base_x + base_w - lens_w).max(base_x));
    let ry = (cy - lens_h / 2).clamp(base_y, (base_y + base_h - lens_h).max(base_y));

    let frame = capture_screen_region(rx, ry, lens_w, lens_h)?;
    let ocr_lines: Vec<_> = recognize_frame(&frame, &profile.source_lang)?
        .into_iter()
        .filter(|l| is_meaningful_game_text(&l.text, &profile.source_lang, &profile.target_lang))
        .collect();
    if ocr_lines.is_empty() {
        return Ok(());
    }

    let merged = ocr_lines
        .iter()
        .map(|l| l.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();
    if merged.is_empty() {
        return Ok(());
    }

    let norm_x = ((rx - base_x) as f64 / base_w as f64).clamp(0.0, 0.85);
    let norm_y = ((ry - base_y) as f64 / base_h as f64).clamp(0.0, 0.85);
    let norm_w = (lens_w as f64 / base_w as f64).clamp(0.15, 0.7);
    let norm_h = (lens_h as f64 / base_h as f64).clamp(0.10, 0.5);

    let block = translate_and_record(
        state,
        settings,
        profile,
        game_title,
        "lens-cursor",
        "lens-cursor",
        &merged,
        norm_x,
        norm_y,
        norm_w,
        norm_h,
        None,
        None,
        None,
    )
    .await?;

    let batch = TranslationBatchEvent {
        profile_id: profile.id.clone(),
        display_mode: DisplayMode::Lens,
        blocks: vec![block],
        is_lens: true,
    };
    let _ = app.emit("translation-batch", &batch);
    let _ = app.emit("pipeline-status", state.snapshot_status());
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn translate_and_record(
    state: &Arc<AppState>,
    settings: &AppSettings,
    profile: &GameProfile,
    game_title: &str,
    id: &str,
    roi_id: &str,
    original: &str,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    speaker: Option<String>,
    bg_color: Option<String>,
    fg_color: Option<String>,
) -> Result<TranslatedBlock, String> {
    let started = Instant::now();
    let cached = state
        .storage
        .get_cached_translation(&profile.source_lang, &profile.target_lang, original)?;

    let (translated, from_cache, engine_used) = if let Some(hit) = cached {
        (hit, true, "Cache".to_string())
    } else {
        let context: Vec<String> = state
            .runtime
            .lock()
            .map(|r| r.recent_context.iter().cloned().collect())
            .unwrap_or_default();
        let out = state
            .translator
            .translate(
                original,
                &profile.source_lang,
                &profile.target_lang,
                settings,
                &profile.glossary,
                &context,
            )
            .await?;
        let _ = state.storage.save_cached_translation(
            &profile.source_lang,
            &profile.target_lang,
            original,
            &out.text,
        );
        (out.text, false, out.engine_used)
    };

    let latency_ms = started.elapsed().as_millis() as u64;

    if let Ok(mut rt) = state.runtime.lock() {
        rt.total_translations += 1;
        if from_cache {
            rt.cache_hits += 1;
        }
        rt.last_latency_ms = latency_ms;
        if rt.recent_context.len() >= 6 {
            rt.recent_context.pop_front();
        }
        rt.recent_context.push_back(format!("{original} => {translated}"));
    }

    let _ = state.storage.add_history(
        &profile.name,
        game_title,
        original,
        &translated,
        &profile.source_lang,
        &profile.target_lang,
        &engine_used,
        from_cache,
    );

    Ok(TranslatedBlock {
        id: id.to_string(),
        roi_id: roi_id.to_string(),
        original: original.to_string(),
        translated,
        x,
        y,
        width,
        height,
        speaker,
        from_cache,
        latency_ms,
        timestamp_ms: now_ms(),
        engine_used,
        bg_color,
        fg_color,
    })
}

pub fn sync_overlay_window_bounds(app: &AppHandle, target_hwnd: Option<isize>) {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return;
    };

    #[cfg(windows)]
    if let Ok(hwnd) = overlay.hwnd() {
        exclude_window_from_capture(hwnd.0 as isize);
    }

    if let Some(win) = target_hwnd.and_then(get_window_rect_by_hwnd) {
        let _ = overlay.set_position(PhysicalPosition::new(win.x, win.y));
        let _ = overlay.set_size(PhysicalSize::new(win.width as u32, win.height as u32));
    } else {
        let (sw, sh) = get_primary_screen_size();
        let _ = overlay.set_position(PhysicalPosition::new(0, 0));
        let _ = overlay.set_size(PhysicalSize::new(sw as u32, sh as u32));
    }
}

pub fn apply_window_list_filter(windows: Vec<WindowInfo>) -> Vec<WindowInfo> {
    windows
}
