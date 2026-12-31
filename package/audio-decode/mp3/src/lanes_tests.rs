//! Tests holding the register lane types to the plain array implementation.
#[cfg(target_arch = "x86_64")]
use super::Avx;
use super::{
    Here,
    Lanes,
    Plain,
};

/// The bits of one sample,
/// with every NaN folded to one marker.
fn bits_of(sample: f32) -> u32 {
    if sample.is_nan() {
        return u32::MAX;
    } else {
        return sample.to_bits();
    }
}

/// Every operation on `rows`,
/// as bits.
fn everything<L: Lanes>(rows: &[[f32; 8]; 8]) -> Vec<u32> {
    let x = rows.each_ref().map(L::load);
    let mut all: Vec<L> = L::transpose(x).to_vec();
    for (a, b) in x.iter().zip(&x[1..]) {
        all.extend([a.add(*b), a.sub(*b), a.mul(*b), a.max(*b), b.max(*a)]);
        all.push(a.reversed());
    }
    all.push(L::all(rows[3][5]));
    let mut bits = Vec::new();
    for l in all {
        let mut out = [0.0; 8];
        l.store(&mut out);
        // Which NaN comes of arithmetic is the CPU's business.
        bits.extend(out.map(bits_of));
    }
    return bits;
}

/// The next edge-case sample from the linear generator state.
fn next_value(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    match *state >> 28 {
        0 => return 0.0,
        1 => return -0.0,
        2 => return f32::NAN,
        3 => return f32::INFINITY,
        4 => return f32::MIN_POSITIVE / 4.0,
        _ => return f32::from_bits(state.rotate_left(9) & 0xBFFF_FFFF),
    }
}

/// A fresh grid of edge-case floats from the linear generator state.
fn next_rows(state: &mut u32) -> [[f32; 8]; 8] {
    let mut rows = [[0.0; 8]; 8];
    for row in &mut rows {
        for value in row {
            *value = next_value(state);
        }
    }
    return rows;
}

#[test]
fn the_registers_here_do_what_plain_does() {
    let mut state = 1u32;
    for _ in 0..200 {
        let rows = next_rows(&mut state);
        assert_eq!(everything::<Here>(&rows), everything::<Plain>(&rows));
    }
}

#[cfg(target_arch = "x86_64")]
#[test]
fn the_avx_register_does_what_plain_does() {
    if !super::super::decode::isa::use_simd() {
        return;
    }
    let mut state = 1u32;
    for _ in 0..200 {
        let rows = next_rows(&mut state);
        assert_eq!(everything::<Avx>(&rows), everything::<Plain>(&rows));
    }
}
