pub struct AppConfig {
    pub app_name: String,
    pub version: String,
}

impl AppConfig {
    pub fn new() -> Self {
        AppConfig {
            app_name: "文档协作系统".to_string(),
            version: "0.1.0".to_string(),
        }
    }
}
