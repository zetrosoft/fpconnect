use rusqlite::{Connection, Result};
use std::path::Path;
use crate::models::{Settings, Schedule};
use log::{info, error}; // Import error macro

const DB_FILE: &str = "settings.db";

pub fn init_db() -> Result<()> {
    info!("Checking if database file exists: {}", DB_FILE);
    if !Path::new(DB_FILE).exists() {
        info!("Database file does not exist. Creating new database and tables.");
        let conn = Connection::open(DB_FILE).map_err(|e| {
            error!("Failed to open database connection: {}", e);
            e
        })?;
        conn.execute(
            "CREATE TABLE settings (
                key   TEXT PRIMARY KEY,
                value TEXT
            )",
            [],
        ).map_err(|e| {
            error!("Failed to create settings table: {}", e);
            e
        })?;
        // Drop existing schedules table if it exists to handle schema changes during development
        conn.execute("DROP TABLE IF EXISTS schedules", []).map_err(|e| {
            error!("Failed to drop schedules table: {}", e);
            e
        })?;
        conn.execute(
            "CREATE TABLE schedules (
                id         INTEGER PRIMARY KEY AUTOINCREMENT,
                start_time TEXT NOT NULL,
                end_time   TEXT NOT NULL
            )",
            [],
        ).map_err(|e| {
            error!("Failed to create schedules table: {}", e);
            e
        })?;
        info!("Database tables created successfully.");
    } else {
        info!("Database file already exists. Checking/updating schedules table schema.");
        let conn = Connection::open(DB_FILE).map_err(|e| {
            error!("Failed to open database connection: {}", e);
            e
        })?;
        // Attempt to add new columns if they don't exist, or recreate table if schema is incompatible
        // For simplicity during development, we'll just drop and recreate if schema is different
        let mut stmt = conn.prepare("PRAGMA table_info(schedules)").map_err(|e| {
            error!("Failed to prepare PRAGMA statement: {}", e);
            e
        })?;
        let column_names: Vec<String> = stmt.query_map([], |row| row.get(1))
            .map_err(|e| {
                error!("Failed to query PRAGMA table_info: {}", e);
                e
            })?
            .filter_map(|c| c.ok())
            .collect();

        if !column_names.contains(&"start_time".to_string()) || !column_names.contains(&"end_time".to_string()) {
            info!("Schedules table schema is outdated. Dropping and recreating table.");
            conn.execute("DROP TABLE IF EXISTS schedules", []).map_err(|e| {
                error!("Failed to drop schedules table during schema update: {}", e);
                e
            })?;
            conn.execute(
                "CREATE TABLE schedules (
                    id         INTEGER PRIMARY KEY AUTOINCREMENT,
                    start_time TEXT NOT NULL,
                    end_time   TEXT NOT NULL
                )",
                [],
            ).map_err(|e| {
                error!("Failed to recreate schedules table during schema update: {}", e);
                e
            })?;
            info!("Schedules table recreated with new schema.");
        } else {
            info!("Schedules table schema is up to date.");
        }
    }
    Ok(())
}

pub fn save_settings(settings: &Settings) -> Result<()> {
    info!("Opening database to save settings.");
    let conn = Connection::open(DB_FILE).map_err(|e| {
        error!("Failed to open database connection: {}", e);
        e
    })?;
    info!("Database opened. Saving settings: {:?}", settings);

    // Handle device_ips
    if let Some(ips) = &settings.device_ips {
        if ips.is_empty() {
            info!("Deleting empty device_ips from settings.");
            conn.execute("DELETE FROM settings WHERE key = 'device_ips'", []).map_err(|e| {
                error!("Failed to delete empty device_ips: {}", e);
                e
            })?;
        } else {
            info!("Saving device_ips: {}", ips);
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                ("device_ips", ips),
            ).map_err(|e| {
                error!("Failed to save device_ips: {}", e);
                e
            })?;
        }
    } else {
        info!("Deleting None device_ips from settings.");
        conn.execute("DELETE FROM settings WHERE key = 'device_ips'", []).map_err(|e| {
            error!("Failed to delete None device_ips: {}", e);
            e
        })?;
    }

    // Handle server_url: insert/replace if Some(value), delete if Some("") or None
    if let Some(url) = &settings.server_url {
        if url.is_empty() {
            info!("Deleting empty server_url from settings.");
            conn.execute("DELETE FROM settings WHERE key = 'server_url'", []).map_err(|e| {
                error!("Failed to delete empty server_url: {}", e);
                e
            })?;
        } else {
            info!("Saving server_url: {}", url);
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                ("server_url", url),
            ).map_err(|e| {
                error!("Failed to save server_url: {}", e);
                e
            })?;
        }
    } else {
        info!("Deleting None server_url from settings.");
        conn.execute("DELETE FROM settings WHERE key = 'server_url'", []).map_err(|e| {
            error!("Failed to delete None server_url: {}", e);
            e
        })?;
    }

    // Handle read_method
    if let Some(method) = &settings.read_method {
        if method.is_empty() {
            info!("Deleting empty read_method from settings.");
            conn.execute("DELETE FROM settings WHERE key = 'read_method'", []).map_err(|e| {
                error!("Failed to delete empty read_method: {}", e);
                e
            })?;
        } else {
            info!("Saving read_method: {}", method);
            conn.execute(
                "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                ("read_method", method),
            ).map_err(|e| {
                error!("Failed to save read_method: {}", e);
                e
            })?;
        }
    } else {
        info!("Deleting None read_method from settings.");
        conn.execute("DELETE FROM settings WHERE key = 'read_method'", []).map_err(|e| {
            error!("Failed to delete None read_method: {}", e);
            e
        })?;
    }

    info!("Settings saved successfully.");
    Ok(())
}

pub fn load_settings() -> Result<Settings> {
    info!("Opening database to load settings.");
    let conn = Connection::open(DB_FILE).map_err(|e| {
        error!("Failed to open database connection: {}", e);
        e
    })?;
    info!("Database opened. Loading settings.");
    let mut stmt = conn.prepare("SELECT key, value FROM settings").map_err(|e| {
        error!("Failed to prepare SELECT settings statement: {}", e);
        e
    })?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get(0)?, row.get(1)?))
    }).map_err(|e| {
        error!("Failed to query settings: {}", e);
        e
    })?;

    let mut settings = Settings::default();
    for row in rows {
        let (key, value): (String, String) = row.map_err(|e| {
            error!("Failed to get row from settings query: {}", e);
            e
        })?;
        info!("Loaded setting: key={}, value={}", key, value);
        match key.as_str() {
            "device_ips" => settings.device_ips = Some(value),
            "server_url" => settings.server_url = Some(value),
            "read_method" => settings.read_method = Some(value),
            _ => {}
        }
    }
    info!("Settings loaded successfully: {:?}", settings);
    Ok(settings)
}

pub fn save_schedule(schedule: &Schedule) -> Result<()> {
    info!("Opening database to save schedule.");
    let conn = Connection::open(DB_FILE).map_err(|e| {
        error!("Failed to open database connection: {}", e);
        e
    })?;
    info!("Database opened. Saving schedule: {:?}", schedule);
    conn.execute(
        "INSERT INTO schedules (start_time, end_time) VALUES (?1, ?2)",
        &[&schedule.start_time, &schedule.end_time],
    ).map_err(|e| {
        error!("Failed to insert schedule: {}", e);
        e
    })?;
    info!("Schedule saved successfully.");
    Ok(())
}

pub fn load_schedules() -> Result<Vec<Schedule>> {
    info!("Opening database to load schedules.");
    let conn = Connection::open(DB_FILE).map_err(|e| {
        error!("Failed to open database connection: {}", e);
        e
    })?;
    info!("Database opened. Loading schedules.");
    let mut stmt = conn.prepare("SELECT id, start_time, end_time FROM schedules").map_err(|e| {
        error!("Failed to prepare SELECT schedules statement: {}", e);
        e
    })?;
    let schedules_iter = stmt.query_map([], |row| {
        Ok(Schedule {
            id: row.get(0)?,
            start_time: row.get(1)?,
            end_time: row.get(2)?,
        })
    }).map_err(|e| {
        error!("Failed to query schedules: {}", e);
        e
    })?;

    let mut schedules = Vec::new();
    for schedule in schedules_iter {
        schedules.push(schedule.map_err(|e| {
            error!("Failed to get row from schedules query: {}", e);
            e
        })?);
    }
    info!("Schedules loaded successfully: {:?}", schedules);
    Ok(schedules)
}

pub fn delete_schedule(id: i32) -> Result<()> {
    info!("Opening database to delete schedule with ID: {}", id);
    let conn = Connection::open(DB_FILE).map_err(|e| {
        error!("Failed to open database connection: {}", e);
        e
    })?;
    conn.execute("DELETE FROM schedules WHERE id = ?1", [&id]).map_err(|e| {
        error!("Failed to delete schedule: {}", e);
        e
    })?;
    info!("Schedule with ID {} deleted successfully.", id);
    Ok(())
}