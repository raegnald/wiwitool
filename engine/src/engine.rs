//! Authoritative engine owning workspace state, undo/redo history, and logs.

use std::io::{Cursor, Read, Seek, Write};

use serde_json::json;

use crate::audio::{AudioChannels, OggEncoder, PcmAudio};
use crate::error::EngineError;
use crate::history::History;
use crate::image::Image;
use crate::item_frames::InvisibleItemFramesPack;
use crate::log::{LogSink, LogSinkExt, RingLog};
use crate::music_discs::MusicDiscsPack;
use crate::pack::{Pack, PackContext, PackWriter};
use crate::paintings::{
    CropRect, FrameGenerator, PaintingRatio, PaintingsPack,
};
use crate::save::{load_wiwi, save_wiwi};
use crate::workspace::{DiscId, PaintingId, Workspace};

const DATAPACK_MIN_FORMAT: f64 = 88.0;
const RESPACK_MIN_FORMAT: f64 = 73.0;

pub struct Engine {
    workspace: Workspace,
    history: History<Workspace>,
    logs: RingLog,
}

pub struct BatchTx<'a> {
    workspace: &'a mut Workspace,
}

impl Engine {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            workspace: Workspace::new(name),
            history: History::default(),
            logs: RingLog::default(),
        }
    }

    pub fn with_limits(
        name: impl Into<String>,
        max_undo_steps: usize,
        max_log_entries: usize,
    ) -> Self {
        Self {
            workspace: Workspace::new(name),
            history: History::new(max_undo_steps),
            logs: RingLog::new(max_log_entries),
        }
    }

    pub fn workspace(&self) -> &Workspace {
        &self.workspace
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn logs(&self) -> &RingLog {
        &self.logs
    }

    pub fn logs_mut(&mut self) -> &mut RingLog {
        &mut self.logs
    }

    pub fn save_project<W: Write + Seek>(
        &self,
        writer: W,
    ) -> Result<W, EngineError> {
        save_wiwi(&self.workspace, writer)
    }

    pub fn load_project<R: Read + Seek>(
        &mut self,
        reader: R,
    ) -> Result<(), EngineError> {
        let loaded = load_wiwi(reader)?;

        self.workspace = loaded;
        self.history.clear();
        self.logs.info("save", "Loaded project from .wiwi archive");
        Ok(())
    }

    pub fn export_pack<W: Write + Seek>(
        &mut self,
        writer: W,
        encoder: &dyn OggEncoder,
        log: &mut dyn LogSink,
    ) -> Result<W, EngineError> {
        self.workspace.increment_export_count();
        export_workspace(&self.workspace, writer, encoder, log)
    }

    pub fn export_pack_logged<W: Write + Seek>(
        &mut self,
        writer: W,
        encoder: &dyn OggEncoder,
    ) -> Result<W, EngineError> {
        self.workspace.increment_export_count();
        export_workspace(&self.workspace, writer, encoder, &mut self.logs)
    }

    pub fn undo(&mut self) -> bool {
        self.history.commit_gesture(&self.workspace);

        let current = self.workspace.clone();
        let Some(previous) = self.history.undo(current) else {
            return false;
        };

        self.workspace = previous;
        true
    }

    pub fn redo(&mut self) -> bool {
        self.history.commit_gesture(&self.workspace);

        let current = self.workspace.clone();
        let Some(next) = self.history.redo(current) else {
            return false;
        };

        self.workspace = next;
        true
    }

    pub fn begin_gesture(&mut self) {
        self.history.begin_gesture(self.workspace.clone());
    }

    pub fn commit_gesture(&mut self) {
        self.history.commit_gesture(&self.workspace);
    }

    pub fn cancel_gesture(&mut self) -> bool {
        let Some(before) = self.history.cancel_gesture() else {
            return false;
        };

        self.workspace = before;
        true
    }

    pub fn batch<F, R>(&mut self, f: F) -> Result<R, EngineError>
    where
        F: FnOnce(&mut BatchTx<'_>) -> Result<R, EngineError>,
    {
        self.try_mutate(f)
    }

    pub fn set_workspace_name(&mut self, name: impl Into<String>) {
        self.mutate(|tx| tx.set_workspace_name(name));
    }

    pub fn set_workspace_icon(
        &mut self,
        image: Image,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_workspace_icon(image))
    }

    pub fn reset_workspace_icon(&mut self) {
        self.mutate(|tx| tx.reset_workspace_icon());
    }

    pub fn set_invisible_item_frames(&mut self, enabled: bool) {
        self.mutate(|tx| tx.set_invisible_item_frames(enabled));
    }

    pub fn set_paintings_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_paintings_namespace(ns))
    }

    pub fn set_music_discs_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_music_discs_namespace(ns))
    }

    pub fn set_iif_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_iif_namespace(ns))
    }

    pub fn add_painting(&mut self, image: Image) -> PaintingId {
        let before = self.workspace.clone();
        let id = self.workspace.add_painting(image);

        self.history.record(before);
        id
    }

    pub fn remove_painting(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.remove_painting(id))
    }

    pub fn duplicate_painting(
        &mut self,
        id: PaintingId,
    ) -> Result<PaintingId, EngineError> {
        self.try_mutate(|tx| tx.duplicate_painting(id))
    }

    pub fn set_painting_title(
        &mut self,
        id: PaintingId,
        title: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_title(id, title))
    }

    pub fn set_painting_author(
        &mut self,
        id: PaintingId,
        author: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_author(id, author))
    }

    pub fn set_painting_crop(
        &mut self,
        id: PaintingId,
        crop: CropRect,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_crop(id, crop))
    }

    pub fn rotate_painting_cw(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.rotate_painting_cw(id))
    }

    pub fn rotate_painting_ccw(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.rotate_painting_ccw(id))
    }

    pub fn set_painting_brightness(
        &mut self,
        id: PaintingId,
        brightness: i32,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_brightness(id, brightness))
    }

    pub fn set_painting_contrast(
        &mut self,
        id: PaintingId,
        contrast: f32,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_contrast(id, contrast))
    }

    pub fn set_painting_pixels_per_block(
        &mut self,
        id: PaintingId,
        ppb: u32,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_pixels_per_block(id, ppb))
    }

    pub fn add_painting_ratio(
        &mut self,
        id: PaintingId,
        ratio: PaintingRatio,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.add_painting_ratio(id, ratio))
    }

    pub fn remove_painting_ratio(
        &mut self,
        id: PaintingId,
        ratio: PaintingRatio,
    ) -> Result<bool, EngineError> {
        self.try_mutate(|tx| tx.remove_painting_ratio(id, ratio))
    }

    pub fn set_painting_frame(
        &mut self,
        id: PaintingId,
        frame: FrameGenerator,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_frame(id, frame))
    }

    pub fn set_painting_placeable(
        &mut self,
        id: PaintingId,
        placeable: bool,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_placeable(id, placeable))
    }

    pub fn set_painting_stonecutter_recipe(
        &mut self,
        id: PaintingId,
        enabled: bool,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_painting_stonecutter_recipe(id, enabled))
    }

    pub fn add_music_disc(&mut self) -> DiscId {
        let before = self.workspace.clone();
        let id = self.workspace.add_music_disc();

        self.history.record(before);
        id
    }

    pub fn remove_music_disc(&mut self, id: DiscId) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.remove_music_disc(id))
    }

    pub fn set_disc_title(
        &mut self,
        id: DiscId,
        title: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_title(id, title))
    }

    pub fn set_disc_artist(
        &mut self,
        id: DiscId,
        artist: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_artist(id, artist))
    }

    pub fn set_disc_comparator_output(
        &mut self,
        id: DiscId,
        output: u8,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_comparator_output(id, output))
    }

    pub fn set_disc_cover(
        &mut self,
        id: DiscId,
        image: Option<Image>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_cover(id, image))
    }

    pub fn set_disc_original_cover(
        &mut self,
        id: DiscId,
        image: Option<Image>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_original_cover(id, image))
    }

    pub fn restore_disc_original_cover(
        &mut self,
        id: DiscId,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.restore_disc_original_cover(id))
    }

    pub fn set_disc_pcm_audio(
        &mut self,
        id: DiscId,
        pcm: &PcmAudio,
        encoder: &dyn OggEncoder,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_pcm_audio(id, pcm, encoder))
    }

    pub fn set_disc_audio_bytes(
        &mut self,
        id: DiscId,
        bytes: &[u8],
        encoder: &dyn OggEncoder,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_audio_bytes(id, bytes, encoder))
    }

    pub fn set_disc_trim(
        &mut self,
        id: DiscId,
        start_sec: Option<f32>,
        end_sec: Option<f32>,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_trim(id, start_sec, end_sec))
    }

    pub fn set_disc_silence_gap(
        &mut self,
        id: DiscId,
        seconds: f32,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_silence_gap(id, seconds))
    }

    pub fn set_disc_channels(
        &mut self,
        id: DiscId,
        channels: AudioChannels,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_channels(id, channels))
    }

    pub fn set_disc_stonecutter_recipe(
        &mut self,
        id: DiscId,
        enabled: bool,
    ) -> Result<(), EngineError> {
        self.try_mutate(|tx| tx.set_disc_stonecutter_recipe(id, enabled))
    }

    fn mutate<F>(&mut self, f: F)
    where
        F: FnOnce(&mut BatchTx<'_>),
    {
        let before = self.workspace.clone();
        let mut tx = BatchTx {
            workspace: &mut self.workspace,
        };

        f(&mut tx);

        if self.workspace != before {
            self.history.record(before);
        }
    }

    fn try_mutate<F, R>(&mut self, f: F) -> Result<R, EngineError>
    where
        F: FnOnce(&mut BatchTx<'_>) -> Result<R, EngineError>,
    {
        let before = self.workspace.clone();
        let mut tx = BatchTx {
            workspace: &mut self.workspace,
        };

        match f(&mut tx) {
            Ok(result) => {
                if self.workspace != before {
                    self.history.record(before);
                }

                Ok(result)
            }
            Err(err) => {
                self.workspace = before;
                Err(err)
            }
        }
    }
}

impl BatchTx<'_> {
    pub fn set_workspace_name(&mut self, name: impl Into<String>) {
        self.workspace.set_name(name);
    }

    pub fn set_workspace_icon(
        &mut self,
        image: Image,
    ) -> Result<(), EngineError> {
        self.workspace.set_icon(image)
    }

    pub fn reset_workspace_icon(&mut self) {
        self.workspace.reset_icon();
    }

    pub fn set_invisible_item_frames(&mut self, enabled: bool) {
        self.workspace.set_invisible_item_frames(enabled);
    }

    pub fn set_paintings_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.workspace.set_paintings_namespace(ns)
    }

    pub fn set_music_discs_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.workspace.set_music_discs_namespace(ns)
    }

    pub fn set_iif_namespace(
        &mut self,
        ns: Option<&str>,
    ) -> Result<(), EngineError> {
        self.workspace.set_iif_namespace(ns)
    }

    pub fn add_painting(&mut self, image: Image) -> PaintingId {
        self.workspace.add_painting(image)
    }

    pub fn remove_painting(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        self.workspace.remove_painting(id)
    }

    pub fn duplicate_painting(
        &mut self,
        id: PaintingId,
    ) -> Result<PaintingId, EngineError> {
        self.workspace.duplicate_painting(id)
    }

    pub fn set_painting_title(
        &mut self,
        id: PaintingId,
        title: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_title(id, title)
    }

    pub fn set_painting_author(
        &mut self,
        id: PaintingId,
        author: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_author(id, author)
    }

    pub fn set_painting_crop(
        &mut self,
        id: PaintingId,
        crop: CropRect,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_crop(id, crop)
    }

    pub fn rotate_painting_cw(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        self.workspace.rotate_painting_cw(id)
    }

    pub fn rotate_painting_ccw(
        &mut self,
        id: PaintingId,
    ) -> Result<(), EngineError> {
        self.workspace.rotate_painting_ccw(id)
    }

    pub fn set_painting_brightness(
        &mut self,
        id: PaintingId,
        brightness: i32,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_brightness(id, brightness)
    }

    pub fn set_painting_contrast(
        &mut self,
        id: PaintingId,
        contrast: f32,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_contrast(id, contrast)
    }

    pub fn set_painting_pixels_per_block(
        &mut self,
        id: PaintingId,
        ppb: u32,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_pixels_per_block(id, ppb)
    }

    pub fn add_painting_ratio(
        &mut self,
        id: PaintingId,
        ratio: PaintingRatio,
    ) -> Result<(), EngineError> {
        self.workspace.add_painting_ratio(id, ratio)
    }

    pub fn remove_painting_ratio(
        &mut self,
        id: PaintingId,
        ratio: PaintingRatio,
    ) -> Result<bool, EngineError> {
        self.workspace.remove_painting_ratio(id, ratio)
    }

    pub fn set_painting_frame(
        &mut self,
        id: PaintingId,
        frame: FrameGenerator,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_frame(id, frame)
    }

    pub fn set_painting_placeable(
        &mut self,
        id: PaintingId,
        placeable: bool,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_placeable(id, placeable)
    }

    pub fn set_painting_stonecutter_recipe(
        &mut self,
        id: PaintingId,
        enabled: bool,
    ) -> Result<(), EngineError> {
        self.workspace.set_painting_stonecutter_recipe(id, enabled)
    }

    pub fn add_music_disc(&mut self) -> DiscId {
        self.workspace.add_music_disc()
    }

    pub fn remove_music_disc(&mut self, id: DiscId) -> Result<(), EngineError> {
        self.workspace.remove_music_disc(id)
    }

    pub fn set_disc_title(
        &mut self,
        id: DiscId,
        title: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_title(id, title)
    }

    pub fn set_disc_artist(
        &mut self,
        id: DiscId,
        artist: impl Into<String>,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_artist(id, artist)
    }

    pub fn set_disc_comparator_output(
        &mut self,
        id: DiscId,
        output: u8,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_comparator_output(id, output)
    }

    pub fn set_disc_cover(
        &mut self,
        id: DiscId,
        image: Option<Image>,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_cover(id, image)
    }

    pub fn set_disc_original_cover(
        &mut self,
        id: DiscId,
        image: Option<Image>,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_original_cover(id, image)
    }

    pub fn restore_disc_original_cover(
        &mut self,
        id: DiscId,
    ) -> Result<(), EngineError> {
        self.workspace.restore_disc_original_cover(id)
    }

    pub fn set_disc_pcm_audio(
        &mut self,
        id: DiscId,
        pcm: &PcmAudio,
        encoder: &dyn OggEncoder,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_pcm_audio(id, pcm, encoder)
    }

    pub fn set_disc_audio_bytes(
        &mut self,
        id: DiscId,
        bytes: &[u8],
        encoder: &dyn OggEncoder,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_audio_bytes(id, bytes, encoder)
    }

    pub fn set_disc_trim(
        &mut self,
        id: DiscId,
        start_sec: Option<f32>,
        end_sec: Option<f32>,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_trim(id, start_sec, end_sec)
    }

    pub fn set_disc_silence_gap(
        &mut self,
        id: DiscId,
        seconds: f32,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_silence_gap(id, seconds)
    }

    pub fn set_disc_channels(
        &mut self,
        id: DiscId,
        channels: AudioChannels,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_channels(id, channels)
    }

    pub fn set_disc_stonecutter_recipe(
        &mut self,
        id: DiscId,
        enabled: bool,
    ) -> Result<(), EngineError> {
        self.workspace.set_disc_stonecutter_recipe(id, enabled)
    }
}

fn export_workspace<W: Write + Seek>(
    ws: &Workspace,
    writer: W,
    encoder: &dyn OggEncoder,
    log: &mut dyn LogSink,
) -> Result<W, EngineError> {
    log.info("export", format!("Exporting workspace '{}'", ws.name()));

    let paintings_pack =
        PaintingsPack::new(ws.effective_paintings_namespace(), ws.paintings());
    let discs_pack = MusicDiscsPack::new(
        ws.effective_music_discs_namespace(),
        ws.music_discs(),
        encoder,
    );
    let iif_pack = InvisibleItemFramesPack::new(
        ws.effective_iif_namespace(),
        ws.invisible_item_frames(),
    );

    let datapack = build_inner_zip(
        ws,
        DATAPACK_MIN_FORMAT,
        "Wiwitool generated datapack",
        log,
        |ctx| {
            run_enabled_data(&paintings_pack, ctx)?;
            run_enabled_data(&discs_pack, ctx)?;
            run_enabled_data(&iif_pack, ctx)
        },
    )?;

    let respack = build_inner_zip(
        ws,
        RESPACK_MIN_FORMAT,
        "Wiwitool generated resource pack",
        log,
        |ctx| {
            run_enabled_resource(&paintings_pack, ctx)?;
            run_enabled_resource(&discs_pack, ctx)?;
            run_enabled_resource(&iif_pack, ctx)
        },
    )?;

    let wiwi_bytes = save_wiwi(ws, Cursor::new(Vec::new()))?.into_inner();

    let mut outer = PackWriter::new(writer);
    outer.write_stored("datapack.zip", &datapack)?;
    outer.write_stored("respack.zip", &respack)?;
    outer.write_stored("project.wiwi", &wiwi_bytes)?;

    log.info("export", "Export completed");
    outer.finish()
}

fn build_inner_zip<F>(
    ws: &Workspace,
    min_format: f64,
    description: &str,
    log: &mut dyn LogSink,
    write_packs: F,
) -> Result<Vec<u8>, EngineError>
where
    F: FnOnce(&mut PackContext<'_, Cursor<Vec<u8>>>) -> Result<(), EngineError>,
{
    let mut writer = PackWriter::new(Cursor::new(Vec::new()));

    writer.write_json(
        "pack.mcmeta",
        &json!({
            "pack": {
                "description": description,
                "min_format": min_format,
            }
        }),
    )?;

    if let Some(icon) = ws.icon() {
        let png = icon.encode_png()?;
        writer.write_stored("pack.png", &png)?;
    }

    {
        let mut ctx = PackContext {
            writer: &mut writer,
            log,
        };
        write_packs(&mut ctx)?;
    }

    Ok(writer.finish()?.into_inner())
}

fn run_enabled_data<P: Pack, W: Write + Seek>(
    pack: &P,
    ctx: &mut PackContext<'_, W>,
) -> Result<(), EngineError> {
    if pack.is_enabled() {
        pack.write_data(ctx)?;
    }

    Ok(())
}

fn run_enabled_resource<P: Pack, W: Write + Seek>(
    pack: &P,
    ctx: &mut PackContext<'_, W>,
) -> Result<(), EngineError> {
    if pack.is_enabled() {
        pack.write_resource(ctx)?;
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn direct_mutations_undo_and_redo() {
        let mut engine = Engine::new("alpha");

        engine.set_workspace_name("beta");
        engine.set_invisible_item_frames(true);

        assert_eq!(engine.workspace().name(), "beta");
        assert!(engine.workspace().invisible_item_frames());

        assert!(engine.undo());
        assert!(!engine.workspace().invisible_item_frames());

        assert!(engine.undo());
        assert_eq!(engine.workspace().name(), "alpha");

        assert!(engine.redo());
        assert_eq!(engine.workspace().name(), "beta");
    }

    #[test]
    fn batch_undoes_in_one_step_and_rolls_back_on_error() {
        let mut engine = Engine::new("alpha");

        engine
            .batch(|tx| {
                tx.set_workspace_name("beta");
                tx.set_invisible_item_frames(true);
                Ok(())
            })
            .unwrap();

        assert!(engine.undo());
        assert_eq!(engine.workspace().name(), "alpha");
        assert!(!engine.workspace().invisible_item_frames());

        let res = engine.batch(|tx| {
            tx.set_workspace_name("broken");
            tx.set_paintings_namespace(Some("bad/ns"))
        });

        assert!(res.is_err());
        assert_eq!(engine.workspace().name(), "alpha");
        assert!(!engine.can_undo());
    }

    #[test]
    fn gesture_updates_live_and_undoes_or_cancels_cleanly() {
        let mut engine = Engine::new("initial");

        engine.begin_gesture();
        engine.set_workspace_name("step1");
        engine.set_workspace_name("step2");
        assert_eq!(engine.workspace().name(), "step2");
        engine.commit_gesture();

        assert!(engine.undo());
        assert_eq!(engine.workspace().name(), "initial");

        engine.begin_gesture();
        engine.set_workspace_name("aborted");
        assert!(engine.cancel_gesture());
        assert_eq!(engine.workspace().name(), "initial");
        assert!(!engine.can_undo());
    }

    #[test]
    fn painting_edits_slider_gesture_and_batch_undo() {
        let mut engine = Engine::new("art");
        let a = engine.add_painting(Image::new(32, 32).unwrap());
        let b = engine.add_painting(Image::new(32, 32).unwrap());

        engine.begin_gesture();
        engine.set_painting_brightness(a, 10).unwrap();
        engine.set_painting_brightness(a, 25).unwrap();
        assert_eq!(engine.workspace().painting(a).unwrap().brightness, 25);
        engine.commit_gesture();

        assert!(engine.undo());
        assert_eq!(engine.workspace().painting(a).unwrap().brightness, 0);

        let ratio = PaintingRatio::new(2, 2).unwrap();
        engine
            .batch(|tx| {
                tx.add_painting_ratio(a, ratio)?;
                tx.add_painting_ratio(b, ratio)
            })
            .unwrap();

        assert!(engine.undo());
        assert!(
            !engine
                .workspace()
                .painting(a)
                .unwrap()
                .ratios
                .contains(&ratio)
        );
        assert!(
            !engine
                .workspace()
                .painting(b)
                .unwrap()
                .ratios
                .contains(&ratio)
        );
    }

    #[test]
    fn music_disc_bulk_channels_and_validation_work_with_undo() {
        let mut engine = Engine::new("music");
        let d0 = engine.add_music_disc();
        let d1 = engine.add_music_disc();

        engine
            .batch(|tx| {
                tx.set_disc_channels(d0, AudioChannels::Stereo)?;
                tx.set_disc_channels(d1, AudioChannels::Stereo)
            })
            .unwrap();

        assert_eq!(
            engine.workspace().music_disc(d0).unwrap().channels,
            AudioChannels::Stereo
        );
        assert!(engine.undo());
        assert_eq!(
            engine.workspace().music_disc(d0).unwrap().channels,
            AudioChannels::Mono
        );

        assert!(engine.set_disc_comparator_output(d0, 20).is_err());
        assert_eq!(
            engine.workspace().music_disc(d0).unwrap().comparator_output,
            15
        );
    }

    #[test]
    fn export_pack_logged_produces_valid_bundle_and_reimportable_wiwi() {
        use zip::ZipArchive;

        struct FakeEncoder;
        impl OggEncoder for FakeEncoder {
            fn encode(
                &self,
                _pcm: &PcmAudio,
                _channels: AudioChannels,
            ) -> Result<Vec<u8>, EngineError> {
                Ok(vec![0x4f, 0x67, 0x67, 0x53])
            }
        }

        let mut engine = Engine::new("Demo");
        engine
            .set_workspace_icon(Image::new(32, 32).unwrap())
            .unwrap();
        engine.add_painting(Image::new(32, 32).unwrap());

        let disc = engine.add_music_disc();
        let pcm = PcmAudio::new(vec![0.1; 441], None, 44100).unwrap();
        engine.set_disc_pcm_audio(disc, &pcm, &FakeEncoder).unwrap();
        engine.set_invisible_item_frames(true);

        let bundle = engine
            .export_pack_logged(Cursor::new(Vec::new()), &FakeEncoder)
            .unwrap()
            .into_inner();

        let mut outer = ZipArchive::new(Cursor::new(bundle)).unwrap();
        assert!(outer.by_name("datapack.zip").is_ok());
        assert!(outer.by_name("respack.zip").is_ok());

        let mut wiwi_bytes = Vec::new();
        outer
            .by_name("project.wiwi")
            .unwrap()
            .read_to_end(&mut wiwi_bytes)
            .unwrap();

        let reloaded = load_wiwi(Cursor::new(wiwi_bytes)).unwrap();
        assert_eq!(reloaded.export_count(), 1);
        assert!(engine.logs().by_topic("export").count() > 0);
    }
}
