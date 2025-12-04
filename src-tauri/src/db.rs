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
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub path: String,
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
            duration TEXT
        )",
        [],
    )?;

    // Performance Indexes
    conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_category ON samples (category)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_bpm ON samples (bpm)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_key ON samples (key)", [])?;
    conn.execute("CREATE INDEX IF NOT EXISTS idx_samples_name ON samples (name)", [])?; // Useful for search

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
        "INSERT OR REPLACE INTO samples (id, name, path, category, sub_category, bpm, sample_type, library, key, duration)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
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
            sample.duration
        ],
    )?;
    Ok(())
}

pub fn get_all_samples(conn: &Connection, search: &str) -> Result<Vec<AudioSample>> {
    let mut samples = Vec::new();

    if search.is_empty() {
        let mut stmt = conn.prepare("SELECT id, name, path, category, sub_category, bpm, sample_type, library, key, duration FROM samples")?;
        let sample_iter = stmt.query_map([], |row| {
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
            })
        })?;
        for sample in sample_iter {
            samples.push(sample?);
        }
    } else {
        // Use parameterized query
        let query_str = format!("%{}%", search);
        let mut stmt = conn.prepare(
            "SELECT id, name, path, category, sub_category, bpm, sample_type, library, key, duration FROM samples
             WHERE name LIKE ?1 OR category LIKE ?1 OR library LIKE ?1"
        )?;
        let sample_iter = stmt.query_map(params![query_str], |row| {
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
            })
        })?;
        for sample in sample_iter {
            samples.push(sample?);
        }
    }

    Ok(samples)
}

pub fn insert_collection(conn: &Connection, name: String, path: String) -> Result<()> {
    // Check if exists to avoid duplicates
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
