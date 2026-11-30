//! OpenRouter browser sign-in: PKCE S256 with a one-shot loopback callback on an
//! ephemeral port. OpenRouter returns an API key for the signed-in account, and the
//! caller stores it exactly like a key typed in /settings. Method from the Pi coding
//! agent (MIT, `packages/ai/src/auth/oauth/openrouter.ts`, commit f6d0c2f9); it is
//! reimplemented here and no source text is copied.

use super::openai_codex::{browser, callback, pkce};
use reqwest::Url;
use serde_json::{json, Value};
use std::time::Duration;

const AUTHORIZE_URL: &str = "https://openrouter.ai/auth";
const TOKEN_URL: &str = "https://openrouter.ai/api/v1/auth/keys";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(30);

/// Runs the browser sign-in and returns the API key OpenRouter issued.
pub async fn login(progress: impl Fn(String)) -> Result<String, String> {
    let pkce = pkce::generate()?;
    // OpenRouter sends no `state`; the random path keeps stray requests from completing the sign-in.
    let path = format!("/oauth/callback/{}", pkce::state()?);
    let listener = callback::bind(0)
        .await
        .map_err(|error| format!("could not open the callback port: {error}"))?;
    let port = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    let url = authorize_url(&format!("http://127.0.0.1:{port}{path}"), &pkce.challenge);
    progress(format!(
        "sign in at {url} · waiting for the browser on port {port}"
    ));
    browser::open_browser(&url);
    let client = reqwest::Client::builder()
        .timeout(EXCHANGE_TIMEOUT)
        .build()
        .map_err(|error| error.to_string())?;
    callback::wait_for_callback(&listener, &path, None, LOGIN_TIMEOUT, |code| async move {
        progress("authorization approved · exchanging for an API key…".into());
        exchange(&client, &code, &pkce.verifier).await
    })
    .await
}

fn authorize_url(callback_url: &str, challenge: &str) -> String {
    let mut url = Url::parse(AUTHORIZE_URL).expect("static authorize URL");
    url.query_pairs_mut()
        .append_pair("callback_url", callback_url)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256");
    url.into()
}

async fn exchange(client: &reqwest::Client, code: &str, verifier: &str) -> Result<String, String> {
    let response = client
        .post(TOKEN_URL)
        .json(&json!({
            "code": code,
            "code_verifier": verifier,
            "code_challenge_method": "S256",
        }))
        .send()
        .await
        .map_err(|error| format!("OpenRouter key exchange failed: {error}"))?;
    let status = response.status();
    let body: Value = response.json().await.unwrap_or(Value::Null);
    parse_key(status.is_success(), status.as_u16(), &body)
}

fn parse_key(ok: bool, status: u16, body: &Value) -> Result<String, String> {
    if !ok {
        let detail = error_detail(body)
            .map(|detail| format!(": {detail}"))
            .unwrap_or_default();
        return Err(format!(
            "OpenRouter key exchange failed (HTTP {status}){detail}"
        ));
    }
    body.get("key")
        .and_then(Value::as_str)
        .filter(|key| !key.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| "OpenRouter response carries no \"key\"".to_string())
}

fn error_detail(body: &Value) -> Option<String> {
    ["error_description", "message"]
        .iter()
        .find_map(|key| body.get(*key).and_then(Value::as_str))
        .or_else(|| body.get("error").and_then(Value::as_str))
        .or_else(|| body.get("error")?.get("message")?.as_str())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorize_url_carries_callback_and_pkce() {
        let url = Url::parse(&authorize_url("http://127.0.0.1:1/x", "chal")).unwrap();
        let pairs: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
        assert_eq!(pairs["callback_url"], "http://127.0.0.1:1/x");
        assert_eq!(pairs["code_challenge"], "chal");
        assert_eq!(pairs["code_challenge_method"], "S256");
        assert!(!pairs.contains_key("state"));
    }

    #[test]
    fn returns_the_issued_key() {
        let body = json!({"key": "sk-or-test"});
        assert_eq!(parse_key(true, 200, &body).unwrap(), "sk-or-test");
    }

    #[test]
    fn reports_provider_error_detail() {
        let body = json!({"error": {"message": "invalid code"}});
        let error = parse_key(false, 400, &body).unwrap_err();
        assert_eq!(
            error,
            "OpenRouter key exchange failed (HTTP 400): invalid code"
        );
    }

    #[test]
    fn rejects_missing_or_empty_key() {
        assert!(parse_key(true, 200, &json!({})).is_err());
        assert!(parse_key(true, 200, &json!({"key": ""})).is_err());
    }
}
