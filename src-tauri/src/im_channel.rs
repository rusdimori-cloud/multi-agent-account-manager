// Stub aman Muse AI Kopdar: kanal pesan eksternal dinonaktifkan.
// Signature publik dan bentuk tipe dipertahankan agar pemakai lama
// tetap terkompilasi, tetapi tidak ada login, koneksi jaringan,
// worker, maupun pengiriman pesan dari modul ini.

use crate::session_manager::SessionManager;
use crate::storage::{
  AccountKey, GroupWorkflowMode, ImChannelConfig, ImChannelKind, ImChannelRuntimeStatus,
  ImWechatQrPollResult, ImWechatQrStartResult,
};
use serde_json::Value;
use std::sync::Arc;
use tauri::AppHandle;
use tokio::sync::Mutex as AsyncMutex;

const DISABLED: &str = "dinonaktifkan di Muse AI Kopdar";

pub fn validate_wechat_base_url(raw: &str) -> Result<String, String> {
  let _ = raw;
  Err(DISABLED.to_string())
}

pub fn strip_note_action_blocks(text: &str) -> String {
  let _ = text;
  String::new()
}

pub fn split_text_chunks(text: &str, max_chars: usize, max_chunks: usize) -> Vec<String> {
  let _ = (text, max_chars, max_chunks);
  Vec::new()
}

pub fn is_sender_allowed(cfg: &ImChannelConfig, sender_id: &str) -> bool {
  let _ = (cfg, sender_id);
  false
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InboundMessage {
  pub channel_id: String,
  pub channel_name: String,
  pub kind: ImChannelKind,
  pub sender_id: String,
  pub sender_label: String,
  pub peer_id: String,
  pub is_group_peer: bool,
  pub reply_token: String,
  pub text: String,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct QqTokenCache {
  app_id: String,
  client_secret: String,
  client: reqwest::Client,
  inner: Arc<AsyncMutex<Option<String>>>,
}

impl QqTokenCache {
  pub fn new(app_id: String, client_secret: String, client: reqwest::Client) -> Self {
    Self {
      app_id,
      client_secret,
      client,
      inner: Arc::new(AsyncMutex::new(None)),
    }
  }

  pub async fn get_token(&self, force_refresh: bool) -> Result<String, String> {
    let _ = force_refresh;
    Err(DISABLED.to_string())
  }
}

#[derive(Clone)]
#[allow(dead_code)]
pub enum OutboundSink {
  Wechat {
    client: reqwest::Client,
    base_url: String,
    bot_token: String,
    to_user_id: String,
    context_token: String,
  },
  Qq {
    client: reqwest::Client,
    api_base: String,
    token_cache: QqTokenCache,
    peer_id: String,
    is_group_peer: bool,
    msg_id: String,
  },
}

impl OutboundSink {
  pub async fn send_typing(&self) {}

  pub async fn send_text(&self, raw_text: &str) -> Result<(), String> {
    let _ = raw_text;
    Err(DISABLED.to_string())
  }
}

pub fn build_wechat_send_payload(to_user_id: &str, context_token: &str, text: &str) -> Value {
  let _ = (to_user_id, context_token, text);
  Value::Null
}

pub async fn start_wechat_qr_login(raw_base_url: &str) -> Result<ImWechatQrStartResult, String> {
  let _ = raw_base_url;
  Err(DISABLED.to_string())
}

pub async fn poll_wechat_qr_login(
  raw_base_url: &str,
  qrcode: &str,
) -> Result<ImWechatQrPollResult, String> {
  let _ = (raw_base_url, qrcode);
  Err(DISABLED.to_string())
}

pub fn parse_wechat_inbound_msgs(
  channel_id: &str,
  channel_name: &str,
  val: &Value,
) -> Vec<(String, InboundMessage)> {
  let _ = (channel_id, channel_name, val);
  Vec::new()
}

pub fn parse_qq_dispatch_event(
  channel_id: &str,
  channel_name: &str,
  event_type: &str,
  data: &Value,
) -> Option<InboundMessage> {
  let _ = (channel_id, channel_name, event_type, data);
  None
}

#[allow(dead_code)]
pub enum ImCommand {
  Help,
  ListGroups,
  ListMembers,
  ListAccounts,
  Status,
  Mode(String),
  Commander(String),
  UseTarget(String),
  UseGroup(String),
  UseAccount(String),
  Unknown(String),
}

pub fn parse_workflow_mode_arg(raw: &str) -> Option<GroupWorkflowMode> {
  let _ = raw;
  None
}

pub fn workflow_mode_label(mode: GroupWorkflowMode) -> &'static str {
  let _ = mode;
  DISABLED
}

pub fn resolve_im_group_mentions(
  content: &str,
  members: &[(usize, AccountKey, String, String, bool, bool)],
) -> (bool, Vec<AccountKey>) {
  let _ = (content, members);
  (false, Vec::new())
}

pub fn parse_im_command(raw_text: &str) -> Option<ImCommand> {
  let _ = raw_text;
  None
}

pub fn is_im_admin(cfg: &ImChannelConfig, sender_id: &str) -> bool {
  let _ = (cfg, sender_id);
  false
}

pub struct ImChannelRuntime;

impl ImChannelRuntime {
  pub fn new() -> Arc<Self> {
    Arc::new(Self)
  }

  pub fn statuses(&self, configs: &[ImChannelConfig]) -> Vec<ImChannelRuntimeStatus> {
    configs
      .iter()
      .map(|cfg| ImChannelRuntimeStatus {
        id: cfg.id.clone(),
        running: false,
        connected: false,
        state_label: DISABLED.to_string(),
        last_error: Some(DISABLED.to_string()),
        last_inbound_at_ms: None,
        last_sender_id: None,
        handled_count: 0,
      })
      .collect()
  }

  pub fn stop_all(&self) {}

  pub async fn push_to_bound_group_channels(
    &self,
    configs: &[ImChannelConfig],
    group_id: &str,
    text: &str,
  ) {
    let _ = (configs, group_id, text);
  }

  pub fn sync_channels(
    self: &Arc<Self>,
    mgr: Arc<SessionManager>,
    app: AppHandle,
    channels: Vec<ImChannelConfig>,
  ) {
    let _ = (mgr, app, channels);
  }
}
