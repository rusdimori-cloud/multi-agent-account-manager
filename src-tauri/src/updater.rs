// Stub aman Muse AI Kopdar: pembaruan dan komunitas penulis asli dinonaktifkan.
// Tipe dan tanda tangan publik dipertahankan agar modul lain tetap kompatibel.

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use url::Url;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
  pub current_version: String,
  pub latest_version: String,
  pub has_update: bool,
  pub release_notes: String,
  pub pub_date: Option<String>,
  pub download_url: Option<String>,
  pub sha256: Option<String>,
  pub filename: Option<String>,
  pub size: Option<u64>,
  pub release_page_url: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallUpdateRequest {
  pub version: String,
  pub download_url: String,
  pub sha256: Option<String>,
  pub filename: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallUpdateOutcome {
  pub status: String,
  pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProgressEvent {
  pub stage: String,
  pub downloaded: u64,
  pub total: Option<u64>,
  pub percent: Option<u8>,
  pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommunityQrInfo {
  pub title: String,
  pub subtitle: String,
  pub qr_data_url: Option<String>,
  pub wechat_qr_data_url: Option<String>,
  pub wechat_id: String,
  pub telegram_url: String,
  pub group_tip: String,
  pub github_url: String,
  pub updated_at: Option<String>,
  pub source: String,
}

pub async fn check_for_updates(app: &AppHandle) -> Result<UpdateCheckResult, String> {
  let current_version = app.package_info().version.to_string();
  Ok(UpdateCheckResult {
    latest_version: current_version.clone(),
    current_version,
    has_update: false,
    release_notes: String::new(),
    pub_date: None,
    download_url: None,
    sha256: None,
    filename: None,
    size: None,
    release_page_url: String::new(),
  })
}

pub async fn download_and_install_update(
  app: &AppHandle,
  req: InstallUpdateRequest,
) -> Result<InstallUpdateOutcome, String> {
  let _ = (app, req);
  Err("Pembaruan dinonaktifkan di Muse AI Kopdar".to_string())
}

pub async fn open_external_url(app: &AppHandle, raw_url: &str) -> Result<(), String> {
  let parsed = Url::parse(raw_url.trim()).map_err(|_| "Alamat tautan tidak valid".to_string())?;
  if parsed.scheme() != "https" && parsed.scheme() != "http" {
    return Err("Hanya tautan HTTP dan HTTPS yang dapat dibuka".to_string());
  }

  #[cfg(desktop)]
  {
    let _ = app;
    crate::platform::open_external_browser(parsed.as_str())
  }

  #[cfg(mobile)]
  {
    crate::platform::mobile::open_external_url(app, parsed.as_str()).await
  }
}

pub async fn fetch_community_qr(force: bool) -> Result<CommunityQrInfo, String> {
  let _ = force;
  Err("Komunitas dinonaktifkan di Muse AI Kopdar".to_string())
}
