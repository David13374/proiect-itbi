use std::env;

pub struct Config {
    pub listen_port: u16,
    pub upstream_dns: String,
    pub blocklist_path: String,
    pub timeout_ms: u64,
}

impl Config {
    pub fn from_args() -> Self {
        let args: Vec<String> = env::args().collect();
        let listen_port = args
            .get(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(15353);
        let upstream_dns = args
            .get(2)
            .cloned()
            .unwrap_or_else(|| "8.8.8.8:53".to_string());
        let blocklist_path = args
            .get(3)
            .cloned()
            .unwrap_or_else(|| "blocklist.txt".to_string());

        Self {
            listen_port,
            upstream_dns,
            blocklist_path,
            timeout_ms: 2000,
        }
    }
}