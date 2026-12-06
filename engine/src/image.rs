//! Pure RGBA image container with decoding, transforms, and PNG encoding.

use std::io::Cursor;

use image::ImageEncoder;
use image::codecs::png::PngEncoder;

use crate::colour::Rgba;
use crate::error::EngineError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<Rgba>,
}

impl Image {
    pub fn new(width: u32, height: u32) -> Result<Self, EngineError> {
        let len = checked_pixel_count(width, height)?;

        Ok(Self {
            width,
            height,
            pixels: vec![Rgba::TRANSPARENT; len],
        })
    }

    pub fn from_pixels(
        width: u32,
        height: u32,
        pixels: Vec<Rgba>,
    ) -> Result<Self, EngineError> {
        let expected = checked_pixel_count(width, height)?;

        if pixels.len() != expected {
            return Err(EngineError::InvalidDimensions { width, height });
        }

        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, EngineError> {
        let decoded = image::load_from_memory(bytes)
            .map_err(|err| EngineError::ImageDecode(err.to_string()))?;

        let rgba = decoded.to_rgba8();
        let (width, height) = rgba.dimensions();
        let pixels = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| Rgba::new(c[0], c[1], c[2], c[3]))
            .collect();

        Self::from_pixels(width, height, pixels)
    }

    pub fn encode_png(&self) -> Result<Vec<u8>, EngineError> {
        let raw: Vec<u8> = self
            .pixels
            .iter()
            .flat_map(|p| [p.r, p.g, p.b, p.a])
            .collect();

        let mut out = Vec::new();
        let encoder = PngEncoder::new(Cursor::new(&mut out));

        encoder
            .write_image(
                &raw,
                self.width,
                self.height,
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|err| EngineError::ImageEncode(err.to_string()))?;

        Ok(out)
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[Rgba] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [Rgba] {
        &mut self.pixels
    }

    pub fn pixel(&self, x: u32, y: u32) -> Option<Rgba> {
        let idx = self.pixel_index(x, y)?;
        self.pixels.get(idx).copied()
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, pixel: Rgba) -> bool {
        let Some(idx) = self.pixel_index(x, y) else {
            return false;
        };

        if let Some(slot) = self.pixels.get_mut(idx) {
            *slot = pixel;
            return true;
        }

        false
    }

    pub fn crop_rect(
        &self,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
    ) -> Result<Self, EngineError> {
        if w == 0 || h == 0 || x + w > self.width || y + h > self.height {
            return Err(EngineError::InvalidCrop);
        }

        let mut out = Self::new(w, h)?;

        for dy in 0..h {
            for dx in 0..w {
                if let Some(px) = self.pixel(x + dx, y + dy) {
                    out.set_pixel(dx, dy, px);
                }
            }
        }

        Ok(out)
    }

    pub fn crop_aspect(
        &self,
        ratio_w: u32,
        ratio_h: u32,
    ) -> Result<Self, EngineError> {
        if ratio_w == 0 || ratio_h == 0 {
            return Err(EngineError::InvalidRatio {
                width: ratio_w,
                height: ratio_h,
            });
        }

        let target = f64::from(ratio_w) / f64::from(ratio_h);
        let current = f64::from(self.width) / f64::from(self.height);

        if (current - target).abs() < 0.001 {
            return Ok(self.clone());
        }

        let (new_w, new_h, x0, y0) = if current > target {
            let nw = ((f64::from(self.height) * target) as u32).max(1);
            (nw, self.height, (self.width - nw) / 2, 0)
        } else {
            let nh = ((f64::from(self.width) / target) as u32).max(1);
            (self.width, nh, 0, (self.height - nh) / 2)
        };

        self.crop_rect(x0, y0, new_w, new_h)
    }

    pub fn scale_nearest(
        &self,
        target_w: u32,
        target_h: u32,
    ) -> Result<Self, EngineError> {
        if target_w == 0 || target_h == 0 {
            return Err(EngineError::InvalidDimensions {
                width: target_w,
                height: target_h,
            });
        }

        let step_x = self.width as f32 / target_w as f32;
        let step_y = self.height as f32 / target_h as f32;
        let mut out = Self::new(target_w, target_h)?;

        for y in 0..target_h {
            let src_y = ((y as f32 * step_y) as u32).min(self.height - 1);

            for x in 0..target_w {
                let src_x = ((x as f32 * step_x) as u32).min(self.width - 1);

                if let Some(px) = self.pixel(src_x, src_y) {
                    out.set_pixel(x, y, px);
                }
            }
        }

        Ok(out)
    }

    pub fn rotate_cw(&self) -> Self {
        let mut pixels = vec![Rgba::TRANSPARENT; self.pixels.len()];

        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(px) = self.pixel(x, y) {
                    let nx = self.height - y - 1;
                    let ny = x;
                    let idx = (ny * self.height + nx) as usize;
                    pixels[idx] = px;
                }
            }
        }

        Self {
            width: self.height,
            height: self.width,
            pixels,
        }
    }

    pub fn rotate_ccw(&self) -> Self {
        let mut pixels = vec![Rgba::TRANSPARENT; self.pixels.len()];

        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(px) = self.pixel(x, y) {
                    let nx = y;
                    let ny = self.width - x - 1;
                    let idx = (ny * self.height + nx) as usize;
                    pixels[idx] = px;
                }
            }
        }

        Self {
            width: self.height,
            height: self.width,
            pixels,
        }
    }

    pub fn flip_h(&self) -> Self {
        let mut out = self.clone();

        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(px) = self.pixel(x, y) {
                    out.set_pixel(self.width - x - 1, y, px);
                }
            }
        }

        out
    }

    pub fn flip_v(&self) -> Self {
        let mut out = self.clone();

        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(px) = self.pixel(x, y) {
                    out.set_pixel(x, self.height - y - 1, px);
                }
            }
        }

        out
    }

    pub fn adjust_contrast_brightness(
        &self,
        contrast: f32,
        brightness: i32,
    ) -> Self {
        if (contrast - 1.0).abs() < f32::EPSILON && brightness == 0 {
            return self.clone();
        }

        let adjust = |v: u8| -> u8 {
            let shifted =
                (f32::from(v) - 128.0) * contrast + 128.0 + brightness as f32;
            shifted.clamp(0.0, 255.0) as u8
        };

        let pixels = self
            .pixels
            .iter()
            .map(|p| Rgba::new(adjust(p.r), adjust(p.g), adjust(p.b), p.a))
            .collect();

        Self {
            width: self.width,
            height: self.height,
            pixels,
        }
    }

    fn pixel_index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }

        Some((y as usize) * (self.width as usize) + (x as usize))
    }
}

fn checked_pixel_count(width: u32, height: u32) -> Result<usize, EngineError> {
    if width == 0 || height == 0 {
        return Err(EngineError::InvalidDimensions { width, height });
    }

    (width as usize)
        .checked_mul(height as usize)
        .ok_or(EngineError::InvalidDimensions { width, height })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn sample_image() -> Image {
        let mut im = Image::new(3, 2).unwrap();

        im.set_pixel(0, 0, Rgba::new(10, 20, 30, 255));
        im.set_pixel(1, 0, Rgba::new(40, 50, 60, 255));
        im.set_pixel(2, 1, Rgba::new(70, 80, 90, 255));
        im
    }

    #[test]
    fn four_cw_rotations_return_identity() {
        let im = sample_image();
        let rotated = im.rotate_cw().rotate_cw().rotate_cw().rotate_cw();

        assert_eq!(rotated, im);
    }

    #[test]
    fn cw_then_ccw_and_double_flip_are_identity() {
        let im = sample_image();

        assert_eq!(im.rotate_cw().rotate_ccw(), im);
        assert_eq!(im.flip_h().flip_h(), im);
        assert_eq!(im.flip_v().flip_v(), im);
    }

    #[test]
    fn png_roundtrip_preserves_pixels() {
        let im = sample_image();
        let png = im.encode_png().unwrap();
        let decoded = Image::from_bytes(&png).unwrap();

        assert_eq!(decoded, im);
    }

    #[test]
    fn crop_aspect_square_produces_equal_sides() {
        let im = Image::new(16, 9).unwrap();
        let cropped = im.crop_aspect(1, 1).unwrap();

        assert_eq!(cropped.width(), cropped.height());
        assert_eq!(cropped.width(), 9);
    }

    #[test]
    fn scale_nearest_produces_exact_dimensions() {
        let im = sample_image();
        let scaled = im.scale_nearest(16, 12).unwrap();

        assert_eq!(scaled.width(), 16);
        assert_eq!(scaled.height(), 12);
    }
}
