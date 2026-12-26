//! Requests to Discord's HTTP API.

use crate::config::Config;
use crate::protocol::{Failure, Incoming, MAX_LINE, one_line};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, HeaderValue};
use reqwest::{Client, Method, redirect};
use serde::Serialize;
use serde_json::value::RawValue;
use std::collections::BTreeMap;
use std::time::Duration;

/// Discord asks for this form, with the library's URL. TODO: put this project's URL here before a real bot runs.
const USER_AGENT: &str = concat!("DiscordBot (https://discord-rt.invalid, ", env!("CARGO_PKG_VERSION"), ")");

/// What is around a body in a reply. The headers that are passed on are far shorter.
const ENVELOPE: usize = 64 * 1024;

#[derive(Serialize)]
pub(crate) struct Response {
    status: u16,
    headers: BTreeMap<String, String>,
    body: Option<Box<RawValue>>,
}

pub(crate) fn client() -> reqwest::Result<Client> {
    Client::builder()
        .user_agent(USER_AGENT)
        .redirect(redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .no_proxy()
        .build()
}

pub(crate) async fn send(client: &Client, config: &Config, request: Incoming) -> Result<Response, Failure> {
    let method = match request.method.as_deref() {
        Some("GET") => Method::GET,
        Some("POST") => Method::POST,
        Some("PUT") => Method::PUT,
        Some("PATCH") => Method::PATCH,
        Some("DELETE") => Method::DELETE,
        Some(_) => return Err(Failure::new("bad_request", "`method` isn't GET, POST, PUT, PATCH or DELETE")),
        None => return Err(Failure::missing("method")),
    };
    let path = request.path.ok_or_else(|| Failure::missing("path"))?;
    let url = config
        .api_url(&path, &request.query)
        .ok_or_else(|| Failure::new("forbidden_url", "`path` doesn't lead to Discord's API"))?;

    let mut builder = client.request(method, url).header(AUTHORIZATION, config.token.for_header());
    if let Some(body) = request.body {
        builder = builder.header(CONTENT_TYPE, "application/json").body(body.get().to_string());
    }
    if let Some(reason) = request.reason {
        builder = builder.header("X-Audit-Log-Reason", encode(&reason));
    }

    let mut response = builder.send().await.map_err(failure)?;
    let headers = response
        .headers()
        .iter()
        .filter(|(name, _)| name.as_str() == "retry-after" || name.as_str().starts_with("x-ratelimit-"))
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_string())))
        .collect();
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(failure)? {
        if body.len() + chunk.len() + ENVELOPE > MAX_LINE {
            return Err(Failure::new("too_large", "the response is over the line limit"));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(Response { status: response.status().as_u16(), headers, body: String::from_utf8(body).ok().and_then(one_line) })
}

/// A path can have the token of a webhook or an interaction, so the message leaves the URL out.
fn failure(error: reqwest::Error) -> Failure {
    let code = if error.is_timeout() { "timeout" } else { "http_failed" };
    Failure::new(code, error.without_url().to_string())
}

/// Percent-encodes a reason, which may have any character.
fn encode(reason: &str) -> HeaderValue {
    let text: String = reason
        .bytes()
        .map(|byte| match byte {
            b' ' | b'!'..=b'$' | b'&'..=b'~' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect();
    HeaderValue::from_str(&text).expect("it is printable ASCII")
}

#[cfg(test)]
mod tests {
    #[test]
    fn reasons_are_encoded() {
        assert_eq!(super::encode("50% spam\r\nX: é").to_str().unwrap(), "50%25 spam%0D%0AX: %C3%A9");
    }
}
