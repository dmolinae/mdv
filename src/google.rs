use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Json, Response},
};
use base64::{
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD},
    Engine as _,
};
use futures_util::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex,
    },
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::io::AsyncWriteExt;

use crate::{load_user_config, update_user_config, AppState};

static NONCE_COUNTER: AtomicU64 = AtomicU64::new(1);

const DEFAULT_AUTH_URI: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const DEFAULT_TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_OAUTH_SCOPES: &str = "openid email profile https://www.googleapis.com/auth/calendar.readonly https://www.googleapis.com/auth/gmail.modify";

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GoogleConfig {
    #[serde(default)]
    pub access_token: Option<String>,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_at: Option<u64>,
    #[serde(default)]
    pub user_email: Option<String>,
    #[serde(default)]
    pub user_name: Option<String>,
    #[serde(default)]
    pub user_picture: Option<String>,
    #[serde(default)]
    pub custom_client_json: Option<String>,
    #[serde(default)]
    pub granted_scopes: Option<String>,
}

impl GoogleConfig {
    pub fn can_modify_mail(&self) -> bool {
        self.granted_scopes
            .as_deref()
            .map(|s| s.contains("gmail.modify"))
            .unwrap_or(false)
    }
    pub fn is_connected(&self) -> bool {
        self.refresh_token
            .as_deref()
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
            || self
                .access_token
                .as_deref()
                .map(|s| !s.trim().is_empty())
                .unwrap_or(false)
    }
}

#[derive(Clone, Debug)]
pub struct GoogleOAuthClientCreds {
    pub client_id: String,
    pub client_secret: Option<String>,
    pub auth_uri: String,
    pub token_uri: String,
    pub source: &'static str,
}

#[derive(Clone, Debug)]
struct PendingOAuthFlow {
    state: String,
    code_verifier: String,
    redirect_uri: String,
    creds: GoogleOAuthClientCreds,
    created_at_secs: u64,
}

#[derive(Default)]
pub struct GoogleRuntime {
    pending_oauth: Mutex<Option<PendingOAuthFlow>>,
    refresh_lock: tokio::sync::Mutex<()>,
    cached_messages: Mutex<HashMap<String, GmailMessageSummary>>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GoogleEventAttendee {
    pub name: String,
    pub email: String,
    pub response_status: String,
    #[serde(default)]
    pub is_self: bool,
    #[serde(default)]
    pub is_organizer: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GoogleCalendarEventSummary {
    pub id: String,
    pub item_key: String,
    pub summary: String,
    pub status: String,
    pub start_iso: String,
    pub end_iso: String,
    pub is_all_day: bool,
    pub location: Option<String>,
    pub meet_url: Option<String>,
    pub html_link: String,
    pub organizer: Option<String>,
    pub self_response_status: Option<String>,
    pub attendees: Vec<GoogleEventAttendee>,
    pub description: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GmailAttachment {
    pub filename: String,
    pub mime_type: String,
    pub size: u64,
    pub attachment_id: String,
    pub message_id: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct GmailMessageSummary {
    pub id: String,
    pub thread_id: String,
    pub item_key: String,
    pub subject: String,
    pub from: String,
    pub from_name: String,
    pub from_email: String,
    pub to: String,
    pub cc: String,
    pub date_header: String,
    pub internal_date_ms: u64,
    pub snippet: String,
    pub body_text: String,
    pub is_unread: bool,
    pub is_starred: bool,
    pub is_important: bool,
    pub label_ids: Vec<String>,
    pub attachments: Vec<GmailAttachment>,
    #[serde(default)]
    pub body_html: Option<String>,
    pub web_url: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StartAuthPayload {
    pub custom_client_json: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SaveClientJsonPayload {
    pub custom_client_json: Option<String>,
}

#[derive(Deserialize, Default)]
pub struct OAuthCallbackQuery {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
    pub error_description: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventsQuery {
    pub range: Option<String>,
    pub time_min: Option<String>,
    pub time_max: Option<String>,
    pub q: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GmailMessagesQuery {
    pub filter: Option<String>,
    pub q: Option<String>,
    pub page_token: Option<String>,
    pub refresh: Option<bool>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PrepareContextPayload {
    pub kind: String,
    pub event: Option<GoogleCalendarEventSummary>,
    pub message: Option<GmailMessageSummary>,
    pub wsl_distro: Option<String>,
    #[serde(default)]
    pub is_instabox: bool,
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation for RFC 7636 PKCE (`S256`).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0x00);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn compute_pkce_s256_challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(sha256(verifier.as_bytes()))
}

fn random_entropy_bytes(len: usize) -> Vec<u8> {
    let mut buf = vec![0u8; len];
    #[cfg(unix)]
    {
        use std::io::Read;
        if let Ok(mut f) = fs::File::open("/dev/urandom") {
            if f.read_exact(&mut buf).is_ok() {
                return buf;
            }
        }
    }
    #[cfg(windows)]
    {
        #[link(name = "advapi32")]
        extern "system" {
            fn SystemFunction036(buf: *mut u8, len: u32) -> u8; // RtlGenRandom
        }
        unsafe {
            if SystemFunction036(buf.as_mut_ptr(), len as u32) != 0 {
                return buf;
            }
        }
    }
    // Deterministic fallback mixed with high-resolution clock, PID, stack address, and counter
    let mut out = Vec::with_capacity(len);
    let mut block_idx = 0u64;
    while out.len() < len {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let ctr = NONCE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let addr = (&block_idx as *const u64) as usize as u64;
        let mut seed = Vec::with_capacity(40);
        seed.extend_from_slice(&nanos.to_le_bytes());
        seed.extend_from_slice(&std::process::id().to_le_bytes());
        seed.extend_from_slice(&ctr.to_le_bytes());
        seed.extend_from_slice(&addr.to_le_bytes());
        seed.extend_from_slice(&block_idx.to_le_bytes());
        let digest = sha256(&seed);
        out.extend_from_slice(&digest);
        block_idx += 1;
    }
    out.truncate(len);
    out
}

fn generate_pkce_verifier() -> String {
    URL_SAFE_NO_PAD.encode(random_entropy_bytes(32))
}

fn generate_oauth_state() -> String {
    URL_SAFE_NO_PAD.encode(random_entropy_bytes(24))
}

pub fn parse_google_oauth_client_json(
    raw: &str,
    source: &'static str,
) -> Result<GoogleOAuthClientCreds, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("El JSON de credenciales OAuth está vacío.".to_string());
    }
    let val: serde_json::Value = serde_json::from_str(trimmed)
        .map_err(|e| format!("JSON de credenciales OAuth inválido: {}", e))?;

    let inner = val
        .get("installed")
        .or_else(|| val.get("web"))
        .unwrap_or(&val);

    let client_id = inner
        .get("client_id")
        .or_else(|| inner.get("clientId"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with("TU_CLIENT_ID"))
        .ok_or_else(|| {
            "El JSON no contiene un `client_id` válido (descarga el JSON OAuth de tipo Desktop app en Google Cloud Console).".to_string()
        })?
        .to_string();

    let client_secret = inner
        .get("client_secret")
        .or_else(|| inner.get("clientSecret"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.starts_with("GOCSPX-TU_"))
        .map(str::to_string);

    let auth_uri = inner
        .get("auth_uri")
        .or_else(|| inner.get("authUri"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_AUTH_URI)
        .to_string();

    let token_uri = inner
        .get("token_uri")
        .or_else(|| inner.get("tokenUri"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_TOKEN_URI)
        .to_string();

    Ok(GoogleOAuthClientCreds {
        client_id,
        client_secret,
        auth_uri,
        token_uri,
        source,
    })
}

pub fn resolve_oauth_client_credentials(cfg: &GoogleConfig) -> Option<GoogleOAuthClientCreds> {
    // El JSON de credenciales OAuth lo carga el usuario manualmente desde la interfaz
    let custom = cfg.custom_client_json.as_deref()?;
    if custom.trim().is_empty() {
        return None;
    }
    parse_google_oauth_client_json(custom, "custom").ok()
}

fn escape_curl_cfg(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

fn find_curl_bin() -> &'static str {
    #[cfg(windows)]
    {
        if Path::new(r"C:\Windows\System32\curl.exe").is_file() {
            return r"C:\Windows\System32\curl.exe";
        }
        "curl.exe"
    }
    #[cfg(not(windows))]
    {
        "curl"
    }
}

async fn google_http_request(
    method: &str,
    url: &str,
    bearer_token: Option<&str>,
    form_body: Option<&str>,
) -> Result<(u16, serde_json::Value), String> {
    google_http_request_ct(method, url, bearer_token, form_body, "application/x-www-form-urlencoded").await
}

async fn google_http_request_json(
    method: &str,
    url: &str,
    bearer_token: Option<&str>,
    json_body: &str,
) -> Result<(u16, serde_json::Value), String> {
    google_http_request_ct(method, url, bearer_token, Some(json_body), "application/json").await
}

async fn google_http_request_ct(
    method: &str,
    url: &str,
    bearer_token: Option<&str>,
    form_body: Option<&str>,
    content_type: &str,
) -> Result<(u16, serde_json::Value), String> {
    let mut cfg = String::new();
    cfg.push_str(&format!("url = \"{}\"\n", escape_curl_cfg(url)));
    cfg.push_str(&format!("request = \"{}\"\n", escape_curl_cfg(method)));
    cfg.push_str("header = \"Accept: application/json\"\n");
    if let Some(tok) = bearer_token {
        cfg.push_str(&format!(
            "header = \"Authorization: Bearer {}\"\n",
            escape_curl_cfg(tok)
        ));
    }
    if let Some(form) = form_body {
        cfg.push_str(&format!("header = \"Content-Type: {}\"\n", content_type));
        cfg.push_str(&format!("data = \"{}\"\n", escape_curl_cfg(form)));
    }

    let mut cmd = tokio::process::Command::new(find_curl_bin());
    cmd.args([
        "-sS",
        "-L",
        "--max-time",
        "25",
        "-w",
        "\n__MDV_HTTP_STATUS__:%{http_code}",
        "--config",
        "-",
    ])
    .stdin(std::process::Stdio::piped())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::piped());

    #[cfg(windows)]
    {
        #[allow(unused_imports)]
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No se pudo ejecutar curl hacia Google APIs: {}", e))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(cfg.as_bytes())
            .await
            .map_err(|e| format!("Error enviando petición a curl: {}", e))?;
    }

    let out = child
        .wait_with_output()
        .await
        .map_err(|e| format!("Error esperando respuesta de Google APIs: {}", e))?;

    let stdout_str = String::from_utf8_lossy(&out.stdout);
    let stderr_str = String::from_utf8_lossy(&out.stderr);

    let Some((raw_body, code_str)) = stdout_str.rsplit_once("\n__MDV_HTTP_STATUS__:") else {
        let detail = stderr_str.trim();
        return Err(if detail.is_empty() {
            "Sin respuesta de red al conectar con Google.".to_string()
        } else {
            format!("Error de red hacia Google: {}", detail)
        });
    };

    let status = code_str.trim().parse::<u16>().unwrap_or(0);
    if status == 0 {
        let detail = stderr_str.trim();
        return Err(if detail.is_empty() {
            "No se pudo establecer conexión con Google APIs.".to_string()
        } else {
            format!("No se pudo conectar con Google APIs: {}", detail)
        });
    }

    let parsed = serde_json::from_str::<serde_json::Value>(raw_body.trim())
        .unwrap_or_else(|_| serde_json::json!({ "raw": raw_body.trim() }));
    Ok((status, parsed))
}

fn extract_google_error(status: u16, val: &serde_json::Value) -> String {
    if let Some(desc) = val.get("error_description").and_then(|v| v.as_str()) {
        return format!("Google ({}): {}", status, desc);
    }
    if let Some(msg) = val
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|v| v.as_str())
    {
        return format!("Google ({}): {}", status, msg);
    }
    if let Some(err_str) = val.get("error").and_then(|v| v.as_str()) {
        return format!("Google ({}): {}", status, err_str);
    }
    format!("Error HTTP {} al consultar Google API.", status)
}

async fn ensure_valid_access_token(state: &AppState) -> Result<(String, GoogleConfig), (u16, String)> {
    let cur = load_user_config().google;
    let now = now_unix_secs();
    if let (Some(ref tok), Some(exp)) = (&cur.access_token, cur.expires_at) {
        if !tok.trim().is_empty() && exp > now.saturating_add(90) {
            return Ok((tok.clone(), cur));
        }
    }

    let _guard = state.google.refresh_lock.lock().await;
    let cur = load_user_config().google;
    let now = now_unix_secs();
    if let (Some(ref tok), Some(exp)) = (&cur.access_token, cur.expires_at) {
        if !tok.trim().is_empty() && exp > now.saturating_add(90) {
            return Ok((tok.clone(), cur));
        }
    }

    let Some(refresh_tok) = cur
        .refresh_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
    else {
        if let Some(tok) = cur
            .access_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Ok((tok.to_string(), cur.clone()));
        }
        return Err((
            401,
            "Tu cuenta de Google no está conectada o la sesión expiró.".to_string(),
        ));
    };

    let Some(creds) = resolve_oauth_client_credentials(&cur) else {
        return Err((
            400,
            "Faltan las credenciales OAuth de Google (google-oauth-client.json).".to_string(),
        ));
    };

    let mut form_parts = vec![
        format!("client_id={}", urlencoding::encode(&creds.client_id)),
        format!("refresh_token={}", urlencoding::encode(&refresh_tok)),
        "grant_type=refresh_token".to_string(),
    ];
    if let Some(ref sec) = creds.client_secret {
        if !sec.is_empty() {
            form_parts.push(format!("client_secret={}", urlencoding::encode(sec)));
        }
    }
    let body = form_parts.join("&");

    let (status, json) = google_http_request("POST", &creds.token_uri, None, Some(&body))
        .await
        .map_err(|e| (502u16, e))?;

    if status == 400 || status == 401 {
        let is_invalid_grant = json
            .get("error")
            .and_then(|v| v.as_str())
            .map(|s| s == "invalid_grant")
            .unwrap_or(false);
        if is_invalid_grant {
            update_user_config(|c| {
                c.google.access_token = None;
                c.google.refresh_token = None;
                c.google.expires_at = None;
            });
            return Err((
                401,
                "La autorización de Google expiró o fue revocada. Vuelve a conectar tu cuenta.".to_string(),
            ));
        }
    }

    if !(200..300).contains(&status) {
        return Err((status, extract_google_error(status, &json)));
    }

    let new_access = json
        .get("access_token")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| (502u16, "Google no devolvió un access_token válido.".to_string()))?
        .to_string();
    let expires_in = json
        .get("expires_in")
        .and_then(|v| v.as_u64())
        .unwrap_or(3500);
    let new_refresh = json
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let new_exp = now_unix_secs().saturating_add(expires_in);

    let updated = update_user_config(|c| {
        c.google.access_token = Some(new_access.clone());
        c.google.expires_at = Some(new_exp);
        if let Some(rt) = new_refresh {
            c.google.refresh_token = Some(rt);
        }
    });

    Ok((new_access, updated.google))
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

pub fn format_unix_rfc3339(epoch_secs: i64) -> String {
    let days = epoch_secs.div_euclid(86_400);
    let rem = epoch_secs.rem_euclid(86_400) as u32;
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3600;
    let min = (rem % 3600) / 60;
    let sec = rem % 60;
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, min, sec
    )
}

fn decode_gmail_base64url(raw: &str) -> Option<String> {
    let cleaned: String = raw
        .chars()
        .filter(|c| !matches!(c, '\r' | '\n' | ' ' | '\t'))
        .collect();
    if cleaned.is_empty() {
        return Some(String::new());
    }
    let unpadded = cleaned.trim_end_matches('=');
    let bytes = URL_SAFE_NO_PAD
        .decode(unpadded)
        .or_else(|_| URL_SAFE.decode(&cleaned))
        .or_else(|_| STANDARD_NO_PAD.decode(unpadded))
        .or_else(|_| STANDARD.decode(&cleaned))
        .ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn decode_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(rel_semi) = input[i + 1..].find(';') {
                if rel_semi <= 12 {
                    let ent = &input[i + 1..i + 1 + rel_semi];
                    let decoded: Option<char> = match ent {
                        "nbsp" | "#160" => Some(' '),
                        "amp" => Some('&'),
                        "lt" => Some('<'),
                        "gt" => Some('>'),
                        "quot" => Some('"'),
                        "apos" | "#39" => Some('\''),
                        "ndash" => Some('–'),
                        "mdash" => Some('—'),
                        "bull" => Some('•'),
                        "hellip" => Some('…'),
                        _ if ent.starts_with("#x") || ent.starts_with("#X") => {
                            u32::from_str_radix(&ent[2..], 16)
                                .ok()
                                .and_then(char::from_u32)
                        }
                        _ if ent.starts_with('#') => {
                            ent[1..].parse::<u32>().ok().and_then(char::from_u32)
                        }
                        _ => None,
                    };
                    if let Some(ch) = decoded {
                        out.push(ch);
                        i += 1 + rel_semi + 1;
                        continue;
                    }
                }
            }
        }
        let ch = input[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub fn html_to_readable_text(html: &str) -> String {
    if html.trim().is_empty() {
        return String::new();
    }
    let mut buf = String::with_capacity(html.len());
    let lower = html.to_ascii_lowercase();
    let bytes = html.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'<' {
            // Skip `<style>...</style>`, `<script>...</script>`, `<head>...</head>`
            let mut skipped_block = false;
            for (open_tag, close_tag) in [
                ("<style", "</style>"),
                ("<script", "</script>"),
                ("<head", "</head>"),
            ] {
                if lower[i..].starts_with(open_tag) {
                    if let Some(end_rel) = lower[i..].find(close_tag) {
                        i += end_rel + close_tag.len();
                        skipped_block = true;
                        break;
                    }
                }
            }
            if skipped_block {
                continue;
            }

            if let Some(gt_rel) = html[i..].find('>') {
                let tag_inner = lower[i + 1..i + gt_rel].trim();
                let tag_name = tag_inner
                    .trim_start_matches('/')
                    .split(|c: char| c.is_ascii_whitespace() || c == '/')
                    .next()
                    .unwrap_or("");
                let is_closing = tag_inner.starts_with('/');
                match tag_name {
                    "br" | "hr" => buf.push('\n'),
                    "p" | "div" | "tr" | "section" | "article" | "header" | "footer"
                    | "blockquote" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        buf.push('\n');
                    }
                    "li" => {
                        if !is_closing {
                            buf.push_str("\n- ");
                        } else {
                            buf.push('\n');
                        }
                    }
                    "td" | "th" => {
                        if is_closing {
                            buf.push('\t');
                        }
                    }
                    _ => {}
                }
                i += gt_rel + 1;
                continue;
            }
        }
        let ch = html[i..].chars().next().unwrap_or(' ');
        buf.push(ch);
        i += ch.len_utf8();
    }

    let decoded = decode_html_entities(&buf);
    let mut cleaned_lines: Vec<String> = Vec::new();
    let mut blank_run = 0usize;
    for line in decoded.lines() {
        let trimmed_end = line.trim_end();
        if trimmed_end.trim().is_empty() {
            blank_run += 1;
            if blank_run <= 1 && !cleaned_lines.is_empty() {
                cleaned_lines.push(String::new());
            }
        } else {
            blank_run = 0;
            cleaned_lines.push(trimmed_end.to_string());
        }
    }
    while cleaned_lines.last().map(|s| s.is_empty()).unwrap_or(false) {
        cleaned_lines.pop();
    }
    cleaned_lines.join("\n")
}

fn collect_gmail_mime_parts(
    part: &serde_json::Value,
    message_id: &str,
    plain_parts: &mut Vec<String>,
    html_parts: &mut Vec<String>,
    attachments: &mut Vec<GmailAttachment>,
) {
    let mime = part
        .get("mimeType")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if let Some(fname) = part
        .get("filename")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let att_id = part
            .get("body")
            .and_then(|b| b.get("attachmentId"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let size = part
            .get("body")
            .and_then(|b| b.get("size"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if !attachments
            .iter()
            .any(|a| a.filename == fname && a.attachment_id == att_id)
        {
            attachments.push(GmailAttachment {
                filename: fname.to_string(),
                mime_type: mime.clone(),
                size,
                attachment_id: att_id,
                message_id: message_id.to_string(),
            });
        }
    }

    if let Some(data_b64) = part
        .get("body")
        .and_then(|b| b.get("data"))
        .and_then(|v| v.as_str())
    {
        if let Some(decoded) = decode_gmail_base64url(data_b64) {
            let trimmed = decoded.trim();
            if !trimmed.is_empty() {
                if mime == "text/plain" {
                    plain_parts.push(trimmed.to_string());
                } else if mime == "text/html" {
                    html_parts.push(trimmed.to_string());
                } else if mime.starts_with("text/") {
                    plain_parts.push(trimmed.to_string());
                }
            }
        }
    }

    if let Some(subparts) = part.get("parts").and_then(|v| v.as_array()) {
        for sp in subparts {
            collect_gmail_mime_parts(sp, message_id, plain_parts, html_parts, attachments);
        }
    }
}

fn parse_email_display_and_addr(raw: &str) -> (String, String) {
    let trimmed = raw.trim();
    if let (Some(lt), Some(gt)) = (trimmed.rfind('<'), trimmed.rfind('>')) {
        if lt < gt {
            let addr = trimmed[lt + 1..gt].trim().to_string();
            let name = trimmed[..lt]
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .trim()
                .to_string();
            return (
                if name.is_empty() { addr.clone() } else { name },
                addr,
            );
        }
    }
    let clean = trimmed.trim_matches('"').to_string();
    (clean.clone(), clean)
}

pub(crate) fn truncate_utf8_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars).collect();
    out.push_str("\n… [contenido truncado]");
    out
}

pub fn parse_gmail_message_json(
    msg: &serde_json::Value,
    account_email: Option<&str>,
) -> Option<GmailMessageSummary> {
    let id = msg.get("id")?.as_str()?.trim().to_string();
    if id.is_empty() {
        return None;
    }
    let thread_id = msg
        .get("threadId")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&id)
        .to_string();

    let internal_date_ms = msg
        .get("internalDate")
        .and_then(|v| v.as_str().and_then(|s| s.parse::<u64>().ok()).or_else(|| v.as_u64()))
        .unwrap_or(0);

    let label_ids: Vec<String> = msg
        .get("labelIds")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let is_unread = label_ids.iter().any(|l| l == "UNREAD");
    let is_starred = label_ids.iter().any(|l| l == "STARRED");
    let is_important = label_ids.iter().any(|l| l == "IMPORTANT");

    let mut subject = String::new();
    let mut from = String::new();
    let mut to = String::new();
    let mut cc = String::new();
    let mut date_header = String::new();

    if let Some(headers) = msg
        .get("payload")
        .and_then(|p| p.get("headers"))
        .and_then(|v| v.as_array())
    {
        for h in headers {
            let name = h.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let value = h.get("value").and_then(|v| v.as_str()).unwrap_or("").trim();
            if name.eq_ignore_ascii_case("Subject") {
                subject = value.to_string();
            } else if name.eq_ignore_ascii_case("From") {
                from = value.to_string();
            } else if name.eq_ignore_ascii_case("To") {
                to = value.to_string();
            } else if name.eq_ignore_ascii_case("Cc") {
                cc = value.to_string();
            } else if name.eq_ignore_ascii_case("Date") {
                date_header = value.to_string();
            }
        }
    }

    if subject.trim().is_empty() {
        subject = "(Sin asunto)".to_string();
    }
    let (from_name, from_email) = parse_email_display_and_addr(&from);

    let snippet_raw = msg
        .get("snippet")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let snippet = decode_html_entities(snippet_raw);

    let mut plain_parts = Vec::new();
    let mut html_parts = Vec::new();
    let mut attachments = Vec::new();
    if let Some(payload) = msg.get("payload") {
        collect_gmail_mime_parts(payload, &id, &mut plain_parts, &mut html_parts, &mut attachments);
    }
    let body_html = if html_parts.is_empty() {
        None
    } else {
        let joined = html_parts.join("\n<hr>\n");
        Some(if joined.len() > 300_000 {
            let mut cut = 300_000;
            while !joined.is_char_boundary(cut) {
                cut -= 1;
            }
            joined[..cut].to_string()
        } else {
            joined
        })
    };

    let body_raw = if !plain_parts.is_empty() {
        plain_parts.join("\n\n")
    } else if !html_parts.is_empty() {
        html_to_readable_text(&html_parts.join("\n\n"))
    } else {
        snippet.clone()
    };
    let body_text = truncate_utf8_chars(body_raw.trim(), 12_000);

    let web_url = match account_email.map(str::trim).filter(|s| !s.is_empty()) {
        Some(em) => format!(
            "https://mail.google.com/mail/u/?authuser={}#all/{}",
            urlencoding::encode(em),
            urlencoding::encode(&thread_id)
        ),
        None => format!(
            "https://mail.google.com/mail/u/0/#all/{}",
            urlencoding::encode(&thread_id)
        ),
    };

    Some(GmailMessageSummary {
        item_key: format!("gmail:{}", thread_id),
        id,
        thread_id,
        subject,
        from,
        from_name,
        from_email,
        to,
        cc,
        date_header,
        internal_date_ms,
        snippet,
        body_text,
        is_unread,
        is_starred,
        is_important,
        label_ids,
        attachments,
        body_html,
        web_url,
    })
}

pub fn parse_calendar_event_json(ev: &serde_json::Value) -> Option<GoogleCalendarEventSummary> {
    let status = ev
        .get("status")
        .and_then(|v| v.as_str())
        .unwrap_or("confirmed")
        .to_string();
    if status == "cancelled" {
        return None;
    }

    let id = ev.get("id")?.as_str()?.trim().to_string();
    if id.is_empty() {
        return None;
    }

    let summary = ev
        .get("summary")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("(Sin título)")
        .to_string();

    let start_obj = ev.get("start")?;
    let (start_iso, is_all_day) = if let Some(dt) = start_obj.get("dateTime").and_then(|v| v.as_str()) {
        (dt.trim().to_string(), false)
    } else if let Some(d) = start_obj.get("date").and_then(|v| v.as_str()) {
        (d.trim().to_string(), true)
    } else {
        return None;
    };

    let end_iso = ev
        .get("end")
        .and_then(|e| {
            e.get("dateTime")
                .and_then(|v| v.as_str())
                .or_else(|| e.get("date").and_then(|v| v.as_str()))
        })
        .unwrap_or(&start_iso)
        .trim()
        .to_string();

    let location = ev
        .get("location")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut meet_url = ev
        .get("hangoutLink")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    if meet_url.is_none() {
        if let Some(eps) = ev
            .get("conferenceData")
            .and_then(|c| c.get("entryPoints"))
            .and_then(|v| v.as_array())
        {
            for ep in eps {
                let ep_type = ep
                    .get("entryPointType")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if ep_type == "video" {
                    if let Some(uri) = ep
                        .get("uri")
                        .and_then(|v| v.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                    {
                        meet_url = Some(uri.to_string());
                        break;
                    }
                }
            }
        }
    }

    let html_link = ev
        .get("htmlLink")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("https://calendar.google.com")
        .to_string();

    let organizer = ev.get("organizer").and_then(|o| {
        o.get("displayName")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                o.get("email")
                    .and_then(|v| v.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            })
            .map(str::to_string)
    });

    let mut self_response_status: Option<String> = None;
    let mut attendees = Vec::new();
    if let Some(att_arr) = ev.get("attendees").and_then(|v| v.as_array()) {
        for att in att_arr.iter().take(40) {
            let email = att
                .get("email")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let name = att
                .get("displayName")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or(&email)
                .to_string();
            let resp = att
                .get("responseStatus")
                .and_then(|v| v.as_str())
                .unwrap_or("needsAction")
                .to_string();
            let is_self = att.get("self").and_then(|v| v.as_bool()).unwrap_or(false);
            let is_org = att
                .get("organizer")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if is_self {
                self_response_status = Some(resp.clone());
            }
            if !email.is_empty() || !name.is_empty() {
                attendees.push(GoogleEventAttendee {
                    name,
                    email,
                    response_status: resp,
                    is_self,
                    is_organizer: is_org,
                });
            }
        }
    }

    let raw_desc = ev
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let clean_desc = if raw_desc.contains('<') && raw_desc.contains('>') {
        html_to_readable_text(raw_desc)
    } else {
        raw_desc.to_string()
    };
    let description = truncate_utf8_chars(clean_desc.trim(), 8_000);

    Some(GoogleCalendarEventSummary {
        item_key: format!("gcal:{}", id),
        id,
        summary,
        status,
        start_iso,
        end_iso,
        is_all_day,
        location,
        meet_url,
        html_link,
        organizer,
        self_response_status,
        attendees,
        description,
    })
}

pub fn host_path_for_terminal_shell(path: &Path, wsl_distro: Option<&str>) -> String {
    let raw = path.to_string_lossy();
    let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    let targets_wsl = cfg!(windows)
        && wsl_distro
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false);
    if targets_wsl {
        convert_windows_drive_path_to_wsl(stripped).unwrap_or_else(|| stripped.to_string())
    } else {
        stripped.to_string()
    }
}

pub fn convert_windows_drive_path_to_wsl(win_path: &str) -> Option<String> {
    let s = win_path.strip_prefix(r"\\?\").unwrap_or(win_path).trim();
    let bytes = s.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
    {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = s[3..].replace('\\', "/");
        return Some(format!("/mnt/{}/{}", drive, rest));
    }
    None
}

pub(crate) fn sanitize_context_filename(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(64));
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
        if out.len() >= 64 {
            break;
        }
    }
    if out.is_empty() {
        "item".to_string()
    } else {
        out
    }
}

fn google_context_dir() -> PathBuf {
    dirs::cache_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("mdv")
        .join("google-context")
}

pub(crate) fn shell_escape_double_quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 12);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '`' => out.push_str("\\`"),
            '\n' | '\r' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

fn build_calendar_markdown_context(ev: &GoogleCalendarEventSummary) -> String {
    let mut md = String::with_capacity(2048);
    md.push_str("# Evento de Google Calendar\n\n");
    md.push_str(&format!("- **Título**: {}\n", ev.summary));
    if ev.is_all_day {
        md.push_str(&format!(
            "- **Fecha (día completo)**: {} → {}\n",
            ev.start_iso, ev.end_iso
        ));
    } else {
        md.push_str(&format!("- **Inicio**: {}\n", ev.start_iso));
        md.push_str(&format!("- **Fin**: {}\n", ev.end_iso));
    }
    if let Some(ref org) = ev.organizer {
        md.push_str(&format!("- **Organizador**: {}\n", org));
    }
    if let Some(ref resp) = ev.self_response_status {
        md.push_str(&format!("- **Tu respuesta**: {}\n", resp));
    }
    if let Some(ref loc) = ev.location {
        md.push_str(&format!("- **Ubicación**: {}\n", loc));
    }
    if let Some(ref meet) = ev.meet_url {
        md.push_str(&format!("- **Videollamada (Meet/Link)**: {}\n", meet));
    }
    md.push_str(&format!("- **Enlace en Calendar**: {}\n", ev.html_link));

    if !ev.attendees.is_empty() {
        md.push_str("\n## Asistentes\n\n");
        for att in &ev.attendees {
            let role = if att.is_organizer {
                " *(organizador)*"
            } else if att.is_self {
                " *(tú)*"
            } else {
                ""
            };
            if !att.email.is_empty() && att.name != att.email {
                md.push_str(&format!(
                    "- {} <{}> — `{}`{}\n",
                    att.name, att.email, att.response_status, role
                ));
            } else {
                md.push_str(&format!(
                    "- {} — `{}`{}\n",
                    if att.email.is_empty() { &att.name } else { &att.email },
                    att.response_status,
                    role
                ));
            }
        }
    }

    md.push_str("\n## Descripción / Agenda\n\n");
    if ev.description.trim().is_empty() {
        md.push_str("*(Sin descripción adicional en el evento)*\n");
    } else {
        md.push_str(ev.description.trim());
        md.push('\n');
    }
    md
}

fn build_gmail_markdown_context(messages: &[GmailMessageSummary]) -> String {
    let mut md = String::with_capacity(4096);
    let first = match messages.first() {
        Some(m) => m,
        None => return "# Correo de Gmail\n".to_string(),
    };
    let last = messages.last().unwrap_or(first);
    md.push_str("# Hilo de correo en Gmail\n\n");
    md.push_str(&format!("- **Asunto**: {}\n", last.subject));
    md.push_str(&format!("- **Mensajes en el hilo**: {}\n", messages.len()));
    md.push_str(&format!("- **Enlace en Gmail**: {}\n", last.web_url));

    for (idx, m) in messages.iter().enumerate() {
        md.push_str(&format!("\n---\n\n## Mensaje {} de {}\n\n", idx + 1, messages.len()));
        md.push_str(&format!("- **De**: {}\n", m.from));
        if !m.to.is_empty() {
            md.push_str(&format!("- **Para**: {}\n", m.to));
        }
        if !m.cc.is_empty() {
            md.push_str(&format!("- **CC**: {}\n", m.cc));
        }
        if !m.date_header.is_empty() {
            md.push_str(&format!("- **Fecha**: {}\n", m.date_header));
        }
        if !m.attachments.is_empty() {
            md.push_str(&format!(
                "- **Adjuntos**: {}\n",
                m.attachments
                    .iter()
                    .map(|a| a.filename.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        md.push_str("\n### Contenido\n\n");
        if m.body_text.trim().is_empty() {
            md.push_str(&m.snippet);
            md.push('\n');
        } else {
            md.push_str(m.body_text.trim());
            md.push('\n');
        }
    }
    md
}

// ============================================================================
// HTTP HANDLERS
// ============================================================================

pub async fn api_google_status_handler() -> impl IntoResponse {
    let cfg = load_user_config().google;
    let creds = resolve_oauth_client_credentials(&cfg);
    Json(serde_json::json!({
        "ok": true,
        "connected": cfg.is_connected(),
        "hasClientCredentials": creds.is_some(),
        "credentialsSource": creds.map(|c| c.source),
        "email": cfg.user_email,
        "name": cfg.user_name,
        "picture": cfg.user_picture,
        "canModifyMail": cfg.can_modify_mail(),
    }))
}

pub async fn api_google_save_client_json_handler(
    Json(payload): Json<SaveClientJsonPayload>,
) -> Response {
    let raw = payload.custom_client_json.unwrap_or_default();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        let updated = update_user_config(|c| {
            c.google.custom_client_json = None;
        });
        let creds = resolve_oauth_client_credentials(&updated.google);
        return Json(serde_json::json!({
            "ok": true,
            "hasClientCredentials": creds.is_some(),
            "credentialsSource": creds.map(|c| c.source),
        }))
        .into_response();
    }

    if let Err(err) = parse_google_oauth_client_json(trimmed, "custom") {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "error": err })),
        )
            .into_response();
    }

    let updated = update_user_config(|c| {
        c.google.custom_client_json = Some(trimmed.to_string());
    });
    let creds = resolve_oauth_client_credentials(&updated.google);
    Json(serde_json::json!({
        "ok": true,
        "hasClientCredentials": creds.is_some(),
        "credentialsSource": creds.map(|c| c.source),
    }))
    .into_response()
}

pub async fn api_google_auth_start_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<StartAuthPayload>,
) -> Response {
    if let Some(ref custom_raw) = payload.custom_client_json {
        let trimmed = custom_raw.trim();
        if !trimmed.is_empty() {
            if let Err(err) = parse_google_oauth_client_json(trimmed, "custom") {
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "ok": false, "error": err })),
                )
                    .into_response();
            }
            update_user_config(|c| {
                c.google.custom_client_json = Some(trimmed.to_string());
            });
        }
    }

    let cfg = load_user_config().google;
    let Some(creds) = resolve_oauth_client_credentials(&cfg) else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "ok": false,
                "needsClientJson": true,
                "error": "Carga primero el archivo JSON de credenciales OAuth de Google (tipo Desktop app).",
            })),
        )
            .into_response();
    };

    let port = state.bound_port.load(Ordering::Relaxed);
    if port == 0 {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": "Puerto local del servidor aún no disponible." })),
        )
            .into_response();
    }

    let oauth_state = generate_oauth_state();
    let code_verifier = generate_pkce_verifier();
    let code_challenge = compute_pkce_s256_challenge(&code_verifier);
    let redirect_uri = format!("http://127.0.0.1:{}/api/google/oauth/callback", port);

    let sep = if creds.auth_uri.contains('?') { '&' } else { '?' };
    let auth_url = format!(
        "{auth_uri}{sep}client_id={cid}&redirect_uri={redir}&response_type=code&scope={scope}&access_type=offline&prompt=consent&include_granted_scopes=true&state={st}&code_challenge={cc}&code_challenge_method=S256",
        auth_uri = creds.auth_uri,
        sep = sep,
        cid = urlencoding::encode(&creds.client_id),
        redir = urlencoding::encode(&redirect_uri),
        scope = urlencoding::encode(GOOGLE_OAUTH_SCOPES),
        st = urlencoding::encode(&oauth_state),
        cc = urlencoding::encode(&code_challenge),
    );

    if let Ok(mut guard) = state.google.pending_oauth.lock() {
        *guard = Some(PendingOAuthFlow {
            state: oauth_state,
            code_verifier,
            redirect_uri,
            creds,
            created_at_secs: now_unix_secs(),
        });
    }

    Json(serde_json::json!({
        "ok": true,
        "authUrl": auth_url,
    }))
    .into_response()
}

fn render_oauth_callback_html(success: bool, title: &str, message: &str) -> Html<String> {
    let accent = if success { "#10b981" } else { "#f87171" };
    let icon = if success { "✓" } else { "✕" };
    let auto_close_js = if success {
        "setTimeout(() => { try { window.close(); } catch (_) {} }, 1200);"
    } else {
        ""
    };
    Html(format!(
        r#"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title} — mdv</title>
  <style>
    body {{
      margin: 0;
      min-height: 100vh;
      display: grid;
      place-items: center;
      background: #0f111a;
      color: #e2e8f0;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, sans-serif;
      padding: 24px;
      box-sizing: border-box;
    }}
    .card {{
      max-width: 440px;
      width: 100%;
      padding: 28px;
      border-radius: 14px;
      background: #161926;
      border: 1px solid rgba(148, 163, 184, 0.2);
      box-shadow: 0 20px 50px rgba(0, 0, 0, 0.45);
      text-align: center;
    }}
    .badge {{
      width: 48px;
      height: 48px;
      margin: 0 auto 14px;
      border-radius: 999px;
      display: grid;
      place-items: center;
      font-size: 22px;
      font-weight: 700;
      color: {accent};
      background: color-mix(in srgb, {accent} 16%, transparent);
      border: 1px solid color-mix(in srgb, {accent} 45%, transparent);
    }}
    h1 {{
      margin: 0 0 8px;
      font-size: 1.15rem;
      color: #f8fafc;
    }}
    p {{
      margin: 0;
      font-size: 0.9rem;
      line-height: 1.5;
      color: #94a3b8;
    }}
  </style>
</head>
<body>
  <div class="card">
    <div class="badge">{icon}</div>
    <h1>{title}</h1>
    <p>{msg}</p>
  </div>
  <script>{auto_close_js}</script>
</body>
</html>"#,
        title = crate::workspace::escape_html_attr(title),
        msg = crate::workspace::escape_html_attr(message),
        accent = accent,
        icon = icon,
        auto_close_js = auto_close_js,
    ))
}

pub async fn api_google_oauth_callback_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<OAuthCallbackQuery>,
) -> impl IntoResponse {
    if let Some(err) = q.error.as_deref() {
        let desc = q.error_description.as_deref().unwrap_or(err);
        let payload = serde_json::json!({
            "reason": "google_auth",
            "connected": false,
            "error": format!("Autorización cancelada o rechazada: {}", desc),
        })
        .to_string();
        let _ = state.reload_tx.send(payload);
        return render_oauth_callback_html(
            false,
            "No se completó la conexión con Google",
            &format!("Google devolvió: {}. Puedes cerrar esta ventana y reintentar desde mdv.", desc),
        );
    }

    let Some(code) = q.code.as_deref().map(str::trim).filter(|s| !s.is_empty()) else {
        return render_oauth_callback_html(
            false,
            "Código OAuth faltante",
            "No se recibió el parámetro `code` desde Google. Vuelve a intentarlo desde mdv.",
        );
    };

    let pending = state.google.pending_oauth.lock().ok().and_then(|mut g| g.take());
    let Some(flow) = pending else {
        return render_oauth_callback_html(
            false,
            "Sesión de inicio expirada",
            "No había una solicitud de inicio de sesión activa en mdv. Haz clic en «Conectar con Google» nuevamente.",
        );
    };

    if now_unix_secs().saturating_sub(flow.created_at_secs) > 900 {
        return render_oauth_callback_html(
            false,
            "Solicitud OAuth expirada",
            "Pasaron más de 15 minutos desde que iniciaste la conexión. Reintenta desde mdv.",
        );
    }

    if q.state.as_deref() != Some(flow.state.as_str()) {
        return render_oauth_callback_html(
            false,
            "Estado OAuth no coincide",
            "El parámetro de seguridad `state` no coincide. Reintenta desde mdv.",
        );
    }

    let mut form_parts = vec![
        format!("code={}", urlencoding::encode(code)),
        format!("client_id={}", urlencoding::encode(&flow.creds.client_id)),
        format!("redirect_uri={}", urlencoding::encode(&flow.redirect_uri)),
        format!("code_verifier={}", urlencoding::encode(&flow.code_verifier)),
        "grant_type=authorization_code".to_string(),
    ];
    if let Some(ref sec) = flow.creds.client_secret {
        if !sec.is_empty() {
            form_parts.push(format!("client_secret={}", urlencoding::encode(sec)));
        }
    }
    let form_body = form_parts.join("&");

    let token_res =
        google_http_request("POST", &flow.creds.token_uri, None, Some(&form_body)).await;
    let (status, tok_json) = match token_res {
        Ok(pair) => pair,
        Err(err) => {
            let payload = serde_json::json!({
                "reason": "google_auth",
                "connected": false,
                "error": err,
            })
            .to_string();
            let _ = state.reload_tx.send(payload);
            return render_oauth_callback_html(false, "Error de red con Google", &err);
        }
    };

    if !(200..300).contains(&status) {
        let err_msg = extract_google_error(status, &tok_json);
        let payload = serde_json::json!({
            "reason": "google_auth",
            "connected": false,
            "error": err_msg,
        })
        .to_string();
        let _ = state.reload_tx.send(payload);
        return render_oauth_callback_html(false, "Error al canjear credenciales OAuth", &err_msg);
    }

    let Some(access_token) = tok_json
        .get("access_token")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
    else {
        return render_oauth_callback_html(
            false,
            "Respuesta OAuth incompleta",
            "Google no devolvió un access_token válido.",
        );
    };

    let refresh_token = tok_json
        .get("refresh_token")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let expires_in = tok_json
        .get("expires_in")
        .and_then(|v| v.as_u64())
        .unwrap_or(3500);
    let expires_at = now_unix_secs().saturating_add(expires_in);

    let mut email: Option<String> = None;
    let mut name: Option<String> = None;
    let mut picture: Option<String> = None;
    if let Ok((u_status, u_json)) = google_http_request(
        "GET",
        "https://www.googleapis.com/oauth2/v2/userinfo",
        Some(&access_token),
        None,
    )
    .await
    {
        if (200..300).contains(&u_status) {
            email = u_json
                .get("email")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            name = u_json
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
            picture = u_json
                .get("picture")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string);
        }
    }

    if let Ok(mut cache) = state.google.cached_messages.lock() {
        cache.clear();
    }

    let granted_scope = tok_json
        .get("scope")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let updated = update_user_config(|c| {
        c.google.access_token = Some(access_token.clone());
        c.google.granted_scopes = granted_scope.clone();
        if let Some(rt) = refresh_token {
            c.google.refresh_token = Some(rt);
        }
        c.google.expires_at = Some(expires_at);
        if email.is_some() {
            c.google.user_email = email.clone();
        }
        if name.is_some() {
            c.google.user_name = name.clone();
        }
        if picture.is_some() {
            c.google.user_picture = picture.clone();
        }
    });

    let sse_payload = serde_json::json!({
        "reason": "google_auth",
        "connected": true,
        "email": updated.google.user_email,
        "name": updated.google.user_name,
    })
    .to_string();
    let _ = state.reload_tx.send(sse_payload);

    let account_label = updated
        .google
        .user_email
        .as_deref()
        .or(updated.google.user_name.as_deref())
        .unwrap_or("tu cuenta de Google");

    render_oauth_callback_html(
        true,
        "Cuenta de Google conectada",
        &format!(
            "Conectado como {}. Ya puedes cerrar esta pestaña y volver a mdv.",
            account_label
        ),
    )
}

pub async fn api_google_disconnect_handler(
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    if let Ok(mut guard) = state.google.pending_oauth.lock() {
        *guard = None;
    }
    if let Ok(mut cache) = state.google.cached_messages.lock() {
        cache.clear();
    }
    update_user_config(|c| {
        c.google.access_token = None;
        c.google.refresh_token = None;
        c.google.expires_at = None;
        c.google.user_email = None;
        c.google.user_name = None;
        c.google.user_picture = None;
    });
    let sse_payload = serde_json::json!({
        "reason": "google_auth",
        "connected": false,
    })
    .to_string();
    let _ = state.reload_tx.send(sse_payload);
    Json(serde_json::json!({ "ok": true }))
}

pub async fn api_google_calendar_events_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<CalendarEventsQuery>,
) -> Response {
    let (access_token, cfg) = match ensure_valid_access_token(&state).await {
        Ok(pair) => pair,
        Err((code, err)) => {
            return (
                StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
                Json(serde_json::json!({
                    "ok": false,
                    "unauthorized": code == 401,
                    "error": err,
                })),
            )
                .into_response();
        }
    };

    let now_i = now_unix_secs() as i64;
    let range = q.range.as_deref().unwrap_or("upcoming");
    let default_min_max = match range {
        "today" => (now_i - 18 * 3600, now_i + 30 * 3600),
        "week" => (now_i - 12 * 3600, now_i + 7 * 86_400),
        "recent" => (now_i - 7 * 86_400, now_i + 7 * 86_400),
        _ => (now_i - 12 * 3600, now_i + 14 * 86_400),
    };

    let time_min = q
        .time_min
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format_unix_rfc3339(default_min_max.0));
    let time_max = q
        .time_max
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format_unix_rfc3339(default_min_max.1));

    let mut url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/primary/events?singleEvents=true&orderBy=startTime&maxResults=60&timeMin={}&timeMax={}",
        urlencoding::encode(&time_min),
        urlencoding::encode(&time_max),
    );
    if let Some(search) = q.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        url.push_str(&format!("&q={}", urlencoding::encode(search)));
    }

    let (status, json) = match google_http_request("GET", &url, Some(&access_token), None).await {
        Ok(res) => res,
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({ "ok": false, "error": err })),
            )
                .into_response();
        }
    };

    if status == 401 {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "ok": false,
                "unauthorized": true,
                "error": "Sesión de Google expirada. Vuelve a conectar tu cuenta.",
            })),
        )
            .into_response();
    }
    if !(200..300).contains(&status) {
        return (
            StatusCode::BAD_GATEWAY,
            Json(serde_json::json!({
                "ok": false,
                "error": extract_google_error(status, &json),
            })),
        )
            .into_response();
    }

    let events: Vec<GoogleCalendarEventSummary> = json
        .get("items")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(parse_calendar_event_json).collect())
        .unwrap_or_default();

    Json(serde_json::json!({
        "ok": true,
        "email": cfg.user_email,
        "name": cfg.user_name,
        "events": events,
    }))
    .into_response()
}

pub async fn api_google_gmail_messages_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<GmailMessagesQuery>,
) -> Response {
    let (access_token, cfg) = match ensure_valid_access_token(&state).await {
        Ok(pair) => pair,
        Err((code, err)) => {
            return (
                StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
                Json(serde_json::json!({
                    "ok": false,
                    "unauthorized": code == 401,
                    "error": err,
                })),
            )
                .into_response();
        }
    };

    if q.refresh == Some(true) {
        if let Ok(mut cache) = state.google.cached_messages.lock() {
            cache.clear();
        }
    }

    let base_filter = match q.filter.as_deref().unwrap_or("inbox") {
        "unread" => "in:inbox is:unread",
        "starred" => "is:starred",
        "important" => "is:important",
        "all" => "-in:spam -in:trash",
        _ => "in:inbox",
    };
    let user_q = q.q.as_deref().map(str::trim).unwrap_or("");
    let full_query = if user_q.is_empty() {
        base_filter.to_string()
    } else if base_filter == "-in:spam -in:trash" {
        user_q.to_string()
    } else {
        format!("{} {}", base_filter, user_q)
    };

    let mut next_page_token = q
        .page_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    // Fetch enough message stubs so that even after deduplicating by threadId,
    // the initial view shows at least 20 unique email threads without clicking "Cargar más".
    let mut seen_threads = std::collections::HashSet::new();
    let mut msg_ids: Vec<String> = Vec::new();
    for page_attempt in 0..2 {
        let mut list_url = format!(
            "https://gmail.googleapis.com/gmail/v1/users/me/messages?maxResults=35&q={}",
            urlencoding::encode(&full_query)
        );
        if let Some(ref pt) = next_page_token {
            list_url.push_str(&format!("&pageToken={}", urlencoding::encode(pt)));
        }

        let (status, list_json) =
            match google_http_request("GET", &list_url, Some(&access_token), None).await {
                Ok(res) => res,
                Err(err) => {
                    if page_attempt > 0 && !msg_ids.is_empty() {
                        break;
                    }
                    return (
                        StatusCode::BAD_GATEWAY,
                        Json(serde_json::json!({ "ok": false, "error": err })),
                    )
                        .into_response();
                }
            };

        if status == 401 {
            return (
                StatusCode::UNAUTHORIZED,
                Json(serde_json::json!({
                    "ok": false,
                    "unauthorized": true,
                    "error": "Sesión de Google expirada. Vuelve a conectar tu cuenta.",
                })),
            )
                .into_response();
        }
        if !(200..300).contains(&status) {
            if page_attempt > 0 && !msg_ids.is_empty() {
                break;
            }
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "ok": false,
                    "error": extract_google_error(status, &list_json),
                })),
            )
                .into_response();
        }

        next_page_token = list_json
            .get("nextPageToken")
            .and_then(|v| v.as_str())
            .map(str::to_string);

        if let Some(arr) = list_json.get("messages").and_then(|v| v.as_array()) {
            for item in arr {
                let Some(id) = item.get("id").and_then(|v| v.as_str()).map(str::trim) else {
                    continue;
                };
                if id.is_empty() {
                    continue;
                }
                let tid = item
                    .get("threadId")
                    .and_then(|v| v.as_str())
                    .unwrap_or(id)
                    .trim()
                    .to_string();
                if seen_threads.insert(tid) {
                    msg_ids.push(id.to_string());
                }
            }
        }

        if msg_ids.len() >= 20 || next_page_token.is_none() {
            break;
        }
    }

    let account_email = cfg.user_email.clone();
    let mut ordered_results: Vec<Option<GmailMessageSummary>> = vec![None; msg_ids.len()];
    let mut missing: Vec<(usize, String)> = Vec::new();

    if let Ok(cache) = state.google.cached_messages.lock() {
        for (idx, mid) in msg_ids.iter().enumerate() {
            if let Some(cached) = cache.get(mid) {
                ordered_results[idx] = Some(cached.clone());
            } else {
                missing.push((idx, mid.clone()));
            }
        }
    } else {
        missing = msg_ids.iter().cloned().enumerate().collect();
    }

    if !missing.is_empty() {
        let tok_ref = access_token.clone();
        let email_ref = account_email.clone();
        let fetched: Vec<(usize, Option<GmailMessageSummary>)> = stream::iter(missing)
            .map(|(idx, mid)| {
                let tok = tok_ref.clone();
                let em = email_ref.clone();
                async move {
                    let url = format!(
                        "https://gmail.googleapis.com/gmail/v1/users/me/messages/{}?format=full",
                        urlencoding::encode(&mid)
                    );
                    let parsed = match google_http_request("GET", &url, Some(&tok), None).await {
                        Ok((st, j)) if (200..300).contains(&st) => {
                            parse_gmail_message_json(&j, em.as_deref())
                        }
                        _ => None,
                    };
                    (idx, parsed)
                }
            })
            .buffer_unordered(12)
            .collect()
            .await;

        if let Ok(mut cache) = state.google.cached_messages.lock() {
            if cache.len() > 300 {
                cache.clear();
            }
            for (idx, maybe_msg) in fetched {
                if let Some(m) = maybe_msg {
                    cache.insert(m.id.clone(), m.clone());
                    ordered_results[idx] = Some(m);
                }
            }
        }
    }

    let messages: Vec<GmailMessageSummary> = ordered_results.into_iter().flatten().collect();

    Json(serde_json::json!({
        "ok": true,
        "email": cfg.user_email,
        "name": cfg.user_name,
        "messages": messages,
        "nextPageToken": next_page_token,
    }))
    .into_response()
}

pub async fn api_google_prepare_context_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<PrepareContextPayload>,
) -> Response {
    let is_calendar = payload.kind.eq_ignore_ascii_case("calendar");
    let (file_stem, markdown_content, inline_fallback) = if is_calendar {
        let Some(ev) = payload.event else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Faltan datos del evento." })),
            )
                .into_response();
        };
        let md = build_calendar_markdown_context(&ev);
        let inline = format!(
            "Conversemos sobre este evento de Google Calendar: \"{}\" ({} -> {}). {}. Hazme un resumen breve y pregúntame en qué me ayudas.",
            ev.summary,
            ev.start_iso,
            ev.end_iso,
            truncate_utf8_chars(&ev.description, 400)
        );
        (
            format!("gcal-{}", sanitize_context_filename(&ev.id)),
            md,
            inline,
        )
    } else {
        let Some(msg) = payload.message else {
            return (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({ "ok": false, "error": "Faltan datos del correo." })),
            )
                .into_response();
        };

        // Fetch full Gmail thread messages when connected so Claude has the complete email conversation
        let mut thread_messages: Vec<GmailMessageSummary> = Vec::new();
        if let Ok((access_token, cfg)) = ensure_valid_access_token(&state).await {
            let thread_url = format!(
                "https://gmail.googleapis.com/gmail/v1/users/me/threads/{}?format=full",
                urlencoding::encode(&msg.thread_id)
            );
            if let Ok((st, t_json)) =
                google_http_request("GET", &thread_url, Some(&access_token), None).await
            {
                if (200..300).contains(&st) {
                    if let Some(arr) = t_json.get("messages").and_then(|v| v.as_array()) {
                        for raw_m in arr.iter().take(20) {
                            if let Some(parsed) =
                                parse_gmail_message_json(raw_m, cfg.user_email.as_deref())
                            {
                                thread_messages.push(parsed);
                            }
                        }
                    }
                }
            }
        }
        if thread_messages.is_empty() {
            thread_messages.push(msg.clone());
        }

        let md = build_gmail_markdown_context(&thread_messages);
        let inline = format!(
            "Conversemos sobre este correo de Gmail: Asunto \"{}\" de {}. Contenido: {}. Hazme un resumen breve y pregúntame qué necesito hacer o responder.",
            msg.subject,
            msg.from,
            truncate_utf8_chars(&msg.body_text, 400)
        );
        (
            format!("gmail-{}", sanitize_context_filename(&msg.thread_id)),
            md,
            inline,
        )
    };

    if payload.is_instabox {
        let escaped = shell_escape_double_quoted(&inline_fallback);
        return Json(serde_json::json!({
            "ok": true,
            "shellCommand": format!("claude \"{}\"", escaped),
        }))
        .into_response();
    }

    let dir = google_context_dir();
    if let Err(e) = fs::create_dir_all(&dir) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": format!("No se pudo crear directorio de contexto: {}", e) })),
        )
            .into_response();
    }

    let file_path = dir.join(format!("{}.md", file_stem));
    if let Err(e) = fs::write(&file_path, &markdown_content) {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(serde_json::json!({ "ok": false, "error": format!("No se pudo escribir archivo de contexto: {}", e) })),
        )
            .into_response();
    }

    let shell_path = host_path_for_terminal_shell(&file_path, payload.wsl_distro.as_deref());
    let prompt = if is_calendar {
        format!(
            "Lee el archivo '{}' que contiene el detalle completo de este evento de Google Calendar. Hazme un resumen breve de los puntos clave y pregúntame en qué te gustaría que trabajemos sobre este evento.",
            shell_path.replace('\'', "'\\''")
        )
    } else {
        format!(
            "Lee el archivo '{}' que contiene el hilo completo de este correo de Gmail. Hazme un resumen breve con los puntos clave o pendientes y pregúntame cómo quieres abordarlo o responderlo.",
            shell_path.replace('\'', "'\\''")
        )
    };
    let shell_cmd = format!("claude \"{}\"", shell_escape_double_quoted(&prompt));

    Json(serde_json::json!({
        "ok": true,
        "contextPath": shell_path,
        "shellCommand": shell_cmd,
    }))
    .into_response()
}

// ============================================================================
// GMAIL DETAIL DIALOG: thread, mark-read, attachments download, open-path
// ============================================================================

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GmailThreadQuery {
    pub thread_id: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MarkReadPayload {
    pub thread_id: String,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DownloadAttachmentPayload {
    pub message_id: String,
    pub attachment_id: String,
    pub filename: String,
}

#[derive(Deserialize, Default)]
pub struct OpenPathPayload {
    pub path: String,
    #[serde(default)]
    pub reveal: bool,
}

pub fn downloads_dir() -> PathBuf {
    dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join("mdv-downloads")))
        .unwrap_or_else(|| std::env::temp_dir().join("mdv-downloads"))
}

pub fn sanitize_download_filename(raw: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let mut out: String = leaf
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    out = out.trim().trim_matches('.').trim().to_string();
    if out.is_empty() {
        out = "adjunto".to_string();
    }
    let stem_upper = out
        .split('.')
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    let reserved = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "LPT1", "LPT2", "LPT3",
    ];
    if reserved.contains(&stem_upper.as_str()) {
        out = format!("_{}", out);
    }
    if out.chars().count() > 150 {
        let ext = Path::new(&out)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e.chars().take(10).collect::<String>()))
            .unwrap_or_default();
        let stem: String = out.chars().take(120).collect();
        out = format!("{}{}", stem, ext);
    }
    out
}

pub fn unique_download_path(dir: &Path, filename: &str) -> PathBuf {
    let first = dir.join(filename);
    if !first.exists() {
        return first;
    }
    let p = Path::new(filename);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("adjunto");
    let ext = p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e))
        .unwrap_or_default();
    for n in 1..10_000 {
        let cand = dir.join(format!("{} ({}){}", stem, n, ext));
        if !cand.exists() {
            return cand;
        }
    }
    dir.join(format!("{}-{}{}", stem, now_unix_secs(), ext))
}

fn gmail_auth_error_response(code: u16, err: String) -> Response {
    (
        StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_GATEWAY),
        Json(serde_json::json!({
            "ok": false,
            "unauthorized": code == 401,
            "error": err,
        })),
    )
        .into_response()
}

pub async fn api_google_gmail_thread_handler(
    State(state): State<Arc<AppState>>,
    Query(q): Query<GmailThreadQuery>,
) -> Response {
    let (access_token, cfg) = match ensure_valid_access_token(&state).await {
        Ok(pair) => pair,
        Err((code, err)) => return gmail_auth_error_response(code, err),
    };
    let url = format!(
        "https://gmail.googleapis.com/gmail/v1/users/me/threads/{}?format=full",
        urlencoding::encode(q.thread_id.trim())
    );
    let (status, json) = match google_http_request("GET", &url, Some(&access_token), None).await {
        Ok(r) => r,
        Err(e) => return gmail_auth_error_response(502, e),
    };
    if status == 401 {
        return gmail_auth_error_response(401, "Sesión de Google expirada.".to_string());
    }
    if !(200..300).contains(&status) {
        return gmail_auth_error_response(502, extract_google_error(status, &json));
    }
    let mut messages: Vec<GmailMessageSummary> = json
        .get("messages")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|m| parse_gmail_message_json(m, cfg.user_email.as_deref()))
                .collect()
        })
        .unwrap_or_default();
    let total = messages.len();
    if total > 20 {
        messages = messages.split_off(total - 20);
    }
    Json(serde_json::json!({
        "ok": true,
        "messages": messages,
        "totalInThread": total,
        "canModifyMail": cfg.can_modify_mail(),
    }))
    .into_response()
}

pub async fn api_google_gmail_mark_read_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<MarkReadPayload>,
) -> Response {
    let (access_token, cfg) = match ensure_valid_access_token(&state).await {
        Ok(pair) => pair,
        Err((code, err)) => return gmail_auth_error_response(code, err),
    };
    if !cfg.can_modify_mail() {
        return Json(serde_json::json!({
            "ok": false,
            "needsReconnect": true,
            "error": "Para marcar como leído debes reconectar tu cuenta de Google (nuevo permiso).",
        }))
        .into_response();
    }
    let thread_id = payload.thread_id.trim().to_string();
    let url = format!(
        "https://gmail.googleapis.com/gmail/v1/users/me/threads/{}/modify",
        urlencoding::encode(&thread_id)
    );
    let body = "{\"removeLabelIds\":[\"UNREAD\"]}";
    let (status, json) =
        match google_http_request_json("POST", &url, Some(&access_token), body).await {
            Ok(r) => r,
            Err(e) => return gmail_auth_error_response(502, e),
        };
    if status == 403 {
        return Json(serde_json::json!({
            "ok": false,
            "needsReconnect": true,
            "error": "Permiso insuficiente: reconecta tu cuenta de Google.",
        }))
        .into_response();
    }
    if !(200..300).contains(&status) {
        return gmail_auth_error_response(502, extract_google_error(status, &json));
    }
    if let Ok(mut cache) = state.google.cached_messages.lock() {
        for m in cache.values_mut() {
            if m.thread_id == thread_id {
                m.is_unread = false;
                m.label_ids.retain(|l| l != "UNREAD");
            }
        }
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

pub async fn api_google_gmail_attachment_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<DownloadAttachmentPayload>,
) -> Response {
    let (access_token, _cfg) = match ensure_valid_access_token(&state).await {
        Ok(pair) => pair,
        Err((code, err)) => return gmail_auth_error_response(code, err),
    };
    if payload.attachment_id.trim().is_empty() {
        return gmail_auth_error_response(400, "El adjunto no tiene identificador.".to_string());
    }
    let url = format!(
        "https://gmail.googleapis.com/gmail/v1/users/me/messages/{}/attachments/{}",
        urlencoding::encode(payload.message_id.trim()),
        urlencoding::encode(payload.attachment_id.trim())
    );
    let (status, json) = match google_http_request("GET", &url, Some(&access_token), None).await {
        Ok(r) => r,
        Err(e) => return gmail_auth_error_response(502, e),
    };
    if !(200..300).contains(&status) {
        return gmail_auth_error_response(502, extract_google_error(status, &json));
    }
    let Some(data_b64) = json.get("data").and_then(|v| v.as_str()) else {
        return gmail_auth_error_response(502, "Gmail no devolvió datos del adjunto.".to_string());
    };
    let cleaned: String = data_b64.chars().filter(|c| !c.is_whitespace()).collect();
    let unpadded = cleaned.trim_end_matches('=');
    let bytes = match URL_SAFE_NO_PAD
        .decode(unpadded)
        .or_else(|_| STANDARD_NO_PAD.decode(unpadded))
    {
        Ok(b) => b,
        Err(_) => return gmail_auth_error_response(502, "Adjunto con codificación inválida.".to_string()),
    };
    if bytes.len() > 50 * 1024 * 1024 {
        return gmail_auth_error_response(413, "El adjunto supera el límite de 50 MB.".to_string());
    }
    let dir = downloads_dir();
    if let Err(e) = fs::create_dir_all(&dir) {
        return gmail_auth_error_response(500, format!("No se pudo crear la carpeta de descargas: {}", e));
    }
    let name = sanitize_download_filename(&payload.filename);
    let path = unique_download_path(&dir, &name);
    if let Err(e) = fs::write(&path, &bytes) {
        return gmail_auth_error_response(500, format!("No se pudo guardar el adjunto: {}", e));
    }
    Json(serde_json::json!({
        "ok": true,
        "path": path.to_string_lossy(),
        "fileName": path.file_name().map(|n| n.to_string_lossy().to_string()),
        "size": bytes.len(),
    }))
    .into_response()
}

pub async fn api_open_path_handler(Json(payload): Json<OpenPathPayload>) -> Response {
    let dir = downloads_dir();
    let (Ok(canon_dir), Ok(canon_path)) = (dir.canonicalize(), PathBuf::from(&payload.path).canonicalize())
    else {
        return gmail_auth_error_response(404, "Archivo no encontrado.".to_string());
    };
    if !canon_path.starts_with(&canon_dir) {
        return gmail_auth_error_response(403, "Solo se pueden abrir archivos de la carpeta de descargas.".to_string());
    }
    let target = canon_path.to_string_lossy().to_string();
    #[cfg(windows)]
    let target_clean = target.strip_prefix(r"\\?\").unwrap_or(&target).to_string();
    #[cfg(not(windows))]
    let target_clean = target.clone();

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = if payload.reveal {
            let mut c = std::process::Command::new("explorer");
            c.arg(format!("/select,{}", target_clean));
            c
        } else {
            let mut c = std::process::Command::new("cmd");
            c.args(["/c", "start", "", &target_clean]);
            c.creation_flags(0x08000000);
            c
        };
        let _ = cmd.spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let mut c = std::process::Command::new("/usr/bin/open");
        if payload.reveal {
            c.arg("-R");
        }
        let _ = c.arg(&target_clean).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let open_target = if payload.reveal {
            canon_path
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or(target_clean.clone())
        } else {
            target_clean.clone()
        };
        let _ = std::process::Command::new("xdg-open").arg(open_target).spawn();
    }
    Json(serde_json::json!({ "ok": true })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_download_names_and_dedupes_with_counter() {
        assert_eq!(sanitize_download_filename("../../x.exe"), "x.exe");
        assert_eq!(sanitize_download_filename("C:\\a\\b\\inf?orme*.pdf"), "inf_orme_.pdf");
        assert_eq!(sanitize_download_filename("CON.txt"), "_CON.txt");
        assert_eq!(sanitize_download_filename("  ..  "), "adjunto");
        let dir = std::env::temp_dir().join(format!("mdv_dl_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let p1 = unique_download_path(&dir, "informe.pdf");
        assert_eq!(p1.file_name().unwrap(), "informe.pdf");
        fs::write(&p1, b"a").unwrap();
        let p2 = unique_download_path(&dir, "informe.pdf");
        assert_eq!(p2.file_name().unwrap(), "informe (1).pdf");
        fs::write(&p2, b"b").unwrap();
        let p3 = unique_download_path(&dir, "informe.pdf");
        assert_eq!(p3.file_name().unwrap(), "informe (2).pdf");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn can_modify_mail_depends_on_granted_scopes() {
        let mut cfg = GoogleConfig::default();
        assert!(!cfg.can_modify_mail());
        cfg.granted_scopes = Some("openid https://www.googleapis.com/auth/gmail.readonly".into());
        assert!(!cfg.can_modify_mail());
        cfg.granted_scopes = Some("openid https://www.googleapis.com/auth/gmail.modify".into());
        assert!(cfg.can_modify_mail());
    }

    #[test]
    fn sha256_and_pkce_s256_match_rfc7636_test_vectors() {
        let abc = sha256(b"abc");
        let hex: String = abc.iter().map(|b| format!("{:02x}", b)).collect();
        assert_eq!(
            hex,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );

        // RFC 7636 Appendix B exact PKCE vector
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(
            compute_pkce_s256_challenge(verifier),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn parses_google_oauth_client_json_installed_web_and_flat() {
        let installed = r#"{
            "installed": {
                "client_id": "12345-abc.apps.googleusercontent.com",
                "client_secret": "GOCSPX-secret123",
                "auth_uri": "https://accounts.google.com/o/oauth2/auth",
                "token_uri": "https://oauth2.googleapis.com/token"
            }
        }"#;
        let creds = parse_google_oauth_client_json(installed, "test").expect("installed JSON");
        assert_eq!(creds.client_id, "12345-abc.apps.googleusercontent.com");
        assert_eq!(creds.client_secret.as_deref(), Some("GOCSPX-secret123"));

        // Rejects placeholder example JSON cleanly
        let example = include_str!("../assets/google-oauth-client.example.json");
        assert!(parse_google_oauth_client_json(example, "example").is_err());
    }

    #[test]
    fn parses_gmail_multipart_and_calendar_event_and_wsl_paths() {
        let html_b64 = URL_SAFE_NO_PAD.encode(
            b"<html><head><style>.x{color:red}</style></head><body><p>Hola <b>equipo</b>,</p><ul><li>Punto 1</li><li>Punto 2 &amp; final</li></ul></body></html>",
        );
        let msg_json = serde_json::json!({
            "id": "18f123abc",
            "threadId": "18f120000",
            "internalDate": "1733330000000",
            "labelIds": ["INBOX", "UNREAD", "IMPORTANT"],
            "snippet": "Hola equipo, Punto 1...",
            "payload": {
                "mimeType": "multipart/mixed",
                "headers": [
                    { "name": "Subject", "value": "Revisión Q4" },
                    { "name": "From", "value": "\"Ana Pérez\" <ana@empresa.cl>" },
                    { "name": "To", "value": "daniel@empresa.cl" }
                ],
                "parts": [
                    {
                        "mimeType": "text/html",
                        "body": { "data": html_b64 }
                    },
                    {
                        "mimeType": "application/pdf",
                        "filename": "informe-q4.pdf",
                        "body": { "attachmentId": "att-1", "size": 42000 }
                    }
                ]
            }
        });
        let parsed_msg =
            parse_gmail_message_json(&msg_json, Some("daniel@empresa.cl")).expect("gmail msg");
        assert_eq!(parsed_msg.item_key, "gmail:18f120000");
        assert_eq!(parsed_msg.subject, "Revisión Q4");
        assert_eq!(parsed_msg.from_name, "Ana Pérez");
        assert_eq!(parsed_msg.from_email, "ana@empresa.cl");
        assert!(parsed_msg.is_unread);
        assert!(parsed_msg.is_important);
        assert_eq!(parsed_msg.attachments.len(), 1);
        assert_eq!(parsed_msg.attachments[0].filename, "informe-q4.pdf");
        assert_eq!(parsed_msg.attachments[0].attachment_id, "att-1");
        assert_eq!(parsed_msg.attachments[0].size, 42000);
        assert_eq!(parsed_msg.attachments[0].message_id, "18f123abc");
        assert!(parsed_msg.body_html.as_deref().unwrap_or("").contains("<b>equipo</b>"));
        assert!(parsed_msg.body_text.contains("Hola equipo,"));
        assert!(parsed_msg.body_text.contains("- Punto 2 & final"));
        assert!(!parsed_msg.body_text.contains("color:red"));
        assert!(parsed_msg.web_url.contains("authuser=daniel%40empresa.cl"));

        let cal_json = serde_json::json!({
            "id": "evt_99",
            "status": "confirmed",
            "summary": "Sync Arquitectura",
            "htmlLink": "https://www.google.com/calendar/event?eid=xyz",
            "start": { "dateTime": "2026-12-04T15:00:00-03:00" },
            "end": { "dateTime": "2026-12-04T15:45:00-03:00" },
            "conferenceData": {
                "entryPoints": [
                    { "entryPointType": "video", "uri": "https://meet.google.com/abc-defg-hij" }
                ]
            },
            "attendees": [
                { "email": "daniel@empresa.cl", "displayName": "Daniel", "self": true, "responseStatus": "accepted" }
            ],
            "description": "<p>Revisar integración con <b>Claude</b></p>"
        });
        let parsed_ev = parse_calendar_event_json(&cal_json).expect("calendar event");
        assert_eq!(parsed_ev.item_key, "gcal:evt_99");
        assert_eq!(
            parsed_ev.meet_url.as_deref(),
            Some("https://meet.google.com/abc-defg-hij")
        );
        assert_eq!(parsed_ev.self_response_status.as_deref(), Some("accepted"));
        assert_eq!(parsed_ev.description, "Revisar integración con Claude");

        assert_eq!(
            convert_windows_drive_path_to_wsl(r"C:\Users\Daniel\AppData\Local\mdv\ctx.md"),
            Some("/mnt/c/Users/Daniel/AppData/Local/mdv/ctx.md".to_string())
        );
    }
}
