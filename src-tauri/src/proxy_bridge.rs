//! Stub aman Muse AI Kopdar.
//!
//! Pool proxy, rotasi IP, jembatan proxy lokal, dan proses eksternal
//! dinonaktifkan. Signature publik dipertahankan persis seperti aslinya
//! supaya modul pemanggil tidak perlu berubah. Koneksi TCP berjalan
//! langsung tanpa proxy, fungsi yang wajib mengembalikan URL proxy
//! membalas error, dan fungsi sinkronisasi rute menjadi no-op.

use std::time::Duration;
use tokio::net::TcpStream;

const DISABLED: &str = "Proxy dinonaktifkan di Muse AI Kopdar";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

pub fn hash_pool_node_index(account_uuid: &str, len: usize) -> usize {
  let _ = (account_uuid, len);
  0
}

pub fn is_dynamic_rotating_proxy(proxy_url: &url::Url) -> bool {
  let _ = proxy_url;
  false
}

pub fn resolve_pool_http_proxy(
  account_uuid: &str,
  pool_id: &str,
  proxies: Vec<url::Url>,
  preferred_index: Option<usize>,
  dynamic_rotating: bool,
) -> Result<url::Url, String> {
  let _ = (account_uuid, pool_id, proxies, preferred_index, dynamic_rotating);
  Err(DISABLED.to_string())
}

pub fn update_account_pool_route_if_present(
  account_uuid: &str,
  pool_id: &str,
  proxies: Vec<url::Url>,
  preferred_index: Option<usize>,
  dynamic_rotating: bool,
) {
  let _ = (account_uuid, pool_id, proxies, preferred_index, dynamic_rotating);
}

pub async fn connect_proxied_tcp(
  proxy_url: Option<&url::Url>,
  target_host: &str,
  target_port: u16,
) -> Result<TcpStream, String> {
  let _ = proxy_url;
  let clean_host = target_host.trim_matches(['[', ']']);
  let stream = tokio::time::timeout(
    CONNECT_TIMEOUT,
    TcpStream::connect((clean_host, target_port)),
  )
  .await
  .map_err(|_| "Koneksi langsung ke target timeout".to_string())?
  .map_err(|e| format!("Koneksi langsung ke target gagal: {e}"))?;
  let _ = stream.set_nodelay(true);
  Ok(stream)
}

pub fn sync_pool_routes(pool_id: &str, proxies: &[url::Url], dynamic_rotating: bool) {
  let _ = (pool_id, proxies, dynamic_rotating);
}

pub fn resolve_local_http_proxy(upstream: &url::Url) -> Result<url::Url, String> {
  let _ = upstream;
  Err(DISABLED.to_string())
}

pub(crate) fn resolve_media_http_proxy(upstream: &url::Url) -> Result<url::Url, String> {
  let _ = upstream;
  Err(DISABLED.to_string())
}
