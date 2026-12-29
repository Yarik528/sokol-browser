use crate::adblock::{infer_type, Blocker};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::io::{copy_bidirectional, AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Запуск локального фильтрующего прокси на случайном порту.
/// HTTPS — через CONNECT (блокировка по домену), HTTP — с фильтрацией полного URL.
pub fn start(blocker: Arc<Blocker>, app: AppHandle) -> u16 {
    let std_listener = match std::net::TcpListener::bind("127.0.0.1:0") {
        Ok(l) => l,
        Err(_) => return 0,
    };
    let port = std_listener
        .local_addr()
        .map(|a| a.port())
        .unwrap_or(0);
    let _ = std_listener.set_nonblocking(true);
    tauri::async_runtime::spawn(async move {
        let listener = match TcpListener::from_std(std_listener) {
            Ok(l) => l,
            Err(_) => return,
        };
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let b = blocker.clone();
                    let a = app.clone();
                    tokio::spawn(async move {
                        handle(stream, b, a).await;
                    });
                }
                Err(_) => break,
            }
        }
    });
    port
}

fn find_end(b: &[u8]) -> Option<usize> {
    b.windows(4).position(|w| w == b"\r\n\r\n")
}

fn is_loopback(host: &str) -> bool {
    let h = host.trim_start_matches('[').trim_end_matches(']');
    h == "127.0.0.1" || h == "localhost" || h == "::1" || h == "0.0.0.0"
}

fn bump(blocker: &Blocker, app: &AppHandle) {
    let n = blocker.bump();
    if n % 10 == 0 {
        let _ = app.emit("blocked", serde_json::json!({"count": n}));
    }
}

async fn handle(mut client: TcpStream, blocker: Arc<Blocker>, app: AppHandle) {
    let mut buf: Vec<u8> = Vec::with_capacity(2048);
    let mut tmp = [0u8; 4096];
    let end_idx;
    loop {
        match client.read(&mut tmp).await {
            Ok(0) => return,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
            Err(_) => return,
        }
        if let Some(p) = find_end(&buf) {
            end_idx = p;
            break;
        }
        if buf.len() > 16384 {
            return;
        }
    }
    let head = String::from_utf8_lossy(&buf[..end_idx]).to_string();
    let body = buf[end_idx + 4..].to_vec();
    let first = head.lines().next().unwrap_or("").to_string();
    let parts: Vec<&str> = first.split_whitespace().collect();
    if parts.len() < 3 {
        return;
    }
    let method = parts[0].to_uppercase();
    let target = parts[1].to_string();

    if method == "CONNECT" {
        let hostport = target.clone();
        let host = hostport
            .rsplit_once(':')
            .map(|(h, _)| h.trim_start_matches('[').trim_end_matches(']').to_string())
            .unwrap_or_else(|| hostport.clone());
        if host.is_empty() {
            return;
        }
        if is_loopback(&host) {
            relay(client, &hostport).await;
            return;
        }
        let url = format!("https://{}/", host);
        if blocker.check(&url, "", "other", "CONNECT") {
            bump(&blocker, &app);
            let _ = client
                .write_all(
                    b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            return;
        }
        relay(client, &hostport).await;
        return;
    }

    // Обычный HTTP в абсолютной форме
    if !target.to_lowercase().starts_with("http://") {
        return;
    }
    let rest = &target[7..];
    let (hostport, path) = match rest.split_once('/') {
        Some((h, p)) => (h.to_string(), format!("/{}", p)),
        None => (rest.to_string(), "/".to_string()),
    };
    let host = hostport
        .rsplit_once(':')
        .map(|(h, _)| h.to_string())
        .unwrap_or_else(|| hostport.clone());
    if host.is_empty() {
        return;
    }
    if is_loopback(&host) {
        return;
    }

    let referer = head
        .lines()
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            if k.trim().eq_ignore_ascii_case("referer") {
                Some(v.trim().to_string())
            } else {
                None
            }
        })
        .unwrap_or_default();

    let rtype = infer_type(&path);
    if blocker.check(&target, &referer, rtype, &method) {
        bump(&blocker, &app);
        let page = b"<html><body style=\"background:#12141c;color:#8b93a7;font-family:Segoe UI,sans-serif;display:grid;place-items:center;height:100%\"><p>Sokol: \xd1\x80\xd0\xb5\xd0\xba\xd0\xbb\xd0\xb0\xd0\xbc\xd0\xb0 \xd0\xb7\xd0\xb0\xd0\xb1\xd0\xbb\xd0\xbe\xd0\xba\xd0\xb8\xd1\x80\xd0\xbe\xd0\xb2\xd0\xb0\xd0\xbd\xd0\xb0</p></body></html>";
        let hdr = format!(
            "HTTP/1.1 403 Forbidden\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            page.len()
        );
        let _ = client.write_all(hdr.as_bytes()).await;
        let _ = client.write_all(page).await;
        return;
    }

    // Пересобираем запрос в origin-form
    let mut out = format!(
        "{} {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n",
        method, path, hostport
    );
    for line in head.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let lk = line.to_lowercase();
        if lk.starts_with("proxy-")
            || lk.starts_with("connection:")
            || lk.starts_with("keep-alive:")
            || lk.starts_with("host:")
        {
            continue;
        }
        out.push_str(line);
        out.push_str("\r\n");
    }
    out.push_str("\r\n");
    let mut req_bytes = out.into_bytes();
    req_bytes.extend_from_slice(&body);

    let mut upstream = match TcpStream::connect(&hostport).await {
        Ok(u) => u,
        Err(_) => {
            let _ = client
                .write_all(
                    b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            return;
        }
    };
    if upstream.write_all(&req_bytes).await.is_err() {
        return;
    }
    let _ = copy_bidirectional(&mut client, &mut upstream).await;
}

async fn relay(mut client: TcpStream, hostport: &str) {
    let mut upstream = match TcpStream::connect(hostport).await {
        Ok(u) => u,
        Err(_) => {
            let _ = client
                .write_all(
                    b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                )
                .await;
            return;
        }
    };
    let _ = client
        .write_all(b"HTTP/1.1 200 Connection established\r\n\r\n")
        .await;
    let _ = copy_bidirectional(&mut client, &mut upstream).await;
}
