//! Authoritative workspace state and typed entity identifiers.

use std::fmt;
use std::sync::Arc;

use crate::error::EngineError;
use crate::image::Image;
use crate::pack::MinecraftId;

const ICON_SIZE: u32 = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PaintingId(pub u64);

impl fmt::Display for PaintingId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "painting_{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DiscId(pub u64);

impl fmt::Display for DiscId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "music_disc_{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    name: String,
    icon: Option<Arc<Image>>,
    export_count: u32,
    next_painting_id: u64,
    next_disc_id: u64,
    paintings_namespace: Option<String>,
    music_discs_namespace: Option<String>,
    invisible_item_frames: bool,
    iif_namespace: Option<String>,
}

impl Workspace {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            icon: None,
            export_count: 0,
            next_painting_id: 0,
            next_disc_id: 0,
            paintings_namespace: None,
            music_discs_namespace: None,
            invisible_item_frames: false,
            iif_namespace: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn icon(&self) -> Option<&Arc<Image>> {
        self.icon.as_ref()
    }

    pub fn export_count(&self) -> u32 {
        self.export_count
    }

    pub fn is_new(&self) -> bool {
        self.export_count == 0
    }

    pub fn invisible_item_frames(&self) -> bool {
        self.invisible_item_frames
    }

    pub fn paintings_namespace(&self) -> Option<&str> {
        self.paintings_namespace.as_deref()
    }

    pub fn music_discs_namespace(&self) -> Option<&str> {
        self.music_discs_namespace.as_deref()
    }

    pub fn iif_namespace(&self) -> Option<&str> {
        self.iif_namespace.as_deref()
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    pub fn set_icon(&mut self, image: Image) -> Result<(), EngineError> {
        let squared = image.crop_aspect(1, 1)?;
        let resized = squared.scale_nearest(ICON_SIZE, ICON_SIZE)?;

        self.icon = Some(Arc::new(resized));
        Ok(())
    }

    pub fn reset_icon(&mut self) {
        self.icon = None;
    }

    pub fn set_invisible_item_frames(&mut self, enabled: bool) {
        self.invisible_item_frames = enabled;
    }

    pub fn set_paintings_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.paintings_namespace = sanitize_optional_namespace(ns)?;
        Ok(())
    }

    pub fn set_music_discs_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.music_discs_namespace = sanitize_optional_namespace(ns)?;
        Ok(())
    }

    pub fn set_iif_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.iif_namespace = sanitize_optional_namespace(ns)?;
        Ok(())
    }
}

fn sanitize_optional_namespace(
    raw: Option<&str>,
) -> Result<Option<String>, EngineError> {
    let Some(text) = raw else {
        return Ok(None);
    };

    if text.trim().is_empty() {
        return Ok(None);
    }

    let clean = MinecraftId::sanitize_namespace(text)?;
    Ok(Some(clean))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn icon_is_cropped_square_and_scaled_to_256() {
        let mut ws = Workspace::new("demo");
        let wide = Image::new(400, 200).unwrap();

        ws.set_icon(wide).unwrap();

        let icon = ws.icon().unwrap();

        assert_eq!(icon.width(), 256);
        assert_eq!(icon.height(), 256);
    }

    #[test]
    fn optional_namespaces_normalize_and_reject_invalid() {
        let mut ws = Workspace::new("demo");

        ws.set_paintings_namespace(Some("My Pack")).unwrap();
        assert_eq!(ws.paintings_namespace(), Some("my_pack"));

        ws.set_paintings_namespace(Some("   ")).unwrap();
        assert_eq!(ws.paintings_namespace(), None);

        assert!(ws.set_iif_namespace(Some("bad/ns")).is_err());
    }

    #[test]
    fn entity_ids_format_consistently() {
        assert_eq!(PaintingId(3).to_string(), "painting_3");
        assert_eq!(DiscId(7).to_string(), "music_disc_7");
    }
}
