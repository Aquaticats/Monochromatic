//! How the land is packed into patches for the graphics card.
//!
//! What:
//!     The `Terrain` methods `half_heights`,
//!     `pack_shade`,
//!     `pack_colour`,
//!     `pack` and `pack_normals`:
//!     cutting heights,
//!     shadows,
//!     colours,
//!     normals and building ids into small texture patches with their mip levels.
//! Why:
//!     The map changes during a game,
//!     and the renderer uploads only the blocks that changed;
//!     these methods turn the height,
//!     colour and sky arrays into the bytes those uploads carry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Terrain.prototype methods: halfHeights, packShade, packColour, pack, packNormals
//! ```

/// What:
///     `super::land_types_and_measures::*` brings the shared land names used here into scope:
///     `Terrain`,
///     the `Patch` and `Tex` records,
///     `HALF`,
///     `CELLS`,
///     `MAP_W`,
///     `RING`,
///     `WATER` and `H_SCALE`.
/// Why:
///     These methods read the `Terrain` arrays and build `Patch` values for the texture kinds in `Tex`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as landTypes from './land_types_and_measures';
/// ```
use super::land_types_and_measures::*;
/// What:
///     `super::smaller_copies_and_halves::*` brings the mip helper names used here into scope:
///     `HEIGHT_MIPS` and `MAP_MIPS`,
///     `smaller`,
///     `half_colour`,
///     `half_plain` and `half_float`.
/// Why:
///     Packing stops at these mip counts and builds every smaller copy with `smaller` and its averaging functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as smallerCopies from './smaller_copies_and_halves';
/// ```
use super::smaller_copies_and_halves::*;
/// What:
///     `lerp` is the linear blend helper from `super::noise` that returns `a` at 0 and `b` at 1.
/// Why:
///     `pack_normals` interpolates open-sky values between four cell samples with `lerp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lerp } from './noise';
/// ```
use super::super::noise::lerp;

/// What:
///     The `impl Terrain` block packs the land into texture patches:
///     height stretches,
///     shadow stretches,
///     colour blocks,
///     full map blocks and normal blocks,
///     each with its smaller copies.
/// Why:
///     The renderer uploads only the blocks that changed,
///     and these methods produce their packed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Terrain {
///   halfHeights(from: bigint, rows: number): number[];
///   static packShade(tex: Tex, level: number[], lo: bigint, out: Patch[]): void;
///   packColour(x0: number, x1: number, y0: number, y1: number, out: Patch[]): void;
///   pack(x0: number, x1: number, y0: number, y1: number, out: Patch[]): void;
///   packNormals(x0: number, x1: number, y0: number, y1: number, out: Patch[]): void;
/// }
/// ```
impl Terrain {
    /// The heights of a stretch of the map,
    /// two samples for each unit.
    /// Rows before the start and past the end repeat the first and the last one.
    pub fn half_heights(&self, from: i64, rows: usize) -> Vec<u16> {
        let last = self.rows as i64 / 2 - 1;
        let mut out = Vec::with_capacity(rows * HALF);
        for y in from..from + rows as i64 {
            let r = y.clamp(0, last) as usize * 2 * MAP_W;
            out.extend(self.h[r..r + MAP_W].iter().step_by(2));
        }
        return out
    }

    /// Pack shadows for one stretch of the ring,
    /// `lo` rows from the start.
    /// Heights in units.
    pub fn pack_shade(tex: Tex, mut level: Vec<f32>, lo: i64, out: &mut Vec<Patch>) {
        let (mut w, mut h) = (HALF, level.len() / HALF);
        let mut at = lo.rem_euclid(RING as i64 / 2) as usize;
        for mip in 0..MAP_MIPS {
            // The ring starts over at its end.
            let first = (RING / 2 >> mip) - at;
            for (a, b, y) in [(0, first.min(h), at), (first.min(h), h, 0)] {
                if b > a {
                    let data = level[a * w..b * w].iter().flat_map(|&v| return half_float(v).to_le_bytes()).collect();
                    out.push(Patch { tex, mip: mip as u32, x: 0, y: y as u32, w: w as u32, h: (b - a) as u32, data });
                }
            }
            let (nw, nh) = (w / 2, h / 2);
            if mip + 1 < MAP_MIPS {
                let mut next = Vec::with_capacity(nw * nh);
                for j in 0..nh {
                    let (even_row, odd_row) = (&level[j * 2 * w..][..w], &level[(j * 2 + 1) * w..][..w]);
                    let (even_pairs, _) = even_row.as_chunks::<2>();
                    let (odd_pairs, _) = odd_row.as_chunks::<2>();
                    next.extend(even_pairs.iter().zip(odd_pairs).map(|(even_pair, odd_pair)| return (even_pair[0] + even_pair[1] + odd_pair[0] + odd_pair[1]) * 0.25));
                }
                level = next;
            }
            (w, h, at) = (nw, nh, at / 2);
        }
    }

    // --- Packing for the graphics card -------------------------------------------------------

    /// Pack only the colours of a block,
    /// given in half units.
    /// It grows so its smaller copies line up.
    pub fn pack_colour(&self, x0: usize, x1: usize, y0: usize, y1: usize, out: &mut Vec<Patch>) {
        /// What:
        ///     `T` is the tile size in half-unit colour samples that one mip level covers at the finest level.
        /// Why:
        ///     Colour blocks grow to whole tiles so every smaller copy lines up with the tile boundaries.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const T = 1 << (MAP_MIPS - 1);
        /// ```
        const T: usize = 1 << (MAP_MIPS - 1);
        let (tile_x0, tile_x1) = (x0 / T * T, x1.next_multiple_of(T).min(HALF));
        let (tile_y0, tile_y1) = (y0 / T * T, y1.next_multiple_of(T).min(self.rows / 2 / T * T));
        if tile_x1 <= tile_x0 || tile_y1 <= tile_y0 {
            return;
        }
        let mut tile_data = Vec::with_capacity((tile_x1 - tile_x0) * (tile_y1 - tile_y0) * 4);
        for y in tile_y0..tile_y1 {
            tile_data.extend(self.col[y * HALF + tile_x0..y * HALF + tile_x1].iter().flatten());
        }
        smaller(Tex::Colour, tile_x0, tile_y0 % (RING / 2), tile_x1 - tile_x0, tile_y1 - tile_y0, tile_data, half_colour, out);
    }

    /// Pack a block of the map.
    /// The block grows to whole 64-cell tiles so every mip level lines up.
    pub fn pack(&self, x0: usize, x1: usize, y0: usize, y1: usize, out: &mut Vec<Patch>) {
        /// What:
        ///     `T` is the tile size in height cells that one mip level covers at the finest level.
        /// Why:
        ///     Height blocks grow to whole 64-cell tiles so every mip level lines up.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const T = 1 << (HEIGHT_MIPS - 1);
        /// ```
        const T: usize = 1 << (HEIGHT_MIPS - 1);
        let tile_x0 = x0 / T * T;
        let tile_x1 = x1.next_multiple_of(T).min(MAP_W);
        let tile_y0 = y0 / T * T;
        let tile_y1 = y1.next_multiple_of(T).min(self.rows / T * T);
        if tile_y1 <= tile_y0 || tile_x1 <= tile_x0 {
            return;
        }
        let (w, hh) = (tile_x1 - tile_x0, tile_y1 - tile_y0);
        let at = |x: usize, y: usize| return self.h[y.min(self.rows - 1) * MAP_W + x.min(MAP_W - 1)];
        let ring = |y: usize, div: usize| return ((y % RING) / div) as u32;

        // Heights: exact value, and the highest corner of the cell for skipping ahead.
        let floor = (WATER * H_SCALE) as u16;
        let mut level: Vec<u16> = Vec::with_capacity(w * hh);
        let mut height_data = Vec::with_capacity(w * hh * 4);
        for y in tile_y0..tile_y1 {
            for x in tile_x0..tile_x1 {
                let h = at(x, y);
                let m = h.max(at(x + 1, y)).max(at(x, y + 1)).max(at(x + 1, y + 1)).max(floor);
                level.push(m);
                height_data.extend_from_slice(&h.to_le_bytes());
                height_data.extend_from_slice(&m.to_le_bytes());
            }
        }
        out.push(Patch { tex: Tex::Height, mip: 0, x: tile_x0 as u32, y: ring(tile_y0, 1), w: w as u32, h: hh as u32, data: height_data });
        let (mut lw, mut lh) = (w, hh);
        for mip in 1..HEIGHT_MIPS {
            let (nw, nh) = (lw / 2, lh / 2);
            let mut next = Vec::with_capacity(nw * nh);
            let mut mip_data = Vec::with_capacity(nw * nh * 4);
            for y in 0..nh {
                for x in 0..nw {
                    let i = y * 2 * lw + x * 2;
                    let m = level[i].max(level[i + 1]).max(level[i + lw]).max(level[i + lw + 1]);
                    next.push(m);
                    mip_data.extend_from_slice(&m.to_le_bytes());
                    mip_data.extend_from_slice(&m.to_le_bytes());
                }
            }
            let div = 1 << mip;
            out.push(Patch { tex: Tex::Height, mip: mip as u32, x: (tile_x0 / div) as u32, y: ring(tile_y0, div), w: nw as u32, h: nh as u32, data: mip_data });
            level = next;
            (lw, lh) = (nw, nh);
        }

        self.pack_normals(tile_x0, tile_x1, tile_y0, tile_y1, out);
        self.pack_colour(tile_x0 / 2, tile_x1 / 2, tile_y0 / 2, tile_y1 / 2, out);
        let mut id_data = Vec::with_capacity(w * hh / 16);
        for y in tile_y0 / CELLS..tile_y1 / CELLS {
            id_data.extend_from_slice(&self.ids[y * UNITS_W + tile_x0 / CELLS..y * UNITS_W + tile_x1 / CELLS]);
        }
        out.push(Patch { tex: Tex::Id, mip: 0, x: (tile_x0 / CELLS) as u32, y: ring(tile_y0, CELLS), w: (w / CELLS) as u32, h: (hh / CELLS) as u32, data: id_data });
    }

    /// Pack only which way the surface faces,
    /// how open the sky is,
    /// and how sharp the edge is.
    /// The block grows
    /// so that its smaller copies line up.
    pub fn pack_normals(&self, x0: usize, x1: usize, y0: usize, y1: usize, out: &mut Vec<Patch>) {
        /// What:
        ///     `T` is the tile size in height cells that one mip level covers at the finest level.
        /// Why:
        ///     Normal blocks grow to whole tiles so their smaller copies line up with the other map blocks.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const T = 1 << (MAP_MIPS - 1);
        /// ```
        const T: usize = 1 << (MAP_MIPS - 1);
        let (tile_x0, tile_x1) = (x0 / T * T, x1.next_multiple_of(T).min(MAP_W));
        let (tile_y0, tile_y1) = (y0 / T * T, y1.next_multiple_of(T).min(self.rows / T * T));
        if tile_x1 <= tile_x0 || tile_y1 <= tile_y0 {
            return;
        }
        let (w, hh) = (tile_x1 - tile_x0, tile_y1 - tile_y0);
        let at = |x: usize, y: usize| return self.h[y.min(self.rows - 1) * MAP_W + x.min(MAP_W - 1)];
        let mut data = Vec::with_capacity(w * hh * 4);
        for y in tile_y0..tile_y1 {
            let (ya, yb) = (y.saturating_sub(1), y + 1);
            for x in tile_x0..tile_x1 {
                let xa = x.saturating_sub(1);
                let height_at = |sample_x: usize, sample_y: usize| return at(sample_x, sample_y) as f32;
                let (l, r) = (height_at(xa, y), height_at(x + 1, y));
                let (d, u) = (height_at(x, ya), height_at(x, yb));
                let (ld, rd, lu, ru) = (height_at(xa, ya), height_at(x + 1, ya), height_at(xa, yb), height_at(x + 1, yb));
                let s = CELLS as f32 / (8.0 * H_SCALE);
                let gx = ((r - l) * 2.0 + (rd - ld) + (ru - lu)) * s;
                let gy = ((u - d) * 2.0 + (lu - ld) + (ru - rd)) * s;
                let inv = 1.0 / (gx * gx + gy * gy + 1.0).sqrt();
                let bend = (height_at(x, y) * 4.0 - l - r - d - u) / H_SCALE;
                let ao = {
                    let (ix, iy) = (x / CELLS, y / CELLS);
                    let (tx, ty) = ((x % CELLS) as f32 / CELLS as f32, (y % CELLS) as f32 / CELLS as f32);
                    let g = |a: usize, b: usize| return self.ao[b.min(self.rows / CELLS - 1) * UNITS_W + a.min(UNITS_W - 1)] as f32;
                    lerp(lerp(g(ix, iy), g(ix + 1, iy), tx), lerp(g(ix, iy + 1), g(ix + 1, iy + 1), tx), ty)
                };
                data.push(((-gx * inv * 0.5 + 0.5) * 255.0 + 0.5) as u8);
                data.push(((-gy * inv * 0.5 + 0.5) * 255.0 + 0.5) as u8);
                data.push(ao as u8);
                data.push((128.0 + bend.clamp(-1.0, 1.0) * 127.0) as u8);
            }
        }
        smaller(Tex::Normal, tile_x0, tile_y0 % RING, w, hh, data, half_plain, out);
    }
}
