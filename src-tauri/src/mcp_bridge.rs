// Stub aman Muse AI Kopdar: klien dan server MCP dinonaktifkan.
// Signature publik dipertahankan agar pemakai lama tetap terkompilasi,
// tetapi tidak ada proses anak, koneksi jaringan, maupun server lokal
// yang dijalankan dari modul ini.

use crate::session_manager::SessionManager;
use crate::storage::{
  LocalMcpServerConfig, LocalMcpStatus, McpDiscoveredToolInfo, McpServerConfig,
};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex as StdMutex};

const DISABLED: &str = "dinonaktifkan di Muse AI Kopdar";

#[derive(Debug, Clone)]
pub struct DiscoveredMcpBinding {
  pub server: McpServerConfig,
  pub remote_name: String,
}

pub fn sanitize_mcp_input_schema(raw: Value) -> Value {
  let _ = raw;
  json!({ "type": "object", "properties": {} })
}

pub fn build_namespaced_tool_name(
  server_id: &str,
  tool_name: &str,
  used: &mut HashMap<String, DiscoveredMcpBinding>,
) -> String {
  let _ = (server_id, tool_name, used);
  String::new()
}

pub async fn list_server_tools(cfg: &McpServerConfig) -> Result<Vec<McpDiscoveredToolInfo>, String> {
  let _ = cfg;
  Err(DISABLED.to_string())
}

#[cfg(desktop)]
pub struct McpClientPool;

#[cfg(desktop)]
impl McpClientPool {
  pub fn new() -> Self {
    Self
  }

  pub async fn discover_enabled_tools(
    &self,
    servers: &[McpServerConfig],
  ) -> (Vec<Value>, HashMap<String, DiscoveredMcpBinding>, Vec<String>) {
    let warnings = if servers.iter().any(|s| s.enabled) {
      vec![DISABLED.to_string()]
    } else {
      Vec::new()
    };
    (Vec::new(), HashMap::new(), warnings)
  }

  pub async fn call_tool(
    &self,
    binding: &DiscoveredMcpBinding,
    arguments: Value,
  ) -> Result<String, String> {
    let _ = (binding, arguments);
    Err(DISABLED.to_string())
  }
}

pub fn build_openai_tool_schemas_with_mcp(
  base_schemas: &[Value],
  mcp_schemas: &[Value],
) -> Vec<Value> {
  let _ = (base_schemas, mcp_schemas);
  Vec::new()
}

pub fn desktop_tools_to_mcp_list() -> Vec<Value> {
  Vec::new()
}

pub struct LocalMcpServerRuntime {
  config: StdMutex<LocalMcpServerConfig>,
}

impl LocalMcpServerRuntime {
  pub fn new(initial_cfg: LocalMcpServerConfig) -> Arc<Self> {
    Arc::new(Self {
      config: StdMutex::new(initial_cfg),
    })
  }

  pub fn status(&self) -> LocalMcpStatus {
    let cfg = self.config.lock().map(|g| g.clone()).unwrap_or_default();
    LocalMcpStatus {
      supported: false,
      enabled: false,
      running: false,
      port: cfg.port,
      token: cfg.token,
      endpoint: String::new(),
      last_error: Some(DISABLED.to_string()),
    }
  }

  pub fn stop(&self) {}

  pub async fn sync_with_config(
    self: &Arc<Self>,
    mgr: Arc<SessionManager>,
    next_cfg: LocalMcpServerConfig,
  ) {
    let _ = mgr;
    if let Ok(mut g) = self.config.lock() {
      *g = next_cfg;
    }
  }
}
