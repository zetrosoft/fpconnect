use log::{info, error};
use reqwest;

pub async fn send_data_to_server(server_url: &str, data: Vec<String>) -> Result<String, String> {
    info!("Attempting to send data to server: {}", server_url);
    info!("Data to be sent: {:?}", data);

    if server_url.is_empty() {
        return Err("Server URL tidak boleh kosong.".to_string());
    }

    // Simulate sending data to a server
    // In a real application, you would make an actual HTTP POST request
    // For now, we'll just simulate success or failure
    tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;

    if server_url.contains("success") { // Simple mock for success
        info!("Data successfully sent to (mock) server: {}", server_url);
        Ok("Data berhasil dikirim ke server (mock).".to_string())
    } else if server_url.contains("error") { // Simple mock for error
        error!("Failed to send data to (mock) server: {}", server_url);
        Err("Gagal mengirim data ke server (mock).".to_string())
    } else {
        // Attempt a real HTTP POST request if not a mock URL
        let client = reqwest::Client::new();
        match client.post(server_url)
            .json(&data)
            .send()
            .await {
            Ok(response) => {
                if response.status().is_success() {
                    let response_text = response.text().await.unwrap_or_else(|_| "Empty response".to_string());
                    info!("Data successfully sent to server: {}. Response: {}", server_url, response_text);
                    Ok(format!("Data berhasil dikirim ke server. Respon: {}", response_text))
                } else {
                    let status = response.status();
                    let response_text = response.text().await.unwrap_or_else(|_| "Empty error response".to_string());
                    error!("Failed to send data to server: {}. Status: {}. Response: {}", server_url, status, response_text);
                    Err(format!("Gagal mengirim data ke server. Status: {}. Respon: {}", status, response_text))
                }
            },
            Err(e) => {
                error!("Failed to send data to server: {}. Error: {}", server_url, e);
                Err(format!("Gagal mengirim data ke server. Error: {}", e))
            }
        }
    }
}
