//! Deterministic seeded 3D Perlin noise with optional periodic wrapping.

pub fn noise3_seed(pos: [f32; 3], wrap: [i32; 3], seed: u64) -> f32 {
    let [x, y, z] = pos;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let iz = z.floor() as i32;

    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let fz = z - iz as f32;

    let u = fade(fx);
    let v = fade(fy);
    let w = fade(fz);

    let x0 = wrap_coord(ix, wrap[0]);
    let x1 = wrap_coord(ix + 1, wrap[0]);
    let y0 = wrap_coord(iy, wrap[1]);
    let y1 = wrap_coord(iy + 1, wrap[1]);
    let z0 = wrap_coord(iz, wrap[2]);
    let z1 = wrap_coord(iz + 1, wrap[2]);

    let c000 = grad([x0, y0, z0], [fx, fy, fz], seed);
    let c100 = grad([x1, y0, z0], [fx - 1.0, fy, fz], seed);
    let c010 = grad([x0, y1, z0], [fx, fy - 1.0, fz], seed);
    let c110 = grad([x1, y1, z0], [fx - 1.0, fy - 1.0, fz], seed);

    let c001 = grad([x0, y0, z1], [fx, fy, fz - 1.0], seed);
    let c101 = grad([x1, y0, z1], [fx - 1.0, fy, fz - 1.0], seed);
    let c011 = grad([x0, y1, z1], [fx, fy - 1.0, fz - 1.0], seed);
    let c111 = grad([x1, y1, z1], [fx - 1.0, fy - 1.0, fz - 1.0], seed);

    let x00 = lerp(c000, c100, u);
    let x10 = lerp(c010, c110, u);
    let x01 = lerp(c001, c101, u);
    let x11 = lerp(c011, c111, u);

    let y0_val = lerp(x00, x10, v);
    let y1_val = lerp(x01, x11, v);

    lerp(y0_val, y1_val, w).clamp(-1.0, 1.0)
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn wrap_coord(coord: i32, period: i32) -> i32 {
    if period > 0 {
        coord.rem_euclid(period)
    } else {
        coord
    }
}

fn hash_corner(corner: [i32; 3], seed: u64) -> u64 {
    let mut h = seed ^ 0x9e37_79b9_7f4a_7c15;

    for val in corner {
        h ^= (val as i64) as u64;
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 30;
    }

    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}

fn grad(corner: [i32; 3], offset: [f32; 3], seed: u64) -> f32 {
    let [dx, dy, dz] = offset;
    let hash = (hash_corner(corner, seed) % 12) as u8;

    match hash {
        0 => dx + dy,
        1 => -dx + dy,
        2 => dx - dy,
        3 => -dx - dy,
        4 => dx + dz,
        5 => -dx + dz,
        6 => dx - dz,
        7 => -dx - dz,
        8 => dy + dz,
        9 => -dy + dz,
        10 => dy - dz,
        _ => -dy - dz,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_deterministic_and_bounded() {
        for i in 0..50 {
            let p = [i as f32 * 0.37, i as f32 * 0.19, 0.5];
            let a = noise3_seed(p, [16, 16, 0], 42);
            let b = noise3_seed(p, [16, 16, 0], 42);

            assert_eq!(a, b);
            assert!((-1.0..=1.0).contains(&a));
        }
    }

    #[test]
    fn different_seeds_produce_different_noise() {
        let a = noise3_seed([1.3, 2.7, 0.0], [16, 16, 0], 1);
        let b = noise3_seed([1.3, 2.7, 0.0], [16, 16, 0], 2);

        assert_ne!(a, b);
    }

    #[test]
    fn periodic_wrap_matches_across_boundaries() {
        let a = noise3_seed([2.25, 3.5, 0.0], [16, 16, 0], 99);
        let b = noise3_seed([18.25, 19.5, 0.0], [16, 16, 0], 99);

        assert!((a - b).abs() < 1e-6);
    }
}
