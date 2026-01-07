use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Default)]
pub struct Settings {
    pub device_ips: Option<String>,
    pub server_url: Option<String>,
    pub read_method: Option<String>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Schedule {
    pub id: i32,
    pub start_time: String,
    pub end_time: String,
}
