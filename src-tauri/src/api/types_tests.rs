use super::*;
use serde_json::json;

#[test]
fn test_deserialize_usage_response_full() {
    let json = json!({
        "five_hour": {
            "utilization": 45.0,
            "resets_at": "2025-01-24T20:00:00Z"
        },
        "seven_day": {
            "utilization": 72.0,
            "resets_at": "2025-01-28T00:00:00Z"
        },
        "seven_day_opus": {
            "utilization": 30.0,
            "resets_at": "2025-01-28T00:00:00Z"
        },
        "seven_day_sonnet": {
            "utilization": 85.0,
            "resets_at": "2025-01-28T00:00:00Z"
        }
    });

    let response: UsageResponse = serde_json::from_value(json).unwrap();

    let five_hour = response.five_hour.unwrap();
    assert!((five_hour.utilization - 45.0).abs() < f64::EPSILON);
    assert_eq!(
        five_hour.resets_at,
        Some("2025-01-24T20:00:00Z".to_string())
    );

    let seven_day = response.seven_day.unwrap();
    assert!((seven_day.utilization - 72.0).abs() < f64::EPSILON);

    let opus = response.seven_day_opus.unwrap();
    assert!((opus.utilization - 30.0).abs() < f64::EPSILON);

    let sonnet = response.seven_day_sonnet.unwrap();
    assert!((sonnet.utilization - 85.0).abs() < f64::EPSILON);
}

#[test]
fn test_deserialize_usage_response_minimal() {
    let json = json!({
        "five_hour": {
            "utilization": 10.0,
            "resets_at": null
        }
    });

    let response: UsageResponse = serde_json::from_value(json).unwrap();

    let five_hour = response.five_hour.unwrap();
    assert!((five_hour.utilization - 10.0).abs() < f64::EPSILON);
    assert!(five_hour.resets_at.is_none());
    assert!(response.seven_day.is_none());
    assert!(response.seven_day_opus.is_none());
    assert!(response.seven_day_sonnet.is_none());
}

#[test]
fn test_deserialize_usage_response_over_limit() {
    let json = json!({
        "five_hour": {
            "utilization": 125.0,
            "resets_at": "2025-01-24T20:00:00Z"
        }
    });

    let response: UsageResponse = serde_json::from_value(json).unwrap();
    let five_hour = response.five_hour.unwrap();
    assert!((five_hour.utilization - 125.0).abs() < f64::EPSILON);
}

#[test]
fn test_deserialize_extra_usage_response_full() {
    let json = json!({
        "spendLimitCurrency": "USD",
        "spendLimitAmountCents": 5000,
        "balanceCents": 1250
    });

    let response: ExtraUsageResponse = serde_json::from_value(json).unwrap();

    assert_eq!(response.spend_limit_currency, "USD");
    assert_eq!(response.spend_limit_amount_cents, Some(5000));
    assert_eq!(response.balance_cents, Some(1250));
}

#[test]
fn test_deserialize_extra_usage_response_no_limit() {
    let json = json!({
        "spendLimitCurrency": "USD",
        "spendLimitAmountCents": null,
        "balanceCents": null
    });

    let response: ExtraUsageResponse = serde_json::from_value(json).unwrap();

    assert_eq!(response.spend_limit_currency, "USD");
    assert!(response.spend_limit_amount_cents.is_none());
    assert!(response.balance_cents.is_none());
}

#[test]
fn test_deserialize_organizations_response() {
    let json = json!([
        {
            "id": 12345,
            "uuid": "550e8400-e29b-41d4-a716-446655440000",
            "name": "Personal"
        },
        {
            "id": 67890,
            "uuid": "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
            "name": "Work Team"
        }
    ]);

    let response: OrganizationsResponse = serde_json::from_value(json).unwrap();

    assert_eq!(response.0.len(), 2);
    assert_eq!(response.0[0].id, 12345);
    assert_eq!(response.0[0].uuid, "550e8400-e29b-41d4-a716-446655440000");
    assert_eq!(response.0[0].name, "Personal");
    assert_eq!(response.0[1].name, "Work Team");
}

#[test]
fn test_usage_limit_type_display_names() {
    assert_eq!(UsageLimitType::FiveHour.display_name(), "5-Hour");
    assert_eq!(UsageLimitType::SevenDay.display_name(), "7-Day");
    assert_eq!(UsageLimitType::ExtraUsage.display_name(), "Extra Usage");
    assert_eq!(UsageLimitType::Opus.display_name(), "Opus");
    assert_eq!(UsageLimitType::Sonnet.display_name(), "Sonnet");
}

#[test]
fn test_usage_summary_serialization() {
    let summary = UsageSummary {
        limit_type: UsageLimitType::FiveHour,
        percentage: 75,
        reset_time: Some("2h 30m".to_string()),
        is_active: true,
    };

    let json = serde_json::to_value(&summary).unwrap();

    assert_eq!(json["limit_type"], "FiveHour");
    assert_eq!(json["percentage"], 75);
    assert_eq!(json["reset_time"], "2h 30m");
    assert_eq!(json["is_active"], true);
}

#[test]
fn test_usage_state_serialization() {
    let state = UsageState {
        organization_name: "Personal".to_string(),
        limits: vec![UsageSummary {
            limit_type: UsageLimitType::FiveHour,
            percentage: 50,
            reset_time: None,
            is_active: true,
        }],
        extra_usage: None,
        most_urgent: None,
        last_updated: "2025-01-24T18:00:00Z".to_string(),
    };

    let json = serde_json::to_value(&state).unwrap();

    assert_eq!(json["organization_name"], "Personal");
    assert_eq!(json["limits"].as_array().unwrap().len(), 1);
    assert!(json["extra_usage"].is_null());
}

#[test]
fn test_api_error_display() {
    assert_eq!(
        ApiError::Unauthorized.to_string(),
        "Invalid or expired session key"
    );

    assert_eq!(
        ApiError::RateLimited {
            retry_after: Some(30)
        }
        .to_string(),
        "Rate limited. Retry after 30 seconds"
    );

    assert_eq!(
        ApiError::RateLimited { retry_after: None }.to_string(),
        "Rate limited"
    );

    assert_eq!(
        ApiError::NetworkError("connection refused".to_string()).to_string(),
        "Network error: connection refused"
    );

    assert_eq!(
        ApiError::ParseError("invalid json".to_string()).to_string(),
        "Failed to parse response: invalid json"
    );

    assert_eq!(
        ApiError::OrganizationNotFound.to_string(),
        "Organization not found"
    );
}

#[test]
fn test_api_error_serialization() {
    let error = ApiError::RateLimited {
        retry_after: Some(60),
    };
    let json = serde_json::to_value(&error).unwrap();

    assert!(json["RateLimited"]["retry_after"].as_u64().is_some());
}
