//! A tiny HTTP server for the client tests: routes are matched on the
//! path (without the query), exact first, then by longest prefix.
#![allow(dead_code, clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Once;

pub struct Route {
    pub path: &'static str,
    pub status: u16,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

pub fn json(path: &'static str, body: serde_json::Value) -> Route {
    Route {
        path,
        status: 200,
        content_type: "application/json",
        body: body.to_string().into_bytes(),
    }
}

pub fn status(path: &'static str, status: u16) -> Route {
    Route {
        path,
        status,
        content_type: "application/json",
        body: b"{}".to_vec(),
    }
}

pub fn bytes(path: &'static str, body: &[u8]) -> Route {
    Route {
        path,
        status: 200,
        content_type: "image/jpeg",
        body: body.to_vec(),
    }
}

/// Serves `routes` from a thread of this process; the base address.
pub fn serve(routes: Vec<Route>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let mut buf = [0u8; 8192];
            let n = s.read(&mut buf).unwrap_or(0);
            let head = String::from_utf8_lossy(&buf[..n]).to_string();
            let target = head.split_whitespace().nth(1).unwrap_or("/");
            let path = target.split('?').next().unwrap_or("/");
            let found = routes.iter().find(|r| r.path == path).or_else(|| {
                routes
                    .iter()
                    .filter(|r| r.path.ends_with('/') && path.starts_with(r.path))
                    .max_by_key(|r| r.path.len())
            });
            let (code, ctype, body) = match found {
                Some(r) => (r.status, r.content_type, r.body.clone()),
                None => (404, "application/json", b"{}".to_vec()),
            };
            let _ = write!(
                s,
                "HTTP/1.1 {code} X\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(&body);
        }
    });
    format!("http://{addr}")
}

/// An isolated data directory for the answers kept on disk.
pub fn isolate() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let dir = tempfile::tempdir().unwrap();
        // SAFETY: set once, before the tests of this file read it.
        unsafe { std::env::set_var("RENOME_DIR", dir.path()) };
        std::mem::forget(dir);
    });
}

/// Serves what `answer` makes of the whole request (its first lines and
/// body): the status, the type and the body, or `None` for a 404.
pub fn serve_fn<F>(answer: F) -> String
where
    F: Fn(&str) -> Option<(u16, String)> + Send + 'static,
{
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let mut buf = vec![0u8; 65536];
            let mut n = s.read(&mut buf).unwrap_or(0);
            // A body may arrive after the head.
            std::thread::sleep(std::time::Duration::from_millis(5));
            s.set_nonblocking(true).ok();
            if let Ok(more) = s.read(&mut buf[n..]) {
                n += more;
            }
            s.set_nonblocking(false).ok();
            let request = String::from_utf8_lossy(&buf[..n]).to_string();
            let (code, body) = answer(&request).unwrap_or((404, "{}".to_string()));
            let _ = write!(
                s,
                "HTTP/1.1 {code} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    format!("http://{addr}")
}
