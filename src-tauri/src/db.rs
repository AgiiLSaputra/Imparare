// Logika database SQLite Imparare (semua operasi data dari Backend/server.js versi Rust).
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const ALLOWED_STATUS: [&str; 3] = ["Sedang dipelajari", "Selesai", "Mau diulang"];
const DB_FILE: &str = "learninglog.db";

const SCHEMA: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS groups (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  nama        TEXT NOT NULL,
  created_at  INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS entries (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  judul       TEXT NOT NULL,
  tanggal     TEXT NOT NULL,
  durasi      INTEGER NOT NULL CHECK (durasi > 0),
  sumber      TEXT NOT NULL DEFAULT '[]',
  status      TEXT NOT NULL DEFAULT 'Sedang dipelajari'
              CHECK (status IN ('Sedang dipelajari', 'Selesai', 'Mau diulang')),
  paham       INTEGER NOT NULL CHECK (paham BETWEEN 1 AND 5),
  dipelajari  TEXT NOT NULL,
  bingung     TEXT NOT NULL DEFAULT '',
  tags        TEXT NOT NULL DEFAULT '[]',
  group_id    INTEGER REFERENCES groups(id) ON DELETE SET NULL,
  created_at  INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS entries_tanggal_idx ON entries (tanggal DESC);
CREATE INDEX IF NOT EXISTS entries_group_id_idx ON entries (group_id);

CREATE TABLE IF NOT EXISTS checklists (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  nama        TEXT NOT NULL,
  created_at  INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS checklist_items (
  id            INTEGER PRIMARY KEY AUTOINCREMENT,
  checklist_id  INTEGER NOT NULL REFERENCES checklists(id) ON DELETE CASCADE,
  teks          TEXT NOT NULL,
  selesai       INTEGER NOT NULL DEFAULT 0,
  urutan        INTEGER NOT NULL DEFAULT 0,
  created_at    INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS checklist_items_checklist_id_idx
  ON checklist_items (checklist_id, urutan);

CREATE TABLE IF NOT EXISTS resource_groups (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  nama        TEXT NOT NULL,
  created_at  INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS resources (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  nama        TEXT NOT NULL,
  deskripsi   TEXT NOT NULL DEFAULT '',
  link_video  TEXT NOT NULL DEFAULT '',
  group_id    INTEGER REFERENCES resource_groups(id) ON DELETE SET NULL,
  created_at  INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS resources_group_id_idx ON resources (group_id);

CREATE TABLE IF NOT EXISTS drawings (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  entry_id    INTEGER NOT NULL REFERENCES entries(id) ON DELETE CASCADE,
  label       TEXT NOT NULL DEFAULT '',
  judul       TEXT NOT NULL,
  data        TEXT NOT NULL DEFAULT '{"strokes":[]}',
  created_at  INTEGER NOT NULL,
  updated_at  INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS drawings_entry_id_idx
  ON drawings (entry_id, updated_at DESC);

CREATE TABLE IF NOT EXISTS schedules (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  judul       TEXT NOT NULL,
  tanggal     TEXT NOT NULL,
  jam         TEXT NOT NULL,
  selesai     INTEGER NOT NULL DEFAULT 0,
  created_at  INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS schedules_when_idx
  ON schedules (tanggal ASC, jam ASC);
"#;

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn db_err(e: rusqlite::Error) -> String {
    eprintln!("[db] {e}");
    "Terjadi kesalahan pada database.".to_string()
}

fn open(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| format!("Tidak bisa membuka database: {e}"))?;
    conn.execute_batch(SCHEMA)
        .map_err(|e| format!("Tidak bisa menyiapkan database: {e}"))?;
    migrate_schedules(&conn)?;
    Ok(conn)
}

// Database lama belum punya kolom `selesai` di tabel schedules — tambahkan sekali.
fn migrate_schedules(conn: &Connection) -> Result<(), String> {
    let cols: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(schedules)").map_err(db_err)?;
        let rows = stmt
            .query_map([], |r| r.get::<_, String>(1))
            .map_err(db_err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_err)?;
        rows
    };
    if !cols.iter().any(|c| c == "selesai") {
        conn.execute(
            "ALTER TABLE schedules ADD COLUMN selesai INTEGER NOT NULL DEFAULT 0",
            [],
        )
        .map_err(db_err)?;
    }
    Ok(())
}

pub fn open_db(dir: &Path) -> Result<Connection, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Tidak bisa membuat folder data: {e}"))?;
    open(&dir.join(DB_FILE))
}

// Pindah folder penyimpanan: buat folder tujuan, salin database lama bila di
// tujuan belum ada database, lalu buka koneksi baru.
pub fn switch_data_dir(old_dir: &Path, new_dir: &Path) -> Result<(Connection, bool), String> {
    std::fs::create_dir_all(new_dir).map_err(|e| format!("Tidak bisa membuat folder data: {e}"))?;
    let target = new_dir.join(DB_FILE);
    let current = old_dir.join(DB_FILE);
    let copied = !target.exists() && current.exists();
    if copied {
        std::fs::copy(&current, &target)
            .map_err(|e| format!("Gagal menyalin data ke folder baru: {e}"))?;
    }
    match open(&target) {
        Ok(conn) => Ok((conn, copied)),
        Err(e) => {
            if copied {
                let _ = std::fs::remove_file(&target);
            }
            Err(e)
        }
    }
}

/* ===================== Helper nilai ala JavaScript ===================== */

// String(v) untuk nilai JSON; null/undefined menjadi string kosong.
fn js_string(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => b.to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(other) => other.to_string(),
    }
}

// Number(v); NaN bila tidak bisa dijadikan angka.
fn js_number(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Null) => 0.0,
        Some(Value::Bool(true)) => 1.0,
        Some(Value::Bool(false)) => 0.0,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse::<f64>().unwrap_or(f64::NAN)
            }
        }
        _ => f64::NAN,
    }
}

fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn js_truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|f| f != 0.0).unwrap_or(false),
        Some(Value::String(s)) => !s.is_empty(),
        _ => true,
    }
}

fn check_id(id: i64) -> Result<i64, String> {
    if id <= 0 {
        Err("ID tidak valid.".to_string())
    } else {
        Ok(id)
    }
}

fn is_int(v: f64) -> bool {
    v.is_finite() && v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_991.0
}

/* ===================== Entri ===================== */

const ENTRY_FIELDS: &str =
    "id, judul, tanggal, durasi, sumber, status, paham, dipelajari, bingung, tags, group_id, created_at";

struct ParsedEntry {
    judul: String,
    tanggal: String,
    durasi: i64,
    paham: i64,
    status: String,
    dipelajari: String,
    bingung: String,
    tags: Vec<String>,
    sumber: Vec<Value>,
    group_id: Option<i64>,
}

fn sumber_item(s: &Value) -> Option<Value> {
    match s {
        Value::String(_) => {
            let url = js_string(Some(s)).trim().to_string();
            if url.is_empty() {
                None
            } else {
                Some(json!({ "url": url, "judul": "" }))
            }
        }
        Value::Object(_) => {
            let url = js_string(s.get("url")).trim().to_string();
            if url.is_empty() {
                return None;
            }
            let judul = js_string(s.get("judul")).trim().to_string();
            Some(json!({ "url": url, "judul": judul }))
        }
        _ => None,
    }
}

fn parse_group_id(v: Option<&Value>, err_msg: &str) -> Result<Option<i64>, String> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if s.is_empty() => Ok(None),
        Some(val) => {
            let n = js_number(Some(val));
            if is_int(n) && n > 0.0 {
                Ok(Some(n as i64))
            } else {
                Err(err_msg.to_string())
            }
        }
    }
}

fn parse_entry(body: &Value) -> Result<ParsedEntry, String> {
    let judul = js_string(body.get("judul")).trim().to_string();
    let tanggal = js_string(body.get("tanggal")).trim().to_string();
    let durasi = js_round(js_number(body.get("durasi")));
    let paham = js_round(js_number(body.get("paham")));
    let status = js_string(body.get("status"));
    let dipelajari = js_string(body.get("dipelajari")).trim().to_string();
    let bingung = js_string(body.get("bingung")).trim().to_string();
    let tags: Vec<String> = body
        .get("tags")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|t| js_string(Some(t)).trim().to_string())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let sumber: Vec<Value> = body
        .get("sumber")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(sumber_item).collect())
        .unwrap_or_default();
    let group_id = parse_group_id(body.get("group_id"), "Kelompok tidak valid.")?;

    if judul.is_empty() {
        return Err("Judul wajib diisi.".to_string());
    }
    let tb = tanggal.as_bytes();
    let valid_tanggal = tb.len() == 10
        && tb[4] == b'-'
        && tb[7] == b'-'
        && tb
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !valid_tanggal {
        return Err("Format tanggal tidak valid.".to_string());
    }
    if !durasi.is_finite() || durasi <= 0.0 {
        return Err("Durasi harus lebih dari 0 menit.".to_string());
    }
    if !ALLOWED_STATUS.contains(&status.as_str()) {
        return Err("Status tidak valid.".to_string());
    }
    if !paham.is_finite() || paham < 1.0 || paham > 5.0 {
        return Err("Tingkat paham harus 1-5.".to_string());
    }
    if dipelajari.is_empty() {
        return Err("Rincian \"apa yang dipelajari\" wajib diisi.".to_string());
    }
    if tags.is_empty() {
        return Err("Minimal satu tag.".to_string());
    }

    Ok(ParsedEntry {
        judul,
        tanggal,
        durasi: durasi as i64,
        paham: paham as i64,
        status,
        dipelajari,
        bingung,
        tags,
        sumber,
        group_id,
    })
}

fn row_to_entry(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    let sumber_raw: String = r.get(4)?;
    let tags_raw: String = r.get(9)?;
    let sumber: Vec<Value> = serde_json::from_str::<Vec<Value>>(&sumber_raw)
        .unwrap_or_default()
        .iter()
        .filter_map(sumber_item)
        .collect();
    let tags: Vec<Value> = serde_json::from_str::<Vec<Value>>(&tags_raw)
        .unwrap_or_default()
        .into_iter()
        .map(|t| json!(js_string(Some(&t))))
        .collect();
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "judul": r.get::<_, String>(1)?,
        "tanggal": r.get::<_, String>(2)?,
        "durasi": r.get::<_, i64>(3)?,
        "sumber": sumber,
        "status": r.get::<_, String>(5)?,
        "paham": r.get::<_, i64>(6)?,
        "dipelajari": r.get::<_, String>(7)?,
        "bingung": r.get::<_, String>(8)?,
        "tags": tags,
        "group_id": r.get::<_, Option<i64>>(10)?,
        "createdAt": r.get::<_, i64>(11)?,
    }))
}

fn get_entry(conn: &Connection, id: i64) -> Result<Value, String> {
    conn.query_row(
        &format!("SELECT {ENTRY_FIELDS} FROM entries WHERE id=?1"),
        [id],
        row_to_entry,
    )
    .optional()
    .map_err(db_err)?
    .ok_or_else(|| "Entri tidak ditemukan.".to_string())
}

pub fn list_entries(conn: &Connection) -> Result<Value, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {ENTRY_FIELDS} FROM entries ORDER BY tanggal DESC, created_at DESC, id DESC"
        ))
        .map_err(db_err)?;
    let rows = stmt
        .query_map([], row_to_entry)
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;
    Ok(Value::Array(rows))
}

pub fn create_entry(conn: &Connection, body: &Value) -> Result<Value, String> {
    let d = parse_entry(body)?;
    conn.execute(
        "INSERT INTO entries (judul, tanggal, durasi, sumber, status, paham, dipelajari, bingung, tags, group_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            d.judul,
            d.tanggal,
            d.durasi,
            serde_json::to_string(&d.sumber).unwrap_or_else(|_| "[]".into()),
            d.status,
            d.paham,
            d.dipelajari,
            d.bingung,
            serde_json::to_string(&d.tags).unwrap_or_else(|_| "[]".into()),
            d.group_id,
            now_ms()
        ],
    )
    .map_err(db_err)?;
    get_entry(conn, conn.last_insert_rowid())
}

pub fn update_entry(conn: &Connection, id: i64, body: &Value) -> Result<Value, String> {
    let id = check_id(id)?;
    let d = parse_entry(body)?;
    let changed = conn
        .execute(
            "UPDATE entries SET judul=?2, tanggal=?3, durasi=?4, sumber=?5, status=?6, paham=?7,
             dipelajari=?8, bingung=?9, tags=?10, group_id=?11 WHERE id=?1",
            params![
                id,
                d.judul,
                d.tanggal,
                d.durasi,
                serde_json::to_string(&d.sumber).unwrap_or_else(|_| "[]".into()),
                d.status,
                d.paham,
                d.dipelajari,
                d.bingung,
                serde_json::to_string(&d.tags).unwrap_or_else(|_| "[]".into()),
                d.group_id
            ],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Entri tidak ditemukan.".to_string());
    }
    get_entry(conn, id)
}

pub fn delete_entry(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM entries WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Entri tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

/* ===================== Kelompok belajar ===================== */

pub fn list_groups(conn: &Connection) -> Result<Value, String> {
    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.nama, g.created_at, COUNT(e.id) AS jumlah
             FROM groups g LEFT JOIN entries e ON e.group_id = g.id
             GROUP BY g.id ORDER BY g.created_at ASC, g.id ASC",
        )
        .map_err(db_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "nama": r.get::<_, String>(1)?,
                "jumlah": r.get::<_, i64>(3)?,
                "createdAt": r.get::<_, i64>(2)?,
            }))
        })
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;
    Ok(Value::Array(rows))
}

pub fn create_group(conn: &Connection, body: &Value) -> Result<Value, String> {
    let nama = js_string(body.get("nama")).trim().to_string();
    if nama.is_empty() {
        return Err("Nama kelompok wajib diisi.".to_string());
    }
    let created_at = now_ms();
    conn.execute(
        "INSERT INTO groups (nama, created_at) VALUES (?1, ?2)",
        params![nama, created_at],
    )
    .map_err(db_err)?;
    Ok(json!({
        "id": conn.last_insert_rowid(),
        "nama": nama,
        "jumlah": 0,
        "createdAt": created_at,
    }))
}

pub fn delete_group(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM groups WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Kelompok tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

/* ===================== Checklist proyek ===================== */

const CHECKLIST_ITEM_FIELDS: &str = "id, checklist_id, teks, selesai";

fn row_to_checklist_item(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "checklistId": r.get::<_, i64>(1)?,
        "teks": r.get::<_, String>(2)?,
        "selesai": r.get::<_, bool>(3)?,
    }))
}

fn load_checklist(conn: &Connection, id: i64) -> Result<Option<Value>, String> {
    let head = conn
        .query_row(
            "SELECT id, nama, created_at FROM checklists WHERE id=?1",
            [id],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                ))
            },
        )
        .optional()
        .map_err(db_err)?;
    let Some((id, nama, created_at)) = head else {
        return Ok(None);
    };
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {CHECKLIST_ITEM_FIELDS} FROM checklist_items
             WHERE checklist_id=?1 ORDER BY urutan ASC, id ASC"
        ))
        .map_err(db_err)?;
    let items = stmt
        .query_map([id], row_to_checklist_item)
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;
    Ok(Some(json!({
        "id": id,
        "nama": nama,
        "createdAt": created_at,
        "items": items,
    })))
}

pub fn list_checklists(conn: &Connection) -> Result<Value, String> {
    let mut lists_stmt = conn
        .prepare("SELECT id, nama, created_at FROM checklists ORDER BY created_at ASC, id ASC")
        .map_err(db_err)?;
    let heads = lists_stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                json!({
                    "id": r.get::<_, i64>(0)?,
                    "nama": r.get::<_, String>(1)?,
                    "createdAt": r.get::<_, i64>(2)?,
                    "items": [],
                }),
            ))
        })
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;

    let mut items_stmt = conn
        .prepare(&format!(
            "SELECT {CHECKLIST_ITEM_FIELDS} FROM checklist_items ORDER BY urutan ASC, id ASC"
        ))
        .map_err(db_err)?;
    let items = items_stmt
        .query_map([], row_to_checklist_item)
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;

    let mut index = std::collections::HashMap::new();
    let mut out: Vec<Value> = Vec::new();
    for (id, head) in heads {
        index.insert(id, out.len());
        out.push(head);
    }
    for item in items {
        let cid = item["checklistId"].as_i64().unwrap_or(0);
        if let Some(&i) = index.get(&cid) {
            if let Some(arr) = out[i]["items"].as_array_mut() {
                arr.push(item);
            }
        }
    }
    Ok(Value::Array(out))
}

pub fn create_checklist(conn: &Connection, body: &Value) -> Result<Value, String> {
    let nama = js_string(body.get("nama")).trim().to_string();
    if nama.is_empty() {
        return Err("Nama checklist wajib diisi.".to_string());
    }
    let items: Vec<String> = body
        .get("items")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .map(|t| js_string(Some(t)).trim().to_string())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let tx = conn.unchecked_transaction().map_err(db_err)?;
    let now = now_ms();
    tx.execute(
        "INSERT INTO checklists (nama, created_at) VALUES (?1, ?2)",
        params![nama, now],
    )
    .map_err(db_err)?;
    let id = tx.last_insert_rowid();
    for (i, teks) in items.iter().enumerate() {
        tx.execute(
            "INSERT INTO checklist_items (checklist_id, teks, urutan, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, teks, i as i64, now],
        )
        .map_err(db_err)?;
    }
    tx.commit().map_err(db_err)?;
    load_checklist(conn, id)?.ok_or_else(|| "Checklist tidak ditemukan.".to_string())
}

pub fn delete_checklist(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM checklists WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Checklist tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

pub fn add_checklist_item(conn: &Connection, id: i64, body: &Value) -> Result<Value, String> {
    let id = check_id(id)?;
    let teks = js_string(body.get("teks")).trim().to_string();
    if teks.is_empty() {
        return Err("Teks poin checklist wajib diisi.".to_string());
    }
    let exists: Option<i64> = conn
        .query_row("SELECT 1 FROM checklists WHERE id=?1", [id], |r| r.get(0))
        .optional()
        .map_err(db_err)?;
    if exists.is_none() {
        return Err("Checklist tidak ditemukan.".to_string());
    }
    let next: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(urutan), -1) + 1 FROM checklist_items WHERE checklist_id=?1",
            [id],
            |r| r.get(0),
        )
        .map_err(db_err)?;
    conn.execute(
        "INSERT INTO checklist_items (checklist_id, teks, urutan, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![id, teks, next, now_ms()],
    )
    .map_err(db_err)?;
    let item_id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {CHECKLIST_ITEM_FIELDS} FROM checklist_items WHERE id=?1"),
        [item_id],
        row_to_checklist_item,
    )
    .map_err(db_err)
}

pub fn update_checklist_item(conn: &Connection, id: i64, body: &Value) -> Result<Value, String> {
    let id = check_id(id)?;
    let teks_in = body.get("teks");
    let selesai_in = body.get("selesai");
    let mut new_teks: Option<String> = None;
    if let Some(v) = teks_in {
        let teks = js_string(Some(v)).trim().to_string();
        if teks.is_empty() {
            return Err("Teks poin checklist wajib diisi.".to_string());
        }
        new_teks = Some(teks);
    }
    let new_selesai: Option<bool> = selesai_in.map(|v| {
        matches!(v, Value::Bool(true)) || matches!(v, Value::String(s) if s == "true")
    });
    if new_teks.is_none() && new_selesai.is_none() {
        return Err("Tidak ada perubahan yang dikirim.".to_string());
    }

    let existing = conn
        .query_row(
            "SELECT teks, selesai FROM checklist_items WHERE id=?1",
            [id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?)),
        )
        .optional()
        .map_err(db_err)?;
    let Some((old_teks, old_selesai)) = existing else {
        return Err("Poin checklist tidak ditemukan.".to_string());
    };
    let teks = new_teks.unwrap_or(old_teks);
    let selesai = new_selesai.unwrap_or(old_selesai);
    conn.execute(
        "UPDATE checklist_items SET teks=?1, selesai=?2 WHERE id=?3",
        params![teks, selesai, id],
    )
    .map_err(db_err)?;
    conn.query_row(
        &format!("SELECT {CHECKLIST_ITEM_FIELDS} FROM checklist_items WHERE id=?1"),
        [id],
        row_to_checklist_item,
    )
    .map_err(db_err)
}

pub fn remove_checklist_item(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM checklist_items WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Poin checklist tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

pub fn reset_checklist(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let exists: Option<i64> = conn
        .query_row("SELECT 1 FROM checklists WHERE id=?1", [id], |r| r.get(0))
        .optional()
        .map_err(db_err)?;
    if exists.is_none() {
        return Err("Checklist tidak ditemukan.".to_string());
    }
    conn.execute(
        "UPDATE checklist_items SET selesai=0 WHERE checklist_id=?1",
        [id],
    )
    .map_err(db_err)?;
    load_checklist(conn, id)?.ok_or_else(|| "Checklist tidak ditemukan.".to_string())
}

/* ===================== Draw belajar ===================== */

const DRAWING_LITE_FIELDS: &str = "id, entry_id, label, judul, created_at, updated_at";
const DRAWING_FIELDS: &str = "id, entry_id, label, judul, created_at, updated_at, data";

fn row_to_drawing_lite(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "entryId": r.get::<_, i64>(1)?,
        "label": r.get::<_, String>(2)?,
        "judul": r.get::<_, String>(3)?,
        "createdAt": r.get::<_, i64>(4)?,
        "updatedAt": r.get::<_, i64>(5)?,
    }))
}

fn row_to_drawing(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    let raw: String = r.get(6)?;
    let data = serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({ "strokes": [] }));
    let mut v = row_to_drawing_lite(r)?;
    v["data"] = data;
    Ok(v)
}

// Foto latar (opsional): data URL + posisi/ukuran/rotasi ternormalisasi 0..1 terhadap kanvas.
fn parse_background(v: Option<&Value>) -> Result<Option<Value>, String> {
    let Some(Value::Object(o)) = v else {
        return match v {
            None | Some(Value::Null) => Ok(None),
            _ => Err("Foto latar tidak valid.".to_string()),
        };
    };
    let src = o.get("src").and_then(Value::as_str).unwrap_or("");
    if src.is_empty() {
        return Ok(None);
    }
    if !(src.starts_with("data:image/jpeg;base64,")
        || src.starts_with("data:image/png;base64,")
        || src.starts_with("data:image/webp;base64,"))
    {
        return Err("Foto latar tidak valid.".to_string());
    }
    if src.len() > 6_000_000 {
        return Err("Foto terlalu besar.".to_string());
    }
    let num = |key: &str, def: f64| {
        let n = js_number(o.get(key));
        if n.is_finite() {
            n
        } else {
            def
        }
    };
    Ok(Some(json!({
        "src": src,
        "x": num("x", 0.5).clamp(-5.0, 6.0),
        "y": num("y", 0.5).clamp(-5.0, 6.0),
        "w": num("w", 0.8).clamp(0.02, 8.0),
        "h": num("h", 0.8).clamp(0.02, 8.0),
        "rotation": num("rotation", 0.0).rem_euclid(360.0),
    })))
}

// Validasi + rapikan isi kanvas: [{ color, width, erase, points: [{x, y}] }]
fn parse_drawing(body: &Value) -> Result<(String, String, String), String> {
    let label = js_string(body.get("label")).trim().to_string();
    let judul = js_string(body.get("judul")).trim().to_string();
    if judul.is_empty() {
        return Err("Judul draw wajib diisi.".to_string());
    }
    let data = body.get("data");
    let valid_data = matches!(data, Some(Value::Object(_)));
    let strokes = data
        .and_then(|d| d.get("strokes"))
        .and_then(Value::as_array);
    let Some(strokes) = strokes.filter(|_| valid_data) else {
        return Err("Isi kanvas tidak valid.".to_string());
    };
    let size = data
        .and_then(|d| serde_json::to_string(d).ok())
        .map(|s| s.len())
        .unwrap_or(0);
    if size > 8_000_000 {
        return Err("Gambar terlalu besar.".to_string());
    }

    let mut out: Vec<Value> = Vec::new();
    for s in strokes {
        let Some(points) = s.get("points").and_then(Value::as_array) else {
            continue;
        };
        let color = match s.get("color") {
            None | Some(Value::Null) => "#111116".to_string(),
            Some(v) => js_string(Some(v)),
        };
        let raw_width = js_number(s.get("width"));
        let width = if raw_width == 0.0 || raw_width.is_nan() {
            3.0
        } else {
            raw_width
        }
        .clamp(1.0, 60.0);
        let erase = js_truthy(s.get("erase"));
        let mut pts: Vec<Value> = Vec::new();
        for p in points {
            let x = js_number(p.get("x"));
            let y = js_number(p.get("y"));
            if x.is_finite() && y.is_finite() {
                pts.push(json!({ "x": x, "y": y }));
            }
        }
        if pts.is_empty() {
            continue;
        }
        out.push(json!({
            "color": color,
            "width": width,
            "erase": erase,
            "points": pts,
        }));
    }
    // Foto latar (opsional) berupa data URL gambar yang sudah diperkecil di frontend.
    let background = parse_background(data.and_then(|d| d.get("background")))?;
    let normalized = match background {
        Some(bg) => json!({ "strokes": out, "background": bg }),
        None => json!({ "strokes": out }),
    };
    Ok((
        label,
        judul,
        serde_json::to_string(&normalized).unwrap_or_else(|_| "{\"strokes\":[]}".into()),
    ))
}

pub fn list_drawings(conn: &Connection, entry_id: Option<i64>) -> Result<Value, String> {
    let rows: Vec<Value> = if let Some(eid) = entry_id {
        if eid <= 0 {
            return Err("ID entri tidak valid.".to_string());
        }
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {DRAWING_LITE_FIELDS} FROM drawings
                 WHERE entry_id=?1 ORDER BY updated_at DESC, id DESC"
            ))
            .map_err(db_err)?;
        let mapped = stmt
            .query_map([eid], row_to_drawing_lite)
            .map_err(db_err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_err)?;
        mapped
    } else {
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {DRAWING_LITE_FIELDS} FROM drawings ORDER BY updated_at DESC, id DESC"
            ))
            .map_err(db_err)?;
        let mapped = stmt
            .query_map([], row_to_drawing_lite)
            .map_err(db_err)?
            .collect::<rusqlite::Result<Vec<_>>>()
            .map_err(db_err)?;
        mapped
    };
    Ok(Value::Array(rows))
}

pub fn get_drawing(conn: &Connection, id: i64) -> Result<Value, String> {
    conn.query_row(
        &format!("SELECT {DRAWING_FIELDS} FROM drawings WHERE id=?1"),
        [id],
        row_to_drawing,
    )
    .optional()
    .map_err(db_err)?
    .ok_or_else(|| "Gambar tidak ditemukan.".to_string())
}

pub fn create_drawing(conn: &Connection, body: &Value) -> Result<Value, String> {
    let entry_raw = js_number(body.get("entry_id"));
    if !is_int(entry_raw) || entry_raw <= 0.0 {
        return Err("Entri tidak valid.".to_string());
    }
    let entry_id = entry_raw as i64;
    let exists: Option<i64> = conn
        .query_row("SELECT 1 FROM entries WHERE id=?1", [entry_id], |r| r.get(0))
        .optional()
        .map_err(db_err)?;
    if exists.is_none() {
        return Err("Entri tidak ditemukan.".to_string());
    }
    let (label, judul, data) = parse_drawing(body)?;
    let now = now_ms();
    conn.execute(
        "INSERT INTO drawings (entry_id, label, judul, data, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![entry_id, label, judul, data, now, now],
    )
    .map_err(db_err)?;
    get_drawing(conn, conn.last_insert_rowid())
}

pub fn update_drawing(conn: &Connection, id: i64, body: &Value) -> Result<Value, String> {
    let id = check_id(id)?;
    let (label, judul, data) = parse_drawing(body)?;
    let changed = conn
        .execute(
            "UPDATE drawings SET label=?2, judul=?3, data=?4, updated_at=?5 WHERE id=?1",
            params![id, label, judul, data, now_ms()],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Gambar tidak ditemukan.".to_string());
    }
    get_drawing(conn, id)
}

pub fn delete_drawing(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM drawings WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Gambar tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

/* ===================== Jadwal ===================== */

const SCHEDULE_FIELDS: &str = "id, judul, tanggal, jam, selesai, created_at";

fn row_to_schedule(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "judul": r.get::<_, String>(1)?,
        "tanggal": r.get::<_, String>(2)?,
        "jam": r.get::<_, String>(3)?,
        "selesai": r.get::<_, i64>(4)? != 0,
        "createdAt": r.get::<_, i64>(5)?,
    }))
}

struct ParsedSchedule {
    judul: String,
    tanggal: String,
    jam: String,
}

fn parse_schedule(body: &Value) -> Result<ParsedSchedule, String> {
    let judul = js_string(body.get("judul")).trim().to_string();
    let tanggal = js_string(body.get("tanggal")).trim().to_string();
    let jam = js_string(body.get("jam")).trim().to_string();
    if judul.is_empty() {
        return Err("Nama kegiatan wajib diisi.".to_string());
    }
    if judul.chars().count() > 200 {
        return Err("Nama kegiatan terlalu panjang (maks 200 karakter).".to_string());
    }
    let tb = tanggal.as_bytes();
    let format_tanggal = tb.len() == 10
        && tb[4] == b'-'
        && tb[7] == b'-'
        && tb
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    let bulan: u32 = if format_tanggal { tanggal[5..7].parse().unwrap_or(0) } else { 0 };
    let hari: u32 = if format_tanggal { tanggal[8..10].parse().unwrap_or(0) } else { 0 };
    if !format_tanggal || !(1..=12).contains(&bulan) || !(1..=31).contains(&hari) {
        return Err("Format tanggal tidak valid (YYYY-MM-DD).".to_string());
    }
    // Jam opsional — boleh kosong kalau waktunya belum ditentukan
    if !jam.is_empty() {
        let jb = jam.as_bytes();
        let format_jam = jb.len() == 5
            && jb[2] == b':'
            && jb.iter().enumerate().all(|(i, c)| i == 2 || c.is_ascii_digit());
        let jam_ok = if format_jam { jam[0..2].parse::<u32>().map(|h| h <= 23).unwrap_or(false) } else { false };
        let menit_ok = if format_jam { jam[3..5].parse::<u32>().map(|m| m <= 59).unwrap_or(false) } else { false };
        if !format_jam || !jam_ok || !menit_ok {
            return Err("Format jam tidak valid (HH:MM).".to_string());
        }
    }
    Ok(ParsedSchedule { judul, tanggal, jam })
}

fn get_schedule(conn: &Connection, id: i64) -> Result<Value, String> {
    conn.query_row(
        &format!("SELECT {SCHEDULE_FIELDS} FROM schedules WHERE id=?1"),
        [id],
        row_to_schedule,
    )
    .optional()
    .map_err(db_err)?
    .ok_or_else(|| "Jadwal tidak ditemukan.".to_string())
}

pub fn list_schedules(conn: &Connection) -> Result<Value, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {SCHEDULE_FIELDS} FROM schedules ORDER BY tanggal ASC, jam ASC, id ASC"
        ))
        .map_err(db_err)?;
    let rows = stmt
        .query_map([], row_to_schedule)
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;
    Ok(Value::Array(rows))
}

pub fn create_schedule(conn: &Connection, body: &Value) -> Result<Value, String> {
    let d = parse_schedule(body)?;
    conn.execute(
        "INSERT INTO schedules (judul, tanggal, jam, selesai, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
        params![d.judul, d.tanggal, d.jam, now_ms()],
    )
    .map_err(db_err)?;
    get_schedule(conn, conn.last_insert_rowid())
}

pub fn set_schedule_done(conn: &Connection, id: i64, selesai: bool) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute(
            "UPDATE schedules SET selesai=?2 WHERE id=?1",
            params![id, if selesai { 1 } else { 0 }],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Jadwal tidak ditemukan.".to_string());
    }
    get_schedule(conn, id)
}

pub fn update_schedule(conn: &Connection, id: i64, body: &Value) -> Result<Value, String> {
    let id = check_id(id)?;
    let d = parse_schedule(body)?;
    let changed = conn
        .execute(
            "UPDATE schedules SET judul=?2, tanggal=?3, jam=?4 WHERE id=?1",
            params![id, d.judul, d.tanggal, d.jam],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Jadwal tidak ditemukan.".to_string());
    }
    get_schedule(conn, id)
}

pub fn delete_schedule(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM schedules WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Jadwal tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

/* ===================== Library referensi ===================== */

const RESOURCE_FIELDS: &str = "id, nama, deskripsi, link_video, group_id, created_at";

fn row_to_resource(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, i64>(0)?,
        "nama": r.get::<_, String>(1)?,
        "deskripsi": r.get::<_, String>(2)?,
        "link_video": r.get::<_, String>(3)?,
        "group_id": r.get::<_, Option<i64>>(4)?,
        "createdAt": r.get::<_, i64>(5)?,
    }))
}

struct ParsedResource {
    nama: String,
    deskripsi: String,
    link_video: String,
    group_id: Option<i64>,
}

fn parse_resource_body(body: &Value) -> Result<ParsedResource, String> {
    let nama = js_string(body.get("nama")).trim().to_string();
    let deskripsi = js_string(body.get("deskripsi")).trim().to_string();
    let link_video = js_string(body.get("link_video")).trim().to_string();
    let group_id = parse_group_id(body.get("group_id"), "Kelompok referensi tidak valid.")?;
    if nama.is_empty() {
        return Err("Nama referensi wajib diisi.".to_string());
    }
    let lower = link_video.to_ascii_lowercase();
    if !link_video.is_empty() && !(lower.starts_with("http://") || lower.starts_with("https://")) {
        return Err("Link video harus diawali http:// atau https://.".to_string());
    }
    Ok(ParsedResource {
        nama,
        deskripsi,
        link_video,
        group_id,
    })
}

fn ensure_resource_group(conn: &Connection, group_id: Option<i64>) -> Result<(), String> {
    let Some(gid) = group_id else {
        return Ok(());
    };
    let exists: Option<i64> = conn
        .query_row("SELECT 1 FROM resource_groups WHERE id=?1", [gid], |r| r.get(0))
        .optional()
        .map_err(db_err)?;
    if exists.is_none() {
        return Err("Kelompok referensi tidak ditemukan.".to_string());
    }
    Ok(())
}

fn get_resource(conn: &Connection, id: i64) -> Result<Value, String> {
    conn.query_row(
        &format!("SELECT {RESOURCE_FIELDS} FROM resources WHERE id=?1"),
        [id],
        row_to_resource,
    )
    .optional()
    .map_err(db_err)?
    .ok_or_else(|| "Referensi tidak ditemukan.".to_string())
}

pub fn list_resources(conn: &Connection) -> Result<Value, String> {
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {RESOURCE_FIELDS} FROM resources ORDER BY created_at DESC, id DESC"
        ))
        .map_err(db_err)?;
    let rows = stmt
        .query_map([], row_to_resource)
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;
    Ok(Value::Array(rows))
}

pub fn create_resource(conn: &Connection, body: &Value) -> Result<Value, String> {
    let d = parse_resource_body(body)?;
    ensure_resource_group(conn, d.group_id)?;
    conn.execute(
        "INSERT INTO resources (nama, deskripsi, link_video, group_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![d.nama, d.deskripsi, d.link_video, d.group_id, now_ms()],
    )
    .map_err(db_err)?;
    get_resource(conn, conn.last_insert_rowid())
}

pub fn update_resource(conn: &Connection, id: i64, body: &Value) -> Result<Value, String> {
    let id = check_id(id)?;
    let d = parse_resource_body(body)?;
    ensure_resource_group(conn, d.group_id)?;
    let changed = conn
        .execute(
            "UPDATE resources SET nama=?2, deskripsi=?3, link_video=?4, group_id=?5 WHERE id=?1",
            params![id, d.nama, d.deskripsi, d.link_video, d.group_id],
        )
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Referensi tidak ditemukan.".to_string());
    }
    get_resource(conn, id)
}

pub fn delete_resource(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM resources WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Referensi tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

/* ===================== Kelompok referensi ===================== */

pub fn list_resource_groups(conn: &Connection) -> Result<Value, String> {
    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.nama, g.created_at, COUNT(r.id) AS jumlah
             FROM resource_groups g LEFT JOIN resources r ON r.group_id = g.id
             GROUP BY g.id ORDER BY g.created_at ASC, g.id ASC",
        )
        .map_err(db_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "nama": r.get::<_, String>(1)?,
                "jumlah": r.get::<_, i64>(3)?,
                "createdAt": r.get::<_, i64>(2)?,
            }))
        })
        .map_err(db_err)?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(db_err)?;
    Ok(Value::Array(rows))
}

pub fn create_resource_group(conn: &Connection, body: &Value) -> Result<Value, String> {
    let nama = js_string(body.get("nama")).trim().to_string();
    if nama.is_empty() {
        return Err("Nama kelompok wajib diisi.".to_string());
    }
    let created_at = now_ms();
    conn.execute(
        "INSERT INTO resource_groups (nama, created_at) VALUES (?1, ?2)",
        params![nama, created_at],
    )
    .map_err(db_err)?;
    Ok(json!({
        "id": conn.last_insert_rowid(),
        "nama": nama,
        "jumlah": 0,
        "createdAt": created_at,
    }))
}

pub fn delete_resource_group(conn: &Connection, id: i64) -> Result<Value, String> {
    let id = check_id(id)?;
    let changed = conn
        .execute("DELETE FROM resource_groups WHERE id=?1", [id])
        .map_err(db_err)?;
    if changed == 0 {
        return Err("Kelompok referensi tidak ditemukan.".to_string());
    }
    Ok(json!({ "ok": true }))
}

/* ===================== Tes ===================== */

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("learninglog_test_{name}_{}", now_ms()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn entry_body(judul: &str) -> Value {
        json!({
            "judul": judul,
            "tanggal": "2026-10-19",
            "durasi": 45,
            "sumber": ["https://contoh.com", { "url": " https://b.com ", "judul": " B " }],
            "status": "Sedang dipelajari",
            "paham": 4,
            "dipelajari": "Materi A",
            "bingung": "",
            "tags": ["rust", "tauri"],
            "group_id": null
        })
    }

    #[test]
    fn entry_crud_and_validation() {
        let dir = temp_dir("entries");
        let conn = open_db(&dir).unwrap();

        let created = create_entry(&conn, &entry_body("Belajar Rust")).unwrap();
        let id = created["id"].as_i64().unwrap();
        assert_eq!(created["sumber"][1]["judul"], "B");
        assert_eq!(created["tags"][1], "tauri");

        let bad = create_entry(&conn, &json!({ "judul": "", "tanggal": "x" }));
        assert_eq!(bad.unwrap_err(), "Judul wajib diisi.");

        let mut edited = entry_body("Belajar Tauri");
        edited["durasi"] = json!(90);
        let updated = update_entry(&conn, id, &edited).unwrap();
        assert_eq!(updated["judul"], "Belajar Tauri");
        assert_eq!(updated["durasi"], 90);

        assert_eq!(delete_entry(&conn, id).unwrap()["ok"], true);
        assert_eq!(delete_entry(&conn, id).unwrap_err(), "Entri tidak ditemukan.");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn group_delete_detaches_entries() {
        let dir = temp_dir("groups");
        let conn = open_db(&dir).unwrap();
        let group = create_group(&conn, &json!({ "nama": "Rust" })).unwrap();
        let gid = group["id"].as_i64().unwrap();
        let mut body = entry_body("Entry");
        body["group_id"] = json!(gid);
        let entry = create_entry(&conn, &body).unwrap();
        assert_eq!(list_groups(&conn).unwrap()[0]["jumlah"], 1);

        delete_group(&conn, gid).unwrap();
        let entries = list_entries(&conn).unwrap();
        assert_eq!(entries[0]["id"], entry["id"]);
        assert!(entries[0]["group_id"].is_null());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn checklist_items_and_reset() {
        let dir = temp_dir("checklists");
        let conn = open_db(&dir).unwrap();
        let list = create_checklist(&conn, &json!({ "nama": "Proyek", "items": ["a", " ", "b"] })).unwrap();
        let cid = list["id"].as_i64().unwrap();
        assert_eq!(list["items"].as_array().unwrap().len(), 2);

        let item = add_checklist_item(&conn, cid, &json!({ "teks": "c" })).unwrap();
        let iid = item["id"].as_i64().unwrap();
        let done = update_checklist_item(&conn, iid, &json!({ "selesai": true })).unwrap();
        assert_eq!(done["selesai"], true);

        let reset = reset_checklist(&conn, cid).unwrap();
        assert!(reset["items"].as_array().unwrap().iter().all(|i| i["selesai"] == false));

        remove_checklist_item(&conn, iid).unwrap();
        delete_checklist(&conn, cid).unwrap();
        assert_eq!(list_checklists(&conn).unwrap().as_array().unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn drawing_crud_and_cascade() {
        let dir = temp_dir("drawings");
        let conn = open_db(&dir).unwrap();
        let entry = create_entry(&conn, &entry_body("Entry")).unwrap();
        let eid = entry["id"].as_i64().unwrap();
        let body = json!({
            "entry_id": eid,
            "label": "Konsep",
            "judul": "Alur",
            "data": { "strokes": [{ "color": "#2563EB", "width": 0, "erase": false, "points": [{ "x": 0.1, "y": 0.2 }, { "x": "bad", "y": 1 }] }] }
        });
        let drawing = create_drawing(&conn, &body).unwrap();
        let did = drawing["id"].as_i64().unwrap();
        assert_eq!(drawing["data"]["strokes"][0]["width"], 3.0);
        assert_eq!(drawing["data"]["strokes"][0]["points"].as_array().unwrap().len(), 1);
        assert!(drawing["data"].get("background").is_none());

        // Foto latar + posisi/ukuran/rotasi tersimpan, src non-data-URL ditolak
        let bg = json!({
            "src": "data:image/jpeg;base64,AAAA",
            "x": 0.4, "y": 0.6, "w": 0.5, "h": 0.3, "rotation": 45.0
        });
        let with_bg = update_drawing(&conn, did, &json!({
            "label": "Konsep",
            "judul": "Alur",
            "data": { "strokes": [], "background": bg }
        }))
        .unwrap();
        assert_eq!(with_bg["data"]["background"], bg);
        for bad in [
            json!({ "src": "javascript:alert(1)" }),
            json!("data:image/jpeg;base64,AAAA"),
        ] {
            let bad_bg = update_drawing(&conn, did, &json!({
                "label": "Konsep",
                "judul": "Alur",
                "data": { "strokes": [], "background": bad }
            }));
            assert_eq!(bad_bg.unwrap_err(), "Foto latar tidak valid.");
        }

        let lite = list_drawings(&conn, Some(eid)).unwrap();
        assert_eq!(lite[0]["id"], did);
        assert!(lite[0].get("data").is_none());
        assert_eq!(list_drawings(&conn, Some(0)).unwrap_err(), "ID entri tidak valid.");

        delete_entry(&conn, eid).unwrap();
        assert_eq!(list_drawings(&conn, None).unwrap().as_array().unwrap().len(), 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn schedules_crud_and_validation() {
        let dir = temp_dir("schedules");
        let conn = open_db(&dir).unwrap();

        let b = create_schedule(&conn, &json!({ "judul": "Seminar online", "tanggal": "2026-12-28", "jam": "19:00" })).unwrap();
        let a = create_schedule(&conn, &json!({ "judul": "Kelas online", "tanggal": "2026-12-28", "jam": "08:30" })).unwrap();
        let c = create_schedule(&conn, &json!({ "judul": "Deadline proyek", "tanggal": "2026-12-29", "jam": "23:59" })).unwrap();
        let list = list_schedules(&conn).unwrap();
        let ids: Vec<i64> = list.as_array().unwrap().iter().map(|s| s["id"].as_i64().unwrap()).collect();
        assert_eq!(ids, vec![a["id"].as_i64().unwrap(), b["id"].as_i64().unwrap(), c["id"].as_i64().unwrap()]);

        let bid = b["id"].as_i64().unwrap();
        assert_eq!(b["selesai"], false);
        let updated = update_schedule(&conn, bid, &json!({ "judul": "Seminar online UI/UX", "tanggal": "2026-12-28", "jam": "20:00" })).unwrap();
        assert_eq!(updated["judul"], "Seminar online UI/UX");
        assert_eq!(updated["jam"], "20:00");
        assert_eq!(updated["selesai"], false);
        // Centang selesai bisa dipasang & dilepas, dan tidak hilang saat jadwal diubah
        assert_eq!(set_schedule_done(&conn, bid, true).unwrap()["selesai"], true);
        let updated_again = update_schedule(&conn, bid, &json!({ "judul": "Seminar online UI/UX", "tanggal": "2026-12-28", "jam": "20:00" })).unwrap();
        assert_eq!(updated_again["selesai"], true);
        assert_eq!(set_schedule_done(&conn, bid, false).unwrap()["selesai"], false);
        assert_eq!(set_schedule_done(&conn, 999999, true).unwrap_err(), "Jadwal tidak ditemukan.");

        for (body, err) in [
            (json!({ "judul": "", "tanggal": "2026-12-28", "jam": "19:00" }), "Nama kegiatan wajib diisi."),
            (json!({ "judul": "X", "tanggal": "2026-13-28", "jam": "19:00" }), "Format tanggal tidak valid (YYYY-MM-DD)."),
            (json!({ "judul": "X", "tanggal": "2026-12-28", "jam": "25:00" }), "Format jam tidak valid (HH:MM)."),
        ] {
            assert_eq!(create_schedule(&conn, &body).unwrap_err(), err);
        }

        delete_schedule(&conn, bid).unwrap();
        assert_eq!(list_schedules(&conn).unwrap().as_array().unwrap().len(), 2);
        assert_eq!(delete_schedule(&conn, bid).unwrap_err(), "Jadwal tidak ditemukan.");

        // Jam opsional: boleh kosong / tidak dikirim, dan tetap bisa diubah
        let all_day = create_schedule(&conn, &json!({ "judul": "Belajar mandiri", "tanggal": "2026-12-28" })).unwrap();
        assert_eq!(all_day["jam"], "");
        let all_day_id = all_day["id"].as_i64().unwrap();
        let updated_all_day = update_schedule(&conn, all_day_id, &json!({ "judul": "Belajar mandiri", "tanggal": "2026-12-28", "jam": "" })).unwrap();
        assert_eq!(updated_all_day["jam"], "");
        let timed = update_schedule(&conn, all_day_id, &json!({ "judul": "Belajar mandiri", "tanggal": "2026-12-28", "jam": "07:15" })).unwrap();
        assert_eq!(timed["jam"], "07:15");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn legacy_schedules_table_gets_selesai_column() {
        let dir = temp_dir("schedules_migrate");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(DB_FILE);
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE schedules (
                   id INTEGER PRIMARY KEY AUTOINCREMENT, judul TEXT NOT NULL,
                   tanggal TEXT NOT NULL, jam TEXT NOT NULL, created_at INTEGER NOT NULL
                 );
                 INSERT INTO schedules (judul, tanggal, jam, created_at)
                 VALUES ('Jadwal lama', '2026-12-28', '', 1);",
            )
            .unwrap();
        }
        let conn = open(&path).unwrap();
        let list = list_schedules(&conn).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["selesai"], false);
        let id = list[0]["id"].as_i64().unwrap();
        assert_eq!(set_schedule_done(&conn, id, true).unwrap()["selesai"], true);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn resources_and_groups() {
        let dir = temp_dir("resources");
        let conn = open_db(&dir).unwrap();
        let group = create_resource_group(&conn, &json!({ "nama": "Animasi" })).unwrap();
        let gid = group["id"].as_i64().unwrap();
        let body = json!({ "nama": "GSAP", "deskripsi": "Animasi web", "link_video": "https://gsap.com", "group_id": gid });
        let res = create_resource(&conn, &body).unwrap();
        let rid = res["id"].as_i64().unwrap();
        assert_eq!(list_resource_groups(&conn).unwrap()[0]["jumlah"], 1);

        let bad = create_resource(&conn, &json!({ "nama": "X", "link_video": "javascript:alert(1)" }));
        assert_eq!(bad.unwrap_err(), "Link video harus diawali http:// atau https://.");

        delete_resource_group(&conn, gid).unwrap();
        let res_list = list_resources(&conn).unwrap();
        assert!(res_list[0]["group_id"].is_null());
        update_resource(&conn, rid, &json!({ "nama": "GSAP 3", "link_video": "" })).unwrap();
        delete_resource(&conn, rid).unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn switch_data_dir_copies_when_target_empty_only() {
        let base = temp_dir("switch");
        let a = base.join("a");
        let b = base.join("b");
        let c = base.join("c");
        let conn_a = open_db(&a).unwrap();
        create_entry(&conn_a, &entry_body("Di folder A")).unwrap();

        let (conn_b, copied) = switch_data_dir(&a, &b).unwrap();
        assert!(copied);
        assert_eq!(list_entries(&conn_b).unwrap().as_array().unwrap().len(), 1);
        drop(conn_b);

        // Folder C sudah punya database sendiri → tidak disalin, pakai data C
        let conn_c = open_db(&c).unwrap();
        create_entry(&conn_c, &entry_body("C1")).unwrap();
        create_entry(&conn_c, &entry_body("C2")).unwrap();
        drop(conn_c);
        let (conn_c2, copied_again) = switch_data_dir(&a, &c).unwrap();
        assert!(!copied_again);
        assert_eq!(list_entries(&conn_c2).unwrap().as_array().unwrap().len(), 2);
        let _ = std::fs::remove_dir_all(base);
    }
}
