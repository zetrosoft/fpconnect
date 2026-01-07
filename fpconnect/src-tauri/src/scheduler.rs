use log::{info, error};
use tokio::time::{self, Duration};
use crate::db;
use crate::fingerprint;
use crate::api; // Add this line

pub async fn start_scheduler() {
    info!("Scheduler started.");
    // In a real application, you would load settings and schedules here
    // For now, we'll just log a message every few seconds
    let mut interval = time::interval(Duration::from_secs(5));

    loop {
        interval.tick().await;
        info!("Scheduler tick: Checking for tasks...");

        // Example: Load settings and decide what to do
        match db::load_settings() {
            Ok(settings) => {
                info!("Loaded settings in scheduler: {:?}", settings);
                if let Some(method) = settings.read_method {
                    match method.as_str() {
                        "live" => {
                            info!("Read method is LIVE. Performing live read (mock)...");
                            // In a real app, you'd continuously check for new logs
                            match fingerprint::download_attendance_logs("192.168.1.201").await {
                                Ok(logs) => {
                                    info!("Live read (mock) successful. Downloaded {} logs.", logs.len());
                                    if let Some(ref server_url) = settings.server_url { // Changed here
                                        match api::send_data_to_server(server_url, logs).await {
                                            Ok(msg) => info!("{}", msg),
                                            Err(e) => error!("Failed to send live data to server: {}", e),
                                        }
                                    } else {
                                        info!("No server URL configured for live data.");
                                    }
                                },
                                Err(e) => error!("Live read (mock) failed: {}", e),
                            }
                        },
                        "scheduled" => {
                            info!("Read method is SCHEDULED. Checking schedules...");
                            match db::load_schedules() {
                                Ok(schedules) => {
                                    if schedules.is_empty() {
                                        info!("No schedules configured.");
                                    } else {
                                        info!("Found {} schedules. Checking if any schedule is due.", schedules.len());
                                        // In a real app, you'd compare current time with start_time/end_time
                                        // For mock, we'll just log them
                                        for schedule in schedules {
                                            info!("Processing scheduled task: {} s/d {}", schedule.start_time, schedule.end_time);
                                            // Simulate downloading logs for each scheduled period
                                            match fingerprint::download_attendance_logs("192.168.1.201").await {
                                                Ok(logs) => {
                                                    info!("Scheduled read (mock) successful for {}-{}. Downloaded {} logs.", schedule.start_time, schedule.end_time, logs.len());
                                                    if let Some(ref server_url) = settings.server_url { // Changed here
                                                        match api::send_data_to_server(server_url, logs).await {
                                                            Ok(msg) => info!("{}", msg),
                                                            Err(e) => error!("Failed to send scheduled data to server: {}", e),
                                                        }
                                                    } else {
                                                        info!("No server URL configured for scheduled data.");
                                                    }
                                                },
                                                Err(e) => error!("Scheduled read (mock) failed for {}-{}: {}", schedule.start_time, schedule.end_time, e),
                                            }
                                        }
                                    }
                                },
                                Err(e) => error!("Failed to load schedules: {}", e),
                            }
                        },
                        _ => info!("Unknown read method: {}", method),
                    }
                } else {
                    info!("No read method configured.");
                }
            },
            Err(e) => error!("Failed to load settings in scheduler: {}", e),
        }
    }
}
