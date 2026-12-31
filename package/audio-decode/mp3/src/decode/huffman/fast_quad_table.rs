use std::sync::OnceLock;

use super::super::codebooks::{
    QUAD_A,
    QUAD_B,
};
use super::lut_filling::{
    apply_signs,
    fill,
};
use super::quad_table::QuadTable;

/// The count1 table width:
/// the longest quad codeword (6) plus four sign bits.
pub(super) const QUAD_BITS: u32 = 10;

/// The decode table of the quads,
/// `b` or a.
pub(super) fn fast_quad(b: bool) -> &'static [u16; 1 << QUAD_BITS] {
    static T: [OnceLock<Box<[u16; 1 << QUAD_BITS]>>; 2] = [const { OnceLock::new() }; 2];
    return T[usize::from(b)].get_or_init(|| return build_quad(if b { &QUAD_B } else { &QUAD_A }));
}

fn build_quad(q: &QuadTable) -> Box<[u16; 1 << QUAD_BITS]> {
    let mut lut = Box::new([0u16; 1 << QUAD_BITS]);
    for (idx, (&code, &len)) in q.book.codes.iter().zip(q.book.lens.iter()).enumerate() {
        let len_bits = u32::from(len);
        let mags = [
            i32::from(idx & 8 != 0),
            i32::from(idx & 4 != 0),
            i32::from(idx & 2 != 0),
            i32::from(idx & 1 != 0),
        ];
        let s = (idx as u32).count_ones();
        for sb in 0..(1u32 << s) {
            let v = apply_signs(mags, sb, s);
            let mut e = (len_bits + s) as u16;
            for (k, &vk) in v.iter().enumerate() {
                e |= (vk as u16 & 3) << (4 + 2 * k);
            }
            fill(
                &mut *lut,
                QUAD_BITS,
                (u32::from(code) << s) | sb,
                len_bits + s,
                e,
            );
        }
    }
    return lut;
}
