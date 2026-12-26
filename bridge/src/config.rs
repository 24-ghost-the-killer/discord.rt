//! Where the bridge may connect to, and the token that it uses there.

use reqwest::header::HeaderValue;
use url::{Host, Url};

/// A bot token. It has no `Debug` or `Display`, so that it can't end up in a log by accident.
pub struct Token(String);

impl Token {
    /// Takes a token as Discord's developer portal shows it, without `Bot ` in front.
    pub fn new(text: &str) -> Result<Token, &'static str> {
        let text = text.trim();
        if text.is_empty() {
            return Err("the token is empty");
        }
        if text.contains(char::is_whitespace) {
            return Err("the token has a space in it. Leave out the word before it");
        }
        HeaderValue::from_str(text).map_err(|_| "the token has a character that no token has")?;
        Ok(Token(text.to_string()))
    }

    pub(crate) fn for_payload(&self) -> &str {
        &self.0
    }

    pub(crate) fn for_header(&self) -> HeaderValue {
        let mut value = HeaderValue::from_str(&format!("Bot {}", self.0)).expect("`new` checks the text");
        value.set_sensitive(true);
        value
    }
}

pub struct Config {
    pub(crate) token: Token,
    api: Url,
    /// Whether `api` is a mock server on this machine.
    is_test: bool,
}

impl Config {
    pub fn discord(token: Token) -> Config {
        let api = Url::parse("https://discord.com/api/v10/").expect("a valid URL");
        Config { token, api, is_test: false }
    }

    /// Only allows a server on this machine, and never has a real token.
    pub fn test_server(base: &str) -> Result<Config, &'static str> {
        let base = Url::parse(base).map_err(|_| "the test server's URL isn't valid")?;
        if base.scheme() != "http" || !is_loopback(&base) || base.port().is_none() {
            return Err("the test server's URL has to be like http://127.0.0.1:8080");
        }
        let api = base.join("/api/v10/").map_err(|_| "the test server's URL isn't valid")?;
        Ok(Config { token: Token("mock-token".to_string()), api, is_test: true })
    }

    /// The URL of an API path, or `None` if the path would lead anywhere else.
    pub(crate) fn api_url(&self, path: &str, query: &[(String, String)]) -> Option<Url> {
        let relative = path.strip_prefix('/')?;
        if relative.starts_with('/') || relative.contains(['?', '#', '\\']) {
            return None;
        }
        // Parsing resolves `..`, also if it is encoded, so the check comes after.
        let mut url = Url::parse(&format!("{}{relative}", self.api)).ok()?;
        if url.origin() != self.api.origin() || !url.path().starts_with(self.api.path()) {
            return None;
        }
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query);
        }
        Some(url)
    }

    /// A gateway URL with the query that the bridge needs, or `None` if it isn't one of Discord's.
    pub(crate) fn gateway_url(&self, text: &str) -> Option<Url> {
        let mut url = Url::parse(text).ok()?;
        let is_allowed = if self.is_test {
            url.scheme() == "ws" && is_loopback(&url) && url.port() == self.api.port()
        } else {
            let Some(Host::Domain(host)) = url.host() else { return None };
            url.scheme() == "wss" && url.port().is_none() && (host == "discord.gg" || host.ends_with(".discord.gg"))
        };
        if !is_allowed || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        url.set_fragment(None);
        url.set_query(Some("v=10&encoding=json&compress=zlib-stream"));
        Some(url)
    }
}

fn is_loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Ipv4(address)) => address.is_loopback(),
        Some(Host::Ipv6(address)) => address.is_loopback(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn discord() -> Config {
        Config::discord(Token::new("abc.def").unwrap_or_else(|error| panic!("{error}")))
    }

    #[test]
    fn api_paths_stay_in_the_api() {
        let config = discord();
        let url = config.api_url("/channels/1/messages", &[("limit".into(), "5&x=1".into())]).unwrap();
        assert_eq!(url.as_str(), "https://discord.com/api/v10/channels/1/messages?limit=5%26x%3D1");
        for path in [
            "", "channels", "//evil.example/x", "/../../login", "/%2e%2e/%2E%2E/login", "/a?b=c", "/a#b",
            "/\\evil.example", "/..\\..\\login",
        ] {
            assert!(config.api_url(path, &[]).is_none(), "{path} was allowed");
        }
    }

    #[test]
    fn gateway_urls_are_discords() {
        let config = discord();
        let url = config.gateway_url("wss://gateway-us-east1-b.discord.gg/?v=6&encoding=etf").unwrap();
        assert_eq!(url.as_str(), "wss://gateway-us-east1-b.discord.gg/?v=10&encoding=json&compress=zlib-stream");
        for text in [
            "ws://gateway.discord.gg", "wss://discord.gg.evil.example", "wss://evildiscord.gg", "wss://127.0.0.1",
            "wss://gateway.discord.gg@evil.example", "wss://user@gateway.discord.gg", "wss://gateway.discord.gg:444", "x",
        ] {
            assert!(config.gateway_url(text).is_none(), "{text} was allowed");
        }
    }

    #[test]
    fn a_test_server_is_on_this_machine() {
        for text in ["http://192.168.1.1:80", "https://127.0.0.1:1", "http://discord.com:80", "http://127.0.0.1"] {
            assert!(Config::test_server(text).is_err(), "{text} was allowed");
        }
        let config = Config::test_server("http://127.0.0.1:8080").unwrap_or_else(|error| panic!("{error}"));
        assert!(config.gateway_url("ws://127.0.0.1:8080/resume").is_some());
        assert!(config.gateway_url("ws://127.0.0.1:8081/").is_none());
        assert!(config.gateway_url("wss://gateway.discord.gg/").is_none());
    }

    #[test]
    fn refuses_tokens_that_cannot_be_right() {
        for text in ["", "  ", "Bot abc", "a\nb", "ab\u{7}"] {
            assert!(Token::new(text).is_err(), "{text:?} was allowed");
        }
        assert!(Token::new(" abc.def\n").is_ok());
    }
}
