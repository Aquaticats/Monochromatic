//! Tests holding the register lane types to the plain array implementation.
use super::{
    Here,
    Lanes,
    Plain,
};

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
        bits.extend(out.map(|sample| {
            if sample.is_nan() {
                return u32::MAX;
            } else {
                return sample.to_bits();
            }
        }));
    }
    return bits;
}

#[test]
fn the_registers_here_do_what_plain_does() {
    let mut state = 1u32;
    for _ in 0..200 {
        let rows = std::array::from_fn(|_| {
            return std::array::from_fn(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                match state >> 28 {
                    0 => return 0.0,
                    1 => return -0.0,
                    2 => return f32::NAN,
                    3 => return f32::INFINITY,
                    4 => return f32::MIN_POSITIVE / 4.0,
                    _ => return f32::from_bits(state.rotate_left(9) & 0xBFFF_FFFF),
                }
            });
        });
        assert_eq!(everything::<Here>(&rows), everything::<Plain>(&rows));
    }
}
