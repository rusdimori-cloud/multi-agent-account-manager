// Stub aman Muse AI Kopdar: jembatan browser dinonaktifkan.
// Signature publik dan bentuk tipe dipertahankan agar pemakai lama
// tetap terkompilasi, tetapi tidak ada server, koneksi ekstensi,
// maupun ekspor berkas ekstensi dari modul ini.

use crate::providers::ProviderId;
use crate::session_manager::SessionManager;
use crate::storage::{BrowserBridgeConfig, BrowserBridgeStatus, DEFAULT_BROWSER_BRIDGE_PORT};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex as StdMutex};
use tauri::AppHandle;

const DISABLED: &str = "dinonaktifkan di Muse AI Kopdar";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BrowserAgentDriver {
  UniversalReAct,
  NativeToolRelay,
}

impl BrowserAgentDriver {
  pub fn for_provider(_provider_id: &ProviderId) -> Self {
    Self::UniversalReAct
  }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeAccountItem {
  pub provider_id: String,
  pub provider_name: String,
  pub uuid: String,
  pub alias: String,
  pub is_external: bool,
  pub supports_vision: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageTabSummary {
  pub id: Option<i64>,
  #[serde(default)]
  pub title: String,
  #[serde(default)]
  pub url: String,
  #[serde(default)]
  pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageElementInfo {
  pub id: String,
  #[serde(default)]
  pub tag: String,
  #[serde(default)]
  pub r#type: String,
  #[serde(default)]
  pub role: String,
  #[serde(default)]
  pub text: String,
  #[serde(default)]
  pub placeholder: String,
  #[serde(default)]
  pub aria_label: String,
  #[serde(default)]
  pub href: String,
  #[serde(default)]
  pub value: String,
  #[serde(default)]
  pub checked: Option<bool>,
  #[serde(default)]
  pub is_password: bool,
  #[serde(default)]
  pub is_sensitive: bool,
  #[serde(default)]
  pub rect: Option<[i32; 4]>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageSnapshot {
  pub tab_id: Option<i64>,
  #[serde(default)]
  pub engine: String,
  #[serde(default)]
  pub url: String,
  #[serde(default)]
  pub title: String,
  #[serde(default)]
  pub selection: String,
  #[serde(default)]
  pub text: String,
  #[serde(default)]
  pub scroll_y: i64,
  #[serde(default)]
  pub scroll_height: i64,
  #[serde(default)]
  pub viewport_height: i64,
  #[serde(default)]
  pub elements: Vec<PageElementInfo>,
  #[serde(default)]
  pub tabs: Vec<PageTabSummary>,
  #[serde(default)]
  pub screenshot_base64: Option<String>,
  #[serde(default)]
  pub screenshot_mime: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BrowserAction {
  Observe,
  Navigate {
    url: String,
  },
  Click {
    #[serde(alias = "elementId", alias = "id", alias = "element", alias = "target")]
    element_id: String,
  },
  Type {
    #[serde(alias = "elementId", alias = "id", alias = "element", alias = "target")]
    element_id: String,
    text: String,
    #[serde(default = "default_true_bool")]
    clear: bool,
    #[serde(default, alias = "pressEnter")]
    press_enter: bool,
  },
  Select {
    #[serde(alias = "elementId", alias = "id", alias = "element", alias = "target")]
    element_id: String,
    value: String,
  },
  Scroll {
    #[serde(default = "default_scroll_dir")]
    direction: String,
    #[serde(default)]
    amount: Option<i32>,
  },
  Wait {
    #[serde(default = "default_wait_ms")]
    ms: u64,
  },
  OpenTab {
    url: String,
  },
  SwitchTab {
    #[serde(alias = "tabId")]
    tab_id: i64,
  },
  GoBack,
  PressKey {
    key: String,
    #[serde(default)]
    modifiers: Vec<String>,
  },
  SaveNote {
    #[serde(default)]
    title: String,
    content: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default, alias = "appendTo")]
    append_to: Option<String>,
  },
  AskUser {
    message: String,
  },
  Done {
    summary: String,
  },
}

fn default_true_bool() -> bool {
  true
}

fn default_scroll_dir() -> String {
  "down".to_string()
}

fn default_wait_ms() -> u64 {
  1500
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskAssessment {
  pub requires_approval: bool,
  pub action_label: String,
  pub reason: Option<String>,
}

pub fn generate_bridge_token() -> String {
  String::new()
}

pub fn constant_time_eq(a: &str, b: &str) -> bool {
  let _ = (a, b);
  false
}

pub fn validate_extension_origin(origin: Option<&str>) -> bool {
  let _ = origin;
  false
}

pub fn is_blocked_url_scheme(raw: &str) -> bool {
  let _ = raw;
  true
}

pub fn assess_action_risk(action: &BrowserAction, snapshot: &PageSnapshot) -> RiskAssessment {
  let _ = (action, snapshot);
  RiskAssessment {
    requires_approval: true,
    action_label: DISABLED.to_string(),
    reason: Some(DISABLED.to_string()),
  }
}

pub fn parse_browser_action(text: &str) -> Option<(String, BrowserAction)> {
  let _ = text;
  None
}

pub fn bundled_extension_version() -> &'static str {
  ""
}

pub fn ensure_bundled_extension_up_to_date(app_data_dir: &Path) {
  let _ = app_data_dir;
}

pub fn export_bundled_extension(app_data_dir: &Path) -> Result<PathBuf, String> {
  let _ = app_data_dir;
  Err(DISABLED.to_string())
}

pub struct BrowserBridgeRuntime {
  app_data_dir: PathBuf,
  config: StdMutex<BrowserBridgeConfig>,
}

impl BrowserBridgeRuntime {
  pub fn new(app_data_dir: PathBuf, config: BrowserBridgeConfig) -> Arc<Self> {
    Arc::new(Self {
      app_data_dir,
      config: StdMutex::new(config),
    })
  }

  pub fn status(&self) -> BrowserBridgeStatus {
    let _ = &self.app_data_dir;
    let cfg = self.config.lock().map(|g| g.clone()).unwrap_or_default();
    BrowserBridgeStatus {
      supported: false,
      enabled: false,
      running: false,
      port: if cfg.port >= 1024 {
        cfg.port
      } else {
        DEFAULT_BROWSER_BRIDGE_PORT
      },
      connected_clients: 0,
      last_error: Some(DISABLED.to_string()),
      extension_dir: None,
    }
  }

  pub fn stop(&self) {}

  pub async fn sync_with_config(
    self: &Arc<Self>,
    mgr: Arc<SessionManager>,
    app: AppHandle,
    next_cfg: BrowserBridgeConfig,
  ) {
    let _ = (mgr, app);
    if let Ok(mut g) = self.config.lock() {
      *g = next_cfg;
    }
  }
}
