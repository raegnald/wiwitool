//! Music disc domain model, item texture renderer, and pack generator.

use std::io::{Seek, Write};
use std::sync::{Arc, OnceLock};

use serde::Serialize;
use serde_json::{Value, json};

use crate::audio::{AudioChannels, OggEncoder, decode_audio_bytes};
use crate::colour::Rgba;
use crate::error::EngineError;
use crate::image::Image;
use crate::log::LogSinkExt;
use crate::pack::{MinecraftId, Pack, PackContext};
use crate::workspace::DiscId;

const DEFAULT_COMPARATOR_OUTPUT: u8 = 15;
const BASE_DISC_ID: &str = "minecraft:music_disc_ward";
const BASE_DISC_NAME: &str = "music_disc_ward";

const DISC_BYTES: &[u8] = include_bytes!("../assets/disc.png");
const DISC_MASK_BYTES: &[u8] = include_bytes!("../assets/disc-mask.png");

static DISC_IMAGE_CACHE: OnceLock<Result<Image, String>> = OnceLock::new();
static DISC_MASK_CACHE: OnceLock<Result<Image, String>> = OnceLock::new();

const VANILLA_MUSIC_DISCS: [&str; 21] = [
    "minecraft:music_disc_11",
    "minecraft:music_disc_13",
    "minecraft:music_disc_5",
    "minecraft:music_disc_blocks",
    "minecraft:music_disc_cat",
    "minecraft:music_disc_chirp",
    "minecraft:music_disc_creator",
    "minecraft:music_disc_creator_music_box",
    "minecraft:music_disc_far",
    "minecraft:music_disc_lava_chicken",
    "minecraft:music_disc_mall",
    "minecraft:music_disc_mellohi",
    "minecraft:music_disc_otherside",
    "minecraft:music_disc_pigstep",
    "minecraft:music_disc_precipice",
    "minecraft:music_disc_relic",
    "minecraft:music_disc_stal",
    "minecraft:music_disc_strad",
    "minecraft:music_disc_tears",
    "minecraft:music_disc_wait",
    "minecraft:music_disc_ward",
];

#[derive(Debug, Clone, PartialEq)]
pub struct MusicDisc {
    pub id: DiscId,
    pub title: String,
    pub artist: String,
    pub comparator_output: u8,
    pub cover: Option<Arc<Image>>,
    pub original_cover: Option<Arc<Image>>,
    pub cover_modified: bool,
    pub ogg_data: Arc<[u8]>,
    pub encoded_channels: AudioChannels,
    pub waveform: Arc<[f32]>,
    pub sample_rate: u32,
    pub duration_seconds: f32,
    pub trim_start: Option<f32>,
    pub trim_end: Option<f32>,
    pub silence_gap: f32,
    pub channels: AudioChannels,
    pub stonecutter_recipe: bool,
}

impl MusicDisc {
    pub fn new(id: DiscId) -> Self {
        Self {
            id,
            title: String::new(),
            artist: String::new(),
            comparator_output: DEFAULT_COMPARATOR_OUTPUT,
            cover: None,
            original_cover: None,
            cover_modified: false,
            ogg_data: Arc::from([]),
            encoded_channels: AudioChannels::Mono,
            waveform: Arc::from([]),
            sample_rate: 0,
            duration_seconds: 0.0,
            trim_start: None,
            trim_end: None,
            silence_gap: 0.0,
            channels: AudioChannels::Mono,
            stonecutter_recipe: true,
        }
    }

    pub fn description(&self) -> String {
        match (self.artist.is_empty(), self.title.is_empty()) {
            (true, true) => "Music disc".to_owned(),
            (true, false) => self.title.clone(),
            (false, true) => self.artist.clone(),
            (false, false) => format!("{} - {}", self.artist, self.title),
        }
    }

    pub fn trimmed_duration(&self) -> f32 {
        let start = self.trim_start.unwrap_or(0.0).max(0.0);
        let end = self
            .trim_end
            .unwrap_or(self.duration_seconds)
            .min(self.duration_seconds);

        (end - start).max(0.0)
    }

    pub fn needs_reencode(&self) -> bool {
        if self.channels != self.encoded_channels {
            return true;
        }

        let start_trimmed = self.trim_start.is_some_and(|s| s > 0.1);
        let end_trimmed = self
            .trim_end
            .is_some_and(|e| e < self.duration_seconds - 0.1);

        start_trimmed || end_trimmed
    }
}

pub fn render_disc_item_image(disc: &MusicDisc) -> Result<Image, EngineError> {
    let Some(ref cover) = disc.cover else {
        return cached_image(&DISC_IMAGE_CACHE, DISC_BYTES).cloned();
    };

    let mask = cached_image(&DISC_MASK_CACHE, DISC_MASK_BYTES)?;
    let scaled = cover.scale_nearest(mask.width(), mask.height())?;
    let mut out = mask.clone();

    for y in 0..out.height() {
        for x in 0..out.width() {
            let Some(mask_px) = out.pixel(x, y) else {
                continue;
            };

            if mask_px.a == 0 {
                continue;
            }

            let Some(cover_px) = scaled.pixel(x, y) else {
                continue;
            };

            let final_px = if mask_px == Rgba::WHITE {
                cover_px
            } else {
                Rgba::blend(mask_px, cover_px, 0.25)
            };

            out.set_pixel(x, y, final_px);
        }
    }

    Ok(out)
}

fn cached_image(
    cell: &'static OnceLock<Result<Image, String>>,
    bytes: &[u8],
) -> Result<&'static Image, EngineError> {
    let res = cell.get_or_init(|| {
        Image::from_bytes(bytes).map_err(|err| err.to_string())
    });

    res.as_ref()
        .map_err(|msg| EngineError::ImageDecode(msg.clone()))
}

pub struct MusicDiscsPack<'a> {
    namespace: String,
    discs: &'a [MusicDisc],
    encoder: &'a dyn OggEncoder,
}

impl<'a> MusicDiscsPack<'a> {
    pub fn new(
        namespace: impl Into<String>,
        discs: &'a [MusicDisc],
        encoder: &'a dyn OggEncoder,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            discs,
            encoder,
        }
    }
}

impl Pack for MusicDiscsPack<'_> {
    fn name(&self) -> &'static str {
        "music_discs"
    }

    fn is_enabled(&self) -> bool {
        !self.discs.is_empty()
    }

    fn write_data<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError> {
        let ns = MinecraftId::sanitize_namespace(&self.namespace)?;

        ctx.log.info(
            "music_discs",
            format!("Writing {} music discs data in '{ns}'", self.discs.len()),
        );

        ctx.writer.write_json(
            &format!("data/{ns}/tags/item/music_discs.json"),
            &json!({ "replace": false, "values": VANILLA_MUSIC_DISCS }),
        )?;

        for disc in self.discs {
            write_disc_data(ctx, &ns, disc)?;
        }

        Ok(())
    }

    fn write_resource<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError> {
        let ns = MinecraftId::sanitize_namespace(&self.namespace)?;

        write_sounds_json(ctx, &ns, self.discs)?;
        write_vanilla_override(ctx, &ns, self.discs)?;

        for disc in self.discs {
            write_disc_resources(ctx, &ns, disc, self.encoder)?;
        }

        Ok(())
    }
}

#[derive(Serialize)]
struct DiscSelectModel {
    model: DiscSelectBody,
}

#[derive(Serialize)]
struct DiscSelectBody {
    #[serde(rename = "type")]
    model_type: &'static str,
    property: &'static str,
    component: &'static str,
    cases: Vec<DiscSelectCase>,
    fallback: DiscModelRef,
}

#[derive(Serialize)]
struct DiscSelectCase {
    when: String,
    model: DiscModelRef,
}

#[derive(Serialize)]
struct DiscModelRef {
    #[serde(rename = "type")]
    model_type: &'static str,
    model: String,
}

fn write_disc_data<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    disc: &MusicDisc,
) -> Result<(), EngineError> {
    let slug = disc.id.to_string();
    let sound_id = MinecraftId::new(ns, &format!("music_disc.{slug}"))?;

    ctx.writer.write_json(
        &format!("data/{ns}/jukebox_song/{slug}.json"),
        &json!({
            "comparator_output": disc.comparator_output,
            "description": disc.description(),
            "length_in_seconds": disc.trimmed_duration() + disc.silence_gap,
            "sound_event": { "sound_id": sound_id.to_string() },
        }),
    )?;

    if disc.stonecutter_recipe {
        let song_id = MinecraftId::new(ns, &slug)?.to_string();
        ctx.writer.write_json(
            &format!("data/{ns}/recipe/{slug}.json"),
            &json!({
                "type": "minecraft:stonecutting",
                "ingredient": format!("#{ns}:music_discs"),
                "result": {
                    "count": 1,
                    "id": BASE_DISC_ID,
                    "components": { "minecraft:jukebox_playable": song_id },
                },
            }),
        )?;
    }

    Ok(())
}

fn write_sounds_json<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    discs: &[MusicDisc],
) -> Result<(), EngineError> {
    let mut map = serde_json::Map::new();

    for disc in discs {
        let slug = disc.id.to_string();
        let sound_event = format!("music_disc.{slug}");
        let sound_path = MinecraftId::new(ns, &format!("records/{slug}"))?;

        map.insert(
            sound_event,
            json!({ "sounds": [{ "name": sound_path.to_string() }] }),
        );
    }

    ctx.writer
        .write_json(&format!("assets/{ns}/sounds.json"), &Value::Object(map))
}

fn write_vanilla_override<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    discs: &[MusicDisc],
) -> Result<(), EngineError> {
    let mut cases = Vec::with_capacity(discs.len());

    for disc in discs {
        let slug = disc.id.to_string();
        cases.push(DiscSelectCase {
            when: MinecraftId::new(ns, &slug)?.to_string(),
            model: DiscModelRef {
                model_type: "minecraft:model",
                model: MinecraftId::item(ns, &slug)?.to_string(),
            },
        });
    }

    let model = DiscSelectModel {
        model: DiscSelectBody {
            model_type: "minecraft:select",
            property: "minecraft:component",
            component: "minecraft:jukebox_playable",
            cases,
            fallback: DiscModelRef {
                model_type: "minecraft:model",
                model: format!("minecraft:item/{BASE_DISC_NAME}"),
            },
        },
    };

    ctx.writer.write_json(
        &format!("assets/minecraft/items/{BASE_DISC_NAME}.json"),
        &model,
    )
}

fn write_disc_resources<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    disc: &MusicDisc,
    encoder: &dyn OggEncoder,
) -> Result<(), EngineError> {
    let slug = disc.id.to_string();
    let item_id = MinecraftId::item(ns, &slug)?.to_string();

    ctx.writer.write_json(
        &format!("assets/{ns}/models/item/{slug}.json"),
        &json!({
            "parent": "minecraft:item/generated",
            "textures": { "layer0": item_id },
        }),
    )?;

    let texture_png = render_disc_item_image(disc)?.encode_png()?;
    ctx.writer.write_stored(
        &format!("assets/{ns}/textures/item/{slug}.png"),
        &texture_png,
    )?;

    if disc.ogg_data.is_empty() {
        return Ok(());
    }

    let ogg_bytes = resolve_ogg_bytes(disc, encoder)?;
    ctx.writer.write_stored(
        &format!("assets/{ns}/sounds/records/{slug}.ogg"),
        &ogg_bytes,
    )
}

fn resolve_ogg_bytes(
    disc: &MusicDisc,
    encoder: &dyn OggEncoder,
) -> Result<Vec<u8>, EngineError> {
    if !disc.needs_reencode() {
        return Ok(disc.ogg_data.to_vec());
    }

    let pcm = decode_audio_bytes(&disc.ogg_data)?;
    let trimmed = pcm.trimmed(disc.trim_start, disc.trim_end);

    encoder.encode(&trimmed, disc.channels)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::io::Cursor;

    use zip::ZipArchive;

    use super::*;
    use crate::audio::PcmAudio;
    use crate::log::RingLog;
    use crate::pack::PackWriter;

    struct FakeOggEncoder;

    impl OggEncoder for FakeOggEncoder {
        fn encode(
            &self,
            _pcm: &PcmAudio,
            _channels: AudioChannels,
        ) -> Result<Vec<u8>, EngineError> {
            Ok(vec![0x4f, 0x67, 0x67, 0x53])
        }
    }

    #[test]
    fn disc_description_handles_empty_and_filled_metadata() {
        let mut disc = MusicDisc::new(DiscId(0));

        assert_eq!(disc.description(), "Music disc");

        disc.title = "Track".to_owned();
        assert_eq!(disc.description(), "Track");

        disc.artist = "Artist".to_owned();
        assert_eq!(disc.description(), "Artist - Track");
    }

    #[test]
    fn render_disc_item_image_works_with_and_without_cover() {
        let mut disc = MusicDisc::new(DiscId(0));
        let default_img = render_disc_item_image(&disc).unwrap();

        assert_eq!(default_img.width(), 16);
        assert_eq!(default_img.height(), 16);

        disc.cover = Some(Arc::new(Image::new(32, 32).unwrap()));
        let custom_img = render_disc_item_image(&disc).unwrap();

        assert_eq!(custom_img.width(), 16);
        assert_eq!(custom_img.height(), 16);
    }

    #[test]
    fn music_discs_pack_writes_expected_paths_and_respects_recipe_flag() {
        let mut disc0 = MusicDisc::new(DiscId(0));
        disc0.stonecutter_recipe = false;
        disc0.ogg_data = Arc::from([1_u8, 2, 3]);

        let mut disc1 = MusicDisc::new(DiscId(1));
        disc1.ogg_data = Arc::from([4_u8, 5, 6]);

        let discs = [disc0, disc1];
        let encoder = FakeOggEncoder;
        let pack = MusicDiscsPack::new("Test", &discs, &encoder);

        let mut writer = PackWriter::new(Cursor::new(Vec::new()));
        let mut log = RingLog::default();

        {
            let mut ctx = PackContext {
                writer: &mut writer,
                log: &mut log,
            };

            pack.write_data(&mut ctx).unwrap();
            pack.write_resource(&mut ctx).unwrap();
        }

        let mut archive = ZipArchive::new(writer.finish().unwrap()).unwrap();

        assert!(
            archive
                .by_name("data/test/recipe/music_disc_0.json")
                .is_err()
        );
        assert!(
            archive
                .by_name("data/test/recipe/music_disc_1.json")
                .is_ok()
        );
        assert!(
            archive
                .by_name("assets/test/sounds/records/music_disc_1.ogg")
                .is_ok()
        );
        assert!(
            archive
                .by_name("assets/minecraft/items/music_disc_ward.json")
                .is_ok()
        );
    }
}
