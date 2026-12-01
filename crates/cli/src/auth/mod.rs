//! Provider-neutral host authentication dispatch.

mod oauth_device;
mod openai_codex;
mod openrouter;
mod store;
pub(crate) mod xai;

use crate::msg::Provider;
pub use openai_codex::CodexCliCredential;

pub fn status(provider: Provider) -> Result<&'static str, String> {
    match provider {
        Provider::OpenAiCodex => CodexCliCredential::discover()
            .status()
            .map_err(|error| error.message),
        Provider::XAi => xai::status(),
        _ => Err(format!("{} does not use OAuth", provider.label())),
    }
}

pub fn status_summary(provider: Provider) -> &'static str {
    match provider {
        Provider::OpenAiCodex => CodexCliCredential::discover().status_summary(),
        Provider::XAi => match xai::status() {
            Ok(status) => status,
            Err(_) => "not signed in · select to log in",
        },
        _ => "OAuth unavailable",
    }
}

pub async fn login(
    provider: Provider,
    progress: impl Fn(String) + Send + Sync + 'static,
) -> Result<(), String> {
    match provider {
        Provider::OpenAiCodex => openai_codex::login(progress)
            .await
            .map(|_| ())
            .map_err(|error| error.message),
        Provider::XAi => xai::login(progress).await,
        // The key OpenRouter issues is stored like one typed in /settings.
        Provider::OpenRouter => {
            let key = openrouter::login(progress).await?;
            crate::config::save_key(provider.label(), &key)
                .map(|_| ())
                .map_err(|error| format!("could not save the OpenRouter key: {error}"))
        }
        _ => Err(format!(
            "{} does not support interactive OAuth",
            provider.label()
        )),
    }
}
