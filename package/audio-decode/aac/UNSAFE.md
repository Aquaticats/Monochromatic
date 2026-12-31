# `unsafe` in the AAC decoder

The last audit was on 2026-12-31 (moved from the shared crate's vendor folder;
edition 2024 explicit blocks for all unsafe functions).
Here `unsafe` exists for two purposes only:
explicit SIMD intrinsics and filling freshly allocated capacity without a zero fill.
There is no FFI,
no `transmute`,
no `static mut`,
no `Box::leak` and no manual `Send` or `Sync`.
Every `unsafe` block carries a `// SAFETY:` comment with its bounds argument.
Every `unsafe fn` carries a `# Safety` section.

Building with `--no-default-features` removes every SIMD kernel.
The remaining `unsafe` is class 2 only.

## Class 1: SIMD kernels

Each kernel is a twin of a safe scalar function that stays in the tree as its oracle.
The `*_matches_scalar` tests compare the twins to that oracle with `to_bits()`;
the twins perform the same products and sums in the same order,
with separate multiply and add and never FMA,
so they are bit-identical by construction.
The scalar function is also the fallback on every CPU without the ISA.

The two obligations,
and how they are discharged:

1. The ISA is present:
   AVX is detected at runtime once with `is_x86_feature_detected!`,
   cached in the plan or a `OnceLock`,
   and every call into a `#[target_feature]` function sits behind that flag.
   SSE2 and NEON are baseline on x86-64 and AArch64 respectively.
2. Every access is in bounds:
   operands are fixed-size arrays or slices the safe dispatcher re-bounds to the
   exact length the kernel reads immediately before the call.
   Pointer offsets are functions of loop counters and those lengths,
   never of stream data.
   Table indices come from internal tables whose sizes are fixed at plan construction.

### `src/dsp_radix2_fft_simd.rs`

- `Radix2Fft::run_avx`,
  `Radix2Fft::stages_avx` and `Radix2Fft::run_neon`
  are the FFT under every IMDCT and both SBR QMF banks.
  The caller re-bounds `buf` to `n`,
  and `stw.len() == n - 2` by construction.
  Oracle tests:
  `fft_simd_matches_scalar` and `run_bitrev_matches_run`.

### `src/dsp_pow2_dct4_sse.rs`

- `Pow2Dct4::rotate_in_sse`,
  `Pow2Dct4::post_sse` and `Pow2Dct4::dct4_post_sse`
  are the IMDCT and QMF-synthesis DCT-IV pre-rotations and post-rotations.
  The dispatcher re-slices `x` to `l = 2m` and `v`/`out` to `m`/`2m`,
  with `m % 4 == 0`.
  Oracle tests:
  `imdct_rotations_sse_match_scalar` and
  `dct4_and_imdct_half_match_reference`.

### `src/decode/synth_window_overlap.rs`

- `fmul_window_sse` and `fmul_window_neon` are the IMDCT overlap window
  (moved here from `src/decode/synth.rs` when that file was split into one file per responsibility).
  All four slices are re-sliced to `len` and `2 * len`.
  The NEON helper `rev4` is register-only.
  Oracle test:
  `fmul_window_matches_reference`.

### `src/sbr/qmf.rs`, `src/sbr/qmf/x86_64.rs` and `src/sbr/qmf/aarch64.rs`

The safe dispatch and the `unsafe` call blocks stay in `src/sbr/qmf.rs`;
the kernels they call live in `src/sbr/qmf/x86_64.rs` (SSE and AVX)
and `src/sbr/qmf/aarch64.rs` (NEON).

- `ana_fold_avx` is the analysis window,
  fold and pre-twiddle;
  `ana_post_avx` is the analysis post-twiddle.
  `seg` is sliced to 320,
  `a` has fixed 64 entries,
  and the twiddle vectors have fixed lengths.
  Oracle tests:
  `ana_fold_matches_scalar` and `ana_post_matches_scalar`.
- `split_slot_avx` splits a synthesis slot into real and imaginary arrays.
  `slot.len() % 8 == 0` and `slot.len() <= 64`.
  Oracle test:
  `split_slot_matches_scalar`.
- `dct_post_avx` is the synthesis butterfly over fixed-size arrays.
  Oracle test:
  `dct_post_matches_scalar`.
- `qmf_window_sse`,
  `qmf_window_avx` and `qmf_window_neon` are the synthesis
  window.
  `vb` and `win` are re-sliced to `20 * bands` and `10 * bands`.
  Oracle test:
  `qmf_window_matches_scalar`.

### `src/sbr/dec/inverse_filter_avx.rs`

- `hf_sums_avx` computes inverse-filter covariance window sums for eight bands.
  The caller in `src/sbr/dec/inverse_filter.rs` slices `rows` and `out` to exactly eight entries.
  It reads `rows[r][i]` for `r < 8` and `i < 40` with unaligned 64-bit loads.
  Oracle test:
  `hf_sums_avx_matches_scalar` in `src/sbr/dec_tests.rs`.

## Class 2: filling fresh capacity

Hot paths that compute every element of a new buffer write into
`Vec::with_capacity` or `MaybeUninit` storage instead of zero-filling it first,
then publish the length.
The obligation is that every element is written before the length is set
or the slice is viewed as initialised.
Each site's `// SAFETY:` comment states why.

### `src/dsp_mdct_fft.rs`

- `mdct_fast` FFT buffers `re` and `im`:
  the pre-rotation loop writes index `p` for every `p < m`.
- `mdct_fast` output:
  `2p` covers the even indices and `L - 1 - 2p` the odd ones,
  with `L = 2M`.

### `src/dsp_pow2_dct4.rs`

- `Pow2Dct4::rotate_in_uninit` and its scalar body:
  `pre` and the pairs of `x` have `m` entries,
  so the loop writes all `m` elements before the `MaybeUninit` slice is viewed
  as initialised.

The local package changes keep these sites.
They add no unsafe operations and remove none.

## Verification

- `cargo nextest run` runs every oracle test on x86-64.
- `cargo clippy --all-targets --deny warnings` checks the x86-64 Linux build.
- The `run_neon` and other AArch64 kernels compile under the
  `aarch64-linux-android` target check.
- The x86-64 Windows GNU target check covers the SSE and AVX paths without
  executing them.
- macOS and Windows MSVC checks run in the repository CI or on a rented machine.

## Changing this file

Adding an `unsafe` block requires:
a scalar oracle and a `*_matches_scalar` test for class 1,
or a written argument that every element is initialised for class 2;
a `// SAFETY:` comment;
an entry in this file;
and a bump of the audit date.
