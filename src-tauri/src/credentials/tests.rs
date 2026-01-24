use super::*;

#[test]
fn test_service_and_account_names_have_no_dots() {
    assert!(!SERVICE_NAME.contains('.'));
    assert!(!ACCOUNT_NAME.contains('.'));
}

#[test]
fn test_credential_error_display() {
    let err = CredentialError::NotFound;
    assert_eq!(format!("{}", err), "Credential not found");
}

#[test]
#[ignore = "Requires macOS Keychain access - run manually with: cargo test credentials -- --ignored"]
fn test_store_and_retrieve_session_key() {
    let test_key = "sk-ant-sid-test-key-12345";

    delete_session_key().ok();

    store_session_key(test_key).expect("Failed to store key");

    let retrieved = get_session_key().expect("Failed to get key");
    assert_eq!(retrieved, Some(test_key.to_string()));

    delete_session_key().expect("Failed to delete key");
}

#[test]
#[ignore = "Requires macOS Keychain access - run manually with: cargo test credentials -- --ignored"]
fn test_delete_session_key() {
    let test_key = "sk-ant-sid-delete-test";

    store_session_key(test_key).expect("Failed to store key");
    delete_session_key().expect("Failed to delete key");

    let retrieved = get_session_key().expect("Failed to get key");
    assert_eq!(retrieved, None);
}

#[test]
#[ignore = "Requires macOS Keychain access - run manually with: cargo test credentials -- --ignored"]
fn test_get_nonexistent_key_returns_none() {
    delete_session_key().ok();

    let retrieved = get_session_key().expect("Failed to get key");
    assert_eq!(retrieved, None);
}

#[test]
#[ignore = "Requires macOS Keychain access - run manually with: cargo test credentials -- --ignored"]
fn test_overwrite_existing_key() {
    let key1 = "sk-ant-sid-first-key";
    let key2 = "sk-ant-sid-second-key";

    delete_session_key().ok();

    store_session_key(key1).expect("Failed to store first key");
    store_session_key(key2).expect("Failed to store second key");

    let retrieved = get_session_key().expect("Failed to get key");
    assert_eq!(retrieved, Some(key2.to_string()));

    delete_session_key().expect("Failed to delete key");
}

#[test]
#[ignore = "Requires macOS Keychain access - run manually with: cargo test credentials -- --ignored"]
fn test_delete_nonexistent_key_succeeds() {
    delete_session_key().ok();

    let result = delete_session_key();
    assert!(result.is_ok());
}
