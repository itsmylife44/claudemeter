use reqwest::{header, Client, StatusCode};
use std::time::Duration;
use tokio::time::sleep;

use super::types::{ApiError, ExtraUsageResponse, Organization, OrganizationsResponse, UsageResponse};

const BASE_URL: &str = "https://claude.ai/api";
const MAX_RETRIES: u32 = 5;
const INITIAL_BACKOFF_MS: u64 = 1000;
const MAX_BACKOFF_MS: u64 = 30000;

pub struct ClaudeApiClient {
    client: Client,
    session_key: String,
}

impl ClaudeApiClient {
    pub fn new(session_key: String) -> Result<Self, ApiError> {
        let mut headers = header::HeaderMap::new();

        let cookie_value = format!("sessionKey={}", session_key);
        headers.insert(
            header::COOKIE,
            header::HeaderValue::from_str(&cookie_value)
                .map_err(|e| ApiError::Unknown(format!("Invalid session key format: {}", e)))?,
        );

        headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static(
                "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36",
            ),
        );

        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json"),
        );

        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| ApiError::NetworkError(e.to_string()))?;

        Ok(Self {
            client,
            session_key,
        })
    }

    pub fn session_key(&self) -> &str {
        &self.session_key
    }

    pub async fn fetch_organizations(&self) -> Result<Vec<Organization>, ApiError> {
        let url = format!("{}/organizations", BASE_URL);
        let response: OrganizationsResponse = self.request_with_retry(&url).await?;
        Ok(response.0)
    }

    pub async fn fetch_first_organization_id(&self) -> Result<String, ApiError> {
        let orgs = self.fetch_organizations().await?;
        orgs.first()
            .map(|org| org.uuid.clone())
            .ok_or(ApiError::OrganizationNotFound)
    }

    pub async fn fetch_usage(&self, org_id: &str) -> Result<UsageResponse, ApiError> {
        let url = format!("{}/organizations/{}/usage", BASE_URL, org_id);
        self.request_with_retry(&url).await
    }

    pub async fn fetch_extra_usage(&self, org_id: &str) -> Result<ExtraUsageResponse, ApiError> {
        let url = format!("{}/organizations/{}/extra_usage", BASE_URL, org_id);
        self.request_with_retry(&url).await
    }

    async fn request_with_retry<T>(&self, url: &str) -> Result<T, ApiError>
    where
        T: serde::de::DeserializeOwned,
    {
        let mut retries = 0;
        let mut backoff_ms = INITIAL_BACKOFF_MS;

        loop {
            match self.make_request(url).await {
                Ok(response) => return Ok(response),
                Err(ApiError::RateLimited { retry_after }) => {
                    if retries >= MAX_RETRIES {
                        return Err(ApiError::RateLimited { retry_after });
                    }

                    let wait_ms = retry_after
                        .map(|s| s * 1000)
                        .unwrap_or(backoff_ms);

                    sleep(Duration::from_millis(wait_ms)).await;

                    retries += 1;
                    backoff_ms = (backoff_ms * 2).min(MAX_BACKOFF_MS);
                }
                Err(ApiError::NetworkError(_)) if retries < MAX_RETRIES => {
                    sleep(Duration::from_millis(backoff_ms)).await;
                    retries += 1;
                    backoff_ms = (backoff_ms * 2).min(MAX_BACKOFF_MS);
                }
                Err(e) => return Err(e),
            }
        }
    }

    async fn make_request<T>(&self, url: &str) -> Result<T, ApiError>
    where
        T: serde::de::DeserializeOwned,
    {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| ApiError::NetworkError(e.to_string()))?;

        let status = response.status();

        match status {
            StatusCode::OK => {
                let body = response
                    .json::<T>()
                    .await
                    .map_err(|e| ApiError::ParseError(e.to_string()))?;
                Ok(body)
            }
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(ApiError::Unauthorized),
            StatusCode::TOO_MANY_REQUESTS => {
                let retry_after = response
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.parse::<u64>().ok());
                Err(ApiError::RateLimited { retry_after })
            }
            StatusCode::NOT_FOUND => Err(ApiError::OrganizationNotFound),
            _ => {
                let body = response.text().await.unwrap_or_default();
                Err(ApiError::Unknown(format!(
                    "HTTP {}: {}",
                    status.as_u16(),
                    body
                )))
            }
        }
    }
}

pub fn calculate_backoff(retry_count: u32) -> Duration {
    let backoff_ms = INITIAL_BACKOFF_MS * 2u64.pow(retry_count);
    Duration::from_millis(backoff_ms.min(MAX_BACKOFF_MS))
}
