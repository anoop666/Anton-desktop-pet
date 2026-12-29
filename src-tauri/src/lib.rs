//! Bugsy the Moth: a small, overdramatic desktop pet for developers.

mod brain;
mod hook;
mod personality;
mod quips;
mod sensors;

use personality::{xp_for_level, Profile, AVATARS};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, Wry};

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
}

struct AppState {
    tx: Mutex<mpsc::Sender<Event>>,
    profile: Arc<Mutex<Profile>>,
    save_path: PathBuf,
    quiet_item: Mutex<Option<CheckMenuItem<Wry>>>,
    sensors: Arc<Mutex<sensors::Snapshot>>,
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
    if let Some(w) = app.get_webview_window("card") {
        let _ = w.set_title(&format!("{name}'s card"));
    }
    if let Some(tray) = app.tray_by_id("bugsy") {
        let _ = tray.set_tooltip(Some(format!("{name} the Moth")));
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

#[tauri::command]
fn set_quiet(state: State<AppState>, quiet: bool) {
    {
        let mut p = state.profile();
        p.quiet = quiet;
        p.save(&state.save_path);
    }
    if let Ok(item) = state.quiet_item.lock() {
        if let Some(item) = item.as_ref() {
            let _ = item.set_checked(quiet);
        }
    }
    state.send(Event::ProfileChanged);
}

#[tauri::command]
async fn open_card(app: AppHandle) {
    show_card(&app);
}

fn show_card(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("card") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let name = app.state::<AppState>().profile().name.clone();
    let _ = WebviewWindowBuilder::new(app, "card", WebviewUrl::App("card.html".into()))
        .title(format!("{name}'s card"))
        .inner_size(400.0, 640.0)
        .min_inner_size(360.0, 480.0)
        .resizable(true)
        .center()
        .build();
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let quiet = app.state::<AppState>().profile().quiet;
    let card = MenuItem::with_id(app, "card", "Open the pet card", true, None::<&str>)?;
    let rename = MenuItem::with_id(app, "rename", "Rename your moth", true, None::<&str>)?;
    let switch = MenuItem::with_id(app, "avatar", "Switch avatar", true, None::<&str>)?;
    let stats = MenuItem::with_id(
        app,
        "stats",
        "PC check-up (CPU, RAM, disk, network)",
        true,
        None::<&str>,
    )?;
    let hide = MenuItem::with_id(app, "hide", "Hide for 30 minutes", true, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Come back now", true, None::<&str>)?;
    let sleep = MenuItem::with_id(app, "sleep", "Tuck in / wake up", true, None::<&str>)?;
    let quiet_item = CheckMenuItem::with_id(
        app,
        "quiet",
        "Quiet mode (no speech bubbles)",
        true,
        quiet,
        None::<&str>,
    )?;
    let pass = MenuItem::with_id(app, "pass", "Pretend a build passed", true, None::<&str>)?;
    let fail = MenuItem::with_id(app, "fail", "Pretend a build failed", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &card,
            &rename,
            &switch,
            &stats,
            &PredefinedMenuItem::separator(app)?,
            &sleep,
            &hide,
            &show,
            &quiet_item,
            &PredefinedMenuItem::separator(app)?,
            &pass,
            &fail,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    if let Ok(mut slot) = app.state::<AppState>().quiet_item.lock() {
        *slot = Some(quiet_item.clone());
    }

    let name = app.state::<AppState>().profile().name.clone();
    let mut tray = TrayIconBuilder::with_id("bugsy")
        .tooltip(format!("{name} the Moth"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let state = app.state::<AppState>();
            match event.id().as_ref() {
                "card" => show_card(app),
                "rename" => {
                    show_card(app);
                    let _ = app.emit_to("card", "focus-name", ());
                }
                "stats" => state.send(Event::ShowStats),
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
                    let quiet = !state.profile().quiet;
                    {
                        let mut p = state.profile();
                        p.quiet = quiet;
                        p.save(&state.save_path);
                    }
                    if let Ok(item) = state.quiet_item.lock() {
                        if let Some(item) = item.as_ref() {
                            let _ = item.set_checked(quiet);
                        }
                    }
                    state.send(Event::ProfileChanged);
                }
                "pass" => state.send(Event::BuildPass),
                "fail" => state.send(Event::BuildFail),
                "quit" => app.exit(0),
                _ => {}
            }
        })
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            // Launching Bugsy again opens the card instead of hatching a second moth.
            show_card(app);
        }))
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
            open_card
        ])
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let save_path = dir.join("bugsy.json");
            let profile = Arc::new(Mutex::new(Profile::load(&save_path)));
            let (tx, rx) = mpsc::channel();

            hook::start(tx.clone());
            let sensors = sensors::start();

            app.manage(AppState {
                tx: Mutex::new(tx),
                profile: profile.clone(),
                save_path: save_path.clone(),
                quiet_item: Mutex::new(None),
                sensors: sensors.clone(),
            });
            build_tray(app.handle())?;

            let win = app
                .get_webview_window("pet")
                .expect("pet window is defined in tauri.conf.json");
            let brain =
                brain::Brain::new(app.handle().clone(), win, profile, sensors, rx, save_path);
            std::thread::spawn(move || brain.run());

            // A brand-new moth asks for a name.
            if !app.state::<AppState>().profile().named {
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
        .expect("error while starting Bugsy");

    app.run(|app, event| match event {
        // Closing the card window must not quit Bugsy.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        RunEvent::Exit => {
            let state = app.state::<AppState>();
            let p = state.profile().clone();
            p.save(&state.save_path);
        }
        _ => {}
    });
}
