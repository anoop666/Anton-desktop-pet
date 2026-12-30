//! Anton: a small, overdramatic desktop pet for developers.

mod audio;
mod brain;
mod calendar;
mod clip;
mod gitwatch;
mod hook;
mod keeper;
mod net;
mod personality;
mod quips;
mod seasons;
mod sensors;
mod typing;
mod voice;
mod weather;

use keeper::{Item, Keeper};
use personality::{now_secs, xp_for_level, LaunchItem, Profile, Settings, AVATARS};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, Wry};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_opener::OpenerExt;

pub enum Event {
    PointerDown,
    PointerUp,
    ToggleSleep,
    BuildStart,
    BuildPass,
    BuildFail,
    ShowStats,
    HideFor(u64),
    ShowNow,
    Ready,
    ProfileChanged,
    FocusToggle,
    Summon,
    Screenshot,
    ScreenshotSaved(String),
    GitCommit(String, String),
    GitDirty(String, u32),
    Voice(voice::Command),
    AskWeather,
    ShowSummary,
    Dance,
}

struct AppState {
    tx: Mutex<mpsc::Sender<Event>>,
    profile: Arc<Mutex<Profile>>,
    save_path: PathBuf,
    quiet_item: Mutex<Option<CheckMenuItem<Wry>>>,
    mute_item: Mutex<Option<CheckMenuItem<Wry>>>,
    autostart_item: Mutex<Option<CheckMenuItem<Wry>>>,
    sensors: Arc<Mutex<sensors::Snapshot>>,
    shared: brain::Shared,
    clips: clip::History,
    voice_error: Arc<Mutex<String>>,
    hotkey_error: Mutex<String>,
    pending_tab: Mutex<Option<String>>,
}

impl AppState {
    fn send(&self, e: Event) {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(e);
        }
    }
    fn profile(&self) -> std::sync::MutexGuard<'_, Profile> {
        self.profile.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn keeper(&self) -> Keeper {
        Keeper::new(self.shared.keeper_dir.clone())
    }
    fn save(&self) {
        let p = self.profile().clone();
        p.save(&self.save_path);
    }
}

#[derive(Serialize)]
struct ProfileCard {
    profile: Profile,
    level: u32,
    title: &'static str,
    xp_into_level: u32,
    xp_for_next: u32,
    accessories: Vec<&'static str>,
    hook_port: u16,
    knows_your_hours: bool,
    busiest_hour: Option<u32>,
    shy: bool,
}

#[tauri::command]
fn pointer_down(state: State<AppState>) {
    state.send(Event::PointerDown);
}

#[tauri::command]
fn pointer_up(state: State<AppState>) {
    state.send(Event::PointerUp);
}

#[tauri::command]
fn toggle_sleep(state: State<AppState>) {
    state.send(Event::ToggleSleep);
}

#[tauri::command]
fn ready(state: State<AppState>) {
    state.send(Event::Ready);
}

#[tauri::command]
fn pretend_build(state: State<AppState>, passed: bool) {
    state.send(if passed {
        Event::BuildPass
    } else {
        Event::BuildFail
    });
}

#[tauri::command]
fn get_profile(state: State<AppState>) -> ProfileCard {
    let p = state.profile().clone();
    let level = p.level();
    let floor = xp_for_level(level);
    ProfileCard {
        level,
        title: p.title(),
        xp_into_level: p.xp - floor,
        xp_for_next: xp_for_level(level + 1) - floor,
        accessories: p.accessories(),
        hook_port: hook::PORT,
        knows_your_hours: p.knows_your_hours(),
        busiest_hour: p.busiest_hour(),
        shy: p.is_shy(),
        profile: p,
    }
}

#[tauri::command]
fn rename(app: AppHandle, state: State<AppState>, name: String) -> String {
    let name = {
        let mut p = state.profile();
        let name = p.rename(&name);
        p.save(&state.save_path);
        name
    };
    if let Some(tray) = app.tray_by_id("bugsy") {
        let _ = tray.set_tooltip(Some(name.clone()));
    }
    state.send(Event::ProfileChanged);
    name
}

#[derive(Serialize)]
struct StatsCard {
    snapshot: sensors::Snapshot,
    report: String,
    verdict: &'static str,
}

#[tauri::command]
fn get_stats(state: State<AppState>) -> StatsCard {
    let snapshot = state.sensors.lock().map(|s| s.clone()).unwrap_or_default();
    StatsCard {
        report: sensors::report(&snapshot),
        verdict: sensors::verdict(&snapshot),
        snapshot,
    }
}

#[tauri::command]
fn set_break_minutes(state: State<AppState>, minutes: u32) {
    let minutes = if minutes == 0 {
        0
    } else {
        minutes.clamp(15, 180)
    };
    {
        let mut p = state.profile();
        p.break_minutes = minutes;
        p.save(&state.save_path);
    }
    state.send(Event::ProfileChanged);
}

/// Puts the right face in the tray for the chosen avatar.
fn update_tray_icon(app: &AppHandle, avatar: &str) {
    let Some(tray) = app.tray_by_id("bugsy") else {
        return;
    };
    let icon = if avatar == "bugsy" {
        app.default_window_icon().cloned()
    } else {
        app.asset_resolver()
            .get(format!("assets/avatar/{avatar}/tray/face.png"))
            .and_then(|a| tauri::image::Image::from_bytes(&a.bytes).ok())
            .map(|i| i.to_owned())
            .or_else(|| app.default_window_icon().cloned())
    };
    let _ = tray.set_icon(icon);
}

fn apply_avatar(app: &AppHandle, wanted: &str) -> String {
    let state = app.state::<AppState>();
    let id = AVATARS
        .iter()
        .find(|a| a.0 == wanted)
        .map(|a| a.0)
        .unwrap_or("bugsy")
        .to_string();
    {
        let mut p = state.profile();
        p.avatar = id.clone();
        p.save(&state.save_path);
    }
    update_tray_icon(app, &id);
    state.send(Event::ProfileChanged);
    id
}

#[derive(Serialize)]
struct AvatarChoice {
    id: &'static str,
    label: &'static str,
}

#[tauri::command]
fn list_avatars() -> Vec<AvatarChoice> {
    AVATARS
        .iter()
        .map(|(id, label)| AvatarChoice { id, label })
        .collect()
}

#[tauri::command]
fn set_avatar(app: AppHandle, avatar: String) -> String {
    apply_avatar(&app, &avatar)
}

fn set_check(item: &Mutex<Option<CheckMenuItem<Wry>>>, on: bool) {
    if let Ok(item) = item.lock() {
        if let Some(item) = item.as_ref() {
            let _ = item.set_checked(on);
        }
    }
}

#[tauri::command]
fn set_quiet(state: State<AppState>, quiet: bool) {
    {
        let mut p = state.profile();
        p.quiet = quiet;
        p.save(&state.save_path);
    }
    set_check(&state.quiet_item, quiet);
    state.send(Event::ProfileChanged);
}

// ---- Settings ------------------------------------------------------------------------

#[tauri::command]
fn get_settings(state: State<AppState>) -> Settings {
    state.profile().settings.clone()
}

/// Turns on and off the parts that run on their own threads.
fn apply_switches(s: &Settings) {
    typing::set_enabled(s.typing);
    clip::set_enabled(s.clipboard);
    voice::set_enabled(s.voice);
}

#[tauri::command]
fn set_settings(state: State<AppState>, mut settings: Settings) -> Settings {
    settings.volume = settings.volume.clamp(0.0, 1.0);
    settings.water_minutes = if settings.water_minutes == 0 {
        0
    } else {
        settings.water_minutes.clamp(15, 240)
    };
    settings.posture_minutes = if settings.posture_minutes == 0 {
        0
    } else {
        settings.posture_minutes.clamp(15, 240)
    };
    settings.focus_minutes = settings.focus_minutes.clamp(5, 120);
    settings.focus_break_minutes = settings.focus_break_minutes.min(60);
    settings.calendar_warn_minutes = settings.calendar_warn_minutes.clamp(1, 60);
    settings.summary_hour = settings.summary_hour.map(|h| h.min(23));
    settings.weather_city = settings.weather_city.trim().chars().take(80).collect();
    settings.calendar = settings.calendar.trim().to_string();
    if !["lamplight", "ocean", "forest", "sakura", "ember"].contains(&settings.theme.as_str()) {
        settings.theme = "lamplight".into();
    }
    if !["auto", "light", "dark"].contains(&settings.appearance.as_str()) {
        settings.appearance = "auto".into();
    }
    let saved = {
        let mut p = state.profile();
        let old = p.settings.clone();
        if old.weather_city != settings.weather_city {
            settings.weather_place.clear();
            settings.weather_lat = None;
            settings.weather_lon = None;
            weather::refresh_soon();
        } else {
            settings.weather_place = old.weather_place.clone();
            settings.weather_lat = old.weather_lat;
            settings.weather_lon = old.weather_lon;
        }
        if old.calendar != settings.calendar {
            calendar::refresh_soon();
        }
        if !settings.clipboard && old.clipboard {
            if let Ok(mut c) = state.clips.lock() {
                c.clear();
            }
        }
        settings.autostart_initialised = old.autostart_initialised;
        p.settings = settings;
        p.save(&state.save_path);
        p.settings.clone()
    };
    apply_switches(&saved);
    set_check(&state.mute_item, !saved.sound);
    state.send(Event::ProfileChanged);
    saved
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn set_autostart(app: AppHandle, on: bool) -> Result<bool, String> {
    let r = if on {
        app.autolaunch().enable()
    } else {
        app.autolaunch().disable()
    };
    r.map_err(|e| e.to_string())?;
    let on = app.autolaunch().is_enabled().unwrap_or(on);
    set_check(&app.state::<AppState>().autostart_item, on);
    Ok(on)
}

#[derive(Serialize)]
struct Status {
    weather: Option<weather::Weather>,
    weather_error: String,
    meetings: Vec<calendar::Meeting>,
    calendar_error: String,
    voice_error: String,
    listening: bool,
    hotkey_error: String,
    autostart: bool,
    phrases: Vec<&'static str>,
    summary: String,
}

#[tauri::command]
fn get_status(app: AppHandle, state: State<AppState>) -> Status {
    let sh = &state.shared;
    let (name, today) = {
        let p = state.profile();
        (p.name.clone(), p.today.clone())
    };
    Status {
        weather: sh.weather.lock().ok().and_then(|w| w.clone()),
        weather_error: sh
            .weather_error
            .lock()
            .map(|e| e.clone())
            .unwrap_or_default(),
        meetings: sh
            .meetings
            .lock()
            .map(|m| {
                m.iter()
                    .filter(|m| m.start >= now_secs() as i64 - 300)
                    .take(6)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default(),
        calendar_error: sh
            .calendar_error
            .lock()
            .map(|e| e.clone())
            .unwrap_or_default(),
        voice_error: state
            .voice_error
            .lock()
            .map(|e| e.clone())
            .unwrap_or_default(),
        listening: voice::listening(),
        hotkey_error: state
            .hotkey_error
            .lock()
            .map(|e| e.clone())
            .unwrap_or_default(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        phrases: voice::PHRASES.iter().map(|p| p.0).collect(),
        summary: brain::summary_text(&name, &today),
    }
}

#[tauri::command]
fn refresh_weather() {
    weather::refresh_soon();
}

#[tauri::command]
fn refresh_calendar() {
    calendar::refresh_soon();
}

#[tauri::command]
fn welcome_done(state: State<AppState>) {
    let mut p = state.profile();
    p.welcomed = true;
    p.save(&state.save_path);
}

/// Pet actions the den and the pet's menu can ask for.
#[tauri::command]
fn pet_action(state: State<AppState>, action: String) {
    let e = match action.as_str() {
        "focus" => Event::FocusToggle,
        "summon" => Event::Summon,
        "screenshot" => Event::Screenshot,
        "weather" => Event::AskWeather,
        "summary" => Event::ShowSummary,
        "dance" => Event::Dance,
        "stats" => Event::ShowStats,
        "sleep" => Event::ToggleSleep,
        "show" => Event::ShowNow,
        _ => return,
    };
    state.send(e);
}

// ---- Keeper ----------------------------------------------------------------------------

#[tauri::command]
fn keeper_list(state: State<AppState>) -> Vec<Item> {
    state.keeper().list()
}

#[tauri::command]
fn keeper_save(app: AppHandle, state: State<AppState>, item: Item) -> Item {
    let mut item = item;
    item.title = item.title.chars().take(200).collect();
    if item.kind.is_empty() {
        item.kind = "note".into();
    }
    let saved = state.keeper().save(item);
    let _ = app.emit("keeper-changed", ());
    saved
}

#[tauri::command]
fn keeper_delete(app: AppHandle, state: State<AppState>, id: String) {
    state.keeper().delete(&id);
    let _ = app.emit("keeper-changed", ());
}

#[tauri::command]
async fn keeper_add_files(app: AppHandle, id: String) -> Result<Option<Item>, String> {
    let Some(files) = app
        .dialog()
        .file()
        .set_title("Add files to the Keeper")
        .blocking_pick_files()
    else {
        return Ok(None);
    };
    let paths: Vec<String> = files
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    let item = app.state::<AppState>().keeper().add_files(&id, &paths)?;
    let _ = app.emit("keeper-changed", ());
    Ok(Some(item))
}

#[tauri::command]
fn keeper_remove_file(app: AppHandle, state: State<AppState>, id: String, name: String) {
    state.keeper().remove_file(&id, &name);
    let _ = app.emit("keeper-changed", ());
}

#[tauri::command]
fn keeper_open_file(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    name: String,
) -> Result<(), String> {
    let path = state.keeper().file_path(&id, &name);
    app.opener()
        .open_path(path.to_string_lossy().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn keeper_reveal_file(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    name: String,
) -> Result<(), String> {
    let path = state.keeper().file_path(&id, &name);
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn keeper_save_file_as(app: AppHandle, id: String, name: String) -> Result<bool, String> {
    let from = app.state::<AppState>().keeper().file_path(&id, &name);
    let Some(to) = app.dialog().file().set_file_name(name).blocking_save_file() else {
        return Ok(false);
    };
    let to = to.into_path().map_err(|e| e.to_string())?;
    std::fs::copy(from, to).map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
fn keeper_copy_image(state: State<AppState>, id: String, name: String) -> Result<(), String> {
    let path = state.keeper().file_path(&id, &name);
    clip::copy_png(&path)
}

/// A small picture of an image file, for the Keeper's list.
#[tauri::command]
fn keeper_thumb(state: State<AppState>, id: String, name: String) -> Option<String> {
    let path = state.keeper().file_path(&id, &name);
    let lower = name.to_lowercase();
    let mime = if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else {
        return None;
    };
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() > 12 * 1024 * 1024 {
        return None;
    }
    Some(format!("data:{mime};base64,{}", base64(&bytes)))
}

fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

// ---- Clipboard history ------------------------------------------------------------------

#[tauri::command]
fn clip_list(state: State<AppState>) -> Vec<clip::Clip> {
    state
        .clips
        .lock()
        .map(|c| c.iter().cloned().collect())
        .unwrap_or_default()
}

#[tauri::command]
fn clip_copy(text: String) -> Result<(), String> {
    clip::copy(&text)
}

#[tauri::command]
fn clip_clear(state: State<AppState>) {
    if let Ok(mut c) = state.clips.lock() {
        c.clear();
    }
}

// ---- Git, calendar and launcher ---------------------------------------------------------

#[tauri::command]
async fn git_add_repo(app: AppHandle) -> Result<Option<Settings>, String> {
    let Some(dir) = app
        .dialog()
        .file()
        .set_title("Pick a git repository folder")
        .blocking_pick_folder()
    else {
        return Ok(None);
    };
    let dir = dir.into_path().map_err(|e| e.to_string())?;
    let top = gitwatch::check(&dir.to_string_lossy())?;
    let state = app.state::<AppState>();
    let s = {
        let mut p = state.profile();
        if !p.settings.git_repos.contains(&top) {
            p.settings.git_repos.push(top);
        }
        p.save(&state.save_path);
        p.settings.clone()
    };
    Ok(Some(s))
}

#[tauri::command]
fn git_remove_repo(state: State<AppState>, path: String) -> Settings {
    let mut p = state.profile();
    p.settings.git_repos.retain(|r| r != &path);
    p.save(&state.save_path);
    p.settings.clone()
}

#[tauri::command]
async fn calendar_pick_file(app: AppHandle) -> Result<Option<Settings>, String> {
    let Some(f) = app
        .dialog()
        .file()
        .set_title("Pick a calendar file")
        .add_filter("Calendar", &["ics"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = f.into_path().map_err(|e| e.to_string())?;
    let state = app.state::<AppState>();
    let s = {
        let mut p = state.profile();
        p.settings.calendar = path.to_string_lossy().to_string();
        p.save(&state.save_path);
        p.settings.clone()
    };
    calendar::refresh_soon();
    Ok(Some(s))
}

#[tauri::command]
async fn launcher_add(app: AppHandle, folder: bool) -> Result<Option<Settings>, String> {
    let dialog = app.dialog().file().set_title(if folder {
        "Pick a folder"
    } else {
        "Pick an app or file"
    });
    let picked = if folder {
        dialog.blocking_pick_folder()
    } else {
        dialog.blocking_pick_file()
    };
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    let name = path
        .file_stem()
        .or_else(|| path.file_name())
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    let state = app.state::<AppState>();
    let s = {
        let mut p = state.profile();
        p.settings.launcher.push(LaunchItem {
            name,
            path: path.to_string_lossy().to_string(),
        });
        p.settings.launcher.truncate(12);
        p.save(&state.save_path);
        p.settings.clone()
    };
    Ok(Some(s))
}

#[tauri::command]
fn launcher_remove(state: State<AppState>, index: usize) -> Settings {
    let mut p = state.profile();
    if index < p.settings.launcher.len() {
        p.settings.launcher.remove(index);
    }
    p.save(&state.save_path);
    p.settings.clone()
}

fn launch(app: &AppHandle, index: usize) {
    let item = app
        .state::<AppState>()
        .profile()
        .settings
        .launcher
        .get(index)
        .cloned();
    if let Some(item) = item {
        let _ = app.opener().open_path(item.path, None::<&str>);
    }
}

#[tauri::command]
fn launcher_open(app: AppHandle, index: usize) {
    launch(&app, index);
}

// ---- Windows and menus -------------------------------------------------------------------

#[tauri::command]
async fn open_card(app: AppHandle) {
    show_card(&app);
}

#[tauri::command]
fn take_pending_tab(state: State<AppState>) -> Option<String> {
    state.pending_tab.lock().ok().and_then(|mut t| t.take())
}

/// Opens Anton's den, on a tab if one is named. Safe from any thread.
pub(crate) fn open_den_from_anywhere(app: &AppHandle, tab: &str) {
    if let Ok(mut t) = app.state::<AppState>().pending_tab.lock() {
        *t = Some(tab.to_string());
    }
    let h = app.clone();
    let tab = tab.to_string();
    let _ = app.run_on_main_thread(move || {
        show_card(&h);
        let _ = h.emit_to("card", "den-tab", tab);
    });
}

fn show_card(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("card") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "card", WebviewUrl::App("card.html".into()))
        .title("Anton")
        .inner_size(880.0, 620.0)
        .min_inner_size(640.0, 500.0)
        .resizable(true)
        .center()
        .build();
}

/// The pet's right-click menu: quick launcher and actions.
#[tauri::command]
fn pet_menu(app: AppHandle, window: tauri::Window) -> Result<(), String> {
    let build = || -> tauri::Result<Menu<Wry>> {
        let s = app.state::<AppState>().profile().settings.clone();
        let menu = Menu::new(&app)?;
        if !s.launcher.is_empty() {
            let mut items: Vec<MenuItem<Wry>> = Vec::new();
            for (i, l) in s.launcher.iter().enumerate() {
                items.push(MenuItem::with_id(
                    &app,
                    format!("launch:{i}"),
                    &l.name,
                    true,
                    None::<&str>,
                )?);
            }
            let refs: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = items
                .iter()
                .map(|i| i as &dyn tauri::menu::IsMenuItem<Wry>)
                .collect();
            let sub = Submenu::with_items(&app, "Open...", true, &refs)?;
            menu.append(&sub)?;
            menu.append(&PredefinedMenuItem::separator(&app)?)?;
        }
        menu.append(&MenuItem::with_id(
            &app,
            "focus",
            "Start or stop the focus timer",
            true,
            Some("Ctrl+Alt+F"),
        )?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "weather",
            "What's the weather?",
            true,
            Some("Ctrl+Alt+W"),
        )?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "keeper",
            "Open the Keeper",
            true,
            Some("Ctrl+Alt+K"),
        )?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "screenshot",
            "Take a screenshot",
            true,
            Some("Ctrl+Alt+S"),
        )?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "summary",
            "How was my day?",
            true,
            None::<&str>,
        )?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "dance",
            "Dance!",
            true,
            None::<&str>,
        )?)?;
        menu.append(&PredefinedMenuItem::separator(&app)?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "sleep",
            "Tuck in / wake up",
            true,
            None::<&str>,
        )?)?;
        menu.append(&MenuItem::with_id(
            &app,
            "card",
            "Open Anton's den",
            true,
            None::<&str>,
        )?)?;
        Ok(menu)
    };
    let menu = build().map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

fn toggle_check(app: &AppHandle, f: impl FnOnce(&mut Profile) -> bool) -> bool {
    let state = app.state::<AppState>();
    let on = {
        let mut p = state.profile();
        let on = f(&mut p);
        p.save(&state.save_path);
        on
    };
    state.send(Event::ProfileChanged);
    let _ = app.emit("settings-changed", ());
    on
}

fn on_menu(app: &AppHandle, id: &str) {
    let state = app.state::<AppState>();
    if let Some(i) = id
        .strip_prefix("launch:")
        .and_then(|i| i.parse::<usize>().ok())
    {
        launch(app, i);
        return;
    }
    match id {
        "card" => show_card(app),
        "keeper" => open_den_from_anywhere(app, "keeper"),
        "rename" => {
            open_den_from_anywhere(app, "home");
            let _ = app.emit_to("card", "focus-name", ());
        }
        "stats" => state.send(Event::ShowStats),
        "focus" => state.send(Event::FocusToggle),
        "weather" => state.send(Event::AskWeather),
        "screenshot" => state.send(Event::Screenshot),
        "summary" => state.send(Event::ShowSummary),
        "dance" => state.send(Event::Dance),
        "avatar" => {
            let now = state.profile().avatar.clone();
            let i = AVATARS.iter().position(|a| a.0 == now).unwrap_or(0);
            let next = AVATARS[(i + 1) % AVATARS.len()].0;
            apply_avatar(app, next);
        }
        "hide" => state.send(Event::HideFor(30 * 60)),
        "show" => state.send(Event::ShowNow),
        "sleep" => state.send(Event::ToggleSleep),
        "quiet" => {
            let on = toggle_check(app, |p| {
                p.quiet = !p.quiet;
                p.quiet
            });
            set_check(&state.quiet_item, on);
        }
        "mute" => {
            let muted = toggle_check(app, |p| {
                p.settings.sound = !p.settings.sound;
                !p.settings.sound
            });
            set_check(&state.mute_item, muted);
        }
        "autostart" => {
            let on = !app.autolaunch().is_enabled().unwrap_or(false);
            let _ = set_autostart(app.clone(), on);
        }
        "pass" => state.send(Event::BuildPass),
        "fail" => state.send(Event::BuildFail),
        "quit" => app.exit(0),
        _ => {}
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let state = app.state::<AppState>();
    let (quiet, muted, name) = {
        let p = state.profile();
        (p.quiet, !p.settings.sound, p.name.clone())
    };
    let autostart = app.autolaunch().is_enabled().unwrap_or(false);
    let item =
        |id: &str, text: &str, accel: Option<&str>| MenuItem::with_id(app, id, text, true, accel);
    let card = item("card", "Open Anton's den", None)?;
    let focus = item("focus", "Start or stop the focus timer", Some("Ctrl+Alt+F"))?;
    let weather = item("weather", "What's the weather?", Some("Ctrl+Alt+W"))?;
    let keeper = item("keeper", "Open the Keeper", Some("Ctrl+Alt+K"))?;
    let shot = item("screenshot", "Take a screenshot", Some("Ctrl+Alt+S"))?;
    let summary = item("summary", "How was my day?", None)?;
    let stats = item("stats", "PC check-up (CPU, RAM, disk, network)", None)?;
    let rename = item("rename", "Rename your pet", None)?;
    let switch = item("avatar", "Switch avatar", None)?;
    let sleep = item("sleep", "Tuck in / wake up", None)?;
    let hide = item("hide", "Hide for 30 minutes", Some("Ctrl+Alt+H"))?;
    let show = item("show", "Come back now", Some("Ctrl+Alt+A"))?;
    let quiet_item = CheckMenuItem::with_id(
        app,
        "quiet",
        "Quiet mode (no chatter)",
        true,
        quiet,
        None::<&str>,
    )?;
    let mute_item = CheckMenuItem::with_id(app, "mute", "Mute sounds", true, muted, None::<&str>)?;
    let autostart_item = CheckMenuItem::with_id(
        app,
        "autostart",
        "Start with Windows",
        true,
        autostart,
        None::<&str>,
    )?;
    let pass = item("pass", "Pretend a build passed", None)?;
    let fail = item("fail", "Pretend a build failed", None)?;
    let quit = item("quit", "Quit", None)?;
    let sep = || PredefinedMenuItem::separator(app);
    let menu = Menu::with_items(
        app,
        &[
            &card,
            &focus,
            &weather,
            &keeper,
            &shot,
            &summary,
            &stats,
            &sep()?,
            &rename,
            &switch,
            &sep()?,
            &sleep,
            &hide,
            &show,
            &quiet_item,
            &mute_item,
            &autostart_item,
            &sep()?,
            &pass,
            &fail,
            &sep()?,
            &quit,
        ],
    )?;
    *state.quiet_item.lock().unwrap() = Some(quiet_item);
    *state.mute_item.lock().unwrap() = Some(mute_item);
    *state.autostart_item.lock().unwrap() = Some(autostart_item);

    let mut tray = TrayIconBuilder::with_id("bugsy")
        .tooltip(name)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_card(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    let avatar = app.state::<AppState>().profile().avatar.clone();
    update_tray_icon(app, &avatar);
    Ok(())
}

const HOTKEYS: &[(Code, &str)] = &[
    (Code::KeyA, "Ctrl+Alt+A (come here)"),
    (Code::KeyK, "Ctrl+Alt+K (Keeper)"),
    (Code::KeyF, "Ctrl+Alt+F (focus timer)"),
    (Code::KeyS, "Ctrl+Alt+S (screenshot)"),
    (Code::KeyH, "Ctrl+Alt+H (hide or show)"),
    (Code::KeyW, "Ctrl+Alt+W (weather)"),
];

fn on_hotkey(app: &AppHandle, key: Code) {
    let state = app.state::<AppState>();
    match key {
        Code::KeyA => state.send(Event::Summon),
        Code::KeyK => open_den_from_anywhere(app, "keeper"),
        Code::KeyF => state.send(Event::FocusToggle),
        Code::KeyS => state.send(Event::Screenshot),
        Code::KeyW => state.send(Event::AskWeather),
        Code::KeyH => {
            let visible = app
                .get_webview_window("pet")
                .and_then(|w| w.is_visible().ok())
                .unwrap_or(true);
            state.send(if visible {
                Event::HideFor(30 * 60)
            } else {
                Event::ShowNow
            });
        }
        _ => {}
    }
}

fn register_hotkeys(app: &AppHandle) {
    let mut failed = Vec::new();
    for (code, label) in HOTKEYS {
        let sc = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), *code);
        if app.global_shortcut().register(sc).is_err() {
            failed.push(*label);
        }
    }
    if !failed.is_empty() {
        *app.state::<AppState>().hotkey_error.lock().unwrap() = format!(
            "Another app already uses {}, so those shortcuts are off.",
            failed.join(", ")
        );
    }
}

/// The app used to be called Bugsy the Moth and shares Anton's identifier, so an
/// old copy that is still running would answer for Anton and show its old card.
/// Anton closes any copy of that old program, installed somewhere other than
/// Anton itself, before it starts. Returns true if one was closed.
fn close_old_version() -> bool {
    use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
    let me = std::process::id();
    let my_exe = std::env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok());
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    let mut closed = false;
    for (pid, p) in sys.processes() {
        if pid.as_u32() == me {
            continue;
        }
        let name = p.name().to_string_lossy().to_lowercase();
        if name != "bugsy the moth.exe" && name != "bugsy.exe" {
            continue;
        }
        let exe = p.exe().and_then(|e| e.canonicalize().ok());
        let same_program = exe.is_some() && exe == my_exe;
        let old_install = p
            .exe()
            .map(|e| {
                e.to_string_lossy()
                    .to_lowercase()
                    .contains("bugsy the moth")
            })
            .unwrap_or(name == "bugsy the moth.exe");
        if !same_program && old_install && p.kill() {
            closed = true;
        }
    }
    if closed {
        std::thread::sleep(std::time::Duration::from_millis(1200));
    }
    closed
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let closed_old = close_old_version();
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // Launching Anton again opens the den instead of hatching a second pet.
            show_card(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        on_hotkey(app, shortcut.key);
                    }
                })
                .build(),
        )
        .on_menu_event(|app, event| on_menu(app, event.id().as_ref()))
        .invoke_handler(tauri::generate_handler![
            pointer_down,
            pointer_up,
            toggle_sleep,
            ready,
            pretend_build,
            get_profile,
            get_stats,
            set_break_minutes,
            list_avatars,
            set_avatar,
            rename,
            set_quiet,
            open_card,
            get_settings,
            set_settings,
            get_autostart,
            set_autostart,
            get_status,
            refresh_weather,
            refresh_calendar,
            welcome_done,
            pet_action,
            keeper_list,
            keeper_save,
            keeper_delete,
            keeper_add_files,
            keeper_remove_file,
            keeper_open_file,
            keeper_reveal_file,
            keeper_save_file_as,
            keeper_copy_image,
            keeper_thumb,
            clip_list,
            clip_copy,
            clip_clear,
            git_add_repo,
            git_remove_repo,
            calendar_pick_file,
            launcher_add,
            launcher_remove,
            launcher_open,
            take_pending_tab,
            pet_menu
        ])
        .setup(move |app| {
            let dir = app.path().app_data_dir()?;
            let save_path = dir.join("bugsy.json");
            let profile = Arc::new(Mutex::new(Profile::load(&save_path)));
            let (tx, rx) = mpsc::channel();

            hook::start(tx.clone());
            typing::start();
            let settings = profile
                .lock()
                .map(|p| p.settings.clone())
                .unwrap_or_default();
            apply_switches(&settings);
            let sensors = sensors::start();

            let shared = brain::Shared {
                weather: Arc::new(Mutex::new(None)),
                weather_error: Arc::new(Mutex::new(String::new())),
                meetings: Arc::new(Mutex::new(Vec::new())),
                calendar_error: Arc::new(Mutex::new(String::new())),
                keeper_dir: dir.join("keeper"),
                tx: tx.clone(),
            };
            weather::start(
                profile.clone(),
                save_path.clone(),
                shared.weather.clone(),
                shared.weather_error.clone(),
            );
            calendar::start(
                profile.clone(),
                shared.meetings.clone(),
                shared.calendar_error.clone(),
            );
            gitwatch::start(profile.clone(), tx.clone());
            let clips: clip::History = Arc::new(Mutex::new(Default::default()));
            clip::start(clips.clone());
            let voice_error = Arc::new(Mutex::new(String::new()));
            voice::start(tx.clone(), voice_error.clone());

            app.manage(AppState {
                tx: Mutex::new(tx),
                profile: profile.clone(),
                save_path: save_path.clone(),
                quiet_item: Mutex::new(None),
                mute_item: Mutex::new(None),
                autostart_item: Mutex::new(None),
                sensors: sensors.clone(),
                shared: shared.clone(),
                clips,
                voice_error,
                hotkey_error: Mutex::new(String::new()),
                pending_tab: Mutex::new(None),
            });

            // Start with Windows is on by default, once. After that it's your choice.
            if !settings.autostart_initialised {
                let _ = app.autolaunch().enable();
                let state = app.state::<AppState>();
                state.profile().settings.autostart_initialised = true;
                state.save();
            }
            build_tray(app.handle())?;
            register_hotkeys(app.handle());

            let win = app
                .get_webview_window("pet")
                .expect("pet window is defined in tauri.conf.json");
            let brain = brain::Brain::new(
                app.handle().clone(),
                win,
                profile,
                sensors,
                rx,
                save_path,
                shared,
            );
            std::thread::spawn(move || brain.run());

            // A brand-new pet asks for a name and shows the walkthrough.
            if closed_old {
                if let Ok(mut t) = app.state::<AppState>().pending_tab.lock() {
                    *t = Some("home".into());
                }
            }
            let state = app.state::<AppState>();
            let fresh = closed_old || {
                let p = state.profile();
                !p.named || !p.welcomed
            };
            if fresh {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    let h = handle.clone();
                    let _ = handle.run_on_main_thread(move || show_card(&h));
                });
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while starting Anton");

    app.run(|app, event| match event {
        // Closing the den window must not quit Anton.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => {
            app.state::<AppState>().save();
        }
        _ => {}
    });
}
