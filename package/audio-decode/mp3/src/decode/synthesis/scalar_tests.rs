//! Tests of the scalar matrixing and the dense cosine reference.
use super::*;

/// The scalar matrixing runs `k` outer for independent accumulators;
/// this is
/// the one-dot-product-per-`m` form it replaced,
/// and the two must agree bit
/// for bit,
/// signed zeros included.
#[test]
fn matrixing_fast_matches_serial() {
    let serial = |s: &[f32; SUBBANDS]| {
        let c = half_dct();
        let plus: [f32; 16] = std::array::from_fn(|k| return s[k] + s[31 - k]);
        let minus: [f32; 16] = std::array::from_fn(|k| return s[k] - s[31 - k]);
        let g: [f32; 32] = std::array::from_fn(|m| {
            let src = if m & 1 == 0 { &plus } else { &minus };
            let mut acc = 0f32;
            for k in 0..16 {
                acc += c[m][k] * src[k];
            }
            return acc;
        });
        return expand_g(&g);
    };
    let mut st = 0x6A09_E667u32;
    for trial in 0..512 {
        let s: [f32; SUBBANDS] = std::array::from_fn(|k| {
            st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            match (st >> 28, k * 3 + trial) {
                (0, _) => return 0.0,
                (1, _) => return -0.0,
                (_, x) if x % 7 == 0 => return 0.0,
                _ => return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5,
            }
        });
        let (a, b) = (matrixing_fast(&s), serial(&s));
        for i in 0..64 {
            assert_eq!(a[i].to_bits(), b[i].to_bits(), "V[{i}] trial {trial}");
        }
    }
}

#[test]
fn matrix_matches_cosine_formula() {
    let n = matrix();
    // Spot-check a couple of entries against N[i][k] = cos((16+i)(2k+1)π/64).
    let e = |i: usize, k: usize| {
        return (PI / 64.0 * (16 + i) as f64 * (2 * k + 1) as f64).cos() as f32;
    };
    assert!((n[0][0] - e(0, 0)).abs() < 1e-6);
    assert!((n[33][7] - e(33, 7)).abs() < 1e-6);
    assert!((n[63][31] - e(63, 31)).abs() < 1e-6);
}

/// The dense 64×32 matrixing — the reference `matrixing_fast` must reproduce.
fn matrixing_dense(s: &[f32; SUBBANDS]) -> [f32; 64] {
    let n = matrix();
    let mut v = [0f32; 64];
    for (i, vi) in v.iter_mut().enumerate() {
        let mut acc = 0f32;
        for k in 0..SUBBANDS {
            acc += n[i][k] * s[k];
        }
        *vi = acc;
    }
    return v;
}

/// **B3 gate.**
/// The fast matrixing must equal the dense reference to float
/// precision (the symmetries are exact;
/// only ULP reassociation differs) — for
/// many random subband inputs.
/// A bug in the index/sign map shows up as a large
/// error here,
/// long before it could reach the FFmpeg-conformance check.
#[test]
#[cfg_attr(
    miri,
    ignore = "end-to-end / exhaustive: too slow to interpret under Miri (> 5 min)"
)]
fn fast_matrixing_matches_dense() {
    let mut st = 0x1234_9ABCu32;
    let mut rng = || {
        st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (st >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
    };
    let mut worst = 0f32;
    for _ in 0..2000 {
        let mut s = [0f32; SUBBANDS];
        for sv in &mut s {
            *sv = rng() * 100.0;
        }
        let dense = matrixing_dense(&s);
        let fast = matrixing_fast(&s);
        for i in 0..64 {
            // relative error vs the row's scale (sum of |s|).
            let scale = s.iter().map(|x| return x.abs()).sum::<f32>().max(1.0);
            worst = worst.max((dense[i] - fast[i]).abs() / scale);
        }
    }
    eprintln!("[B3] worst relative matrixing error fast vs dense: {worst:.2e}");
    assert!(
        worst < 1e-5,
        "fast matrixing diverges from dense: {worst:.2e}"
    );
}
