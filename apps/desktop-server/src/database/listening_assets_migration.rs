use std::path::Path;

use core_db::database::asset_sync::AssetSyncOutcome;
use core_db::database::listening_assets_migration::{
    sync_listening_assets_from_dir, LISTENING_ASSETS_DIR_NAME,
};
use core_db::database::Db;
use core_domain::error::AppError;
use tauri::Manager;

/// Resource-relative path (as configured in `tauri.conf.json`'s
/// `bundle.resources`) to the directory bundling seed Listening test
/// assets, keyed by `<test_id>/` subfolder (currently `tts-config/*.json`
/// files and, once generated, `section-<N>.mp3` audio files).
///
/// Resolved at *runtime* via `tauri::Manager::path()`'s
/// `resolve(.., BaseDirectory::Resource)`, mirroring
/// `writing_assets_migration::SEED_WRITING_ASSETS_RESOURCE_PATH` — see that
/// module's docs for why this must be resolved at runtime rather than baked
/// in at compile time.
const SEED_LISTENING_ASSETS_RESOURCE_PATH: &str = "seeds/listening/listening-assets";

/// Copies bundled seed Listening test audio assets (`SEED_LISTENING_ASSETS_DIR`)
/// into the user's local `$HOME/.imh/listening-assets/` storage, backfilling
/// each matching `listening_sections.audio_url` to point at a freshly-copied
/// `section-<N>.mp3` file.
///
/// Purely additive/non-destructive: only files missing from the
/// destination are copied over; anything already present under
/// `$HOME/.imh/listening-assets/` (whether seeded previously or created by
/// the user/app) is left untouched, and `audio_url` is only ever backfilled
/// — never overwritten once set. Individual per-entry problems (an
/// unreadable subdirectory, an unreadable file, a failed copy, a failed
/// `audio_url` update) are logged with `log::warn!`/`log::error!` and
/// skipped — they never abort the sync or block app startup. A missing seed
/// source directory is also non-fatal (see [`AssetSyncOutcome::SourceMissing`]):
/// it's logged loudly with `log::warn!` (including the exact resolved path)
/// so it's visible in both `tauri dev` and packaged-build logs, but never
/// blocks startup, since a build may legitimately ship without seed assets.
/// Only a missing `$HOME`/`%USERPROFILE%` is propagated as `Err`.
pub async fn sync_listening_assets_to_local_storage(
    pool: &Db,
    app_handle: &tauri::AppHandle,
) -> Result<AssetSyncOutcome, AppError> {
    let home = core_db::database::home_dir().ok_or_else(|| {
        AppError::Validation("HOME/USERPROFILE environment variable is not set".to_string())
    })?;
    let dest_root = Path::new(&home)
        .join(".imh")
        .join(LISTENING_ASSETS_DIR_NAME);
    let source_dir = app_handle
        .path()
        .resolve(
            SEED_LISTENING_ASSETS_RESOURCE_PATH,
            tauri::path::BaseDirectory::Resource,
        )
        .map_err(|e| {
            AppError::Validation(format!(
                "failed to resolve listening asset seed resource directory {SEED_LISTENING_ASSETS_RESOURCE_PATH}: {e}"
            ))
        })?;

    let source_exists = tokio::fs::metadata(&source_dir).await.is_ok();
    log::info!(
        "[sync_listening_assets_to_local_storage] resolved seed source directory to {} (exists: {source_exists})",
        source_dir.display()
    );

    let outcome = sync_listening_assets_from_dir(pool, &source_dir, &dest_root).await?;
    if let AssetSyncOutcome::SourceMissing { source_dir } = &outcome {
        log::warn!(
            "[sync_listening_assets_to_local_storage] seed source directory {} does not exist; no listening test audio was copied. \
             If this is unexpected (e.g. not an intentionally asset-free build), check `bundle.resources` in tauri.conf.json \
             and how resources are resolved in this environment.",
            source_dir.display()
        );
    }
    Ok(outcome)
}
