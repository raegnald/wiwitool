//! Painting domain types, pure renderers, and Minecraft pack generator.

use std::io::{Seek, Write};
use std::sync::{Arc, OnceLock};

use serde::Serialize;
use serde_json::{Value, json};

use crate::colour::{Hsv, Rgba};
use crate::error::EngineError;
use crate::image::Image;
use crate::log::LogSinkExt;
use crate::pack::{MinecraftId, Pack, PackContext};
use crate::perlin;
use crate::workspace::PaintingId;

const MAX_SIDE_BLOCKS: u32 = 16;
const DEFAULT_PIXELS_PER_BLOCK: u32 = 16;
const DEFAULT_FRAME_TINT: Rgba = Rgba::new(144, 70, 0, 255);
const PAINTING_ICON_TEMPLATE: &[u8] = include_bytes!("../assets/painting.png");

static ICON_TEMPLATE_CACHE: OnceLock<Result<Image, String>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PaintingRatio {
    Nearest,
    Fixed { width: u32, height: u32 },
}

impl PaintingRatio {
    pub const PREFERRED: [Self; 12] = [
        Self::Fixed {
            width: 1,
            height: 1,
        },
        Self::Fixed {
            width: 1,
            height: 2,
        },
        Self::Fixed {
            width: 2,
            height: 1,
        },
        Self::Fixed {
            width: 2,
            height: 2,
        },
        Self::Fixed {
            width: 2,
            height: 3,
        },
        Self::Fixed {
            width: 2,
            height: 4,
        },
        Self::Fixed {
            width: 3,
            height: 2,
        },
        Self::Fixed {
            width: 3,
            height: 3,
        },
        Self::Fixed {
            width: 3,
            height: 4,
        },
        Self::Fixed {
            width: 4,
            height: 2,
        },
        Self::Fixed {
            width: 4,
            height: 3,
        },
        Self::Fixed {
            width: 4,
            height: 4,
        },
    ];

    pub const REASONABLE: [Self; 16] = [
        Self::Fixed {
            width: 1,
            height: 1,
        },
        Self::Fixed {
            width: 1,
            height: 2,
        },
        Self::Fixed {
            width: 1,
            height: 3,
        },
        Self::Fixed {
            width: 1,
            height: 4,
        },
        Self::Fixed {
            width: 2,
            height: 1,
        },
        Self::Fixed {
            width: 2,
            height: 2,
        },
        Self::Fixed {
            width: 2,
            height: 3,
        },
        Self::Fixed {
            width: 2,
            height: 4,
        },
        Self::Fixed {
            width: 3,
            height: 1,
        },
        Self::Fixed {
            width: 3,
            height: 2,
        },
        Self::Fixed {
            width: 3,
            height: 3,
        },
        Self::Fixed {
            width: 3,
            height: 4,
        },
        Self::Fixed {
            width: 4,
            height: 1,
        },
        Self::Fixed {
            width: 4,
            height: 2,
        },
        Self::Fixed {
            width: 4,
            height: 3,
        },
        Self::Fixed {
            width: 4,
            height: 4,
        },
    ];

    pub fn new(width: u32, height: u32) -> Result<Self, EngineError> {
        let valid_w = (1..=MAX_SIDE_BLOCKS).contains(&width);
        let valid_h = (1..=MAX_SIDE_BLOCKS).contains(&height);

        if !valid_w || !valid_h {
            return Err(EngineError::InvalidRatio { width, height });
        }

        Ok(Self::Fixed { width, height })
    }

    pub fn nearest_to(width: u32, height: u32) -> Self {
        if width == 0 || height == 0 {
            return Self::Fixed {
                width: 1,
                height: 1,
            };
        }

        let target = f64::from(width) / f64::from(height);
        let mut best = Self::REASONABLE[0];
        let mut best_diff = f64::MAX;

        for candidate in Self::REASONABLE {
            let (cw, ch) = candidate.resolved(width, height);
            let diff = (target - f64::from(cw) / f64::from(ch)).abs();

            if diff < best_diff {
                best_diff = diff;
                best = candidate;
            }
        }

        best
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Nearest => Self::Nearest,
            Self::Fixed { width, height } => Self::Fixed {
                width: height,
                height: width,
            },
        }
    }

    pub fn resolved(self, image_width: u32, image_height: u32) -> (u32, u32) {
        match self {
            Self::Fixed { width, height } => (width, height),
            Self::Nearest => Self::nearest_to(image_width, image_height)
                .resolved(image_width, image_height),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl CropRect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Result<Self, EngineError> {
        let valid = x.is_finite()
            && y.is_finite()
            && w.is_finite()
            && h.is_finite()
            && x >= 0.0
            && y >= 0.0
            && w > 0.0
            && h > 0.0
            && x + w <= 1.000_001
            && y + h <= 1.000_001;

        if !valid {
            return Err(EngineError::InvalidCrop);
        }

        Ok(Self { x, y, w, h })
    }
}

impl Default for CropRect {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameGenerator {
    None,
    Procedural { seed: u64, tint: Rgba },
}

impl Default for FrameGenerator {
    fn default() -> Self {
        Self::Procedural {
            seed: 0,
            tint: DEFAULT_FRAME_TINT,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Painting {
    pub id: PaintingId,
    pub title: String,
    pub author: String,
    pub original_image: Arc<Image>,
    pub crop: CropRect,
    pub brightness: i32,
    pub contrast: f32,
    pub pixels_per_block: u32,
    pub ratios: Vec<PaintingRatio>,
    pub frame: FrameGenerator,
    pub placeable: bool,
    pub stonecutter_recipe: bool,
}

impl Painting {
    pub fn new(id: PaintingId, image: Image) -> Self {
        Self {
            id,
            title: String::new(),
            author: String::new(),
            original_image: Arc::new(image),
            crop: CropRect::default(),
            brightness: 0,
            contrast: 1.0,
            pixels_per_block: DEFAULT_PIXELS_PER_BLOCK,
            ratios: vec![PaintingRatio::Nearest],
            frame: FrameGenerator::default(),
            placeable: true,
            stonecutter_recipe: true,
        }
    }
}

pub fn render_cropped(painting: &Painting) -> Result<Image, EngineError> {
    let img = &painting.original_image;
    let x = ((painting.crop.x * f64::from(img.width())) as u32)
        .min(img.width().saturating_sub(1));
    let y = ((painting.crop.y * f64::from(img.height())) as u32)
        .min(img.height().saturating_sub(1));

    let w = ((painting.crop.w * f64::from(img.width())).round() as u32)
        .clamp(1, img.width() - x);
    let h = ((painting.crop.h * f64::from(img.height())).round() as u32)
        .clamp(1, img.height() - y);

    img.crop_rect(x, y, w, h)
}

pub fn render_painting(
    painting: &Painting,
    ratio: PaintingRatio,
) -> Result<Image, EngineError> {
    let cropped = render_cropped(painting)?;
    let (bw, bh) = ratio.resolved(cropped.width(), cropped.height());
    let ppb = painting.pixels_per_block.max(1);

    let aspect = cropped.crop_aspect(bw, bh)?;
    let scaled = aspect.scale_nearest(bw * ppb, bh * ppb)?;
    let mut adjusted = scaled
        .adjust_contrast_brightness(painting.contrast, painting.brightness);

    if let Some(frame) = render_frame(painting.frame, bw, bh, ppb)? {
        overlay_opaque(&mut adjusted, &frame);
    }

    Ok(adjusted)
}

pub fn render_icon(painting: &Painting) -> Result<Image, EngineError> {
    let template = icon_template()?;
    let cropped = render_cropped(painting)?;
    let aspect = cropped.crop_aspect(11, 8)?;
    let mini = aspect.scale_nearest(11, 8)?;

    let mut out = template.clone();

    for dy in 0..8 {
        for dx in 0..11 {
            if let Some(px) = mini.pixel(dx, dy) {
                out.set_pixel(3 + dx, 5 + dy, px);
            }
        }
    }

    Ok(out)
}

pub fn render_frame(
    frame: FrameGenerator,
    width_blocks: u32,
    height_blocks: u32,
    pixels_per_block: u32,
) -> Result<Option<Image>, EngineError> {
    let FrameGenerator::Procedural { seed, tint } = frame else {
        return Ok(None);
    };

    let pw = width_blocks * pixels_per_block.max(1);
    let ph = height_blocks * pixels_per_block.max(1);
    let border = (pixels_per_block / 16).max(1);
    let base = Hsv::from(tint);
    let mut out = Image::new(pw, ph)?;

    for y in 0..ph {
        for x in 0..pw {
            if !in_border(x, y, pw, ph, border) {
                continue;
            }

            let px = procedural_border_pixel(x, y, [pw, ph], base, seed);
            out.set_pixel(x, y, px);
        }
    }

    Ok(Some(out))
}

fn in_border(x: u32, y: u32, pw: u32, ph: u32, border: u32) -> bool {
    y < border || y >= ph - border || x < border || x >= pw - border
}

fn procedural_border_pixel(
    x: u32,
    y: u32,
    dims: [u32; 2],
    base: Hsv,
    seed: u64,
) -> Rgba {
    const AMPLITUDE: f32 = 0.25;
    const POWER: i32 = 4;

    let wrap = 1_i32 << POWER;
    let scale = (1_u32 << POWER) as f32;
    let px = (scale * x as f32) / dims[0] as f32;
    let py = (scale * y as f32) / dims[1] as f32;

    let delta =
        AMPLITUDE * perlin::noise3_seed([px, py, 0.0], [wrap, wrap, 0], seed);

    let mut tinted = base;
    tinted.v = (tinted.v + delta).clamp(0.0, 1.0);
    Rgba::from(tinted)
}

fn overlay_opaque(dst: &mut Image, overlay: &Image) {
    for y in 0..dst.height().min(overlay.height()) {
        for x in 0..dst.width().min(overlay.width()) {
            if let Some(px) = overlay.pixel(x, y)
                && px.a != 0
            {
                dst.set_pixel(x, y, px);
            }
        }
    }
}

fn icon_template() -> Result<&'static Image, EngineError> {
    let cached = ICON_TEMPLATE_CACHE.get_or_init(|| {
        let im = Image::from_bytes(PAINTING_ICON_TEMPLATE)
            .map_err(|err| err.to_string())?;

        if im.width() != 16 || im.height() != 16 {
            return Err("painting.png template is not 16x16".to_owned());
        }

        Ok(im)
    });

    cached
        .as_ref()
        .map_err(|msg| EngineError::ImageDecode(msg.clone()))
}

pub struct PaintingsPack<'a> {
    namespace: String,
    paintings: &'a [Painting],
}

impl<'a> PaintingsPack<'a> {
    pub fn new(
        namespace: impl Into<String>,
        paintings: &'a [Painting],
    ) -> Self {
        Self {
            namespace: namespace.into(),
            paintings,
        }
    }
}

impl Pack for PaintingsPack<'_> {
    fn name(&self) -> &'static str {
        "paintings"
    }

    fn is_enabled(&self) -> bool {
        !self.paintings.is_empty()
    }

    fn write_data<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError> {
        let ns = MinecraftId::sanitize_namespace(&self.namespace)?;

        ctx.log.info(
            "paintings",
            format!(
                "Writing {} paintings data in '{ns}'",
                self.paintings.len()
            ),
        );

        write_placeable_tag(ctx, &ns, self.paintings)?;

        for painting in self.paintings {
            write_painting_data(ctx, &ns, painting)?;
        }

        Ok(())
    }

    fn write_resource<W: Write + Seek>(
        &self,
        ctx: &mut PackContext<'_, W>,
    ) -> Result<(), EngineError> {
        let ns = MinecraftId::sanitize_namespace(&self.namespace)?;

        for painting in self.paintings {
            write_painting_resources(ctx, &ns, painting)?;
        }

        write_painting_item_select(ctx, &ns, self.paintings)
    }
}

#[derive(Serialize)]
struct ItemSelectModel {
    model: SelectBody,
}

#[derive(Serialize)]
struct SelectBody {
    #[serde(rename = "type")]
    model_type: &'static str,
    property: &'static str,
    component: &'static str,
    cases: Vec<SelectCase>,
    fallback: ModelRef,
}

#[derive(Serialize)]
struct SelectCase {
    when: String,
    model: ModelRef,
}

#[derive(Serialize)]
struct ModelRef {
    #[serde(rename = "type")]
    model_type: &'static str,
    model: String,
}

fn variant_slug(painting: &Painting, ratio: PaintingRatio) -> String {
    let img = &painting.original_image;
    let (w, h) = ratio.resolved(img.width(), img.height());

    format!("{}_{w}x{h}", painting.id)
}

fn write_placeable_tag<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    paintings: &[Painting],
) -> Result<(), EngineError> {
    let mut values = Vec::new();

    for painting in paintings.iter().filter(|p| p.placeable) {
        for &ratio in &painting.ratios {
            let slug = variant_slug(painting, ratio);
            values.push(MinecraftId::new(ns, &slug)?.to_string());
        }
    }

    ctx.writer.write_json(
        "data/minecraft/tags/painting_variant/placeable.json",
        &json!({ "replace": false, "values": values }),
    )
}

fn write_painting_data<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    painting: &Painting,
) -> Result<(), EngineError> {
    let img = &painting.original_image;

    for &ratio in &painting.ratios {
        let (w, h) = ratio.resolved(img.width(), img.height());
        let slug = format!("{}_{w}x{h}", painting.id);
        let variant_id = MinecraftId::new(ns, &slug)?.to_string();

        let variant_path = format!("data/{ns}/painting_variant/{slug}.json");
        let variant_json = variant_json(&variant_id, painting, w, h);
        ctx.writer.write_json(&variant_path, &variant_json)?;

        if painting.stonecutter_recipe {
            let recipe_path = format!("data/{ns}/recipe/{slug}_recipe.json");
            let recipe = stonecutting_recipe(&variant_id);
            ctx.writer.write_json(&recipe_path, &recipe)?;
        }
    }

    Ok(())
}

fn variant_json(
    asset_id: &str,
    painting: &Painting,
    width: u32,
    height: u32,
) -> Value {
    json!({
        "asset_id": asset_id,
        "width": width,
        "height": height,
        "title": [{ "text": format!("{} ({width}:{height})", painting.title) }],
        "author": [{ "text": painting.author }],
    })
}

fn stonecutting_recipe(variant_id: &str) -> Value {
    json!({
        "type": "minecraft:stonecutting",
        "ingredient": "minecraft:painting",
        "result": {
            "id": "minecraft:painting",
            "components": {
                "minecraft:painting/variant": variant_id,
            },
            "count": 1,
        },
    })
}

fn write_painting_resources<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    painting: &Painting,
) -> Result<(), EngineError> {
    let icon_png = render_icon(painting)?.encode_png()?;

    for &ratio in &painting.ratios {
        let slug = variant_slug(painting, ratio);
        let tex_png = render_painting(painting, ratio)?.encode_png()?;

        ctx.writer.write_stored(
            &format!("assets/{ns}/textures/painting/{slug}.png"),
            &tex_png,
        )?;
        ctx.writer.write_stored(
            &format!("assets/{ns}/textures/item/{slug}.png"),
            &icon_png,
        )?;

        let item_id = MinecraftId::item(ns, &slug)?.to_string();
        ctx.writer.write_json(
            &format!("assets/{ns}/models/item/{slug}.json"),
            &json!({
                "parent": "minecraft:item/generated",
                "textures": { "layer0": item_id },
            }),
        )?;
    }

    Ok(())
}

fn write_painting_item_select<W: Write + Seek>(
    ctx: &mut PackContext<'_, W>,
    ns: &str,
    paintings: &[Painting],
) -> Result<(), EngineError> {
    let mut cases = Vec::new();

    for painting in paintings {
        for &ratio in &painting.ratios {
            let slug = variant_slug(painting, ratio);
            cases.push(SelectCase {
                when: MinecraftId::new(ns, &slug)?.to_string(),
                model: ModelRef {
                    model_type: "minecraft:model",
                    model: MinecraftId::item(ns, &slug)?.to_string(),
                },
            });
        }
    }

    let select = ItemSelectModel {
        model: SelectBody {
            model_type: "minecraft:select",
            property: "minecraft:component",
            component: "minecraft:painting/variant",
            cases,
            fallback: ModelRef {
                model_type: "minecraft:model",
                model: "minecraft:item/painting".to_owned(),
            },
        },
    };

    ctx.writer
        .write_json("assets/minecraft/items/painting.json", &select)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::io::{Cursor, Read};

    use zip::ZipArchive;

    use super::*;
    use crate::log::RingLog;
    use crate::pack::PackWriter;

    fn sample_painting(id: u64) -> Painting {
        let im = Image::new(64, 32).unwrap();
        let mut p = Painting::new(PaintingId(id), im);

        p.title = "Sunset".to_owned();
        p.author = "Alex".to_owned();
        p
    }

    #[test]
    fn ratio_validates_bounds_and_matches_nearest() {
        assert!(PaintingRatio::new(0, 1).is_err());
        assert!(PaintingRatio::new(17, 1).is_err());
        assert!(PaintingRatio::new(4, 3).is_ok());

        assert_eq!(
            PaintingRatio::nearest_to(100, 100),
            PaintingRatio::Fixed {
                width: 1,
                height: 1
            }
        );
        assert_eq!(
            PaintingRatio::nearest_to(200, 100),
            PaintingRatio::Fixed {
                width: 2,
                height: 1
            }
        );
    }

    #[test]
    fn render_painting_and_icon_produce_exact_dimensions() {
        let p = sample_painting(0);
        let rendered = render_painting(&p, PaintingRatio::Nearest).unwrap();

        assert_eq!(rendered.width(), 32);
        assert_eq!(rendered.height(), 16);

        let icon = render_icon(&p).unwrap();

        assert_eq!(icon.width(), 16);
        assert_eq!(icon.height(), 16);
    }

    #[test]
    fn procedural_frame_is_deterministic_and_none_is_noop() {
        let a = render_frame(FrameGenerator::default(), 2, 1, 16)
            .unwrap()
            .unwrap();
        let b = render_frame(FrameGenerator::default(), 2, 1, 16)
            .unwrap()
            .unwrap();

        assert_eq!(a, b);
        assert!(
            render_frame(FrameGenerator::None, 2, 1, 16)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn paintings_pack_respects_placeable_and_stonecutter_flags() {
        let mut hidden = sample_painting(0);
        hidden.placeable = false;
        hidden.stonecutter_recipe = false;

        let visible = sample_painting(1);
        let list = [hidden, visible];
        let pack = PaintingsPack::new("Test", &list);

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
                .by_name("data/test/recipe/painting_0_2x1_recipe.json")
                .is_err()
        );
        assert!(
            archive
                .by_name("data/test/recipe/painting_1_2x1_recipe.json")
                .is_ok()
        );

        let mut placeable_text = String::new();
        archive
            .by_name("data/minecraft/tags/painting_variant/placeable.json")
            .unwrap()
            .read_to_string(&mut placeable_text)
            .unwrap();

        assert!(!placeable_text.contains("painting_0"));
        assert!(placeable_text.contains("painting_1"));
    }
}
