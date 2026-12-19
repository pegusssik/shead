use reqwest::{Client, Response, header::HeaderMap};
use serde::Serialize;
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Semaphore;

pub const HEADERS: [&str; 5] = [
    "strict-transport-security",
    "content-security-policy",
    "x-frame-options",
    "x-content-type-options",
    "referrer-policy",
];

#[derive(Serialize, Debug)]
pub struct HeadersReport {
    pub name: String,
    pub value: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct Report {
    pub url: String,
    pub statuscode: Option<u16>,
    pub ms_elapsed: u128,
    pub headers: Vec<HeadersReport>,
    pub error: Option<String>,
}

pub async fn check_url(client: Client, raw_url: String, semaphore: Arc<Semaphore>) -> Report {
    let _permit = semaphore
        .acquire_owned()
        .await
        .expect("semaphore is closed");

    let url = normalize_url(&raw_url);

    let start_time = Instant::now();
    let req = client.get(&url).send().await;
    let elapsed = Instant::elapsed(&start_time);

    build_report(&req, url, elapsed)
}

pub fn normalize_url(raw_url: &str) -> String {
    if !raw_url.starts_with("http://") && !raw_url.starts_with("https://") {
        format!("https://{}", raw_url.trim())
    } else {
        raw_url.trim().to_string()
    }
}

pub fn build_report(
    response: &Result<Response, reqwest::Error>,
    url: String,
    elapsed: Duration,
) -> Report {
    match response {
        Ok(resp) => Report {
            url,
            statuscode: Some(resp.status().as_u16()),
            ms_elapsed: elapsed.as_millis(),
            headers: parse_headers(resp.headers()),
            error: None,
        },
        Err(err) => Report {
            url,
            statuscode: err.status().map(|e| e.as_u16()),
            ms_elapsed: elapsed.as_millis(),
            headers: Vec::new(),
            error: Some(err.to_string()),
        },
    }
}

pub fn parse_headers(header_map: &HeaderMap) -> Vec<HeadersReport> {
    let mut headers = Vec::new();
    for name in HEADERS {
        let h = header_map
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(String::from);
        headers.push(HeadersReport {
            name: name.to_string(),
            value: h,
        });
    }
    headers
}

#[cfg(test)]
mod test {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn test_normalizer_url() {
        assert_eq!(
            normalize_url("example.com"),
            "https://example.com".to_string()
        );
        assert_eq!(
            normalize_url("httpbin.org"),
            "https://httpbin.org".to_string()
        );
        assert_eq!(
            normalize_url("   example.com   "),
            "https://example.com".to_string()
        );
    }

    #[test]
    fn test_parse_headers() {
        let empty = parse_headers(&HeaderMap::new());
        assert!(empty.iter().all(|h| h.value.is_none()));

        let mut map = HeaderMap::new();
        map.insert(
            "strict-transport-security",
            HeaderValue::from_static("max-age=31536000"),
        );
        let filled = parse_headers(&map);
        assert_eq!(filled[0].value.as_deref(), Some("max-age=31536000"));
    }
}
