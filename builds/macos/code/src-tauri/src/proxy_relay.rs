use crate::error::AppError;
use crate::proxy::ProxyConfig;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

pub fn start_auth_relay(upstream: &ProxyConfig) -> Result<(u16, Arc<AtomicBool>), AppError> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|err| AppError::Io(format!("Could not start local proxy: {err}")))?;
    listener
        .set_nonblocking(true)
        .map_err(|err| AppError::Io(err.to_string()))?;
    let port = listener
        .local_addr()
        .map_err(|err| AppError::Io(err.to_string()))?
        .port();
    let shutdown = Arc::new(AtomicBool::new(false));
    let flag = shutdown.clone();
    let upstream = upstream.clone();
    thread::spawn(move || accept_loop(listener, upstream, flag));
    Ok((port, shutdown))
}

fn accept_loop(listener: TcpListener, upstream: ProxyConfig, shutdown: Arc<AtomicBool>) {
    while !shutdown.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((client, _)) => {
                let upstream = upstream.clone();
                thread::spawn(move || {
                    let _ = handle_client(client, &upstream);
                });
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(40));
            }
            Err(_) => break,
        }
    }
}

fn handle_client(mut client: TcpStream, upstream: &ProxyConfig) -> io::Result<()> {
    client.set_nodelay(true)?;
    let _ = client.set_read_timeout(Some(Duration::from_secs(45)));
    let _ = client.set_write_timeout(Some(Duration::from_secs(45)));

    let headers = read_http_head(&mut client)?;
    let mut remote = TcpStream::connect((upstream.host.as_str(), upstream.port))?;
    remote.set_nodelay(true)?;
    let _ = remote.set_read_timeout(Some(Duration::from_secs(45)));
    let _ = remote.set_write_timeout(Some(Duration::from_secs(45)));

    if upstream.scheme == "socks5" {
        let (host, port) = destination_from_http(&headers)?;
        socks5_connect(
            &mut remote,
            &host,
            port,
            upstream.username.as_deref(),
            upstream.password.as_deref(),
        )?;
        if is_connect(&headers) {
            client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
            client.flush()?;
            return tunnel(client, remote);
        }
        remote.write_all(&headers)?;
        remote.flush()?;
        return tunnel(client, remote);
    }

    let token = basic_token(upstream);
    let forwarded = with_proxy_auth(&headers, &token);
    remote.write_all(&forwarded)?;
    remote.flush()?;

    if is_connect(&headers) {
        let response = read_http_head(&mut remote)?;
        client.write_all(&response)?;
        client.flush()?;
        if is_connect_ok(&response) {
            tunnel(client, remote)?;
        }
        return Ok(());
    }

    tunnel(client, remote)
}

fn destination_from_http(headers: &[u8]) -> io::Result<(String, u16)> {
    let text = String::from_utf8_lossy(headers);
    let first = text.lines().next().unwrap_or("");
    if first.to_ascii_uppercase().starts_with("CONNECT ") {
        let target = first
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "CONNECT missing host"))?;
        return Ok(split_host_port(target));
    }
    for line in text.lines() {
        if let Some(rest) = line
            .strip_prefix("Host:")
            .or_else(|| line.strip_prefix("host:"))
        {
            return Ok(split_host_port(rest.trim()));
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "Proxy request missing Host",
    ))
}

fn split_host_port(value: &str) -> (String, u16) {
    if let Some((host, port)) = value.rsplit_once(':')
        && let Ok(parsed) = port.parse::<u16>()
        && parsed != 0
    {
        return (host.trim().to_string(), parsed);
    }
    (value.trim().to_string(), 80)
}

fn socks5_connect(
    stream: &mut TcpStream,
    host: &str,
    port: u16,
    username: Option<&str>,
    password: Option<&str>,
) -> io::Result<()> {
    let auth = username.is_some();
    if auth {
        stream.write_all(&[5, 1, 2])?;
    } else {
        stream.write_all(&[5, 1, 0])?;
    }
    let mut method = [0_u8; 2];
    stream.read_exact(&mut method)?;
    if method[0] != 5 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "SOCKS version mismatch",
        ));
    }
    if method[1] == 2 {
        let user = username.unwrap_or("");
        let pass = password.unwrap_or("");
        if user.len() > 255 || pass.len() > 255 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "SOCKS credentials too long",
            ));
        }
        let mut payload = Vec::with_capacity(3 + user.len() + pass.len());
        payload.push(1);
        payload.push(u8::try_from(user.len()).unwrap_or(0));
        payload.extend_from_slice(user.as_bytes());
        payload.push(u8::try_from(pass.len()).unwrap_or(0));
        payload.extend_from_slice(pass.as_bytes());
        stream.write_all(&payload)?;
        let mut status = [0_u8; 2];
        stream.read_exact(&mut status)?;
        if status[1] != 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "SOCKS authentication failed",
            ));
        }
    } else if method[1] != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "SOCKS method not accepted",
        ));
    }

    if host.len() > 255 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "SOCKS host too long",
        ));
    }
    let mut request = Vec::with_capacity(7 + host.len());
    request.extend_from_slice(&[5, 1, 0, 3, u8::try_from(host.len()).unwrap_or(0)]);
    request.extend_from_slice(host.as_bytes());
    request.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&request)?;

    let mut reply = [0_u8; 4];
    stream.read_exact(&mut reply)?;
    if reply[1] != 0 {
        return Err(io::Error::new(
            io::ErrorKind::ConnectionRefused,
            "SOCKS connect failed",
        ));
    }
    match reply[3] {
        1 => {
            let mut rest = [0_u8; 6];
            stream.read_exact(&mut rest)?;
        }
        3 => {
            let mut len = [0_u8; 1];
            stream.read_exact(&mut len)?;
            let mut rest = vec![0_u8; usize::from(len[0]) + 2];
            stream.read_exact(&mut rest)?;
        }
        4 => {
            let mut rest = [0_u8; 18];
            stream.read_exact(&mut rest)?;
        }
        _ => {}
    }
    Ok(())
}

fn basic_token(proxy: &ProxyConfig) -> String {
    let user = proxy.username.as_deref().unwrap_or("");
    let pass = proxy.password.as_deref().unwrap_or("");
    STANDARD.encode(format!("{user}:{pass}"))
}

fn read_http_head(stream: &mut TcpStream) -> io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let mut byte = [0_u8; 1];
    while buf.len() < 65_536 {
        stream.read_exact(&mut byte)?;
        buf.push(byte[0]);
        if buf.ends_with(b"\r\n\r\n") {
            return Ok(buf);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "HTTP header too large",
    ))
}

fn is_connect(headers: &[u8]) -> bool {
    headers
        .get(..8)
        .is_some_and(|slice| slice.eq_ignore_ascii_case(b"CONNECT "))
}

fn is_connect_ok(response: &[u8]) -> bool {
    let text = String::from_utf8_lossy(response);
    let first = text.lines().next().unwrap_or("");
    first.contains(" 200 ") || first.ends_with(" 200")
}

fn with_proxy_auth(headers: &[u8], token: &str) -> Vec<u8> {
    let text = String::from_utf8_lossy(headers);
    let mut lines: Vec<&str> = text.split("\r\n").collect();
    lines.retain(|line| {
        !line
            .to_ascii_lowercase()
            .starts_with("proxy-authorization:")
    });
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    let mut out = lines.join("\r\n");
    out.push_str("\r\nProxy-Authorization: Basic ");
    out.push_str(token);
    out.push_str("\r\n\r\n");
    out.into_bytes()
}

fn tunnel(left: TcpStream, right: TcpStream) -> io::Result<()> {
    let mut left_read = left.try_clone()?;
    let mut right_write = right.try_clone()?;
    let mut right_read = right;
    let mut left_write = left;
    thread::spawn(move || {
        let _ = io::copy(&mut left_read, &mut right_write);
        let _ = right_write.shutdown(std::net::Shutdown::Both);
    });
    let _ = io::copy(&mut right_read, &mut left_write);
    let _ = left_write.shutdown(std::net::Shutdown::Both);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_basic_auth_and_keeps_connect_line() {
        let headers = b"CONNECT www.google.com:443 HTTP/1.1\r\nHost: www.google.com:443\r\n\r\n";
        let out = with_proxy_auth(headers, "dXNlcjpwYXNz");
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with("CONNECT www.google.com:443 HTTP/1.1"));
        assert!(text.contains("Proxy-Authorization: Basic dXNlcjpwYXNz"));
        assert_eq!(
            text.to_ascii_lowercase()
                .matches("proxy-authorization")
                .count(),
            1
        );
    }

    #[test]
    fn reads_connect_destination() {
        let headers = b"CONNECT example.com:443 HTTP/1.1\r\nHost: example.com:443\r\n\r\n";
        let (host, port) = destination_from_http(headers).unwrap();
        assert_eq!(host, "example.com");
        assert_eq!(port, 443);
    }
}
