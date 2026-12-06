//! Typed error definitions for all wiwitool-engine operations.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("invalid dimensions: {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },

    #[error("invalid crop rectangle")]
    InvalidCrop,

    #[error("invalid ratio: {width}x{height}")]
    InvalidRatio { width: u32, height: u32 },

    #[error("invalid comparator output: {0} (expected 1..=15)")]
    InvalidComparatorOutput(u8),

    #[error("invalid namespace: {0}")]
    InvalidNamespace(String),

    #[error("invalid identifier: {0}")]
    InvalidIdentifier(String),

    #[error("failed to decode image: {0}")]
    ImageDecode(String),

    #[error("failed to encode image: {0}")]
    ImageEncode(String),

    #[error("failed to decode audio: {0}")]
    AudioDecode(String),

    #[error("failed to encode audio: {0}")]
    AudioEncode(String),

    #[error("archive error: {0}")]
    Archive(String),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("unsupported save format version: {0}")]
    UnsupportedSaveVersion(u32),

    #[error("missing blob in archive: {0}")]
    MissingBlob(String),

    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}
