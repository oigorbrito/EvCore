//! xAI (SuperGrok / X Premium) sign-in: OAuth 2.0 device authorization (RFC 8628)
//! and refresh. Behaviour follows the Pi coding agent (MIT, `packages/ai/src/auth/oauth/xai.ts`)
//! and its Rust port pi-rs (MIT, `crates/pi-ai/src/auth/oauth/xai.rs`), and the
//! agent-code `xai_auth.rs` (MIT) for the stored file layout. No source text is copied.
//! Deliberate difference: the device request sends no `referrer` field, so EvCore does
//! not identify itself as Pi. agent-code also sends none, and xAI accepts the request
//! without it (observed 2026-11-18: HTTP 200 with device_code, user_code, interval 5).

use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::openai_codex::{browser::open_browser, orcacode_auth_dir};
use super::store::write_private_json;

/// Public client id shared by OSS coding agents for SuperGrok OAuth. Not a secret.
const CLIENT_ID: &str = "b1a00492-073a-47ea-816f-4c329264a828";
const SCOPE: &str = "openid profile email offline_access grok-cli:access api:access";
const DEVICE_CODE_URL: &str = "https://auth.x.ai/oauth2/device/code";
const TOKEN_URL: &str = "https://auth.x.ai/oauth2/token";
const DEVICE_GRANT: &str = "urn:ietf:params:oauth:grant-type:device_code";
const FILE_NAME: &str = "xai.json";
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const DEFAULT_INTERVAL_SECS: u64 = 5;
const DEFAULT_LIFETIME_SECS: u64 = 3600;
/// Refresh this many seconds before the access token expires.
const REFRESH_SKEW_SECS: u64 = 300;

/// The OpenAI-compatible API root that accepts the xAI access token as a Bearer key.
pub const BASE_URL: &str = "https://api.x.ai/v1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    /// Link with the user code already filled in, when xAI provides one.
    pub verification_uri_complete: Option<String>,
    pub interval_secs: u64,
    pub expires_in_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stored {
    pub access: String,
    pub refresh: String,
    /// Unix seconds when `access` stops being valid.
    pub expires_at: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Poll {
    Pending,
    SlowDown,
    Denied,
    Expired,
    Done(Stored),
    Failed(String),
}

/// Parses the device authorization response. Only https verification URIs are accepted,
/// because the URI is opened in the browser.
pub fn parse_device_code(body: &Value) -> Result<DeviceCode, String> {
    let text = |key: &str| {
        body.get(key)
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("xAI device response has no {key}"))
    };
    let interval_secs = match body.get("interval").and_then(as_u64) {
        Some(0) | None => DEFAULT_INTERVAL_SECS,
        Some(seconds) => seconds,
    };
    let expires_in_secs = body
        .get("expires_in")
        .and_then(as_u64)
        .filter(|seconds| *seconds > 0)
        .ok_or("xAI device response has no expires_in")?;
    let verification_uri = https_only(&text("verification_uri")?)?;
    let verification_uri_complete = body
        .get("verification_uri_complete")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(https_only)
        .transpose()?;
    Ok(DeviceCode {
        device_code: text("device_code")?,
        user_code: text("user_code")?,
        verification_uri,
        verification_uri_complete,
        interval_secs,
        expires_in_secs,
    })
}

fn as_u64(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

fn https_only(raw: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(raw).map_err(|_| "xAI returned an invalid verification URI")?;
    if url.scheme() != "https" {
        return Err("xAI returned a non-https verification URI".into());
    }
    Ok(url.to_string())
}

/// Failure text for a non-success response. Shows the server's own description, and
/// explains HTTP 403: xAI refuses OAuth tokens for accounts without SuperGrok or X Premium.
pub fn failure_message(action: &str, status: u16, body: &Value) -> String {
    let detail = ["error_description", "error"].iter().find_map(|key| {
        body.get(*key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    });
    let detail = detail.map(|text| format!(": {text}")).unwrap_or_default();
    if status == 403 {
        return format!(
            "xAI refused the {action} (HTTP 403){detail}. The account may not include SuperGrok or X Premium;              set XAI_API_KEY from console.x.ai to use an API key instead."
        );
    }
    format!("xAI {action} failed (HTTP {status}){detail}")
}

/// Maps one token-endpoint response to the next polling step (RFC 8628 §3.5).
pub fn poll_outcome(ok: bool, status: u16, body: &Value, now: u64) -> Poll {
    if ok {
        return match parse_tokens(body, None, now) {
            Ok(stored) => Poll::Done(stored),
            Err(error) => Poll::Failed(error),
        };
    }
    match body.get("error").and_then(Value::as_str) {
        Some("authorization_pending") => Poll::Pending,
        Some("slow_down") => Poll::SlowDown,
        Some("access_denied" | "authorization_denied") => Poll::Denied,
        Some("expired_token") => Poll::Expired,
        Some(_) | None => Poll::Failed(failure_message("device sign-in", status, body)),
    }
}

/// Builds the stored credential from a token response. A refresh response may omit
/// `refresh_token` when it is not rotated; the previous one is kept in that case.
pub fn parse_tokens(
    body: &Value,
    previous_refresh: Option<&str>,
    now: u64,
) -> Result<Stored, String> {
    let access = body
        .get("access_token")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or("xAI token response has no access_token")?;
    let refresh = match body.get("refresh_token").and_then(Value::as_str) {
        Some(value) if !value.is_empty() => value.to_owned(),
        _ => previous_refresh
            .filter(|value| !value.is_empty())
            .ok_or("xAI token response has no refresh_token")?
            .to_owned(),
    };
    let lifetime = body
        .get("expires_in")
        .and_then(as_u64)
        .filter(|seconds| *seconds > 0)
        .unwrap_or(DEFAULT_LIFETIME_SECS);
    Ok(Stored {
        access: access.to_owned(),
        refresh,
        expires_at: now.saturating_add(lifetime),
    })
}

/// True when the stored access token can still be used without refreshing.
pub fn is_fresh(stored: &Stored, now: u64) -> bool {
    now.saturating_add(REFRESH_SKEW_SECS) < stored.expires_at
}

pub fn to_json(stored: &Stored) -> Value {
    json!({
        "access_token": stored.access,
        "refresh_token": stored.refresh,
        "expires_at": stored.expires_at,
    })
}

pub fn from_json(value: &Value) -> Option<Stored> {
    Some(Stored {
        access: value.get("access_token")?.as_str()?.to_owned(),
        refresh: value.get("refresh_token")?.as_str()?.to_owned(),
        expires_at: value.get("expires_at")?.as_u64()?,
    })
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

fn auth_path() -> Result<PathBuf, String> {
    orcacode_auth_dir()
        .map(|dir| dir.join(FILE_NAME))
        .map_err(|error| error.message)
}

/// The saved credential, if the file exists and parses.
pub fn load() -> Option<Stored> {
    let bytes = std::fs::read(auth_path().ok()?).ok()?;
    from_json(&serde_json::from_slice(&bytes).ok()?)
}

fn save(stored: &Stored) -> Result<(), String> {
    let path = auth_path()?;
    write_private_json(&path, &to_json(stored))
        .map_err(|error| format!("could not save the xAI login: {error}"))
}

/// `XAI_API_KEY` from the environment, ignoring blank values. The fallback for accounts
/// that cannot use OAuth.
pub fn env_api_key() -> Option<String> {
    nonblank(std::env::var("XAI_API_KEY").ok())
}

fn nonblank(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

/// Synchronous read for startup and the picker: a fresh OAuth token, else `XAI_API_KEY`.
pub fn fresh_token() -> Option<String> {
    let oauth = load()
        .filter(|stored| is_fresh(stored, now()))
        .map(|stored| stored.access);
    oauth.or_else(env_api_key)
}

/// Status line for the picker: signed in when a credential is saved, or an API key is set.
pub fn status() -> Result<&'static str, String> {
    if load().is_some() {
        return Ok("signed in with SuperGrok / X Premium");
    }
    if env_api_key().is_some() {
        return Ok("using XAI_API_KEY");
    }
    Err("xAI is not signed in; select xai to sign in".into())
}

/// A usable access token, refreshing it first when it is close to expiry.
pub async fn access_token() -> Result<String, String> {
    let stored = load().ok_or("xAI is not signed in; select xai to sign in")?;
    if is_fresh(&stored, now()) {
        return Ok(stored.access);
    }
    let client = http_client()?;
    let form = [
        ("grant_type", "refresh_token"),
        ("client_id", CLIENT_ID),
        ("refresh_token", stored.refresh.as_str()),
    ];
    let response = client
        .post(TOKEN_URL)
        .form(&form)
        .send()
        .await
        .map_err(|error| format!("xAI token refresh failed: {error}"))?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(format!(
            "{}; select xai to sign in again",
            failure_message("token refresh", status.as_u16(), &body)
        ));
    }
    let renewed = parse_tokens(&body, Some(&stored.refresh), now())?;
    save(&renewed)?;
    Ok(renewed.access)
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())
}

/// Device-code sign-in. Prints the code and link through `progress`, polls until the
/// user approves, then saves the credential.
pub async fn login(progress: impl Fn(String)) -> Result<(), String> {
    let client = http_client()?;
    let response = client
        .post(DEVICE_CODE_URL)
        .form(&[("client_id", CLIENT_ID), ("scope", SCOPE)])
        .send()
        .await
        .map_err(|error| format!("xAI device authorization failed: {error}"))?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        return Err(format!("xAI device authorization failed (HTTP {status})"));
    }
    let device = parse_device_code(&body)?;
    let link = device
        .verification_uri_complete
        .clone()
        .unwrap_or_else(|| device.verification_uri.clone());
    progress(format!(
        "sign in at {link} · code: {} · opening the browser",
        device.user_code
    ));
    open_browser(&link);
    let deadline = now() + device.expires_in_secs;
    let mut interval = device.interval_secs;
    loop {
        if now() >= deadline {
            return Err("xAI sign-in timed out".into());
        }
        tokio::time::sleep(Duration::from_secs(interval)).await;
        let response = client
            .post(TOKEN_URL)
            .form(&[
                ("grant_type", DEVICE_GRANT),
                ("client_id", CLIENT_ID),
                ("device_code", device.device_code.as_str()),
            ])
            .send()
            .await
            .map_err(|error| format!("xAI token polling failed: {error}"))?;
        let status = response.status();
        let body: Value = response.json().await.unwrap_or(Value::Null);
        match poll_outcome(status.is_success(), status.as_u16(), &body, now()) {
            Poll::Pending => {}
            Poll::SlowDown => interval += 5,
            Poll::Done(stored) => {
                save(&stored)?;
                return Ok(());
            }
            Poll::Denied => return Err("xAI sign-in was denied in the browser".into()),
            Poll::Expired => return Err("xAI device code expired; sign in again".into()),
            Poll::Failed(message) => return Err(message),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device_body() -> Value {
        json!({
            "device_code": "dev-secret",
            "user_code": "ABCD-1234",
            "verification_uri": "https://accounts.x.ai/oauth2/device",
            "verification_uri_complete": "https://accounts.x.ai/oauth2/device?user_code=ABCD-1234",
            "interval": 5,
            "expires_in": 1800
        })
    }

    #[test]
    fn parses_device_code_from_the_observed_shape() {
        let device = parse_device_code(&device_body()).unwrap();
        assert_eq!(device.user_code, "ABCD-1234");
        assert_eq!(device.interval_secs, 5);
        assert_eq!(device.expires_in_secs, 1800);
    }

    #[test]
    fn zero_or_missing_interval_uses_the_default() {
        let mut body = device_body();
        body["interval"] = json!(0);
        assert_eq!(
            parse_device_code(&body).unwrap().interval_secs,
            DEFAULT_INTERVAL_SECS
        );
        body.as_object_mut().unwrap().remove("interval");
        assert_eq!(
            parse_device_code(&body).unwrap().interval_secs,
            DEFAULT_INTERVAL_SECS
        );
    }

    #[test]
    fn keeps_the_complete_link_when_provided() {
        let device = parse_device_code(&device_body()).unwrap();
        assert!(device
            .verification_uri_complete
            .unwrap()
            .contains("user_code=ABCD-1234"));
    }

    #[test]
    fn rejects_non_https_verification_uri() {
        let mut body = device_body();
        body["verification_uri"] = json!("http://evil.example/device");
        assert!(parse_device_code(&body).is_err());
    }

    #[test]
    fn rejects_device_response_without_device_code() {
        let mut body = device_body();
        body.as_object_mut().unwrap().remove("device_code");
        assert!(parse_device_code(&body).is_err());
    }

    #[test]
    fn maps_each_rfc8628_state() {
        let now = 1_000;
        assert_eq!(
            poll_outcome(false, 400, &json!({"error": "authorization_pending"}), now),
            Poll::Pending
        );
        assert_eq!(
            poll_outcome(false, 400, &json!({"error": "slow_down"}), now),
            Poll::SlowDown
        );
        assert_eq!(
            poll_outcome(false, 400, &json!({"error": "access_denied"}), now),
            Poll::Denied
        );
        assert_eq!(
            poll_outcome(false, 400, &json!({"error": "expired_token"}), now),
            Poll::Expired
        );
        assert!(matches!(
            poll_outcome(false, 500, &json!({}), now),
            Poll::Failed(_)
        ));
    }

    #[test]
    fn success_stores_access_refresh_and_expiry() {
        let body = json!({"access_token": "acc", "refresh_token": "ref", "expires_in": 3600});
        match poll_outcome(true, 200, &body, 1_000) {
            Poll::Done(stored) => {
                assert_eq!(stored.access, "acc");
                assert_eq!(stored.refresh, "ref");
                assert_eq!(stored.expires_at, 4_600);
            }
            other => panic!("expected Done, got {other:?}"),
        }
    }

    #[test]
    fn refresh_without_rotation_keeps_the_previous_refresh_token() {
        let body = json!({"access_token": "new-acc", "expires_in": 60});
        let stored = parse_tokens(&body, Some("old-ref"), 0).unwrap();
        assert_eq!(stored.refresh, "old-ref");
    }

    #[test]
    fn freshness_respects_the_refresh_skew() {
        let stored = Stored {
            access: "a".into(),
            refresh: "r".into(),
            expires_at: 10_000,
        };
        assert!(is_fresh(&stored, 9_000));
        assert!(!is_fresh(&stored, 9_800));
    }

    #[test]
    fn forbidden_response_explains_the_entitlement_and_the_fallback() {
        let message = failure_message(
            "device sign-in",
            403,
            &json!({"error": "forbidden", "error_description": "not entitled"}),
        );
        assert!(message.contains("HTTP 403"));
        assert!(message.contains("not entitled"));
        assert!(message.contains("SuperGrok or X Premium"));
        assert!(message.contains("XAI_API_KEY"));
    }

    #[test]
    fn other_failures_show_the_server_description() {
        let message = failure_message(
            "token refresh",
            400,
            &json!({"error": "invalid_grant", "error_description": "Unknown device code"}),
        );
        assert_eq!(
            message,
            "xAI token refresh failed (HTTP 400): Unknown device code"
        );
    }

    #[test]
    fn blank_api_key_is_ignored() {
        assert_eq!(nonblank(Some("   ".into())), None);
        assert_eq!(nonblank(Some("key".into())), Some("key".into()));
    }

    #[test]
    fn stored_file_round_trips() {
        let stored = Stored {
            access: "a".into(),
            refresh: "r".into(),
            expires_at: 42,
        };
        assert_eq!(from_json(&to_json(&stored)), Some(stored));
        assert_eq!(from_json(&json!({"access_token": "a"})), None);
    }
}
