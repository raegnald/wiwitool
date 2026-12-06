//! RGBA and HSV colour representations with blending and conversions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);
    pub const BLACK: Self = Self::new(0, 0, 0, 255);
    pub const WHITE: Self = Self::new(255, 255, 255, 255);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn blend(mut ca: Self, mut cb: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);

        if ca.a == 0 {
            ca.r = cb.r;
            ca.g = cb.g;
            ca.b = cb.b;
        }

        if cb.a == 0 {
            cb.r = ca.r;
            cb.g = ca.g;
            cb.b = ca.b;
        }

        let lerp_u8 = |a: u8, b: u8| -> u8 {
            let fa = f32::from(a);
            let fb = f32::from(b);
            (fa + (fb - fa) * t).round().clamp(0.0, 255.0) as u8
        };

        Self::new(
            lerp_u8(ca.r, cb.r),
            lerp_u8(ca.g, cb.g),
            lerp_u8(ca.b, cb.b),
            lerp_u8(ca.a, cb.a),
        )
    }
}

impl Default for Rgba {
    fn default() -> Self {
        Self::BLACK
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
    pub a: u8,
}

impl Hsv {
    pub const fn new(h: f32, s: f32, v: f32, a: u8) -> Self {
        Self { h, s, v, a }
    }
}

impl Default for Hsv {
    fn default() -> Self {
        Self::new(0.0, 0.0, 0.0, 255)
    }
}

impl From<Rgba> for Hsv {
    fn from(rgba: Rgba) -> Self {
        let fr = f32::from(rgba.r) / 255.0;
        let fg = f32::from(rgba.g) / 255.0;
        let fb = f32::from(rgba.b) / 255.0;

        let cmax = fr.max(fg).max(fb);
        let cmin = fr.min(fg).min(fb);
        let delta = cmax - cmin;

        if delta <= 0.0 {
            return Self::new(0.0, 0.0, cmax, rgba.a);
        }

        let s = delta / cmax;
        let mut h = if (cmax - fr).abs() < f32::EPSILON {
            60.0 * (((fg - fb) / delta).rem_euclid(6.0))
        } else if (cmax - fg).abs() < f32::EPSILON {
            60.0 * (((fb - fr) / delta) + 2.0)
        } else {
            60.0 * (((fr - fg) / delta) + 4.0)
        };

        if h < 0.0 {
            h += 360.0;
        }

        Self::new(h, s, cmax, rgba.a)
    }
}

impl From<Hsv> for Rgba {
    fn from(hsv: Hsv) -> Self {
        let c = hsv.v * hsv.s;
        let x = c * (1.0 - ((hsv.h / 60.0) % 2.0 - 1.0).abs());
        let m = hsv.v - c;

        let (fr, fg, fb) = if (0.0..60.0).contains(&hsv.h) {
            (c, x, 0.0)
        } else if (60.0..120.0).contains(&hsv.h) {
            (x, c, 0.0)
        } else if (120.0..180.0).contains(&hsv.h) {
            (0.0, c, x)
        } else if (180.0..240.0).contains(&hsv.h) {
            (0.0, x, c)
        } else if (240.0..300.0).contains(&hsv.h) {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };

        let to_u8 = |v: f32| -> u8 {
            ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8
        };

        Self::new(to_u8(fr), to_u8(fg), to_u8(fb), hsv.a)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn rgba_hsv_roundtrip_stays_within_one_unit() {
        let samples = [
            Rgba::new(0, 0, 0, 255),
            Rgba::new(255, 255, 255, 255),
            Rgba::new(200, 40, 90, 128),
            Rgba::new(35, 180, 220, 255),
            Rgba::new(144, 70, 0, 255),
        ];

        for orig in samples {
            let hsv = Hsv::from(orig);
            let back = Rgba::from(hsv);

            assert!(orig.r.abs_diff(back.r) <= 1);
            assert!(orig.g.abs_diff(back.g) <= 1);
            assert!(orig.b.abs_diff(back.b) <= 1);
            assert_eq!(orig.a, back.a);
        }
    }

    #[test]
    fn blend_endpoints_return_inputs() {
        let a = Rgba::new(10, 20, 30, 255);
        let b = Rgba::new(200, 100, 50, 120);

        assert_eq!(Rgba::blend(a, b, 0.0), a);
        assert_eq!(Rgba::blend(a, b, 1.0), b);
    }
}
