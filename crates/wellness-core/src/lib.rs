//! Wellness-only domain types and enforcement helpers.
//!
//! This crate deliberately exposes read-only source data contracts. It does not
//! contain command, diagnostic, prediction, or condition-management APIs.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// The canonical public product name.
pub const PRODUCT_NAME: &str = "Wildfire Wellness";

/// The canonical product category.
pub const PRODUCT_LABEL: &str = "General Wellness Software Package";

/// The complete public release label.
pub const PRODUCT_RELEASE_LABEL: &str = "Wildfire Wellness - General Wellness Software Package";

/// The public no-claim statement displayed by every release.
pub const NO_CLAIM_STATEMENT: &str = "Wildfire Wellness is open-source general-wellness software, provided as-is. It is not intended to diagnose, treat, cure, mitigate, prevent, or manage any disease or condition. No representation is made that it provides a health benefit, therapeutic advantage, or outcome.";

/// A user-owned local profile identifier.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProfileId(pub Uuid);

impl Default for ProfileId {
    fn default() -> Self {
        Self(Uuid::nil())
    }
}

/// A descriptive, read-only data point imported from a compatible source.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WellnessReading {
    /// Identifier allocated by the package when persisted.
    pub id: Uuid,
    /// Local profile that authorized the imported record.
    pub profile_id: ProfileId,
    /// Human-readable source name supplied by the adapter.
    pub source: String,
    /// Timestamp supplied by the source in UTC.
    pub timestamp: DateTime<Utc>,
    /// Numeric reading without any interpretation.
    pub value: f64,
    /// Unit supplied by the source.
    pub unit: String,
    /// User-controlled descriptive label.
    pub user_label: String,
    /// Time the package accepted the record.
    pub imported_at: DateTime<Utc>,
}

/// Input accepted by the one-way hardware-import endpoint.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WellnessReadingInput {
    /// Human-readable source name supplied by the adapter.
    pub source: String,
    /// Timestamp supplied by the source in UTC.
    pub timestamp: DateTime<Utc>,
    /// Numeric reading without any interpretation.
    pub value: f64,
    /// Unit supplied by the source.
    pub unit: String,
    /// User-controlled descriptive label.
    pub user_label: String,
}

/// An explicit read-only source declaration.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SourceManifest {
    /// Source package identity.
    pub source: String,
    /// Supported capabilities. Only `read_observations` is valid.
    pub capabilities: Vec<String>,
}

/// A voluntary journal entry.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct JournalEntryInput {
    /// User-owned text.
    pub entry: String,
}

/// A voluntary check-in with a neutral user-selected label.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CheckInInput {
    /// User-selected descriptive label.
    pub label: String,
    /// Optional user-owned note.
    pub note: String,
}

/// A user-selected routine or goal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GoalInput {
    /// User-owned title.
    pub title: String,
}

/// Rejection reasons for boundaries enforced by the package.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum BoundaryError {
    /// A source requested an unsupported capability.
    #[error("Only read_observations is supported by Wildfire Wellness.")]
    UnsupportedCapability,
    /// Required source input was empty or invalid.
    #[error("Source, unit, and label must be present and at most 120 characters.")]
    InvalidReading,
    /// Required user-owned text was empty or too large.
    #[error("Text must be present and within the supported size limit.")]
    InvalidText,
}

/// Checks that a source is strictly one-way and descriptive.
///
/// # Errors
///
/// Returns [`BoundaryError::UnsupportedCapability`] unless the declaration
/// contains exactly `read_observations`.
pub fn validate_source_manifest(manifest: &SourceManifest) -> Result<(), BoundaryError> {
    if manifest.source.trim().is_empty()
        || manifest.capabilities.len() != 1
        || manifest
            .capabilities
            .first()
            .is_none_or(|value| value != "read_observations")
    {
        return Err(BoundaryError::UnsupportedCapability);
    }

    Ok(())
}

/// Validates a descriptive source input before storage.
///
/// # Errors
///
/// Returns [`BoundaryError::InvalidReading`] when a required field is empty,
/// too long, or the numeric value is not finite.
pub fn validate_reading(input: &WellnessReadingInput) -> Result<(), BoundaryError> {
    let valid_text = |value: &str| !value.trim().is_empty() && value.chars().count() <= 120;

    if !input.value.is_finite()
        || !valid_text(&input.source)
        || !valid_text(&input.unit)
        || !valid_text(&input.user_label)
    {
        return Err(BoundaryError::InvalidReading);
    }

    Ok(())
}

/// Validates voluntary text inputs.
///
/// # Errors
///
/// Returns [`BoundaryError::InvalidText`] when text is empty or exceeds the
/// caller-provided maximum length.
pub fn validate_text(value: &str, maximum_length: usize) -> Result<(), BoundaryError> {
    if value.trim().is_empty() || value.chars().count() > maximum_length {
        return Err(BoundaryError::InvalidText);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_rejects_any_write_capability() {
        let manifest = SourceManifest {
            source: "Example source".to_owned(),
            capabilities: vec!["read_observations".to_owned(), "write_settings".to_owned()],
        };

        assert_eq!(
            validate_source_manifest(&manifest),
            Err(BoundaryError::UnsupportedCapability)
        );
    }

    #[test]
    fn manifest_accepts_only_the_read_contract() {
        let manifest = SourceManifest {
            source: "Example source".to_owned(),
            capabilities: vec!["read_observations".to_owned()],
        };

        assert_eq!(validate_source_manifest(&manifest), Ok(()));
    }
}
