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

- `src/decode/imdct/long_block_dot_products.rs`
  - kernels:
    `imdct36_avx`,
    `imdct36_neon`,
    `imdct36_simd`
  - operands:
    `cos36_t: [[f32; 24]; 18]`,
    `lines` via `first_chunk::<18>`,
    `out: [f32; 24]`
  - oracle tests:
    `imdct_simd_matches_scalar`
- `src/decode/imdct/granule_transform.rs`
  - kernels:
    `hybrid_avx`
  - operands:
    `lines: [f32; 576]`,
    `overlap` and `out: [f32; 576]`,
    fixed-size slices
  - oracle tests:
    `hybrid_matches_reference_bitwise`
- `src/decode/imdct/long_block_dot_products.rs`
  - kernels:
    `imdct36_wasm`
  - operands:
    `lines` via `first_chunk::<18>`,
    `out: [f32; 24]`
  - oracle tests:
    `imdct_simd_matches_scalar`
- `src/decode/imdct/long_subband_simd_kernels.rs`
  - kernels:
    `long_subband_neon/_wasm`
  - operands:
    `lines, overlap, out: [f32; 18]`,
    `win: [f32; 36]`,
    `cos36_t_avx: [[f32; 24]; 18]`
  - oracle tests:
    `hybrid_matches_reference_hostile`,
    `long_subband_starts_from_positive_zero`
- `src/decode/imdct/silent_subband.rs`
  - kernels:
    `silent` (`simd128`)
  - operands:
    `l: [f32; 18]`,
    fixed-size slice
  - oracle tests:
    `silent_sees_one_nonzero_line_in_every_lane`
- `src/decode/synthesis.rs`
  - kernels:
    `matrixing_simd`,
    `window_simd` (dispatch to the per-architecture twins)
  - operands:
    `half_dct_t: [[f32; 32]; 16]`,
    `s: [f32; 32]`,
    `fifo: [f32; 1024]`,
    `d: [f32; 512]`,
    `out: [f32; 32]`
  - oracle tests:
    `matrixing_simd_matches_scalar`,
    `window_simd_matches_scalar` (every legal `head`)
- `src/decode/synthesis/x86_64.rs`
  - kernels:
    `matrixing_avx`,
    `expand_g_avx`,
    `window_avx`,
    `polyphase_avx`,
    `polyphase_stereo_avx`,
    `matrixing2_avx`,
    `window2_avx`
  - operands:
    `half_dct_t: [[f32; 32]; 16]`,
    `s: [f32; 32]`,
    `fifo: [f32; 1024]`,
    `d: [f32; 512]`,
    `out: [f32; 32]` or `[MaybeUninit<f32>; 64]` per pass
  - oracle tests:
    `matrixing_simd_matches_scalar`,
    `window_simd_matches_scalar` (every legal `head`),
    `expand_g_avx_matches_scalar`,
    `polyphase_stereo_matches_two_mono_passes`
- `src/decode/synthesis/aarch64.rs`
  - kernels:
    `matrixing4_neon`,
    `matrixing1_neon`,
    `expand_g_neon`,
    `window_neon`,
    `window2_neon`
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
    `polyphase_batched_matches_scalar`,
    `polyphase_stereo_batched_matches_scalar`
- `src/decode/synthesis/wasm32.rs`
  - kernels:
    `matrixing4_wasm`,
    `matrixing1_wasm`,
    `expand_g_wasm`,
    `window_wasm`,
    `window2_wasm`
  - operands:
    as in `aarch64.rs`
  - oracle tests:
    the same tests under `wasm32` `simd128`
- `src/decode/synthesis/batched_passes.rs`
  - kernels:
    `polyphase_batched`,
    `polyphase_stereo_batched`,
    `batched_passes`
  - operands:
    `time: [f32; 576]`,
    `g: [f32; 32]` or four of them,
    `fifo: [f32; 1024]`,
    `out: [MaybeUninit<f32>; 64]` per pass
  - oracle tests:
    `polyphase_batched_matches_scalar`,
    `polyphase_stereo_batched_matches_scalar`
- `src/decode/imdct/short_subband_avx_kernel.rs`
  - kernels:
    `short_subband_avx`
  - operands:
    `lines, overlap, out: [f32; 18]`,
    `cos12_t: [[f32; 8]; 6]`,
    `win_short_t: [[f32; 8]; 2]`
  - oracle tests:
    `hybrid_matches_reference_bitwise`,
    `hybrid_matches_reference_hostile`
- `src/lib.rs`
  - kernels:
    `within_output_bound_avx` (no intrinsics:
    the safe loop compiled for AVX)
  - operands:
    a slice,
    iterated
  - oracle tests:
    the same source as the scalar path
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
- `src/layer12.rs`
  - kernels:
    `read_twelfth_avx2`
  - operands:
    four `i8` from an `[i8; 4]`,
    multipliers from fixed arrays,
    three floats into `[f32; 3]`
  - oracle tests:
    `twelfths_match_in_avx2`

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
