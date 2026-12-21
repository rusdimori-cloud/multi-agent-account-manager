// Stub aman Muse AI Kopdar: kendali desktop dinonaktifkan.
// Signature publik dipertahankan agar pemakai lama tetap terkompilasi,
// tetapi tidak ada eksekusi shell, kendali mouse atau keyboard,
// tangkapan layar, maupun akses clipboard di modul ini.

use crate::storage::ComputerUseSettings;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::oneshot;

const DISABLED: &str = "dinonaktifkan di Muse AI Kopdar";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopPermissionStatus {
  pub screen_recording: bool,
  pub accessibility: bool,
  pub platform: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopControlProgress {
  pub active: bool,
  pub step: u8,
  pub max_steps: u8,
  pub action: String,
  pub target_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DesktopToolRisk {
  ReadOnly,
  Gui,
  HighRisk,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct DesktopToolOutput {
  pub text: String,
  pub screenshot_jpeg_b64: Option<String>,
  pub outbound_file: Option<(String, Option<String>)>,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ParsedDesktopAction {
  pub tool: String,
  pub args: Value,
  pub target: Option<String>,
}

pub fn reset_emergency_stop() {}

pub fn trigger_emergency_stop() {}

pub fn is_emergency_stopped() -> bool {
  true
}

pub fn register_approval_waiter(approval_id: String) -> oneshot::Receiver<String> {
  let _ = approval_id;
  // Pengirim langsung dibuang, jadi penunggu menerima galat dan
  // pemakai memperlakukannya sebagai penolakan.
  let (_tx, rx) = oneshot::channel();
  rx
}

pub fn resolve_pending_desktop_approval(approval_id: &str, decision: &str) -> bool {
  let _ = (approval_id, decision);
  false
}

pub fn reset_chat_desktop_session(chat_key: &str) {
  let _ = chat_key;
}

pub fn next_chat_desktop_step(chat_key: &str, max_steps: u8) -> Option<u8> {
  let _ = (chat_key, max_steps);
  None
}

pub fn get_chat_desktop_session_allows(chat_key: &str) -> (bool, bool) {
  let _ = chat_key;
  (false, false)
}

pub fn set_chat_desktop_session_allow(chat_key: &str, high_risk: bool) {
  let _ = (chat_key, high_risk);
}

pub fn push_group_followup_attachments(
  msg_id: String,
  atts: Vec<crate::protocol_client::DirectUploadAttachment>,
) {
  let _ = (msg_id, atts);
}

pub fn take_group_followup_attachments(
  msg_id: &str,
) -> Vec<crate::protocol_client::DirectUploadAttachment> {
  let _ = msg_id;
  Vec::new()
}

pub fn build_desktop_control_prompt_with_hosts(
  local_os: Option<&str>,
  remote_hosts: &[(String, String, String)],
) -> String {
  let _ = (local_os, remote_hosts);
  String::new()
}

pub fn build_desktop_control_prompt() -> String {
  String::new()
}

pub fn build_webview_desktop_bridge_js(
  local_os: Option<&str>,
  remote_hosts: &[(String, String, String)],
  is_desktop: bool,
) -> String {
  let _ = (local_os, remote_hosts, is_desktop);
  String::new()
}

pub fn build_mobile_webview_desktop_bridge_js(remote_hosts: &[(String, String, String)]) -> String {
  let _ = remote_hosts;
  String::new()
}

pub fn parse_desktop_action_json(raw_json: &str) -> Vec<ParsedDesktopAction> {
  let _ = raw_json;
  Vec::new()
}

pub fn parse_desktop_action_blocks(reply: &str) -> Vec<ParsedDesktopAction> {
  let _ = reply;
  Vec::new()
}

pub fn cancel_all_pending_desktop_approvals() {}

pub fn desktop_tool_schemas() -> Vec<Value> {
  Vec::new()
}

pub fn detect_sensitive_file_path(path: &std::path::Path) -> Option<&'static str> {
  let _ = path;
  Some(DISABLED)
}

pub fn classify_tool_risk(name: &str, args: &Value) -> DesktopToolRisk {
  let _ = (name, args);
  DesktopToolRisk::HighRisk
}

pub fn summarize_tool_call(name: &str, args: &Value) -> String {
  let _ = (name, args);
  DISABLED.to_string()
}

pub fn normalized_to_screen_coord(norm: f64, origin: i32, size: u32) -> i32 {
  let _ = (norm, size);
  origin
}

pub fn evaluate_app_guard(
  app_name: &str,
  app_id: &str,
  settings: &ComputerUseSettings,
) -> Result<(), String> {
  let _ = (app_name, app_id, settings);
  Err(DISABLED.to_string())
}

pub fn check_permissions() -> DesktopPermissionStatus {
  DesktopPermissionStatus {
    screen_recording: false,
    accessibility: false,
    platform: std::env::consts::OS.to_string(),
  }
}

pub fn open_permission_settings(kind: &str) -> Result<(), String> {
  let _ = kind;
  Err(DISABLED.to_string())
}

pub fn get_foreground_app_info() -> Option<(String, String)> {
  None
}

pub async fn execute_desktop_tool(
  name: &str,
  args: &Value,
  settings: &ComputerUseSettings,
) -> Result<DesktopToolOutput, String> {
  let _ = (name, args, settings);
  Err(DISABLED.to_string())
}
