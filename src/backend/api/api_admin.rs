use dioxus::prelude::*;

#[post("/api/admin/logging", _auth: crate::backend::auth::SessionId)]
pub async fn api_change_log_level(file: bool, level: usize) -> Result<bool> {
    use crate::backend::logging::{change_console_logger_level, change_file_logger_level};
    use tracing::level_filters::LevelFilter;

    let level_filter = match level {
        0 => LevelFilter::TRACE,
        1 => LevelFilter::DEBUG,
        2 => LevelFilter::INFO,
        3 => LevelFilter::WARN,
        4 => LevelFilter::ERROR,
        _ => LevelFilter::OFF,
    };
    Ok(if file {
        change_file_logger_level(level_filter)
    } else {
        change_console_logger_level(level_filter)
    })
}
