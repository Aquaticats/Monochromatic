use super::cosine_and_window_tables::cos36_t;

/// **D6** — AVX twin of the 18 long-block dot products,
/// 8 outputs per lane.
///
/// Bit-identical to the scalar form:
/// `out[j]` owns a lane and accumulates its 18
/// terms in the original `k` order,
/// with separate mul+add rather than FMA.
/// Float multiply is commutative and exact,
/// so `c*x` here equals the scalar's
/// `x*c`.
/// Pinned by `imdct_simd_matches_scalar`.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn imdct36_avx(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    use std::arch::x86_64::*;
    // Same fix as the scalar twin: an unsized slice cannot carry its length, so
    // each of the eighteen broadcasts paid a bounds check.
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    let ct = cos36_t();
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 3];
    for (k, row) in ct.iter().enumerate() {
        // SAFETY: `row` is `[f32; 24]` (`cos36_t`); `v * 8 + 8 <= 24` for `v < 3`. AVX per this fn's contract.
        unsafe {
            let x = _mm256_set1_ps(lines_rows[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(row.as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` is `[f32; 24]`; `v * 8 + 8 <= 24` for `v < 3`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(v * 8), *accv) };
    }
}

/// NEON twin of [`imdct36_avx`]:
/// 4 outputs per lane,
/// 6 accumulators.
/// Bit-identical
/// for the same reason -- each output owns a lane and accumulates its 18 terms in
/// the original `k` order with SEPARATE `vmulq` + `vaddq` (never `vfmaq`,
/// which
/// rounds once where the scalar rounds twice).
/// Pinned by `imdct_simd_matches_scalar`,
/// which runs under qemu-aarch64 (`tools/bench/arm_qemu_test.sh`).
///
/// # Safety
/// NEON is baseline on AArch64;
/// the only obligation is the caller's slice length,
/// checked here by `first_chunk`.
#[cfg(target_arch = "aarch64")]
unsafe fn imdct36_neon(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    use std::arch::aarch64::*;
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    let ct = cos36_t();
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 6];
    for (k, row) in ct.iter().enumerate() {
        // SAFETY: `row` is `[f32; 24]` (`cos36_t`); `v * 4 + 4 <= 24` for `v < 6`.
        unsafe {
            let x = vdupq_n_f32(lines_rows[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = vld1q_f32(row.as_ptr().add(v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(c, x));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
        unsafe { vst1q_f32(out.as_mut_ptr().add(v * 4), *accv) };
    }
}

/// wasm `simd128` twin of [`imdct36_neon`]:
/// the same lanes and order,
/// separate
/// `f32x4_mul` + `f32x4_add`.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// the slice length is checked by
/// `first_chunk`.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn imdct36_wasm(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    use std::arch::wasm32::*;
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    let ct = cos36_t();
    let mut acc = [f32x4_splat(0.0); 6];
    for (k, row) in ct.iter().enumerate() {
        let x = f32x4_splat(lines_rows[k]);
        for (v, accv) in acc.iter_mut().enumerate() {
            // SAFETY: `row` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
            let c = unsafe { v128_load(row.as_ptr().add(v * 4).cast()) };
            *accv = f32x4_add(*accv, f32x4_mul(c, x));
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
        unsafe { v128_store(out.as_mut_ptr().add(v * 4).cast(), *accv) };
    }
}

/// This arch's SIMD twin (AVX on x86_64,
/// NEON on aarch64,
/// simd128 on
/// wasm32,
/// scalar elsewhere).
///
/// No shipping path reaches these twins:
/// on every arch that has one,
/// a long
/// subband runs end to end in a whole-subband kernel ([`long_subband_avx`],
/// [`long_subband_neon`],
/// [`long_subband_wasm`]),
/// and the other arches have no
/// SIMD path.
/// They stay as the dot-product oracle (`imdct_simd_matches_scalar`)
/// in the lane order the whole-subband kernels reorder,
/// as `imdct36_avx` has
/// since [`long_subband_avx`] replaced it.
///
/// # Safety
/// The caller must have checked [`super::isa::simd_available`] (the shipping path
/// asks `use_simd`,
/// which implies it):
/// on x86_64 this executes AVX instructions.
#[inline]
pub(super) unsafe fn imdct36_simd(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        imdct36_avx(lines, out);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        imdct36_neon(lines, out)
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    // SAFETY: forwards this fn's contract (`simd128` is enabled).
    unsafe {
        imdct36_wasm(lines, out);
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    imdct36_scalar(lines, out)
}

/// The scalar twin — oracle and non-SIMD fallback.
#[inline]
pub(super) fn imdct36_scalar(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    // Convert to a fixed-size reference ONCE. As a `&[f32]` the compiler cannot
    // know the length, so each of the eighteen reads in the inner loop carried its
    // own bounds check; every caller passes exactly eighteen lines.
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    // `k` outer over the transposed kernel: each output still sums its 18 terms
    // in `k` order (bit-identical, pinned by `imdct36_scalar_matches_serial`),
    // but the 24 accumulators are independent instead of one chain of 18
    // dependent adds per output. This is the kernel on wasm32 without simd128.
    let ct = cos36_t();
    out.fill(0.0);
    for (k, row) in ct.iter().enumerate() {
        let x = lines_rows[k];
        for (o, &c) in out.iter_mut().zip(row) {
            *o += x * c;
        }
    }
}
