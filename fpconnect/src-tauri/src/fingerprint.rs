use log::{info, error};

pub async fn test_connection(ip_address: &str) -> Result<String, String> {
    info!("Attempting to connect to (mock) fingerprint device at IP: {}", ip_address);
    // Simulate a delay for connection
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    // Simulate success or failure based on IP (for demonstration)
    if ip_address == "192.168.1.201" {
        info!("Successfully connected to (mock) device at {}", ip_address);
        Ok(format!("Koneksi ke mesin sidik jari (mock) di {} berhasil!", ip_address))
    } else {
        error!("Failed to connect to (mock) device at {}", ip_address);
        Err(format!("Gagal terhubung ke mesin sidik jari (mock) di {}. IP tidak valid untuk mock.", ip_address))
    }
}

pub async fn download_attendance_logs(ip_address: &str) -> Result<Vec<String>, String> {
    info!("Attempting to download attendance logs from (mock) device at IP: {}", ip_address);
    // Simulate a delay for downloading
    tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;

    if ip_address == "192.168.1.201" {
        info!("Successfully downloaded logs from (mock) device at {}", ip_address);
        Ok(vec![
            format!("Log from {}: User 1, 2026-01-07 08:00:00", ip_address),
            format!("Log from {}: User 2, 2026-01-07 08:05:00", ip_address),
            format!("Log from {}: User 1, 2026-01-07 17:00:00", ip_address),
        ])
    } else {
        error!("Failed to download logs from (mock) device at {}", ip_address);
        Err(format!("Gagal mengunduh log dari mesin sidik jari (mock) di {}. IP tidak valid untuk mock.", ip_address))
    }
}
