use core_db::database::asset_sync::AssetSyncOutcome;
use core_db::database::writing_assets_migration::sync_writing_assets_from_dir;
use core_db::database::Db;
use core_domain::error::AppError;
use tauri::Manager;

/// Resource-relative path (as configured in `tauri.conf.json`'s
/// `bundle.resources`) to the directory bundling seed images for Writing
/// Task 1 prompts, whose filenames (stem) are `writing_tasks.id` values.
///
/// Resolved at *runtime* via `tauri::Manager::path()`'s
/// `resolve(.., BaseDirectory::Resource)`, so it works both in dev (Tauri
/// resolves resources relative to the crate/source tree) and in a
/// distributed production bundle (resolved relative to the bundled app's
/// Resources directory) — see `sync_writing_assets_to_local_storage`.
const SEED_WRITING_ASSETS_RESOURCE_PATH: &str = "seeds/writing/writing-assets";

/// Copies bundled seed images for Writing Task 1 prompts
/// (`SEED_WRITING_ASSETS_DIR`) into the user's local
/// `$HOME/.imh/writing-assets/` storage, backfilling each matching
/// `writing_tasks.image_url` to point at the copied file.
///
/// Idempotent: a task is skipped entirely once its destination file already
/// exists on disk, so re-running this on every app startup is a cheap no-op
/// once assets are seeded, and it never clobbers an `image_url` a user has
/// since intentionally changed away from the seeded value.
///
/// Individual per-file problems (a task subfolder with no `figure.<ext>`
/// file inside it, a `task_id` with no matching `writing_tasks` row, a
/// copy/IO error, or a failed `UPDATE`) are logged with `log::warn!`/`log::error!`
/// and skipped — they never abort the sync or block app startup. A missing
/// seed source directory is also non-fatal (see [`AssetSyncOutcome::SourceMissing`]):
/// it's logged loudly with `log::warn!` (including the exact resolved path) so it's
/// visible in both `tauri dev` and packaged-build logs, but never blocks startup,
/// since a build may legitimately ship without seed assets. Only a missing
/// `$HOME`/`%USERPROFILE%` is propagated as `Err`.
pub async fn sync_writing_assets_to_local_storage(
    pool: &Db,
    app_handle: &tauri::AppHandle,
) -> Result<AssetSyncOutcome, AppError> {
    let home = core_db::database::home_dir().ok_or_else(|| {
        AppError::Validation("HOME/USERPROFILE environment variable is not set".to_string())
    })?;
    let source_dir = app_handle
        .path()
        .resolve(
            SEED_WRITING_ASSETS_RESOURCE_PATH,
            tauri::path::BaseDirectory::Resource,
        )
        .map_err(|e| {
            AppError::Validation(format!(
                "failed to resolve writing asset seed resource directory {SEED_WRITING_ASSETS_RESOURCE_PATH}: {e}"
            ))
        })?;

    let source_exists = tokio::fs::metadata(&source_dir).await.is_ok();
    log::info!(
        "[sync_writing_assets_to_local_storage] resolved seed source directory to {} (exists: {source_exists})",
        source_dir.display()
    );

    let outcome = sync_writing_assets_from_dir(pool, &source_dir, &home).await?;
    if let AssetSyncOutcome::SourceMissing { source_dir } = &outcome {
        log::warn!(
            "[sync_writing_assets_to_local_storage] seed source directory {} does not exist; no writing task images were copied. \
             If this is unexpected (e.g. not an intentionally asset-free build), check `bundle.resources` in tauri.conf.json \
             and how resources are resolved in this environment.",
            source_dir.display()
        );
    }
    Ok(outcome)
}
