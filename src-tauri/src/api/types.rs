use serde::{Deserialize, Serialize};

// ============================================================================
// API Response Types (for deserializing Claude API responses)
// ============================================================================

/// Response from GET /api/organizations/{org_id}/usage
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UsageResponse {
    /// 5-hour rolling usage limit
    #[serde(rename = "fiveHour")]
    pub five_hour: LimitUsage,

    /// 7-day rolling usage limit (optional - not all plans have this)
    #[serde(rename = "sevenDay")]
    pub seven_day: Option<LimitUsage>,

    /// 7-day Opus-specific limit (optional)
    #[serde(rename = "sevenDayOpus")]
    pub seven_day_opus: Option<LimitUsage>,

    /// 7-day Sonnet-specific limit (optional)
    #[serde(rename = "sevenDaySonnet")]
    pub seven_day_sonnet: Option<LimitUsage>,
}

/// Individual limit usage data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LimitUsage {
    /// Utilization as a decimal (0.0 to 1.0+)
    pub utilization: f64,

    /// ISO 8601 timestamp when this limit resets (optional)
    #[serde(rename = "resetsAt")]
    pub resets_at: Option<String>,
}

/// Response from GET /api/organizations/{org_id}/extra_usage
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExtraUsageResponse {
    /// Currency code (e.g., "USD")
    #[serde(rename = "spendLimitCurrency")]
    pub spend_limit_currency: String,

    /// Spend limit in cents (optional - null if no limit set)
    #[serde(rename = "spendLimitAmountCents")]
    pub spend_limit_amount_cents: Option<i32>,

    /// Remaining balance in cents (optional)
    #[serde(rename = "balanceCents")]
    pub balance_cents: Option<i32>,
}

/// Response from GET /api/organizations
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OrganizationsResponse(pub Vec<Organization>);

/// Individual organization data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Organization {
    /// Numeric organization ID
    pub id: i64,

    /// UUID string
    pub uuid: String,

    /// Organization display name
    pub name: String,
}

// ============================================================================
// Internal Types (for UI and business logic)
// ============================================================================

/// Enum representing the different usage limit types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UsageLimitType {
    /// 5-hour rolling limit
    FiveHour,
    /// 7-day rolling limit
    SevenDay,
    /// Extra usage (pay-as-you-go)
    ExtraUsage,
    /// 7-day Opus-specific limit
    Opus,
    /// 7-day Sonnet-specific limit
    Sonnet,
}

impl UsageLimitType {
    /// Human-readable display name
    pub fn display_name(&self) -> &'static str {
        match self {
            UsageLimitType::FiveHour => "5-Hour",
            UsageLimitType::SevenDay => "7-Day",
            UsageLimitType::ExtraUsage => "Extra Usage",
            UsageLimitType::Opus => "Opus",
            UsageLimitType::Sonnet => "Sonnet",
        }
    }
}

/// Processed usage data ready for UI display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummary {
    /// Type of limit
    pub limit_type: UsageLimitType,

    /// Usage percentage (0-100, can exceed 100 if over limit)
    pub percentage: u8,

    /// Human-readable reset time (e.g., "2h 30m", "Tomorrow 3:00 PM")
    pub reset_time: Option<String>,

    /// Whether this limit is currently active/applicable
    pub is_active: bool,
}

/// Extra usage summary for pay-as-you-go
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtraUsageSummary {
    /// Currency code
    pub currency: String,

    /// Remaining balance formatted (e.g., "$12.50")
    pub balance_formatted: Option<String>,

    /// Spend limit formatted (e.g., "$50.00")
    pub limit_formatted: Option<String>,

    /// Usage percentage of spend limit (0-100)
    pub percentage: Option<u8>,
}

/// Complete usage state for the UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageState {
    /// Organization name
    pub organization_name: String,

    /// All usage limits
    pub limits: Vec<UsageSummary>,

    /// Extra usage info (if applicable)
    pub extra_usage: Option<ExtraUsageSummary>,

    /// The most urgent limit (highest percentage)
    pub most_urgent: Option<UsageSummary>,

    /// Last successful refresh timestamp (ISO 8601)
    pub last_updated: String,
}

// ============================================================================
// Error Types
// ============================================================================

/// API-related errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApiError {
    /// Invalid or expired session key
    Unauthorized,

    /// Rate limited by Claude API
    RateLimited {
        /// Seconds until rate limit resets
        retry_after: Option<u64>,
    },

    /// Network error
    NetworkError(String),

    /// Failed to parse API response
    ParseError(String),

    /// Organization not found
    OrganizationNotFound,

    /// Unknown error
    Unknown(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Unauthorized => write!(f, "Invalid or expired session key"),
            ApiError::RateLimited { retry_after } => {
                if let Some(seconds) = retry_after {
                    write!(f, "Rate limited. Retry after {} seconds", seconds)
                } else {
                    write!(f, "Rate limited")
                }
            }
            ApiError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            ApiError::ParseError(msg) => write!(f, "Failed to parse response: {}", msg),
            ApiError::OrganizationNotFound => write!(f, "Organization not found"),
            ApiError::Unknown(msg) => write!(f, "Unknown error: {}", msg),
        }
    }
}

impl std::error::Error for ApiError {}
