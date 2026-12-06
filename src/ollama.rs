//! Ollama adapter. Lives at the host boundary; excluded from kernel determinism.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::effect::{LlmRequest, Provider};

pub struct Ollama {
    endpoint: String,
}

impl Ollama {
    pub fn new(endpoint: impl Into<String>) -> Result<Self, String> {
        let endpoint = endpoint.into();
        if !endpoint.starts_with("http://") {
            return Err("ollama endpoint must start with http://".to_string());
        }
        Ok(Self { endpoint })
    }

    pub fn from_env() -> Result<Self, String> {
        let endpoint =
            std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
        let endpoint = if endpoint.starts_with("http://") {
            endpoint
        } else {
            format!("http://{endpoint}")
        };
        Self::new(endpoint)
    }
}

impl Provider for Ollama {
    fn complete(&mut self, request: &LlmRequest) -> Result<String, String> {
        let body = serde_json::json!({
            "model": request.model,
            "prompt": request.prompt,
            "stream": false,
            "options": { "temperature": 0, "seed": 42 }
        })
        .to_string();
        let raw = http_post(&self.endpoint, "/api/generate", &body)?;
        let response: serde_json::Value = serde_json::from_str(&raw)
            .map_err(|error| format!("ollama returned non-json: {error}"))?;
        response
            .get("response")
            .and_then(|value| value.as_str())
            .map(|text| text.trim().to_string())
            .ok_or_else(|| format!("ollama response has no text: {raw}"))
    }
}

fn http_post(endpoint: &str, path: &str, body: &str) -> Result<String, String> {
    let address = endpoint
        .strip_prefix("http://")
        .ok_or("endpoint must start with http://")?
        .trim_end_matches('/');
    let mut stream =
        TcpStream::connect(address).map_err(|error| format!("connect {address}: {error}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(600)))
        .map_err(|error| format!("set read timeout: {error}"))?;
    write!(
        stream,
        "POST {path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\nAccept: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
    .map_err(|error| format!("write request: {error}"))?;

    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|error| format!("read response: {error}"))?;
    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .ok_or("malformed http response: no header terminator")?;
    let head = String::from_utf8_lossy(&raw[..split]);
    let status = head.lines().next().unwrap_or_default();
    if !status.contains(" 200 ") {
        return Err(format!("ollama http status: {status}"));
    }
    let body = &raw[split + 4..];
    if head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        return String::from_utf8(decode_chunked(body)?)
            .map_err(|error| format!("ollama response is not utf-8: {error}"));
    }
    Ok(String::from_utf8_lossy(body).to_string())
}

fn decode_chunked(mut data: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    loop {
        let end = data
            .windows(2)
            .position(|window| window == b"\r\n")
            .ok_or("malformed chunked response")?;
        let line = String::from_utf8_lossy(&data[..end]);
        let size = usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|error| format!("malformed chunk size: {error}"))?;
        data = &data[end + 2..];
        if size == 0 {
            return Ok(out);
        }
        if data.len() < size {
            return Err("chunked response ended early".to_string());
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size..];
        if data.starts_with(b"\r\n") {
            data = &data[2..];
        }
    }
}
