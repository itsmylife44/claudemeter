use serde::Deserialize;
use thiserror::Error;
use validator::{Validate, ValidationError};

#[derive(Error, Debug)]
pub enum ValidationErr {
    #[error("Validation failed: {0}")]
    Invalid(String),
}

impl serde::Serialize for ValidationErr {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// Validates that a session key has the correct format
fn validate_session_key_format(key: &str) -> Result<(), ValidationError> {
    if !key.starts_with("sk-ant-sid") {
        return Err(ValidationError::new("invalid_session_key_format"));
    }
    if key.len() < 20 || key.len() > 500 {
        return Err(ValidationError::new("invalid_session_key_length"));
    }
    // Check for suspicious characters that could indicate injection
    if key.contains(['<', '>', '"', '\'', ';', '&', '|', '\n', '\r']) {
        return Err(ValidationError::new("invalid_characters"));
    }
    Ok(())
}

#[derive(Debug, Deserialize, Validate)]
pub struct SessionKeyInput {
    #[validate(custom(function = "validate_session_key_format"))]
    pub key: String,
}

impl SessionKeyInput {
    pub fn new(key: String) -> Result<Self, ValidationErr> {
        let input = Self { key };
        input
            .validate()
            .map_err(|e| ValidationErr::Invalid(e.to_string()))?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_session_key() {
        let result = SessionKeyInput::new("sk-ant-sid01-valid-key-here-1234567890".to_string());
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_session_key_prefix() {
        let result = SessionKeyInput::new("invalid-key".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_session_key_too_short() {
        let result = SessionKeyInput::new("sk-ant-sid".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_session_key_with_injection() {
        let result = SessionKeyInput::new("sk-ant-sid01-key<script>".to_string());
        assert!(result.is_err());
    }

    #[test]
    fn test_session_key_with_newline() {
        let result = SessionKeyInput::new("sk-ant-sid01-key\ninjection".to_string());
        assert!(result.is_err());
    }
}
