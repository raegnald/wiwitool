//! Minecraft pack traits, identifier sanitization, and streaming ZIP writer.

use std::fmt;
use std::io::{Seek, Write};

use serde::Serialize;
use zip::CompressionMethod;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::error::EngineError;
use crate::log::LogSink;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MinecraftId {
    namespace: String,
    path: String,
}

impl MinecraftId {
    pub fn new(namespace: &str, path: &str) -> Result<Self, EngineError> {
        let ns = Self::sanitize_namespace(namespace)?;
        let clean_path = Self::sanitize_path(path)?;

        Ok(Self {
            namespace: ns,
            path: clean_path,
        })
    }

    pub fn item(namespace: &str, name: &str) -> Result<Self, EngineError> {
        let clean_name = Self::sanitize_path(name)?;
        Self::new(namespace, &format!("item/{clean_name}"))
    }

    pub fn sanitize_namespace(raw: &str) -> Result<String, EngineError> {
        let normalized: String = raw
            .trim()
            .chars()
            .map(|c| {
                if c == ' ' {
                    '_'
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();

        let valid = !normalized.is_empty()
            && normalized
                .chars()
                .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '.' | '-'));

        if !valid {
            return Err(EngineError::InvalidNamespace(raw.to_owned()));
        }

        Ok(normalized)
    }

    pub fn sanitize_path(raw: &str) -> Result<String, EngineError> {
        let normalized: String = raw
            .trim()
            .chars()
            .map(|c| {
                if c == ' ' {
                    '_'
                } else {
                    c.to_ascii_lowercase()
                }
            })
            .collect();

        let valid = !normalized.is_empty()
            && normalized.chars().all(
                |c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '.' | '-' | '/'),
            );

        if !valid {
            return Err(EngineError::InvalidIdentifier(raw.to_owned()));
        }

        Ok(normalized)
    }

    pub fn namespace(&self) -> &str {
        &self.namespace
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

impl fmt::Display for MinecraftId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.namespace, self.path)
    }
}

pub struct PackWriter<W: Write + Seek> {
    zip: ZipWriter<W>,
}

impl<W: Write + Seek> PackWriter<W> {
    pub fn new(writer: W) -> Self {
        Self {
            zip: ZipWriter::new(writer),
        }
    }

    pub fn write_bytes(
        &mut self,
        path: &str,
        data: &[u8],
    ) -> Result<(), EngineError> {
        self.write_with_method(path, data, CompressionMethod::Deflated)
    }

    pub fn write_stored(
        &mut self,
        path: &str,
        data: &[u8],
    ) -> Result<(), EngineError> {
        self.write_with_method(path, data, CompressionMethod::Stored)
    }

    pub fn write_json<T: Serialize>(
        &mut self,
        path: &str,
        value: &T,
    ) -> Result<(), EngineError> {
        let mut json = serde_json::to_string_pretty(value)
            .map_err(|err| EngineError::Serialization(err.to_string()))?;

        json.push('\n');
        self.write_bytes(path, json.as_bytes())
    }

    pub fn finish(self) -> Result<W, EngineError> {
        self.zip
            .finish()
            .map_err(|err| EngineError::Archive(err.to_string()))
    }

    fn write_with_method(
        &mut self,
        path: &str,
        data: &[u8],
        method: CompressionMethod,
    ) -> Result<(), EngineError> {
        let options = SimpleFileOptions::default().compression_method(method);

        self.zip
            .start_file(path, options)
            .map_err(|err| EngineError::Archive(err.to_string()))?;

        self.zip.write_all(data)?;
        Ok(())
    }
}

pub struct PackContext<'a, W: Write + Seek> {
    pub writer: &'a mut PackWriter<W>,
    pub log: &'a mut dyn LogSink,
}

pub trait Pack {
    fn name(&self) -> &'static str;

    fn is_enabled(&self) -> bool;

    fn write_data<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError>;

    fn write_resource<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError>;
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::io::{Cursor, Read};

    use serde_json::json;
    use zip::ZipArchive;

    use super::*;

    #[test]
    fn minecraft_id_normalizes_and_validates() {
        let id = MinecraftId::new("My Pack", "Painting 01").unwrap();

        assert_eq!(id.to_string(), "my_pack:painting_01");

        let item = MinecraftId::item("My Pack", "Disc 1").unwrap();

        assert_eq!(item.to_string(), "my_pack:item/disc_1");
        assert!(MinecraftId::sanitize_namespace("").is_err());
        assert!(MinecraftId::sanitize_namespace("bad/ns").is_err());
        assert!(MinecraftId::sanitize_namespace("bad!").is_err());
    }

    #[test]
    fn pack_writer_streams_json_and_stored_bytes() {
        let buf = Cursor::new(Vec::new());
        let mut writer = PackWriter::new(buf);

        writer
            .write_json("pack.mcmeta", &json!({ "pack": { "min_format": 88 } }))
            .unwrap();
        writer.write_stored("icon.png", &[1, 2, 3, 4]).unwrap();

        let cursor = writer.finish().unwrap();
        let mut archive = ZipArchive::new(cursor).unwrap();

        assert_eq!(archive.len(), 2);

        let mut meta = String::new();
        archive
            .by_name("pack.mcmeta")
            .unwrap()
            .read_to_string(&mut meta)
            .unwrap();

        assert!(meta.contains("\"min_format\": 88"));

        let mut icon = Vec::new();
        archive
            .by_name("icon.png")
            .unwrap()
            .read_to_end(&mut icon)
            .unwrap();

        assert_eq!(icon, vec![1, 2, 3, 4]);
    }
}
