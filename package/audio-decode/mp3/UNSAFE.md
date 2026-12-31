# `unsafe` in rusty_mp3

## Last audited

2026-12-30 (eight lanes for the masking model and the alias butterflies,
short-block and Layer II kernels;
full
audit 2026-10-04,
use-protection-please H-16).

## Policy

`unsafe` exists only for
explicit SIMD intrinsics,
for safe code compiled a second time for a wider instruction
set,
and for the output buffers those kernels fill (the second class,
below).
No FFI,
no raw allocation,
no `transmute`,
no `static mut`,
no manual
`Send`/`Sync`.
Every `unsafe` block carries a `// SAFETY:` comment naming its bounds
argument;
every `unsafe fn` carries a `# Safety` section.

## Class 1: SIMD kernels

Each kernel is a twin of a safe scalar function that stays in the tree as its
**oracle** (`*_simd_matches_scalar` tests,
`assert_eq!` — the twins are
bit-identical by construction:
output index = lane,
original accumulation order,
separate mul + add,
never FMA).
The scalar twin is also the fallback on every CPU
without the ISA,
and is forced for A/B with `MP3_ISA=scalar` in a build with the
`env-tuning` feature (a default build never reads the environment).

The two obligations,
and how each is discharged:

1. The ISA is present.
   `isa::use_simd()` / `simd_available()` decide once
   (AVX by runtime detection on x86_64;
   NEON is baseline on AArch64;
   scalar
   elsewhere).
   Every call into an AVX function is behind that flag,
   and the
   shipping paths enter one `#[target_feature(enable = "avx")]` function per
   granule (`hybrid_avx`,
   `polyphase_avx`) so the kernels inline inside it.
2. Every access is in bounds.
   All operands are **fixed-size arrays** whose
   lengths are part of the type,
   and every pointer offset is a function of loop
   counters and constant table dimensions — never of stream data.
   The two kernels
   that take a ring-buffer position (`window_*`,
   `fold_*`) mask it themselves
   (`head & !63`,
   `head & !31`),
   so their bounds hold for any argument;
   the
   quantizer kernels' loads are capped by `i + width <= hi <= 576` whatever the
   band table holds.

## Inventory

- `src/decode/imdct.rs`
  - kernels:
    `imdct36_avx`,
    `imdct36_neon`,
    `imdct36_simd`,
    `hybrid_avx`
  - operands:
    `cos36_t: [[f32; 24]; 18]`,
    `lines` via `first_chunk::<18>`,
    `out: [f32; 24]`
  - oracle tests:
    `imdct_simd_matches_scalar`
- `src/decode/synthesis.rs`
  - kernels:
    `matrixing_avx/_neon/_simd`,
    `window_avx/_neon/_simd`,
    `polyphase_avx`
  - operands:
    `half_dct_t: [[f32; 32]; 16]`,
    `s: [f32; 32]`,
    `fifo: [f32; 1024]`,
    `d: [f32; 512]`,
    `out: [f32; 32]`
  - oracle tests:
    `matrixing_simd_matches_scalar`,
    `window_simd_matches_scalar` (every legal `head`)
- `src/decode/synthesis.rs`
  - kernels:
    `polyphase_stereo_avx`,
    `matrixing2_avx`,
    `window2_avx`
  - operands:
    as above per channel,
    `out: [MaybeUninit<f32>; 64]` per pass
  - oracle tests:
    `polyphase_stereo_matches_two_mono_passes`
- `src/decode/synthesis.rs`
  - kernels:
    `matrixing4_neon/_wasm`,
    `matrixing1_neon/_wasm`,
    `expand_g_neon/_wasm`,
    `window_wasm`,
    `polyphase_batched`
  - operands:
    `time: [f32; 576]`,
    `g: [f32; 32]` or four of them,
    `slot: [f32; 64]`,
    `fifo: [f32; 1024]`,
    `d: [f32; 512]`
  - oracle tests:
    `matrixing4_matches_scalar`,
    `matrixing1_matches_scalar`,
    `expand_g_batched_matches_scalar`,
    `window_simd_matches_scalar_hostile`,
    `polyphase_batched_matches_scalar`
- `src/decode/synthesis.rs`
  - kernels:
    `polyphase_stereo_batched`,
    `batched_passes`,
    `window2_neon/_wasm`
  - operands:
    as above per channel,
    `out: [MaybeUninit<f32>; 64]` per pass
  - oracle tests:
    `polyphase_stereo_batched_matches_scalar`
- `src/decode/imdct.rs`
  - kernels:
    `imdct36_wasm`,
    `long_subband_neon/_wasm`,
    `silent` (`simd128`)
  - operands:
    `lines, overlap, out: [f32; 18]`,
    `win: [f32; 36]`,
    `cos36_t_avx: [[f32; 24]; 18]`
  - oracle tests:
    `imdct_simd_matches_scalar`,
    `hybrid_matches_reference_hostile`,
    `long_subband_starts_from_positive_zero`
- `src/encode/huffman.rs`
  - kernels:
    `pair_cells` (SSE2,
    baseline on x86_64,
    so no detection)
  - operands:
    `lines: [i32; 16]`,
    `cells: [u8; 8]`
  - oracle tests:
    `pair_cells_matches_scalar` (`i32::MIN`/`MAX` included)
- `src/lib.rs`
  - kernels:
    `within_output_bound_avx` (no intrinsics:
    the safe loop compiled for AVX)
  - operands:
    a slice,
    iterated
  - oracle tests:
    the same source as the scalar path
- `src/encode/filterbank.rs`
  - kernels:
    `fold_avx/_neon/_simd`,
    `matrix_avx/_neon/_simd`
  - operands:
    `c, fifo: [f32; 512]`,
    `matrix_t: [[f32; 32]; 32]`,
    `y: [f32; 64]` folded to `[f32; 32]`
  - oracle tests:
    `fold_simd_matches_scalar` (every legal `head`),
    `matrix_simd_matches_scalar`
- `src/encode/quantize.rs`
  - kernels:
    `quantize_lines_avx/_neon/_simd`
  - operands:
    `freq: [f32; 576]`,
    `xrp: [f64; 576]`,
    `out: [i32; 576]`,
    `off: [u16; 23]`,
    `steps: [f64; 22]`
  - oracle tests:
    `quantize_lines_simd_matches_scalar` (rounding seams,
    saturation,
    `-0.0`)
- `src/encode/quantize.rs`
  - kernels:
    `error_sum_avx`
  - operands:
    `freq`,
    `xrp` by `chunks_exact(4)`,
    `levels: [f64; N]` by checked index
  - oracle tests:
    `error_sum_avx_matches_scalar`
- `src/lanes.rs` and `src/lanes/*.rs`
  - kernels:
    `Avx` (x86_64),
    and `Two<Four>` over SSE,
    NEON and wasm `simd128`,
    each its target's baseline,
    so no detection
  - operands:
    loads and stores of whole `[f32; 8]` and `[f32; 4]` by reference;
    the rest is arithmetic.
    `Avx` is named only in `decode/antialias.rs` `butterflies_avx` and `lanes_tests.rs`
  - oracle tests:
    `the_registers_here_do_what_plain_does`,
    `the_avx_register_does_what_plain_does`
- `src/encode/masking.rs`
  - kernels:
    `judge_avx2` (the safe code compiled for AVX2,
    over `lanes::Avx`)
  - operands:
    slices and arrays,
    bounds-checked
  - oracle tests:
    `wider_lanes_change_nothing`
- `src/encode/masking.rs`
  - kernels:
    `exp2`:
    one `to_int_unchecked`,
    so the loop around it vectorizes
  - operands:
    the argument is clamped to a range that fits an `i32` on the line before
  - oracle tests:
    the thresholds' tests
- `src/decode/antialias.rs`
  - kernels:
    `butterflies_avx` (the safe code compiled for AVX,
    over `lanes::Avx`)
  - operands:
    `lines: [f32; 576]`,
    bounds-checked
  - oracle tests:
    the decode tests,
    bit for bit against the scalar reference
- `src/decode/imdct.rs`
  - kernels:
    `short_subband_avx`
  - operands:
    `lines, overlap, out: [f32; 18]`,
    `cos12_t: [[f32; 8]; 6]`,
    `win_short_t: [[f32; 8]; 2]`
  - oracle tests:
    `hybrid_matches_reference_bitwise`,
    `hybrid_matches_reference_hostile`
- `src/layer12.rs`
  - kernels:
    `read_twelfth_avx2`
  - operands:
    four `i8` from an `[i8; 4]`,
    multipliers from fixed arrays,
    three floats into `[f32; 3]`
  - oracle tests:
    `twelfths_match_in_avx2`
- `src/encode/huffman.rs`
  - kernels:
    `select_avx2`,
    `resplit_avx2`,
    `select_split_avx2` (no intrinsics of their own:
    the safe code compiled for AVX2)
  - operands:
    slices and arrays,
    bounds-checked
  - oracle tests:
    `wider_lanes_choose_the_same_tables`
- `src/encode/huffman.rs`
  - kernels:
    `rows_avx2`,
    `next_band_avx2`,
    `cheapest_avx2`,
    `least_avx2` (integer lanes;
    reached through `Sums<true>`,
    which only the three functions above use)
  - operands:
    whole `[u16; 16]` rows by reference;
    cell index is a `u8` into 256 rows
  - oracle tests:
    `wide_sums_match_the_plain_ones`
- `src/encode/psychoacoustic.rs`
  - kernels:
    `attacks_in_avx2` (no intrinsics:
    the safe code compiled for AVX2)
  - operands:
    slices and arrays,
    bounds-checked
  - oracle tests:
    `attacks_are_found_where_the_definition_has_them`
- `src/encode/mdct.rs`
  - kernels:
    `transform_avx` (no intrinsics:
    the safe code compiled for AVX)
  - operands:
    arrays,
    bounds-checked
  - oracle tests:
    `wider_lanes_change_nothing`
- `src/encode/quantize.rs`
  - kernels:
    `three_quarter_powers_avx` (no intrinsics:
    the safe loop compiled for AVX)
  - operands:
    `freq: [f32; 576]`,
    `p: [f64; 576]`,
    iterated
  - oracle tests:
    `xrpow_path_matches_powf_reference`

`src/lab/` (the opt-in `lab` feature) mentions `unsafe` only in documentation.

## Class 2: output that is not zeroed first

The synthesis kernels write every sample of a granule,
so the decoder hands them the
PCM `Vec`'s spare capacity rather than zeroing it.
Three sites:

- `TransformState::granule_to_pcm` (`src/decode/mod.rs`),
  stereo and mono:
  `reserve`,
  take the first 1,152 or 576 spare slots as a fixed-size array,
  synthesise,
  then
  `set_len` by exactly that many.
  The length grows only after the kernel returns,
  so a
  panic in between leaves the `Vec` at its old,
  initialised length.
- `as_uninit` (`src/decode/synthesis.rs`):
  views an initialised `&mut [f32; N]` as
  `MaybeUninit<f32>` for the array-returning API.
  The kernels only write `f32`s
  through it.

That every slot is written follows from the loop shape:
18 passes,
each storing a whole
`[_; 32]` (mono) or `[_; 64]` (stereo) block at `v * 32` / `v * 64`.
Miri runs the scalar
path end to end and would report a read of any slot that was missed;
the SIMD path is
held to the same output bit for bit by the oracle tests.

Outside the library:
`examples/allocaudit.rs` (a dev instrument,
never shipped)
implements `GlobalAlloc` as a counting shim that forwards every call unchanged to
the project allocator;
it carries its own SAFETY comments.

`cargo geiger --all-features` baseline (2026-10-04):
unsafe functions 20/20,
expressions 572/609 (each intrinsic call counts),
impls 0/1 (the example's
shim,
not in the library build),
zero dependencies.
The count must not grow
without a row above (H-11).

## Verification

- Oracle tests run on x86_64 natively and on AArch64 under qemu
  (`tools/bench/arm_qemu_test.sh`);
  poisoning a NEON twin with a fused
  `vfmaq` fails all three decode oracles.
- Miri: `MIRIFLAGS=-Zmiri-deterministic-floats cargo +nightly miri test --lib`
  -> 86 passed, 0 failed, 21 ignored (18 end-to-end tests too slow to interpret,
  3 manual profiling runs), 2026-10-04. Miri's ISA probe reports no SIMD on its
  target (verified: `simd_available() == false` under Miri, `true` natively), so
  it exercises the scalar twins and all safe code; the intrinsic kernels are
  covered by the oracle tests and the bounds argument above.
- Sanitizers on the lib suite:
  ASan + LeakSanitizer,
  TSan,
  MSan -- all clean.
- Byte identity of the whole pipeline across arms:
  720/720 decode hashes,
  `MP3_ISA=scalar` (`env-tuning` build) vs default (docs:
  `docs/plans/mp3-kernel-ledger.md`).

## Changing this file

Adding a SIMD `unsafe` block requires:
a scalar oracle and a `*_matches_scalar` test,
a
`// SAFETY:` comment with the bounds argument,
a row above,
and a bump of the
audit date.
The crate's unsafe count must not grow without that (H-11).
