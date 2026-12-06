//! Authoritative workspace state and typed entity identifiers.

use std::fmt;
use std::sync::Arc;

use crate::audio::{AudioChannels, OggEncoder, PcmAudio, decode_audio_bytes};
use crate::error::EngineError;
use crate::image::Image;
use crate::music_discs::MusicDisc;
use crate::pack::MinecraftId;
use crate::paintings::{CropRect, FrameGenerator, Painting, PaintingRatio};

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

#[derive(Debug, Clone, PartialEq)]
pub struct Workspace {
    name: String,
    icon: Option<Arc<Image>>,
    export_count: u32,
    next_painting_id: u64,
    next_disc_id: u64,
    paintings: Vec<Painting>,
    music_discs: Vec<MusicDisc>,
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
            paintings: Vec::new(),
            music_discs: Vec::new(),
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

    pub fn effective_paintings_namespace(&self) -> String {
        effective_ns(
            self.paintings_namespace.as_deref(),
            &self.name,
            "paintings",
        )
    }

    pub fn effective_music_discs_namespace(&self) -> String {
        effective_ns(
            self.music_discs_namespace.as_deref(),
            &self.name,
            "music_discs",
        )
    }

    pub fn effective_iif_namespace(&self) -> String {
        effective_ns(
            self.iif_namespace.as_deref(),
            &self.name,
            "invisible_item_frame",
        )
    }

    pub(crate) fn increment_export_count(&mut self) {
        self.export_count += 1;
    }

    pub fn paintings(&self) -> &[Painting] {
        &self.paintings
    }

    pub fn painting(&self, id: PaintingId) -> Option<&Painting> {
        self.paintings.iter().find(|p| p.id == id)
    }

    pub fn music_discs(&self) -> &[MusicDisc] {
        &self.music_discs
    }

    pub fn music_disc(&self, id: DiscId) -> Option<&MusicDisc> {
        self.music_discs.iter().find(|d| d.id == id)
    }

    pub(crate) fn next_painting_id(&self) -> u64 {
        self.next_painting_id
    }

    pub(crate) fn next_disc_id(&self) -> u64 {
        self.next_disc_id
    }

    pub(crate) fn from_parts(parts: WorkspaceParts) -> Self {
        Self {
            name: parts.name,
            icon: parts.icon,
            export_count: parts.export_count,
            next_painting_id: parts.next_painting_id,
            next_disc_id: parts.next_disc_id,
            paintings: parts.paintings,
            music_discs: parts.music_discs,
            paintings_namespace: parts.paintings_namespace,
            music_discs_namespace: parts.music_discs_namespace,
            invisible_item_frames: parts.invisible_item_frames,
            iif_namespace: parts.iif_namespace,
        }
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

    pub fn add_painting(&mut self, image: Image) -> PaintingId {
        let id = PaintingId(self.next_painting_id);
        self.next_painting_id += 1;

        self.paintings.push(Painting::new(id, image));
        id
    }

    pub fn remove_painting(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        let Some(pos) = self.paintings.iter().position(|p| p.id == id) else {
            return Err(EngineError::PaintingNotFound(id));
        };

        self.paintings.remove(pos);
        Ok(())
    }

    pub fn duplicate_painting(
        &mut self,
        id: PaintingId,
    ) -> Result<PaintingId, EngineError> {
        let mut copy = self
            .painting(id)
            .ok_or(EngineError::PaintingNotFound(id))?
            .clone();

        let new_id = PaintingId(self.next_painting_id);
        self.next_painting_id += 1;

        copy.id = new_id;
        self.paintings.push(copy);
        Ok(new_id)
    }

    pub fn set_painting_title(
        &mut self,
        id: PaintingId,
        title: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.title = title.into();
        Ok(())
    }

    pub fn set_painting_author(
        &mut self,
        id: PaintingId,
        author: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.author = author.into();
        Ok(())
    }

    pub fn set_painting_crop(
        &mut self,
        id: PaintingId,
        crop: CropRect,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.crop = crop;
        Ok(())
    }

    pub fn rotate_painting_cw(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        let painting = self.painting_mut(id)?;
        painting.original_image = Arc::new(painting.original_image.rotate_cw());
        Ok(())
    }

    pub fn rotate_painting_ccw(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        let painting = self.painting_mut(id)?;
        painting.original_image =
            Arc::new(painting.original_image.rotate_ccw());
        Ok(())
    }

    pub fn set_painting_brightness(
        &mut self,
        id: PaintingId,
        brightness: i32,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.brightness = brightness;
        Ok(())
    }

    pub fn set_painting_contrast(
        &mut self,
        id: PaintingId,
        contrast: f32,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.contrast = contrast;
        Ok(())
    }

    pub fn set_painting_pixels_per_block(
        &mut self,
        id: PaintingId,
        ppb: u32,
    ) -> Result<(), EngineError> {
        if ppb == 0 {
            return Err(EngineError::InvalidDimensions {
                width: 0,
                height: 0,
            });
        }

        self.painting_mut(id)?.pixels_per_block = ppb;
        Ok(())
    }

    pub fn add_painting_ratio(
        &mut self,
        id: PaintingId,
        ratio: PaintingRatio,
    ) -> Result<(), EngineError> {
        let painting = self.painting_mut(id)?;

        if !painting.ratios.contains(&ratio) {
            painting.ratios.push(ratio);
        }

        Ok(())
    }

    pub fn remove_painting_ratio(
        &mut self,
        id: PaintingId,
        ratio: PaintingRatio,
    ) -> Result<bool, EngineError> {
        let painting = self.painting_mut(id)?;
        let Some(pos) = painting.ratios.iter().position(|r| *r == ratio) else {
            return Ok(false);
        };

        painting.ratios.remove(pos);
        Ok(true)
    }

    pub fn set_painting_frame(
        &mut self,
        id: PaintingId,
        frame: FrameGenerator,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.frame = frame;
        Ok(())
    }

    pub fn set_painting_placeable(
        &mut self,
        id: PaintingId,
        placeable: bool,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.placeable = placeable;
        Ok(())
    }

    pub fn set_painting_stonecutter_recipe(
        &mut self,
        id: PaintingId,
        enabled: bool,
    ) -> Result<(), EngineError> {
        self.painting_mut(id)?.stonecutter_recipe = enabled;
        Ok(())
    }

    fn painting_mut(
        &mut self,
        id: PaintingId,
    ) -> Result<&mut Painting, EngineError> {
        self.paintings
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or(EngineError::PaintingNotFound(id))
    }

    pub fn add_music_disc(&mut self) -> DiscId {
        let id = DiscId(self.next_disc_id);
        self.next_disc_id += 1;

        self.music_discs.push(MusicDisc::new(id));
        id
    }

    pub fn remove_music_disc(&mut self, id: DiscId) -> Result<(), EngineError> {
        let Some(pos) = self.music_discs.iter().position(|d| d.id == id) else {
            return Err(EngineError::DiscNotFound(id));
        };

        self.music_discs.remove(pos);
        Ok(())
    }

    pub fn set_disc_title(
        &mut self,
        id: DiscId,
        title: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.disc_mut(id)?.title = title.into();
        Ok(())
    }

    pub fn set_disc_artist(
        &mut self,
        id: DiscId,
        artist: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.disc_mut(id)?.artist = artist.into();
        Ok(())
    }

    pub fn set_disc_comparator_output(
        &mut self,
        id: DiscId,
        output: u8,
    ) -> Result<(), EngineError> {
        if !(1..=15).contains(&output) {
            return Err(EngineError::InvalidComparatorOutput(output));
        }

        self.disc_mut(id)?.comparator_output = output;
        Ok(())
    }

    pub fn set_disc_cover(
        &mut self,
        id: DiscId,
        image: Option<Image>,
    ) -> Result<(), EngineError> {
        let normalized = normalize_cover(image)?;
        let disc = self.disc_mut(id)?;

        disc.cover = normalized;
        disc.cover_modified = true;
        Ok(())
    }

    pub fn set_disc_original_cover(
        &mut self,
        id: DiscId,
        image: Option<Image>,
    ) -> Result<(), EngineError> {
        let normalized = normalize_cover(image)?;
        let disc = self.disc_mut(id)?;

        disc.original_cover = normalized.clone();
        disc.cover = normalized;
        disc.cover_modified = false;
        Ok(())
    }

    pub fn restore_disc_original_cover(
        &mut self,
        id: DiscId,
    ) -> Result<(), EngineError> {
        let disc = self.disc_mut(id)?;
        disc.cover = disc.original_cover.clone();
        disc.cover_modified = false;
        Ok(())
    }

    pub fn set_disc_pcm_audio(
        &mut self,
        id: DiscId,
        pcm: &PcmAudio,
        encoder: &dyn OggEncoder,
    ) -> Result<(), EngineError> {
        let disc = self.disc_mut(id)?;
        let ogg = encoder.encode(pcm, disc.channels)?;
        let waveform = pcm.compute_waveform(100);

        disc.ogg_data = Arc::from(ogg);
        disc.encoded_channels = disc.channels;
        disc.waveform = Arc::from(waveform);
        disc.sample_rate = pcm.sample_rate;
        disc.duration_seconds = pcm.duration_seconds();
        Ok(())
    }

    pub fn set_disc_audio_bytes(
        &mut self,
        id: DiscId,
        bytes: &[u8],
        encoder: &dyn OggEncoder,
    ) -> Result<(), EngineError> {
        let pcm = decode_audio_bytes(bytes)?;
        self.set_disc_pcm_audio(id, &pcm, encoder)
    }

    pub fn set_disc_trim(
        &mut self,
        id: DiscId,
        start_sec: Option<f32>,
        end_sec: Option<f32>,
    ) -> Result<(), EngineError> {
        let disc = self.disc_mut(id)?;
        disc.trim_start = start_sec;
        disc.trim_end = end_sec;
        Ok(())
    }

    pub fn set_disc_silence_gap(
        &mut self,
        id: DiscId,
        seconds: f32,
    ) -> Result<(), EngineError> {
        self.disc_mut(id)?.silence_gap = seconds.max(0.0);
        Ok(())
    }

    pub fn set_disc_channels(
        &mut self,
        id: DiscId,
        channels: AudioChannels,
    ) -> Result<(), EngineError> {
        self.disc_mut(id)?.channels = channels;
        Ok(())
    }

    pub fn set_disc_stonecutter_recipe(
        &mut self,
        id: DiscId,
        enabled: bool,
    ) -> Result<(), EngineError> {
        self.disc_mut(id)?.stonecutter_recipe = enabled;
        Ok(())
    }

    fn disc_mut(&mut self, id: DiscId) -> Result<&mut MusicDisc, EngineError> {
        self.music_discs
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or(EngineError::DiscNotFound(id))
    }
}

fn normalize_cover(
    image: Option<Image>,
) -> Result<Option<Arc<Image>>, EngineError> {
    let Some(img) = image else {
        return Ok(None);
    };

    let squared = img.crop_aspect(1, 1)?;
    let resized = squared.scale_nearest(ICON_SIZE, ICON_SIZE)?;
    Ok(Some(Arc::new(resized)))
}

pub(crate) struct WorkspaceParts {
    pub name: String,
    pub icon: Option<Arc<Image>>,
    pub export_count: u32,
    pub next_painting_id: u64,
    pub next_disc_id: u64,
    pub paintings: Vec<Painting>,
    pub music_discs: Vec<MusicDisc>,
    pub paintings_namespace: Option<String>,
    pub music_discs_namespace: Option<String>,
    pub invisible_item_frames: bool,
    pub iif_namespace: Option<String>,
}

fn effective_ns(
    override_ns: Option<&str>,
    workspace_name: &str,
    suffix: &str,
) -> String {
    if let Some(ns) = override_ns {
        return ns.to_owned();
    }

    format!("{workspace_name}_{suffix}")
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
