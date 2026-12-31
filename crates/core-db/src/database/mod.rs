use std::path::PathBuf;

use core_domain::error::AppError;

pub mod asset_sync;
pub mod listening_assets_migration;
pub mod seed_data;
pub mod writing_assets_migration;

pub type Db = sqlx::SqlitePool;

/// Bundle identifier used to namespace the app's data directory, matching
/// `identifier` in `tauri.conf.json`.
pub const APP_IDENTIFIER: &str = "com.openlingua.ieltsmasteryhub";

/// Resolves the SQLite connection URL to use at runtime.
///
/// If `DATABASE_URL` is set in the environment, it is returned verbatim
/// (trusted as-is, matching the standard `sqlx` convention). Otherwise, a
/// default path is derived per OS using only `std::env`:
///
/// - macOS: `$HOME/Library/Application Support/<identifier>/imh.db`
/// - Linux: `$HOME/.local/share/<identifier>/imh.db`
/// - Windows: `%APPDATA%\<identifier>\imh.db`
pub fn resolve_database_url() -> Result<String, AppError> {
    if let Ok(url) = std::env::var("DATABASE_URL") {
        if !url.is_empty() {
            return Ok(url);
        }
    }

    let db_path = default_db_path(std::env::consts::OS)?;
    Ok(format!("sqlite://{}?mode=rwc", db_path.to_string_lossy()))
}

/// Builds the default database file path for the given OS identifier
/// (as returned by `std::env::consts::OS`), reading the appropriate
/// home/user directory environment variable.
pub fn default_db_path(os: &str) -> Result<PathBuf, AppError> {
    match os {
        "macos" => {
            let home = std::env::var("HOME").map_err(|_| {
                AppError::Validation("HOME environment variable is not set".to_string())
            })?;
            Ok(PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(APP_IDENTIFIER)
                .join("imh.db"))
        }
        "windows" => {
            let app_data = std::env::var("APPDATA").map_err(|_| {
                AppError::Validation("APPDATA environment variable is not set".to_string())
            })?;
            Ok(PathBuf::from(app_data).join(APP_IDENTIFIER).join("imh.db"))
        }
        _ => {
            // Linux and other Unix-like platforms.
            let home = std::env::var("HOME").map_err(|_| {
                AppError::Validation("HOME environment variable is not set".to_string())
            })?;
            Ok(PathBuf::from(home)
                .join(".local")
                .join("share")
                .join(APP_IDENTIFIER)
                .join("imh.db"))
        }
    }
}

/// Resolves the current user's home directory across platforms, for callers
/// that store data under a fixed `<home>/.imh/...` layout regardless of OS
/// (unlike [`default_db_path`], which branches per OS).
///
/// Prefers `$HOME` (always set on Linux/macOS, and also set on Windows in
/// some environments, e.g. Git Bash/MSYS or CI runners that export it),
/// falling back to Windows' `%USERPROFILE%` when `HOME` isn't set — native
/// Windows shells (`cmd.exe`, PowerShell) don't set `HOME` by default.
/// Returns `None` if neither variable is set.
pub fn home_dir() -> Option<String> {
    std::env::var("HOME")
        .ok()
        .or_else(|| std::env::var("USERPROFILE").ok())
}

/// Extracts the filesystem path from a `sqlite://...` connection URL (stripping any
/// trailing `?mode=...` query string). Shared by [`init`] and by callers that need the
/// database's directory without opening a connection (e.g. to locate sibling files like
/// the AI credentials encryption key).
pub fn resolve_db_path(db_url: &str) -> PathBuf {
    let db_path = db_url
        .strip_prefix("sqlite://")
        .and_then(|s| s.split('?').next())
        .unwrap_or(db_url);
    PathBuf::from(db_path)
}
