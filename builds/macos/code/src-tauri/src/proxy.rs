use crate::error::AppError;
use serde::{Deserialize, Serialize};
const PROXY_SCHEMES: [&str; 3] = ["http", "https", "socks5"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfig {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

impl ProxyConfig {
    #[must_use]
    pub fn has_auth(&self) -> bool {
        self.username
            .as_deref()
            .is_some_and(|username| !username.is_empty())
    }
}

pub fn validate_user_agent(value: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > 512 {
        return Err(AppError::InvalidUserAgent(
            "User agent must be 512 characters or fewer.".to_string(),
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(AppError::InvalidUserAgent(
            "User agent contains invalid characters.".to_string(),
        ));
    }
    Ok(Some(trimmed.to_string()))
}

pub fn parse_proxy_line(raw: &str, fallback_scheme: &str) -> Result<ProxyConfig, AppError> {
    let trimmed = raw.trim().trim_matches(|c| c == '"' || c == '\'');
    if trimmed.is_empty() {
        return Err(AppError::InvalidProxy(
            "Proxy host is required.".to_string(),
        ));
    }

    let (scheme_raw, rest) = trimmed
        .split_once("://")
        .map_or((fallback_scheme, trimmed), |(scheme, rest)| (scheme, rest));
    let scheme = scheme_raw.trim().to_ascii_lowercase();
    if !PROXY_SCHEMES.contains(&scheme.as_str()) {
        return Err(AppError::InvalidProxy(
            "Proxy must be http, https, or socks5.".to_string(),
        ));
    }

    if let Some((userinfo, hostport)) = rest.rsplit_once('@') {
        let (username, password) = userinfo
            .split_once(':')
            .map_or((blank_to_none(Some(userinfo)), None), |(user, pass)| {
                (blank_to_none(Some(user)), blank_to_none(Some(pass)))
            });
        let (host, port) = split_host_port(hostport)?;
        return Ok(ProxyConfig {
            scheme,
            host,
            port,
            username,
            password,
        });
    }

    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() == 2 {
        let (host, port) = split_host_port(rest)?;
        return Ok(ProxyConfig {
            scheme,
            host,
            port,
            username: None,
            password: None,
        });
    }
    if parts.len() >= 4 {
        let host = parts
            .first()
            .map_or(String::new(), |part| part.trim().to_string());
        let port = parse_port(parts.get(1).copied().unwrap_or(""))?;
        let password = blank_to_none(parts.last().copied());
        let username = blank_to_none(Some(&parts[2..parts.len() - 1].join(":")));
        if host.is_empty() {
            return Err(AppError::InvalidProxy(
                "Proxy host is required.".to_string(),
            ));
        }
        return Ok(ProxyConfig {
            scheme,
            host,
            port,
            username,
            password,
        });
    }
    if parts.len() == 3 {
        let host = parts
            .first()
            .map_or(String::new(), |part| part.trim().to_string());
        let port = parse_port(parts.get(1).copied().unwrap_or(""))?;
        if host.is_empty() {
            return Err(AppError::InvalidProxy(
                "Proxy host is required.".to_string(),
            ));
        }
        return Ok(ProxyConfig {
            scheme,
            host,
            port,
            username: blank_to_none(parts.get(2).copied()),
            password: None,
        });
    }

    Err(AppError::InvalidProxy(
        "Use host:port:user:pass".to_string(),
    ))
}

fn split_host_port(value: &str) -> Result<(String, u16), AppError> {
    let (host, port) = value
        .rsplit_once(':')
        .ok_or_else(|| AppError::InvalidProxy("Use host:port:user:pass".to_string()))?;
    let host = host.trim().to_string();
    if host.is_empty() {
        return Err(AppError::InvalidProxy(
            "Proxy host is required.".to_string(),
        ));
    }
    Ok((host, parse_port(port)?))
}

fn parse_port(raw: &str) -> Result<u16, AppError> {
    raw.trim()
        .parse::<u16>()
        .map_err(|_| AppError::InvalidProxy("Proxy port must be between 1 and 65535.".to_string()))
        .and_then(|port| {
            if port == 0 {
                Err(AppError::InvalidProxy(
                    "Proxy port must be between 1 and 65535.".to_string(),
                ))
            } else {
                Ok(port)
            }
        })
}

pub fn validate_proxy(proxy: Option<ProxyConfig>) -> Result<Option<ProxyConfig>, AppError> {
    let Some(proxy) = proxy else {
        return Ok(None);
    };

    let proxy = if proxy.host.contains(':') {
        parse_proxy_line(&proxy.host, &proxy.scheme)?
    } else {
        proxy
    };

    let scheme = proxy.scheme.trim().to_ascii_lowercase();
    if !PROXY_SCHEMES.contains(&scheme.as_str()) {
        return Err(AppError::InvalidProxy(
            "Proxy must be http, https, or socks5.".to_string(),
        ));
    }

    let host = proxy.host.trim().to_string();
    if host.is_empty() {
        return Err(AppError::InvalidProxy(
            "Proxy host is required.".to_string(),
        ));
    }
    if host
        .chars()
        .any(|c| c.is_whitespace() || c == '/' || c == ':')
    {
        return Err(AppError::InvalidProxy(
            "Proxy host looks invalid.".to_string(),
        ));
    }
    if proxy.port == 0 {
        return Err(AppError::InvalidProxy(
            "Proxy port must be between 1 and 65535.".to_string(),
        ));
    }

    let username = blank_to_none(proxy.username.as_deref());
    let password = blank_to_none(proxy.password.as_deref());
    if username.is_none() && password.is_some() {
        return Err(AppError::InvalidProxy(
            "Proxy password needs a username.".to_string(),
        ));
    }

    Ok(Some(ProxyConfig {
        scheme,
        host,
        port: proxy.port,
        username,
        password,
    }))
}

#[must_use]
pub fn chrome_proxy_server(proxy: &ProxyConfig) -> String {
    let scheme = if proxy.scheme == "socks5" {
        "socks5"
    } else {
        "http"
    };
    format!("{}://{}:{}", scheme, proxy.host, proxy.port)
}

fn blank_to_none(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_agent_empty_becomes_none() {
        assert_eq!(validate_user_agent(Some("  ")).unwrap(), None);
        assert!(validate_user_agent(Some(&"a".repeat(513))).is_err());
    }

    #[test]
    fn proxy_requires_host_and_known_scheme() {
        assert!(
            validate_proxy(Some(ProxyConfig {
                scheme: "ftp".into(),
                host: "127.0.0.1".into(),
                port: 8080,
                username: None,
                password: None,
            }))
            .is_err()
        );

        let ok = validate_proxy(Some(ProxyConfig {
            scheme: "HTTP".into(),
            host: " 10.0.0.1 ".into(),
            port: 3128,
            username: Some("user".into()),
            password: Some("p@ss".into()),
        }))
        .unwrap()
        .unwrap();
        assert_eq!(ok.scheme, "http");
        assert_eq!(ok.host, "10.0.0.1");
        assert_eq!(chrome_proxy_server(&ok), "http://10.0.0.1:3128");
        assert!(ok.has_auth());
    }

    #[test]
    fn parses_host_port_user_pass_provider_format() {
        let parsed = parse_proxy_line(
            "resi-bridge-us.rainproxy.io:1111:us1si7gmae5-country-US-time-1440-session-hzulp37h:0hnx8i0nqdyn",
            "http",
        )
        .unwrap();
        assert_eq!(parsed.host, "resi-bridge-us.rainproxy.io");
        assert_eq!(parsed.port, 1111);
        assert_eq!(
            parsed.username.as_deref(),
            Some("us1si7gmae5-country-US-time-1440-session-hzulp37h")
        );
        assert_eq!(parsed.password.as_deref(), Some("0hnx8i0nqdyn"));
        assert_eq!(parsed.scheme, "http");
    }
}
