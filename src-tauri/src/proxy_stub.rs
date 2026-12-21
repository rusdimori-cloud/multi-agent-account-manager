//! Stub aman Muse AI Kopdar.
//!
//! Mesin proxy eksternal, unduhan binair, pool node langganan, dan
//! menjalankan proses eksternal dinonaktifkan. Signature publik yang
//! dirujuk modul lain dipertahankan persis seperti aslinya, termasuk
//! varian desktop dan mobile untuk sinkronisasi runtime. Fungsi
//! mengembalikan None, kosong, Ok no-op, atau error dinonaktifkan,
//! sesuai bentuk return aslinya.

use crate::storage::{ProxyPool, SubscriptionNode};
use serde_json::Value;
use url::Url;

const DISABLED: &str = "Proxy dinonaktifkan di Muse AI Kopdar";

#[derive(Debug, Clone)]
#[cfg_attr(not(desktop), allow(dead_code))]
pub struct RelayOutboundSpec {
  pub outbound: Value,
  pub bypass_tun: bool,
  pub label: String,
}

#[derive(Debug, Clone)]
pub struct PoolLocalNode {
  pub node_id: String,
  pub name: String,
  pub url: Url,
}

pub async fn fetch_subscription_nodes(source: &str) -> Result<Vec<SubscriptionNode>, String> {
  let _ = source;
  Err(DISABLED.to_string())
}

pub fn resolve_relay_outbound(
  relay: &crate::storage::RelayProxyConfig,
  pools: &[ProxyPool],
) -> Option<RelayOutboundSpec> {
  let _ = (relay, pools);
  None
}

pub fn get_pool_local_nodes(pool_id: &str) -> Vec<PoolLocalNode> {
  let _ = pool_id;
  Vec::new()
}

pub fn get_skipped_pool_node_reason(pool_id: &str, node_id: &str) -> Option<String> {
  let _ = (pool_id, node_id);
  Some(DISABLED.to_string())
}

pub fn get_pool_local_proxies(pool_id: &str) -> Vec<Url> {
  let _ = pool_id;
  Vec::new()
}

pub fn get_chained_account_proxy(account_uuid: &str) -> Option<Url> {
  let _ = account_uuid;
  None
}

pub fn get_relay_local_proxy() -> Option<Url> {
  None
}

pub fn shutdown_all() {}

#[cfg(desktop)]
pub async fn sync_runtime(
  app: &tauri::AppHandle,
  pools: &[ProxyPool],
  relay: &crate::storage::RelayProxyConfig,
  accounts: &[crate::storage::AccountRecord],
) -> Result<(), String> {
  let _ = (app, pools, relay, accounts);
  Ok(())
}

#[cfg(not(desktop))]
pub async fn sync_runtime(
  pools: &[ProxyPool],
  relay: &crate::storage::RelayProxyConfig,
  accounts: &[crate::storage::AccountRecord],
) -> Result<(), String> {
  let _ = (pools, relay, accounts);
  Ok(())
}

pub async fn validate_subscription_nodes(
  nodes: &[SubscriptionNode],
  enable_ipv6: bool,
) -> Result<(), String> {
  let _ = enable_ipv6;
  if nodes.iter().any(|node| node.enabled) {
    return Err(DISABLED.to_string());
  }
  Ok(())
}

pub async fn probe_chained_proxy_temp(
  app: &tauri::AppHandle,
  relay_spec: &RelayOutboundSpec,
  landing_url: &str,
  entry_url: &str,
  enable_ipv6: bool,
) -> Result<crate::platform::ProxyTestResult, String> {
  let _ = (app, relay_spec, landing_url, entry_url, enable_ipv6);
  Err(DISABLED.to_string())
}

pub async fn probe_subscription_node_temp(
  app: &tauri::AppHandle,
  node: &SubscriptionNode,
  entry_url: &str,
  bypass_tun: bool,
  enable_ipv6: bool,
  route_tag: &str,
) -> Result<crate::platform::ProxyTestResult, String> {
  let _ = (app, node, entry_url, bypass_tun, enable_ipv6, route_tag);
  Err(DISABLED.to_string())
}

pub async fn test_subscription_nodes_temp(
  app: &tauri::AppHandle,
  nodes: &[SubscriptionNode],
  bypass_tun: bool,
  enable_ipv6: bool,
) -> Result<Vec<(String, String, Result<(u64, String), String>)>, String> {
  let _ = (app, bypass_tun, enable_ipv6);
  Ok(
    nodes
      .iter()
      .map(|node| (node.id.clone(), node.name.clone(), Err(DISABLED.to_string())))
      .collect(),
  )
}
