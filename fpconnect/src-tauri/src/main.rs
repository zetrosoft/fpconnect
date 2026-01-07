// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod models;
mod fingerprint;
mod scheduler;
mod api; // Add this line

use models::{Settings, Schedule};
use log::{info, error};
use simple_logger::SimpleLogger;

#[tauri::command]
fn save_settings(settings: Settings) -> Result<(), String> {
    info!("Attempting to save settings: {:?}", settings);
    db::save_settings(&settings).map_err(|e| {
        error!("Failed to save settings: {}", e);
        e.to_string()
    })
}

#[tauri::command]
fn load_settings() -> Result<Settings, String> {
    info!("Attempting to load settings.");
    db::load_settings().map_err(|e| {
        error!("Failed to load settings: {}", e);
        e.to_string()
    })
}

#[tauri::command]
fn save_schedule(schedule: Schedule) -> Result<(), String> {
    info!("Attempting to save schedule: {:?}", schedule);
    db::save_schedule(&schedule).map_err(|e| {
        error!("Failed to save schedule: {}", e);
        e.to_string()
    })
}

#[tauri::command]
fn load_schedules() -> Result<Vec<Schedule>, String> {
    info!("Attempting to load schedules.");
    db::load_schedules().map_err(|e| {
        error!("Failed to load schedules: {}", e);
        e.to_string()
    })
}

#[tauri::command]
fn delete_schedule(id: i32) -> Result<(), String> {
    info!("Attempting to delete schedule with ID: {}", id);
    db::delete_schedule(id).map_err(|e| {
        error!("Failed to delete schedule: {}", e);
        e.to_string()
    })
}

#[tauri::command]
async fn test_connection(ip_address: String) -> Result<String, String> {
    info!("Attempting to test connection to (mock) fingerprint device at IP: {}", ip_address);
    fingerprint::test_connection(&ip_address).await
}

#[tokio::main]
async fn main() {
    SimpleLogger::new().init().expect("Failed to initialize logger");
    info!("Application starting up.");

    // Initialize the database
    info!("Attempting to initialize database.");
    if let Err(e) = db::init_db() {
        error!("Failed to initialize database: {}", e);
        std::process::exit(1);
    }
    info!("Database initialized successfully.");

    // Start the scheduler in a background task
    tokio::spawn(async {
        scheduler::start_scheduler().await;
    });
    info!("Scheduler background task spawned.");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            save_settings,
            load_settings,
            save_schedule,
            load_schedules,
            delete_schedule,
            test_connection
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
