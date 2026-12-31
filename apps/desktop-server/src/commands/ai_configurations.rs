use tauri::State;

use core_db::database::Db;
use core_domain::models::ai_configurations::{AiConfigurationSummary, SaveAiConfiguration};
use core_services::services::ai_configuration_service as service;
use core_services::state::AiConfigKey;

#[tauri::command]
pub async fn list_ai_configurations(
    db: State<'_, Db>,
    key: State<'_, AiConfigKey>,
) -> Result<Vec<AiConfigurationSummary>, String> {
    service::list_configurations(&db, &key)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn save_ai_configuration(
    db: State<'_, Db>,
    key: State<'_, AiConfigKey>,
    input: SaveAiConfiguration,
) -> Result<AiConfigurationSummary, String> {
    service::save_configuration(&db, &key, &input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn delete_ai_configuration(db: State<'_, Db>, provider_id: String) -> Result<(), String> {
    service::delete_configuration(&db, &provider_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn activate_ai_configuration(
    db: State<'_, Db>,
    key: State<'_, AiConfigKey>,
    provider_id: String,
) -> Result<AiConfigurationSummary, String> {
    service::activate_configuration(&db, &key, &provider_id)
        .await
        .map_err(Into::into)
}
