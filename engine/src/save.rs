//! Versioned .wiwi ZIP project persistence with SHA-256 blob deduplication.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Seek, Write};
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::audio::AudioChannels;
use crate::colour::Rgba;
use crate::error::EngineError;
use crate::image::Image;
use crate::music_discs::MusicDisc;
use crate::pack::PackWriter;
use crate::paintings::{CropRect, FrameGenerator, Painting, PaintingRatio};
use crate::workspace::{DiscId, PaintingId, Workspace, WorkspaceParts};

pub const SAVE_FORMAT_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct ProjectManifest {
    version: u32,
    name: String,
    icon_blob: Option<String>,
    export_count: u32,
    next_painting_id: u64,
    next_disc_id: u64,
    paintings_namespace: Option<String>,
    music_discs_namespace: Option<String>,
    invisible_item_frames: bool,
    iif_namespace: Option<String>,
    paintings: Vec<SavedPainting>,
    music_discs: Vec<SavedDisc>,
}

#[derive(Serialize, Deserialize)]
struct SavedPainting {
    id: u64,
    title: String,
    author: String,
    image_blob: String,
    crop: [f64; 4],
    brightness: i32,
    contrast: f32,
    pixels_per_block: u32,
    ratios: Vec<SavedRatio>,
    frame: SavedFrame,
    placeable: bool,
    stonecutter_recipe: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SavedRatio {
    Nearest,
    Fixed { width: u32, height: u32 },
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SavedFrame {
    None,
    Procedural { seed: u64, tint: [u8; 4] },
}

#[derive(Serialize, Deserialize)]
struct SavedDisc {
    id: u64,
    title: String,
    artist: String,
    comparator_output: u8,
    cover_blob: Option<String>,
    original_cover_blob: Option<String>,
    cover_modified: bool,
    ogg_blob: Option<String>,
    encoded_channels: SavedChannels,
    waveform: Vec<f32>,
    sample_rate: u32,
    duration_seconds: f32,
    trim_start: Option<f32>,
    trim_end: Option<f32>,
    silence_gap: f32,
    channels: SavedChannels,
    stonecutter_recipe: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SavedChannels {
    Mono,
    Stereo,
}

pub fn save_wiwi<W: Write + Seek>(
    ws: &Workspace,
    writer: W,
) -> Result<W, EngineError> {
    let mut pack = PackWriter::new(writer);
    let mut written_blobs = HashSet::new();

    let icon_blob = match ws.icon() {
        Some(img) => Some(store_image(&mut pack, &mut written_blobs, img)?),
        None => None,
    };

    let paintings = ws
        .paintings()
        .iter()
        .map(|p| save_painting(&mut pack, &mut written_blobs, p))
        .collect::<Result<Vec<_>, _>>()?;

    let music_discs = ws
        .music_discs()
        .iter()
        .map(|d| save_disc(&mut pack, &mut written_blobs, d))
        .collect::<Result<Vec<_>, _>>()?;

    let manifest = ProjectManifest {
        version: SAVE_FORMAT_VERSION,
        name: ws.name().to_owned(),
        icon_blob,
        export_count: ws.export_count(),
        next_painting_id: ws.next_painting_id(),
        next_disc_id: ws.next_disc_id(),
        paintings_namespace: ws.paintings_namespace().map(str::to_owned),
        music_discs_namespace: ws.music_discs_namespace().map(str::to_owned),
        invisible_item_frames: ws.invisible_item_frames(),
        iif_namespace: ws.iif_namespace().map(str::to_owned),
        paintings,
        music_discs,
    };

    pack.write_json("project.json", &manifest)?;
    pack.finish()
}

pub fn load_wiwi<R: Read + Seek>(reader: R) -> Result<Workspace, EngineError> {
    let mut archive = ZipArchive::new(reader)
        .map_err(|err| EngineError::Archive(err.to_string()))?;

    let manifest = read_manifest(&mut archive)?;

    if manifest.version != SAVE_FORMAT_VERSION {
        return Err(EngineError::UnsupportedSaveVersion(manifest.version));
    }

    let mut image_cache = HashMap::new();
    let mut bytes_cache = HashMap::new();

    let icon = manifest
        .icon_blob
        .as_deref()
        .map(|b| load_image(&mut archive, &mut image_cache, b))
        .transpose()?;

    let paintings = manifest
        .paintings
        .into_iter()
        .map(|p| load_painting(&mut archive, &mut image_cache, p))
        .collect::<Result<Vec<_>, _>>()?;

    let music_discs = manifest
        .music_discs
        .into_iter()
        .map(|d| load_disc(&mut archive, &mut image_cache, &mut bytes_cache, d))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(Workspace::from_parts(WorkspaceParts {
        name: manifest.name,
        icon,
        export_count: manifest.export_count,
        next_painting_id: manifest.next_painting_id,
        next_disc_id: manifest.next_disc_id,
        paintings,
        music_discs,
        paintings_namespace: manifest.paintings_namespace,
        music_discs_namespace: manifest.music_discs_namespace,
        invisible_item_frames: manifest.invisible_item_frames,
        iif_namespace: manifest.iif_namespace,
    }))
}

fn save_painting<W: Write + Seek>(
    pack: &mut PackWriter<W>,
    written: &mut HashSet<String>,
    p: &Painting,
) -> Result<SavedPainting, EngineError> {
    let image_blob = store_image(pack, written, &p.original_image)?;

    let ratios = p
        .ratios
        .iter()
        .map(|r| match r {
            PaintingRatio::Nearest => SavedRatio::Nearest,
            PaintingRatio::Fixed { width, height } => SavedRatio::Fixed {
                width: *width,
                height: *height,
            },
        })
        .collect();

    let frame = match p.frame {
        FrameGenerator::None => SavedFrame::None,
        FrameGenerator::Procedural { seed, tint } => SavedFrame::Procedural {
            seed,
            tint: [tint.r, tint.g, tint.b, tint.a],
        },
    };

    Ok(SavedPainting {
        id: p.id.0,
        title: p.title.clone(),
        author: p.author.clone(),
        image_blob,
        crop: [p.crop.x, p.crop.y, p.crop.w, p.crop.h],
        brightness: p.brightness,
        contrast: p.contrast,
        pixels_per_block: p.pixels_per_block,
        ratios,
        frame,
        placeable: p.placeable,
        stonecutter_recipe: p.stonecutter_recipe,
    })
}

fn save_disc<W: Write + Seek>(
    pack: &mut PackWriter<W>,
    written: &mut HashSet<String>,
    d: &MusicDisc,
) -> Result<SavedDisc, EngineError> {
    let cover_blob = d
        .cover
        .as_ref()
        .map(|img| store_image(pack, written, img))
        .transpose()?;

    let original_cover_blob = d
        .original_cover
        .as_ref()
        .map(|img| store_image(pack, written, img))
        .transpose()?;

    let ogg_blob = if d.ogg_data.is_empty() {
        None
    } else {
        Some(store_blob(pack, written, "ogg", &d.ogg_data)?)
    };

    Ok(SavedDisc {
        id: d.id.0,
        title: d.title.clone(),
        artist: d.artist.clone(),
        comparator_output: d.comparator_output,
        cover_blob,
        original_cover_blob,
        cover_modified: d.cover_modified,
        ogg_blob,
        encoded_channels: to_saved_channels(d.encoded_channels),
        waveform: d.waveform.to_vec(),
        sample_rate: d.sample_rate,
        duration_seconds: d.duration_seconds,
        trim_start: d.trim_start,
        trim_end: d.trim_end,
        silence_gap: d.silence_gap,
        channels: to_saved_channels(d.channels),
        stonecutter_recipe: d.stonecutter_recipe,
    })
}

fn store_image<W: Write + Seek>(
    pack: &mut PackWriter<W>,
    written: &mut HashSet<String>,
    image: &Image,
) -> Result<String, EngineError> {
    let png = image.encode_png()?;
    store_blob(pack, written, "png", &png)
}

fn store_blob<W: Write + Seek>(
    pack: &mut PackWriter<W>,
    written: &mut HashSet<String>,
    ext: &str,
    bytes: &[u8],
) -> Result<String, EngineError> {
    let hash = hex_sha256(bytes);
    let path = format!("blobs/{hash}.{ext}");

    if written.insert(path.clone()) {
        pack.write_stored(&path, bytes)?;
    }

    Ok(path)
}

fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);

    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }

    out
}

fn read_manifest<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
) -> Result<ProjectManifest, EngineError> {
    let file = archive
        .by_name("project.json")
        .map_err(|err| EngineError::Archive(err.to_string()))?;

    serde_json::from_reader(file)
        .map_err(|err| EngineError::Serialization(err.to_string()))
}

fn load_image<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    cache: &mut HashMap<String, Arc<Image>>,
    path: &str,
) -> Result<Arc<Image>, EngineError> {
    if let Some(cached) = cache.get(path) {
        return Ok(Arc::clone(cached));
    }

    let raw = read_blob(archive, path)?;
    let img = Arc::new(Image::from_bytes(&raw)?);

    cache.insert(path.to_owned(), Arc::clone(&img));
    Ok(img)
}

fn load_bytes<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    cache: &mut HashMap<String, Arc<[u8]>>,
    path: &str,
) -> Result<Arc<[u8]>, EngineError> {
    if let Some(cached) = cache.get(path) {
        return Ok(Arc::clone(cached));
    }

    let raw: Arc<[u8]> = Arc::from(read_blob(archive, path)?);

    cache.insert(path.to_owned(), Arc::clone(&raw));
    Ok(raw)
}

fn read_blob<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    path: &str,
) -> Result<Vec<u8>, EngineError> {
    let mut file = archive
        .by_name(path)
        .map_err(|_| EngineError::MissingBlob(path.to_owned()))?;

    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    Ok(buf)
}

fn load_painting<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    cache: &mut HashMap<String, Arc<Image>>,
    s: SavedPainting,
) -> Result<Painting, EngineError> {
    let original_image = load_image(archive, cache, &s.image_blob)?;
    let crop = CropRect::new(s.crop[0], s.crop[1], s.crop[2], s.crop[3])?;

    let ratios = s
        .ratios
        .into_iter()
        .map(|r| match r {
            SavedRatio::Nearest => Ok(PaintingRatio::Nearest),
            SavedRatio::Fixed { width, height } => {
                PaintingRatio::new(width, height)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;

    let frame = match s.frame {
        SavedFrame::None => FrameGenerator::None,
        SavedFrame::Procedural { seed, tint } => FrameGenerator::Procedural {
            seed,
            tint: Rgba::new(tint[0], tint[1], tint[2], tint[3]),
        },
    };

    Ok(Painting {
        id: PaintingId(s.id),
        title: s.title,
        author: s.author,
        original_image,
        crop,
        brightness: s.brightness,
        contrast: s.contrast,
        pixels_per_block: s.pixels_per_block,
        ratios,
        frame,
        placeable: s.placeable,
        stonecutter_recipe: s.stonecutter_recipe,
    })
}

fn load_disc<R: Read + Seek>(
    archive: &mut ZipArchive<R>,
    images: &mut HashMap<String, Arc<Image>>,
    bytes: &mut HashMap<String, Arc<[u8]>>,
    s: SavedDisc,
) -> Result<MusicDisc, EngineError> {
    let cover = s
        .cover_blob
        .as_deref()
        .map(|b| load_image(archive, images, b))
        .transpose()?;

    let original_cover = s
        .original_cover_blob
        .as_deref()
        .map(|b| load_image(archive, images, b))
        .transpose()?;

    let ogg_data = match s.ogg_blob.as_deref() {
        Some(b) => load_bytes(archive, bytes, b)?,
        None => Arc::from([]),
    };

    Ok(MusicDisc {
        id: DiscId(s.id),
        title: s.title,
        artist: s.artist,
        comparator_output: s.comparator_output,
        cover,
        original_cover,
        cover_modified: s.cover_modified,
        ogg_data,
        encoded_channels: from_saved_channels(s.encoded_channels),
        waveform: Arc::from(s.waveform),
        sample_rate: s.sample_rate,
        duration_seconds: s.duration_seconds,
        trim_start: s.trim_start,
        trim_end: s.trim_end,
        silence_gap: s.silence_gap,
        channels: from_saved_channels(s.channels),
        stonecutter_recipe: s.stonecutter_recipe,
    })
}

fn to_saved_channels(ch: AudioChannels) -> SavedChannels {
    match ch {
        AudioChannels::Mono => SavedChannels::Mono,
        AudioChannels::Stereo => SavedChannels::Stereo,
    }
}

fn from_saved_channels(ch: SavedChannels) -> AudioChannels {
    match ch {
        SavedChannels::Mono => AudioChannels::Mono,
        SavedChannels::Stereo => AudioChannels::Stereo,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::io::Cursor;

    use serde_json::json;

    use super::*;

    #[test]
    fn wiwi_roundtrip_preserves_workspace_and_deduplicates_blobs() {
        let mut ws = Workspace::new("My Project");
        let shared = Image::new(16, 16).unwrap();

        ws.set_icon(shared.clone()).unwrap();
        ws.set_invisible_item_frames(true);
        ws.set_paintings_namespace(Some("custom_art")).unwrap();

        let p0 = ws.add_painting(shared.clone());
        let _p1 = ws.add_painting(shared);

        ws.set_painting_title(p0, "Starry").unwrap();

        let d0 = ws.add_music_disc();
        ws.set_disc_title(d0, "Track 1").unwrap();
        ws.set_disc_channels(d0, AudioChannels::Stereo).unwrap();

        let cursor = save_wiwi(&ws, Cursor::new(Vec::new())).unwrap();
        let archive = ZipArchive::new(cursor.clone()).unwrap();

        let blob_count = archive
            .file_names()
            .filter(|name| name.starts_with("blobs/"))
            .count();

        assert_eq!(blob_count, 2);

        let loaded = load_wiwi(Cursor::new(cursor.into_inner())).unwrap();

        assert_eq!(loaded, ws);
    }

    #[test]
    fn load_rejects_unsupported_save_version() {
        let mut writer = PackWriter::new(Cursor::new(Vec::new()));

        writer
            .write_json(
                "project.json",
                &json!({
                    "version": 999,
                    "name": "future",
                    "icon_blob": null,
                    "export_count": 0,
                    "next_painting_id": 0,
                    "next_disc_id": 0,
                    "paintings_namespace": null,
                    "music_discs_namespace": null,
                    "invisible_item_frames": false,
                    "iif_namespace": null,
                    "paintings": [],
                    "music_discs": [],
                }),
            )
            .unwrap();

        let bytes = writer.finish().unwrap().into_inner();
        let err = load_wiwi(Cursor::new(bytes)).unwrap_err();

        assert!(matches!(err, EngineError::UnsupportedSaveVersion(999)));
    }
}
