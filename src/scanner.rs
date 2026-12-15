use reqwest::Client;
use serde::Serialize;
use std::time;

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

pub async fn check_url(client: Client, raw_url: String) -> Report {
    let url = if !raw_url.starts_with("http") {
        format!("https://{}", raw_url)
    } else {
        raw_url
    };

    let start_time = time::Instant::now();
    let req = client.get(&url).send().await;
    let elapsed = time::Instant::elapsed(&start_time);

    match req {
        Ok(resp) => Report {
            url,
            statuscode: Some(resp.status().as_u16()),
            ms_elapsed: elapsed.as_millis(),
            headers: {
                let mut headers = Vec::new();
                for name in HEADERS {
                    let h = resp
                        .headers()
                        .get(name)
                        .and_then(|v| v.to_str().ok())
                        .map(String::from);
                    headers.push(HeadersReport {
                        name: name.to_string(),
                        value: h,
                    });
                }
                headers
            },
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
