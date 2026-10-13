use anyhow::{Context, Result, bail, ensure};
use reqwest::{
    Method, Url,
    blocking::{Client, Response},
    header::{HeaderMap, HeaderValue},
};
use serde::Serialize;
use serde_json::{Value, json};
use std::time::Duration;

pub const BASE_URL: &str = "https://api.creators.jinxxy.com/v1";

/// An HTTP request with separate path parts, query text, and JSON data.
pub struct Request {
    pub method: Method,
    pub segments: Vec<String>,
    pub query: Option<String>,
    pub body: Option<Value>,
}

impl Request {
    pub fn new(method: Method, segments: &[&str]) -> Self {
        Self {
            method,
            segments: segments
                .iter()
                .map(|segment| (*segment).to_owned())
                .collect(),
            query: None,
            body: None,
        }
    }

    pub fn query(mut self, query: impl Serialize) -> Result<Self> {
        self.query = Some(serde_urlencoded::to_string(query)?);
        Ok(self)
    }

    pub fn json(mut self, body: impl Serialize) -> Result<Self> {
        self.body = Some(serde_json::to_value(body)?);
        Ok(self)
    }
}

/// A client that sends requests with a Jinxxy API key.
pub struct Api {
    client: Client,
    base_url: Url,
}

impl Api {
    pub fn new(api_key: &str) -> Result<Self> {
        Self::with_base_url(api_key, BASE_URL)
    }

    pub fn with_base_url(api_key: &str, base_url: &str) -> Result<Self> {
        ensure!(
            !api_key.trim().is_empty(),
            "Set JINXXY_API_KEY to your Jinxxy Creator API key."
        );
        let mut headers = HeaderMap::new();
        let mut api_key_header = HeaderValue::from_str(api_key)
            .context("JINXXY_API_KEY contains characters that an HTTP header cannot use.")?;
        api_key_header.set_sensitive(true);
        headers.insert("x-api-key", api_key_header);
        headers.insert("accept", HeaderValue::from_static("application/json"));
        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .build()
            .context("The HTTP client failed to start.")?;
        Ok(Self {
            client,
            base_url: Url::parse(base_url)?,
        })
    }

    pub fn execute(&self, request: Request) -> Result<Value> {
        let url = self.request_url(&request)?;
        let mut builder = self.client.request(request.method, url);
        if let Some(body) = request.body {
            builder = builder.json(&body);
        }
        let response = builder.send().map_err(|error| {
            let message = if error.is_timeout() {
                "The Jinxxy API request timed out after 30 seconds"
            } else {
                "The request failed to reach the Jinxxy API"
            };
            anyhow::anyhow!("{message}: {}", error.without_url())
        })?;
        read_response(response)
    }

    fn request_url(&self, request: &Request) -> Result<Url> {
        let mut url = self.base_url.clone();
        {
            let mut segments = url
                .path_segments_mut()
                .map_err(|()| anyhow::anyhow!("The API base URL does not support path parts."))?;
            segments.pop_if_empty();
            for segment in &request.segments {
                ensure!(
                    !segment.is_empty() && segment != "." && segment != "..",
                    "An ID cannot be empty, . or .."
                );
                segments.push(segment);
            }
        }
        url.set_query(request.query.as_deref());
        Ok(url)
    }
}

fn read_response(response: Response) -> Result<Value> {
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .bytes()
        .context("The tool failed to read the API response.")?;
    let data = if bytes.is_empty() {
        json!({ "success": status.is_success() })
    } else {
        match serde_json::from_slice::<Value>(&bytes) {
            Ok(data) => data,
            Err(_) if !status.is_success() => {
                json!({ "message": String::from_utf8_lossy(&bytes) })
            }
            Err(error) => return Err(error).context("Jinxxy returned invalid JSON."),
        }
    };
    if !status.is_success() {
        let header_text = |name| headers.get(name).and_then(|value| value.to_str().ok());
        let error = json!({
            "status": status.as_u16(),
            "request_id": header_text("x-request-id"),
            "retry_after": header_text("retry-after"),
            "rate_limit_reset": header_text("x-ratelimit-reset"),
            "error": data,
        });
        bail!("{}", serde_json::to_string_pretty(&error)?);
    }
    Ok(data)
}
