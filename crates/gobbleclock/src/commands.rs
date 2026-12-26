use std::path::PathBuf;
use std::sync::Mutex;

use gc_core::{build, to_ics, to_text, HistoryEntry, PlanInput, Settings};
use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::store::{self, ActiveCook, Data};

pub struct AppState {
    pub dir: PathBuf,
    pub data: Mutex<Data>,
}

#[derive(Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub commit: String,
    pub identifier: String,
    pub data_dir: String,
}

#[tauri::command]
pub fn app_info(app: AppHandle, state: State<'_, AppState>) -> AppInfo {
    AppInfo {
        name: "Gobble Clock".into(),
        version: app.package_info().version.to_string(),
        commit: env!("GC_BUILD_COMMIT").into(),
        identifier: app.config().identifier.clone(),
        data_dir: state.dir.display().to_string(),
    }
}

#[tauri::command]
pub fn load_state(state: State<'_, AppState>) -> Result<Data, String> {
    Ok(state.data.lock().map_err(|e| e.to_string())?.clone())
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    store::write(&store::settings_path(&state.dir), &settings)?;
    state.data.lock().map_err(|e| e.to_string())?.settings = settings;
    Ok(())
}

#[tauri::command]
pub fn save_history(state: State<'_, AppState>, history: Vec<HistoryEntry>) -> Result<(), String> {
    store::write(&store::history_path(&state.dir), &history)?;
    state.data.lock().map_err(|e| e.to_string())?.history = history;
    Ok(())
}

#[tauri::command]
pub fn start_cook(state: State<'_, AppState>, input: PlanInput) -> Result<(), String> {
    let mut data = state.data.lock().map_err(|e| e.to_string())?;
    build(&input, &data.settings).map_err(|e| e.to_string())?;
    let cook = ActiveCook { input, settings: data.settings.clone() };
    store::write(&store::active_path(&state.dir), &cook)?;
    data.active = Some(cook);
    Ok(())
}

#[tauri::command]
pub fn stop_cook(state: State<'_, AppState>) -> Result<(), String> {
    let path = store::active_path(&state.dir);
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| format!("Could not stop the cook: {e}"))?;
    }
    state.data.lock().map_err(|e| e.to_string())?.active = None;
    Ok(())
}

#[tauri::command]
pub fn test_reminder(app: AppHandle, state: State<'_, AppState>) {
    let sound = state.data.lock().map(|d| d.settings.sound).unwrap_or(true);
    crate::reminders::notify(
        &app,
        "Gobble Clock reminders work",
        "You will get a reminder like this at every step while the turkey cooks.",
        sound,
    );
}

/// Asks where to save, then writes the schedule as a calendar file or a text checklist.
#[tauri::command]
pub async fn export_schedule(
    app: AppHandle,
    state: State<'_, AppState>,
    input: PlanInput,
    kind: String,
) -> Result<Option<String>, String> {
    let settings = state.data.lock().map_err(|e| e.to_string())?.settings.clone();
    let schedule = build(&input, &settings).map_err(|e| e.to_string())?;
    let year = input.carve_at.strftime("%Y");
    let (contents, name, filter, ext) = match kind.as_str() {
        "ics" => (to_ics(&schedule, jiff::ZonedDateTime::now().datetime()), format!("turkey-{year}.ics"), "Calendar", "ics"),
        _ => (to_text(&schedule, &settings), format!("turkey-{year}.txt"), "Text", "txt"),
    };
    let picked = app
        .dialog()
        .file()
        .set_file_name(&name)
        .add_filter(filter, &[ext])
        .blocking_save_file();
    let Some(picked) = picked else { return Ok(None) };
    let path = picked.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&path, contents).map_err(|e| format!("Could not save {}: {e}", path.display()))?;
    Ok(Some(path.display().to_string()))
}

fn update_state(state: &State<'_, AppState>) -> crate::updates::UpdateState {
    crate::updates::state_from(&crate::updates::load(&state.dir))
}

/// Reads the stored update check state without contacting anything.
#[tauri::command]
pub fn get_update_state(state: State<'_, AppState>) -> crate::updates::UpdateState {
    update_state(&state)
}

#[tauri::command]
pub fn get_update_consent(state: State<'_, AppState>) -> Option<bool> {
    crate::updates::load(&state.dir).consent
}

/// Records the user's decision about update check network traffic. Revoking also turns
/// off automatic checks, because off means off: no traffic at all from then on.
#[tauri::command]
pub fn set_update_consent(state: State<'_, AppState>, approved: bool) -> Result<(), String> {
    let mut f = crate::updates::load(&state.dir);
    f.consent = Some(approved);
    if !approved {
        f.interval_minutes = 0;
    }
    crate::updates::save(&state.dir, &f)
}

/// Runs the update check now. This is the only network traffic Gobble Clock ever initiates
/// for itself and it only ever runs because the user asked or enabled the timer.
#[tauri::command]
pub async fn check_updates_now(state: State<'_, AppState>) -> Result<crate::updates::UpdateState, String> {
    if crate::updates::load(&state.dir).consent != Some(true) {
        return Err("Update checks need your network approval first. Gobble Clock never contacts anything without it.".into());
    }
    let result = tauri::async_runtime::spawn_blocking(crate::updates::check_now)
        .await
        .map_err(|e| e.to_string())?;
    crate::updates::record(&state.dir, result);
    Ok(update_state(&state))
}

#[tauri::command]
pub fn get_update_check_interval(state: State<'_, AppState>) -> u32 {
    let v = crate::updates::load(&state.dir).interval_minutes;
    if crate::updates::INTERVALS.contains(&v) {
        v
    } else {
        0
    }
}

/// Sets the automatic check interval. Anything above off needs network approval first.
#[tauri::command]
pub fn set_update_check_interval(state: State<'_, AppState>, minutes: u32) -> Result<(), String> {
    if !crate::updates::INTERVALS.contains(&minutes) {
        return Err("Unknown automatic check interval".into());
    }
    let mut f = crate::updates::load(&state.dir);
    if minutes > 0 && f.consent != Some(true) {
        return Err("Automatic checks need your network approval first. Approve update checks, then pick an interval.".into());
    }
    f.interval_minutes = minutes;
    crate::updates::save(&state.dir, &f)
}

#[tauri::command]
pub fn print_page(app: AppHandle) -> Result<(), String> {
    let window = app.get_webview_window(crate::MAIN_WINDOW).ok_or("The main window is missing")?;
    window.print().map_err(|e| e.to_string())
}

/// The only pages the app will open in the browser.
const ALLOWED_LINKS: [&str; 8] = [
    "https://howtocookathanksgivingturkey.com/",
    "https://howtocookathanksgivingturkey.com/pages/turkey-cooking-time.html",
    "https://howtocookathanksgivingturkey.com/pages/convection-ovens.html",
    "https://github.com/NetworkOptional/GobbleClock",
    "https://networkoptional.com/gobbleclock/",
    "https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/poultry/turkey-basics-stuffing",
    "https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/poultry/lets-talk-turkey-roasting",
    "https://www.spendwithpennies.com/easy-stuffing-recipe/",
];

/// Opens a recipe page, the USDA and recipe stuffing pages, the GitHub page or the Gobble Clock website in the default browser. Other addresses are refused.
#[tauri::command]
pub fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    let release_page = url.starts_with("https://github.com/NetworkOptional/GobbleClock/releases");
    if !ALLOWED_LINKS.contains(&url.as_str()) && !release_page {
        return Err("Only the recipe website and the Gobble Clock pages can be opened".into());
    }
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
