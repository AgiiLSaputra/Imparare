#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;

use rusqlite::Connection;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

struct Db {
    dir: PathBuf,
    conn: Connection,
}

struct AppState(Mutex<Db>);

fn config_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("config.json"))
}

fn read_saved_dir(app: &AppHandle) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(config_path(app)?).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let s = v.get("data_dir")?.as_str()?.trim();
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s))
    }
}

// Default: D:\LearningLog bila drive D ada, selain itu folder Documents.
fn default_data_dir(app: &AppHandle) -> PathBuf {
    if Path::new("D:\\").exists() {
        PathBuf::from("D:\\LearningLog")
    } else {
        app.path()
            .document_dir()
            .map(|d| d.join("LearningLog"))
            .unwrap_or_else(|_| PathBuf::from("LearningLog"))
    }
}

fn save_dir_config(app: &AppHandle, dir: &Path) -> Result<(), String> {
    let Some(p) = config_path(app) else {
        return Ok(());
    };
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Gagal menyimpan pengaturan: {e}"))?;
    }
    let body = json!({ "data_dir": dir.to_string_lossy() });
    std::fs::write(&p, serde_json::to_string_pretty(&body).unwrap_or_default())
        .map_err(|e| format!("Gagal menyimpan pengaturan: {e}"))
}

fn settings_json(dir: &Path) -> Value {
    json!({
        "dataDir": dir.to_string_lossy(),
        "dbPath": dir.join("learninglog.db").to_string_lossy(),
    })
}

fn init_db(app: &AppHandle) -> Result<Db, String> {
    if let Some(saved) = read_saved_dir(app) {
        if let Ok(conn) = db::open_db(&saved) {
            return Ok(Db { dir: saved, conn });
        }
        eprintln!("[db] folder tersimpan tidak bisa dibuka, memakai folder default");
    }
    let mut candidates = vec![default_data_dir(app)];
    if let Ok(dir) = app.path().app_data_dir() {
        candidates.push(dir.join("LearningLog"));
    }
    let mut last_err = String::new();
    for dir in candidates {
        match db::open_db(&dir) {
            Ok(conn) => return Ok(Db { dir, conn }),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

fn with_db<T>(
    state: &State<AppState>,
    f: impl FnOnce(&Connection) -> Result<T, String>,
) -> Result<T, String> {
    let db = state
        .0
        .lock()
        .map_err(|_| "Database sedang tidak tersedia.".to_string())?;
    f(&db.conn)
}

/* ===================== Entri ===================== */

#[tauri::command(async)]
fn list_entries(state: State<AppState>) -> Result<Value, String> {
    with_db(&state, db::list_entries)
}

#[tauri::command(async)]
fn create_entry(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_entry(c, &data))
}

#[tauri::command(async)]
fn update_entry(state: State<AppState>, id: i64, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::update_entry(c, id, &data))
}

#[tauri::command(async)]
fn delete_entry(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_entry(c, id))
}

/* ===================== Kelompok belajar ===================== */

#[tauri::command(async)]
fn list_groups(state: State<AppState>) -> Result<Value, String> {
    with_db(&state, db::list_groups)
}

#[tauri::command(async)]
fn create_group(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_group(c, &data))
}

#[tauri::command(async)]
fn delete_group(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_group(c, id))
}

/* ===================== Checklist proyek ===================== */

#[tauri::command(async)]
fn list_checklists(state: State<AppState>) -> Result<Value, String> {
    with_db(&state, db::list_checklists)
}

#[tauri::command(async)]
fn create_checklist(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_checklist(c, &data))
}

#[tauri::command(async)]
fn delete_checklist(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_checklist(c, id))
}

#[tauri::command(async)]
fn add_checklist_item(state: State<AppState>, id: i64, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::add_checklist_item(c, id, &data))
}

#[tauri::command(async)]
fn update_checklist_item(state: State<AppState>, id: i64, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::update_checklist_item(c, id, &data))
}

#[tauri::command(async)]
fn remove_checklist_item(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::remove_checklist_item(c, id))
}

#[tauri::command(async)]
fn reset_checklist(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::reset_checklist(c, id))
}

/* ===================== Draw belajar ===================== */

#[tauri::command(async)]
fn list_drawings(state: State<AppState>, entry_id: Option<i64>) -> Result<Value, String> {
    with_db(&state, |c| db::list_drawings(c, entry_id))
}

#[tauri::command(async)]
fn get_drawing(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::get_drawing(c, id))
}

#[tauri::command(async)]
fn create_drawing(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_drawing(c, &data))
}

#[tauri::command(async)]
fn update_drawing(state: State<AppState>, id: i64, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::update_drawing(c, id, &data))
}

#[tauri::command(async)]
fn delete_drawing(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_drawing(c, id))
}

/* ===================== Jadwal ===================== */

#[tauri::command(async)]
fn list_schedules(state: State<AppState>) -> Result<Value, String> {
    with_db(&state, db::list_schedules)
}

#[tauri::command(async)]
fn create_schedule(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_schedule(c, &data))
}

#[tauri::command(async)]
fn update_schedule(state: State<AppState>, id: i64, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::update_schedule(c, id, &data))
}

#[tauri::command(async)]
fn delete_schedule(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_schedule(c, id))
}

#[tauri::command(async)]
fn set_schedule_done(state: State<AppState>, id: i64, selesai: bool) -> Result<Value, String> {
    with_db(&state, |c| db::set_schedule_done(c, id, selesai))
}

/* ===================== Library referensi ===================== */

#[tauri::command(async)]
fn list_resources(state: State<AppState>) -> Result<Value, String> {
    with_db(&state, db::list_resources)
}

#[tauri::command(async)]
fn create_resource(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_resource(c, &data))
}

#[tauri::command(async)]
fn update_resource(state: State<AppState>, id: i64, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::update_resource(c, id, &data))
}

#[tauri::command(async)]
fn delete_resource(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_resource(c, id))
}

#[tauri::command(async)]
fn list_resource_groups(state: State<AppState>) -> Result<Value, String> {
    with_db(&state, db::list_resource_groups)
}

#[tauri::command(async)]
fn create_resource_group(state: State<AppState>, data: Value) -> Result<Value, String> {
    with_db(&state, |c| db::create_resource_group(c, &data))
}

#[tauri::command(async)]
fn delete_resource_group(state: State<AppState>, id: i64) -> Result<Value, String> {
    with_db(&state, |c| db::delete_resource_group(c, id))
}

/* ===================== Pengaturan & tautan ===================== */

#[tauri::command(async)]
fn get_settings(state: State<AppState>) -> Result<Value, String> {
    let db = state
        .0
        .lock()
        .map_err(|_| "Database sedang tidak tersedia.".to_string())?;
    Ok(settings_json(&db.dir))
}

#[tauri::command(async)]
fn choose_data_dir(app: AppHandle, state: State<AppState>) -> Result<Option<Value>, String> {
    let picked = app.dialog().file().blocking_pick_folder();
    let Some(fp) = picked else {
        return Ok(None);
    };
    let new_dir = fp
        .into_path()
        .map_err(|e| format!("Folder tidak valid: {e}"))?;

    let mut db = state
        .0
        .lock()
        .map_err(|_| "Database sedang tidak tersedia.".to_string())?;
    if db.dir == new_dir {
        let mut out = settings_json(&db.dir);
        out["changed"] = json!(false);
        out["copied"] = json!(false);
        return Ok(Some(out));
    }

    let (conn, copied) = db::switch_data_dir(&db.dir, &new_dir)?;
    save_dir_config(&app, &new_dir)?;
    db.dir = new_dir;
    db.conn = conn;

    let mut out = settings_json(&db.dir);
    out["changed"] = json!(true);
    out["copied"] = json!(copied);
    Ok(Some(out))
}

#[tauri::command]
fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    let u = url.trim();
    let lower = u.to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("Tautan tidak valid.".to_string());
    }
    app.opener()
        .open_url(u, None::<&str>)
        .map_err(|e| format!("Gagal membuka tautan: {e}"))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let db = init_db(&handle).map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
            app.manage(AppState(Mutex::new(db)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_entries,
            create_entry,
            update_entry,
            delete_entry,
            list_groups,
            create_group,
            delete_group,
            list_checklists,
            create_checklist,
            delete_checklist,
            add_checklist_item,
            update_checklist_item,
            remove_checklist_item,
            reset_checklist,
            list_drawings,
            get_drawing,
            create_drawing,
            update_drawing,
            delete_drawing,
            list_schedules,
            create_schedule,
            update_schedule,
            delete_schedule,
            set_schedule_done,
            list_resources,
            create_resource,
            update_resource,
            delete_resource,
            list_resource_groups,
            create_resource_group,
            delete_resource_group,
            get_settings,
            choose_data_dir,
            open_external
        ])
        .run(tauri::generate_context!())
        .expect("error saat menjalankan Imparare");
}
