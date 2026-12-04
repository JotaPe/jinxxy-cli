use anyhow::{Context, Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use std::time::Duration;
use ureq::{
    Agent, Body, SendBody,
    http::{self, Method, Response, header::HeaderValue},
    tls::{RootCerts, TlsConfig, TlsProvider},
};
use url::Url;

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

/// Check that a key can be sent as an HTTP header without contacting the API.
pub fn validate_key(key: &str) -> Result<()> {
    key_header(key).map(|_| ())
}

fn key_header(key: &str) -> Result<HeaderValue> {
    ensure!(!key.trim().is_empty(), "The API key is empty.");
    let mut header =
        HeaderValue::from_str(key).context("The API key contains invalid characters.")?;
    header.set_sensitive(true);
    Ok(header)
}

/// A blocking client that sends requests with a Jinxxy API key.
pub struct Api {
    client: Agent,
    api_key: HeaderValue,
    base_url: Url,
}

impl Api {
    pub fn new(api_key: &str) -> Result<Self> {
        Self::with_base_url(api_key, BASE_URL)
    }

    /// Use a custom API base URL, including its version path. Only use a server you trust with your key.
    pub fn with_base_url(api_key: &str, base_url: &str) -> Result<Self> {
        let api_key_header = key_header(api_key)?;
        let client = Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(30)))
            .max_redirects(0)
            .http_status_as_error(false)
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .build()
            .new_agent();
        Ok(Self {
            client,
            api_key: api_key_header,
            base_url: Url::parse(base_url)?,
        })
    }

    /// Send one request and return its JSON response. An empty success response becomes `{"success":true}`.
    pub fn execute(&self, request: Request) -> Result<Value> {
        let url = self.request_url(&request)?;
        let mut builder = http::Request::builder()
            .method(request.method)
            .uri(url.as_str())
            .header("x-api-key", self.api_key.clone())
            .header("accept", "application/json");
        let body = if let Some(body) = request.body {
            builder = builder.header("content-type", "application/json");
            SendBody::from_json(&body)?
        } else {
            SendBody::none()
        };
        let response = self.client.run(builder.body(body)?).map_err(|error| {
            let message = if matches!(error, ureq::Error::Timeout(_)) {
                "The Jinxxy API request timed out after 30 seconds"
            } else {
                "The request failed to reach the Jinxxy API"
            };
            anyhow::anyhow!("{message}: {error}")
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

fn read_response(response: Response<Body>) -> Result<Value> {
    let (parts, mut body) = response.into_parts();
    let status = parts.status;
    let headers = parts.headers;
    let bytes = body
        .with_config()
        .read_to_vec()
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
