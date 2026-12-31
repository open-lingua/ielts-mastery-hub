use std::path::Path;

use core_db::database::seed_data::run_seed_data_from_dirs;
use core_db::database::Db;
use core_domain::error::AppError;
use tauri::Manager;

/// Resource-relative paths (as configured in `tauri.conf.json`'s
/// `bundle.resources`) to the directories bundling seed `.sql` files for
/// each module, keyed by a short module name used as the tracking-table
/// identifier prefix (e.g. `reading/ielts_reading_...sql`).
///
/// Resolved at *runtime* via `tauri::Manager::path()`'s `resolve(..,
/// BaseDirectory::Resource)`, mirroring
/// `listening_assets_migration`/`writing_assets_migration`'s resource
/// resolution — see those modules' docs for why this must happen at
/// runtime rather than compile time.
const SEED_SQL_RESOURCE_DIRS: [(&str, &str); 3] = [
    ("reading", "seeds/reading"),
    ("listening", "seeds/listening"),
    ("writing", "seeds/writing"),
];

/// Applies every not-yet-applied seed `.sql` file bundled under
/// `seeds/reading`, `seeds/listening`, and `seeds/writing` to `pool`.
///
/// Unlike schema migrations, seed files are **not** run through
/// `sqlx::migrate!`: that macro's directory resolver only scans the
/// immediate files of the given directory (it does not recurse), so
/// pointing it at `./src/database/seeds` (whose `.sql` files all live one
/// level down, under per-module subfolders) always resolved to zero
/// migrations and silently applied nothing. This function walks each
/// module's resource directory directly instead, tracking what's been
/// applied in `_imh_applied_seeds`.
pub async fn run_seed_data(pool: &Db, app_handle: &tauri::AppHandle) -> Result<(), AppError> {
    let mut dirs = Vec::with_capacity(SEED_SQL_RESOURCE_DIRS.len());
    for (module, resource_path) in SEED_SQL_RESOURCE_DIRS {
        let dir = app_handle
            .path()
            .resolve(resource_path, tauri::path::BaseDirectory::Resource)
            .map_err(|e| {
                AppError::Validation(format!(
                    "failed to resolve seed resource directory {resource_path}: {e}"
                ))
            })?;
        dirs.push((module, dir));
    }

    let dir_refs: Vec<(&str, &Path)> = dirs.iter().map(|(m, p)| (*m, p.as_path())).collect();
    run_seed_data_from_dirs(pool, &dir_refs).await
}
