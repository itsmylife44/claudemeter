use super::*;
use std::time::Duration;

#[test]
fn test_calculate_percentage_zero() {
    assert_eq!(calculate_percentage(0.0), 0);
}

#[test]
fn test_calculate_percentage_half() {
    assert_eq!(calculate_percentage(50.0), 50);
}

#[test]
fn test_calculate_percentage_full() {
    assert_eq!(calculate_percentage(100.0), 100);
}

#[test]
fn test_calculate_percentage_over_limit() {
    assert_eq!(calculate_percentage(125.0), 100);
}

#[test]
fn test_calculate_percentage_caps_at_100() {
    assert_eq!(calculate_percentage(150.0), 100);
}

#[test]
fn test_calculate_percentage_rounds() {
    assert_eq!(calculate_percentage(45.6), 46);
    assert_eq!(calculate_percentage(45.5), 46);
    assert_eq!(calculate_percentage(45.4), 45);
}

#[test]
fn test_determine_color_green_low() {
    assert_eq!(determine_color(0), IconColor::Green);
    assert_eq!(determine_color(50), IconColor::Green);
    assert_eq!(determine_color(69), IconColor::Green);
}

#[test]
fn test_determine_color_orange_medium() {
    assert_eq!(determine_color(70), IconColor::Orange);
    assert_eq!(determine_color(80), IconColor::Orange);
    assert_eq!(determine_color(89), IconColor::Orange);
}

#[test]
fn test_determine_color_red_high() {
    assert_eq!(determine_color(90), IconColor::Red);
    assert_eq!(determine_color(100), IconColor::Red);
    assert_eq!(determine_color(150), IconColor::Red);
}

#[test]
fn test_calculate_reset_time_minutes() {
    let now = Utc::now();
    let future = now + chrono::Duration::minutes(30);
    let timestamp = future.to_rfc3339();

    let result = calculate_reset_time(&timestamp).unwrap();
    assert!(result.contains("m"));
    assert!(!result.contains("h"));
}

#[test]
fn test_calculate_reset_time_hours_and_minutes() {
    let now = Utc::now();
    let future = now + chrono::Duration::hours(2) + chrono::Duration::minutes(30);
    let timestamp = future.to_rfc3339();

    let result = calculate_reset_time(&timestamp).unwrap();
    assert!(result.contains("h"));
    assert!(result.contains("m"));
}

#[test]
fn test_calculate_reset_time_hours_only() {
    let now = Utc::now();
    let future = now + chrono::Duration::hours(3) + chrono::Duration::seconds(30);
    let timestamp = future.to_rfc3339();

    let result = calculate_reset_time(&timestamp).unwrap();
    assert!(result.contains("h"));
}

#[test]
fn test_calculate_reset_time_past() {
    let now = Utc::now();
    let past = now - chrono::Duration::hours(1);
    let timestamp = past.to_rfc3339();

    let result = calculate_reset_time(&timestamp).unwrap();
    assert_eq!(result, "Now");
}

#[test]
fn test_calculate_reset_time_invalid() {
    let result = calculate_reset_time("not-a-timestamp");
    assert!(result.is_none());
}

#[test]
fn test_get_most_urgent_limit_single() {
    let limits = vec![UsageSummary {
        limit_type: UsageLimitType::FiveHour,
        percentage: 50,
        reset_time: None,
        is_active: true,
    }];

    let result = get_most_urgent_limit(&limits).unwrap();
    assert_eq!(result.percentage, 50);
}

#[test]
fn test_get_most_urgent_limit_multiple() {
    let limits = vec![
        UsageSummary {
            limit_type: UsageLimitType::FiveHour,
            percentage: 50,
            reset_time: None,
            is_active: true,
        },
        UsageSummary {
            limit_type: UsageLimitType::SevenDay,
            percentage: 80,
            reset_time: None,
            is_active: true,
        },
        UsageSummary {
            limit_type: UsageLimitType::Opus,
            percentage: 30,
            reset_time: None,
            is_active: true,
        },
    ];

    let result = get_most_urgent_limit(&limits).unwrap();
    assert_eq!(result.percentage, 80);
    assert_eq!(result.limit_type, UsageLimitType::SevenDay);
}

#[test]
fn test_get_most_urgent_limit_ignores_inactive() {
    let limits = vec![
        UsageSummary {
            limit_type: UsageLimitType::FiveHour,
            percentage: 50,
            reset_time: None,
            is_active: true,
        },
        UsageSummary {
            limit_type: UsageLimitType::SevenDay,
            percentage: 90,
            reset_time: None,
            is_active: false,
        },
    ];

    let result = get_most_urgent_limit(&limits).unwrap();
    assert_eq!(result.percentage, 50);
}

#[test]
fn test_get_most_urgent_limit_empty() {
    let limits: Vec<UsageSummary> = vec![];
    let result = get_most_urgent_limit(&limits);
    assert!(result.is_none());
}

#[test]
fn test_calculate_refresh_interval_high_usage() {
    assert_eq!(calculate_refresh_interval(80), Duration::from_secs(60));
    assert_eq!(calculate_refresh_interval(90), Duration::from_secs(60));
    assert_eq!(calculate_refresh_interval(100), Duration::from_secs(60));
}

#[test]
fn test_calculate_refresh_interval_medium_usage() {
    assert_eq!(calculate_refresh_interval(50), Duration::from_secs(300));
    assert_eq!(calculate_refresh_interval(60), Duration::from_secs(300));
    assert_eq!(calculate_refresh_interval(79), Duration::from_secs(300));
}

#[test]
fn test_calculate_refresh_interval_low_usage() {
    assert_eq!(calculate_refresh_interval(0), Duration::from_secs(600));
    assert_eq!(calculate_refresh_interval(30), Duration::from_secs(600));
    assert_eq!(calculate_refresh_interval(49), Duration::from_secs(600));
}

#[test]
fn test_process_usage_response_minimal() {
    let response = UsageResponse {
        five_hour: Some(LimitUsage {
            utilization: 45.0,
            resets_at: None,
        }),
        seven_day: None,
        seven_day_opus: None,
        seven_day_sonnet: None,
        seven_day_cowork: None,
    };

    let state = process_usage_response(&response, None, "Test Org".to_string());

    assert_eq!(state.organization_name, "Test Org");
    assert_eq!(state.limits.len(), 1);
    assert_eq!(state.limits[0].percentage, 45);
    assert_eq!(state.limits[0].limit_type, UsageLimitType::FiveHour);
    assert!(state.extra_usage.is_none());
}

#[test]
fn test_process_usage_response_full() {
    let response = UsageResponse {
        five_hour: Some(LimitUsage {
            utilization: 30.0,
            resets_at: None,
        }),
        seven_day: Some(LimitUsage {
            utilization: 50.0,
            resets_at: None,
        }),
        seven_day_opus: Some(LimitUsage {
            utilization: 20.0,
            resets_at: None,
        }),
        seven_day_sonnet: Some(LimitUsage {
            utilization: 80.0,
            resets_at: None,
        }),
        seven_day_cowork: None,
    };

    let state = process_usage_response(&response, None, "Test Org".to_string());

    assert_eq!(state.limits.len(), 4);

    let most_urgent = state.most_urgent.as_ref().unwrap();
    assert_eq!(most_urgent.percentage, 80);
    assert_eq!(most_urgent.limit_type, UsageLimitType::Sonnet);
}

#[test]
fn test_process_extra_usage() {
    let response = UsageResponse {
        five_hour: Some(LimitUsage {
            utilization: 50.0,
            resets_at: None,
        }),
        seven_day: None,
        seven_day_opus: None,
        seven_day_sonnet: None,
        seven_day_cowork: None,
    };

    let extra = ExtraUsageResponse {
        spend_limit_currency: "USD".to_string(),
        spend_limit_amount_cents: Some(5000),
        balance_cents: Some(2500),
    };

    let state = process_usage_response(&response, Some(&extra), "Test".to_string());

    let extra_summary = state.extra_usage.as_ref().unwrap();
    assert_eq!(extra_summary.currency, "USD");
    assert_eq!(extra_summary.balance_formatted, Some("$25.00".to_string()));
    assert_eq!(extra_summary.limit_formatted, Some("$50.00".to_string()));
    assert_eq!(extra_summary.percentage, Some(50));
}

#[test]
fn test_format_currency_usd() {
    assert_eq!(format_currency(1250, "USD"), "$12.50");
    assert_eq!(format_currency(100, "USD"), "$1.00");
    assert_eq!(format_currency(5000, "USD"), "$50.00");
}

#[test]
fn test_format_currency_eur() {
    assert_eq!(format_currency(1250, "EUR"), "12.50€");
}

#[test]
fn test_format_currency_gbp() {
    assert_eq!(format_currency(1250, "GBP"), "£12.50");
}

#[test]
fn test_format_currency_other() {
    assert_eq!(format_currency(1250, "JPY"), "12.50 JPY");
}
