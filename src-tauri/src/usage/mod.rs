use std::time::Duration;

use chrono::{DateTime, Local, Utc};

use crate::api::{
    ExtraUsageResponse, ExtraUsageSummary, LimitUsage, UsageLimitType, UsageResponse, UsageState,
    UsageSummary,
};
use crate::icon::IconColor;

const GREEN_THRESHOLD: u8 = 70;
const ORANGE_THRESHOLD: u8 = 90;

const REFRESH_HIGH_USAGE_SECS: u64 = 60;
const REFRESH_MEDIUM_USAGE_SECS: u64 = 300;
const REFRESH_LOW_USAGE_SECS: u64 = 600;

const HIGH_USAGE_THRESHOLD: u8 = 80;
const MEDIUM_USAGE_THRESHOLD: u8 = 50;

pub fn calculate_percentage(utilization: f64) -> u8 {
    let percentage = utilization.round() as i32;
    percentage.clamp(0, 100) as u8
}

pub fn determine_color(percentage: u8) -> IconColor {
    if percentage < GREEN_THRESHOLD {
        IconColor::Green
    } else if percentage < ORANGE_THRESHOLD {
        IconColor::Orange
    } else {
        IconColor::Red
    }
}

pub fn calculate_reset_time(reset_timestamp: &str) -> Option<String> {
    let reset_time = DateTime::parse_from_rfc3339(reset_timestamp).ok()?;
    let now = Utc::now();

    if reset_time <= now {
        return Some("Now".to_string());
    }

    let duration = reset_time.signed_duration_since(now);
    let total_minutes = duration.num_minutes();

    if total_minutes < 60 {
        Some(format!("{}m", total_minutes.max(1)))
    } else if total_minutes < 24 * 60 {
        let hours = total_minutes / 60;
        let minutes = total_minutes % 60;
        if minutes > 0 {
            Some(format!("{}h {}m", hours, minutes))
        } else {
            Some(format!("{}h", hours))
        }
    } else {
        let local_time: DateTime<Local> = reset_time.into();
        Some(local_time.format("%a %l:%M %p").to_string())
    }
}

pub fn get_most_urgent_limit(limits: &[UsageSummary]) -> Option<&UsageSummary> {
    limits
        .iter()
        .filter(|l| l.is_active)
        .max_by_key(|l| l.percentage)
}

pub fn calculate_refresh_interval(max_percentage: u8) -> Duration {
    if max_percentage >= HIGH_USAGE_THRESHOLD {
        Duration::from_secs(REFRESH_HIGH_USAGE_SECS)
    } else if max_percentage >= MEDIUM_USAGE_THRESHOLD {
        Duration::from_secs(REFRESH_MEDIUM_USAGE_SECS)
    } else {
        Duration::from_secs(REFRESH_LOW_USAGE_SECS)
    }
}

pub fn process_usage_response(
    response: &UsageResponse,
    extra_response: Option<&ExtraUsageResponse>,
    organization_name: String,
) -> UsageState {
    let mut limits = Vec::new();

    if let Some(ref five_hour) = response.five_hour {
        limits.push(create_usage_summary(UsageLimitType::FiveHour, five_hour));
    }

    if let Some(ref seven_day) = response.seven_day {
        limits.push(create_usage_summary(UsageLimitType::SevenDay, seven_day));
    }

    if let Some(ref opus) = response.seven_day_opus {
        limits.push(create_usage_summary(UsageLimitType::Opus, opus));
    }

    if let Some(ref sonnet) = response.seven_day_sonnet {
        limits.push(create_usage_summary(UsageLimitType::Sonnet, sonnet));
    }

    let extra_usage = extra_response.map(process_extra_usage);

    if let Some(ref extra) = extra_usage {
        if extra.percentage.is_some() {
            limits.push(UsageSummary {
                limit_type: UsageLimitType::ExtraUsage,
                percentage: extra.percentage.unwrap_or(0),
                reset_time: None,
                is_active: true,
            });
        }
    }

    let most_urgent = get_most_urgent_limit(&limits).cloned();

    UsageState {
        organization_name,
        limits,
        extra_usage,
        most_urgent,
        last_updated: Utc::now().to_rfc3339(),
    }
}

fn create_usage_summary(limit_type: UsageLimitType, usage: &LimitUsage) -> UsageSummary {
    let percentage = calculate_percentage(usage.utilization);
    let reset_time = usage
        .resets_at
        .as_ref()
        .and_then(|ts| calculate_reset_time(ts));

    UsageSummary {
        limit_type,
        percentage,
        reset_time,
        is_active: true,
    }
}

fn process_extra_usage(response: &ExtraUsageResponse) -> ExtraUsageSummary {
    let balance_formatted = response
        .balance_cents
        .map(|cents| format_currency(cents, &response.spend_limit_currency));

    let limit_formatted = response
        .spend_limit_amount_cents
        .map(|cents| format_currency(cents, &response.spend_limit_currency));

    let percentage = match (response.balance_cents, response.spend_limit_amount_cents) {
        (Some(balance), Some(limit)) if limit > 0 => {
            let used = limit - balance;
            Some(((used as f64 / limit as f64) * 100.0).round() as u8)
        }
        _ => None,
    };

    ExtraUsageSummary {
        currency: response.spend_limit_currency.clone(),
        balance_formatted,
        limit_formatted,
        percentage,
    }
}

fn format_currency(cents: i32, currency: &str) -> String {
    let dollars = cents as f64 / 100.0;
    match currency {
        "USD" => format!("${:.2}", dollars),
        "EUR" => format!("{:.2}€", dollars),
        "GBP" => format!("£{:.2}", dollars),
        _ => format!("{:.2} {}", dollars, currency),
    }
}

#[cfg(test)]
mod tests;
