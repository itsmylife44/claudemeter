use super::client::*;
use std::time::Duration;

#[test]
fn test_client_construction_valid_key() {
    let client = ClaudeApiClient::new("sk-ant-sid01-valid-key".to_string());
    assert!(client.is_ok());
}

#[test]
fn test_client_stores_session_key() {
    let key = "sk-ant-sid01-test-key".to_string();
    let client = ClaudeApiClient::new(key.clone()).unwrap();
    assert_eq!(client.session_key(), key);
}

#[test]
fn test_calculate_backoff_initial() {
    let backoff = calculate_backoff(0);
    assert_eq!(backoff, Duration::from_millis(1000));
}

#[test]
fn test_calculate_backoff_exponential() {
    assert_eq!(calculate_backoff(0), Duration::from_millis(1000));
    assert_eq!(calculate_backoff(1), Duration::from_millis(2000));
    assert_eq!(calculate_backoff(2), Duration::from_millis(4000));
    assert_eq!(calculate_backoff(3), Duration::from_millis(8000));
    assert_eq!(calculate_backoff(4), Duration::from_millis(16000));
}

#[test]
fn test_calculate_backoff_max_cap() {
    let backoff = calculate_backoff(10);
    assert_eq!(backoff, Duration::from_millis(30000));
}

#[test]
fn test_calculate_backoff_at_boundary() {
    let backoff = calculate_backoff(5);
    assert_eq!(backoff, Duration::from_millis(30000));
}
