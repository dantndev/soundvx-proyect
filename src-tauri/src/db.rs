use rusqlite::{params, Connection, Result};
use std::path::Path;
use std::sync::Mutex;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AudioSample {
    pub id: String,
    pub name: String,
    pub path: String,
    pub category: String,
    pub sub_category: String,
    pub bpm: Option<u32>,
    pub sample_type: String, // "One Shot" or "Loop"
    pub library: String,
    pub key: Option<String>,
    pub duration: Option<String>,
    pub is_favorite: bool,
    pub date_added: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct FilterOptions {
    pub search: Option<String>,
    pub collection: Option<String>, // path or name. We will use path for robustness or library name
    pub is_favorite: Option<bool>,
    pub sort_by: Option<String>, // "date", "bpm", "key", "type" (category)
    pub recent: Option<bool>, // limit 100 desc
}

pub struct AppState {
    pub db: Mutex<Connection>,
}

pub fn init_db<P: AsRef<Path>>(path: P) -> Result<Connection> {
    let conn = Connection::open(path)?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS samples (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL,
            category TEXT,
            sub_category TEXT,
            bpm INTEGER,
            sample_type TEXT,
            library TEXT,
            key TEXT,
            duration TEXT,
            is_favorite BOOLEAN DEFAULT 0,
            date_added INTEGER DEFAULT 0
        )",
        [],
    )?;

    // Migrations
    let _ = conn.execute("ALTER TABLE samples ADD COLUMN is_favorite BOOLEAN DEFAULT 0", []);
    let _ = conn.execute("ALTER TABLE samples ADD COLUMN date_added INTEGER DEFAULT 0", []);

    // Performance Indexes
    let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_category ON samples (category)", []);
    let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_bpm ON samples (bpm)", []);
    let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_key ON samples (key)", []);
    let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_name ON samples (name)", []);
    let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_fav ON samples (is_favorite)", []);
    let _ = conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_date ON samples (date_added)", []);

    conn.execute(
        "CREATE TABLE IF NOT EXISTS collections (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            path TEXT NOT NULL
        )",
        [],
    )?;

    Ok(conn)
}

pub fn insert_sample(conn: &Connection, sample: &AudioSample) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO samples (id, name, path, category, sub_category, bpm, sample_type, library, key, duration, is_favorite, date_added)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            sample.id,
            sample.name,
            sample.path,
            sample.category,
            sample.sub_category,
            sample.bpm,
            sample.sample_type,
            sample.library,
            sample.key,
            sample.duration,
            sample.is_favorite,
            sample.date_added
        ],
    )?;
    Ok(())
}

pub fn get_all_samples(conn: &Connection, filters: FilterOptions) -> Result<Vec<AudioSample>> {
    let mut sql = "SELECT id, name, path, category, sub_category, bpm, sample_type, library, key, duration, is_favorite, date_added FROM samples WHERE 1=1".to_string();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    // Search
    if let Some(s) = filters.search {
        if !s.is_empty() {
            sql.push_str(" AND (name LIKE ? OR category LIKE ? OR library LIKE ?)");
            let fuzzy = format!("%{}%", s);
            params_vec.push(Box::new(fuzzy.clone()));
            params_vec.push(Box::new(fuzzy.clone()));
            params_vec.push(Box::new(fuzzy));
        }
    }

    // Collection (Library)
    if let Some(col) = filters.collection {
        if !col.is_empty() {
             sql.push_str(" AND library = ?");
             params_vec.push(Box::new(col));
        }
    }

    // Favorites
    if let Some(fav) = filters.is_favorite {
        if fav {
            sql.push_str(" AND is_favorite = 1");
        }
    }

    // Sort & Limit
    if let Some(sort) = filters.sort_by {
        match sort.as_str() {
            "bpm" => sql.push_str(" ORDER BY bpm ASC"), // Or toggle desc? Simple ASC for now per prompt "sort by BPM"
            "key" => sql.push_str(" ORDER BY key ASC"),
            "type" => sql.push_str(" ORDER BY category ASC"),
            "date" => sql.push_str(" ORDER BY date_added DESC"),
            _ => sql.push_str(" ORDER BY date_added DESC"), // Default Global Pool
        }
    } else {
        // Default to date descending (newest first)
        sql.push_str(" ORDER BY date_added DESC");
    }

    // Recent Limit
    if let Some(recent) = filters.recent {
        if recent {
            sql.push_str(" LIMIT 100");
        }
    }

    let mut stmt = conn.prepare(&sql)?;

    let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();

    let sample_iter = stmt.query_map(params_refs.as_slice(), |row| {
        Ok(AudioSample {
            id: row.get(0)?,
            name: row.get(1)?,
            path: row.get(2)?,
            category: row.get(3)?,
            sub_category: row.get(4)?,
            bpm: row.get(5)?,
            sample_type: row.get(6)?,
            library: row.get(7)?,
            key: row.get(8)?,
            duration: row.get(9)?,
            is_favorite: row.get(10)?,
            date_added: row.get(11)?,
        })
    })?;

    let mut samples = Vec::new();
    for sample in sample_iter {
        samples.push(sample?);
    }
    Ok(samples)
}

pub fn toggle_favorite(conn: &Connection, id: String) -> Result<()> {
    // Check current state
    let current: bool = conn.query_row(
        "SELECT is_favorite FROM samples WHERE id = ?1",
        params![id],
        |row| row.get(0),
    )?;

    conn.execute(
        "UPDATE samples SET is_favorite = ?1 WHERE id = ?2",
        params![!current, id],
    )?;
    Ok(())
}

pub fn insert_collection(conn: &Connection, name: String, path: String) -> Result<()> {
    let exists: i32 = conn.query_row(
        "SELECT COUNT(*) FROM collections WHERE path = ?1",
        params![path],
        |row| row.get(0),
    ).unwrap_or(0);

    if exists == 0 {
        conn.execute(
            "INSERT INTO collections (name, path) VALUES (?1, ?2)",
            params![name, path],
        )?;
    }
    Ok(())
}

pub fn delete_collection(conn: &Connection, id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM collections WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

pub fn get_collections(conn: &Connection) -> Result<Vec<Collection>> {
    let mut stmt = conn.prepare("SELECT id, name, path FROM collections")?;
    let iter = stmt.query_map([], |row| {
        Ok(Collection {
            id: row.get(0)?,
            name: row.get(1)?,
            path: row.get(2)?,
        })
    })?;

    let mut collections = Vec::new();
    for c in iter {
        collections.push(c?);
    }
    Ok(collections)
}
