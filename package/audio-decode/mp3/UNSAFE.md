# `unsafe` in the MP3 decoder

## Last audited

2026-12-31T19:50:00-05:00.

## Policy

`unsafe` exists only for explicit SIMD intrinsics,
for safe code compiled a second time for a wider instruction set,
and for the output buffers those kernels fill.
No FFI,
no raw allocation,
no `transmute`,
no `static mut`,
no manual `Send` or `Sync`.
Every `unsafe` block carries a `// SAFETY:` comment naming its bounds argument;
every `unsafe fn` carries a `# Safety` section.

## Class 1: SIMD kernels

Each kernel is a twin of a safe scalar function that stays in the tree as its
**oracle** (`*_simd_matches_scalar` tests,
`assert_eq!`;
the twins are bit-identical by construction:
output index = lane,
original accumulation order,
separate mul + add,
never FMA).
The scalar twin is also the fallback on every CPU without the ISA,
and is forced for A/B with `MP3_ISA=scalar` in a build with the
`env-tuning` feature (a default build never reads the environment).

The two obligations,
and how each is discharged:

1. The ISA is present.
   `isa::use_simd()` and `simd_available()` decide once
   (AVX by runtime detection on x86_64;
   NEON is baseline on AArch64;
   scalar elsewhere).
   Every call into an AVX function is behind that flag,
   and the shipping paths enter one `#[target_feature(enable = "avx")]` function per
   granule (`hybrid_avx`,
   `polyphase_avx`,
   `polyphase_stereo_avx`) so the kernels inline inside it.
2. Every access is in bounds.
   All operands are **fixed-size arrays** whose
   lengths are part of the type,
   and every pointer offset is a function of loop
   counters and constant table dimensions,
   never of stream data.
   The two kernels that take a ring-buffer position (`window_*`,
   `fold_*`) mask it themselves
   (`head & !63`,
   `head & !31`),
   so their bounds hold for any argument;
   the quantizer kernels' loads are capped by `i + width <= hi <= 576` whatever the
   band table holds.

## Inventory

- `src/decode/antialias.rs`:
  `butterflies`,
  `butterflies_avx`
- `src/decode/imdct/granule_transform.rs`:
  `hybrid_avx`,
  `hybrid_impl`,
  `hybrid_into`
- `src/decode/imdct/long_block_dot_products.rs`:
  `imdct36_avx`,
  `imdct36_neon`,
  `imdct36_simd`,
  `imdct36_wasm`
- `src/decode/imdct/long_subband_simd_kernels.rs`:
  `long_subband_avx`,
  `long_subband_neon`,
  `long_subband_wasm`
- `src/decode/imdct/short_subband_avx_kernel.rs`:
  `short_subband_avx`
- `src/decode/imdct/silent_subband.rs`:
  `silent`
- `src/decode/synthesis.rs`:
  `as_uninit`,
  `matrixing_simd`,
  `polyphase_impl`,
  `polyphase_into`,
  `polyphase_stereo_into`,
  `window_simd`
- `src/decode/synthesis/aarch64.rs`:
  `expand_g_neon`,
  `matrixing1_neon`,
  `matrixing4_neon`,
  `window2_neon`,
  `window_neon`
- `src/decode/synthesis/batched_passes.rs`:
  `batched_passes`,
  `polyphase_batched`,
  `polyphase_stereo_batched`
- `src/decode/synthesis/wasm32.rs`:
  `expand_g_wasm`,
  `matrixing1_wasm`,
  `matrixing4_wasm`,
  `window2_wasm`,
  `window_wasm`
- `src/decode/synthesis/x86_64.rs`:
  `expand_g_avx`,
  `matrixing2_avx`,
  `matrixing_avx`,
  `polyphase_avx`,
  `polyphase_stereo_avx`,
  `reverse_avx_lanes`,
  `shift_avx_up_one_lane`,
  `window2_avx`,
  `window_avx`
- `src/decode/transform_state.rs`:
  `granule_to_pcm`
- `src/lanes/eight_values_in_one_avx_register.rs`:
  `add`,
  `all`,
  `load`,
  `max`,
  `mul`,
  `reversed`,
  `store`,
  `sub`,
  `transpose`
- `src/lanes/four_lane_register_on_aarch64.rs`:
  `add`,
  `all`,
  `load`,
  `max`,
  `mul`,
  `reversed`,
  `store`,
  `sub`,
  `transpose`
- `src/lanes/four_lane_register_on_wasm_simd128.rs`:
  `add`,
  `all`,
  `load`,
  `max`,
  `mul`,
  `reversed`,
  `store`,
  `sub`,
  `transpose`
- `src/lanes/four_lane_register_on_x86_64.rs`:
  `add`,
  `all`,
  `load`,
  `max`,
  `mul`,
  `reversed`,
  `store`,
  `sub`,
  `transpose`
- `src/layer12/subband_sample_requantization.rs`:
  `read_twelfth`,
  `read_twelfth_avx2`
- `src/lib.rs`:
  `within_output_bound`,
  `within_output_bound_avx`

## Class 2: output that is not zeroed first

The synthesis kernels write every sample of a granule,
so the decoder hands them the
PCM `Vec`'s spare capacity rather than zeroing it.
Two places do this:

- `TransformState::granule_to_pcm` (`src/decode/transform_state.rs`),
  stereo and mono:
  `reserve`,
  take the first 1,152 or 576 spare slots as a fixed-size array,
  synthesise,
  then `set_len` by exactly that many.
  The length grows only after the kernel returns,
  so a panic in between leaves the `Vec` at its old,
  initialised length.
- `as_uninit` (`src/decode/synthesis.rs`):
  views an initialised `&mut [f32; N]` as
  `MaybeUninit<f32>` for the array-returning API.
  The kernels only write `f32`s through it.

That every slot is written follows from the loop shape:
18 passes,
each storing a whole
`[_; 32]` (mono) or `[_; 64]` (stereo) block at `v * 32` or `v * 64`.
The SIMD path is held to the same output bit for bit by the oracle tests.

## Tests and test helpers that call `unsafe`

- `src/decode/imdct_tests.rs`:
  `hybrid_reference`,
  `imdct_simd_matches_scalar`
- `src/decode/synthesis/batched_passes_tests.rs`:
  `expand_g_batched_matches_scalar`,
  `matrixing1_matches_scalar`,
  `matrixing4_matches_scalar`,
  `matrixing_starts_from_positive_zero`,
  `polyphase_batched_matches_scalar`,
  `polyphase_stereo_batched_matches_scalar`,
  `window2_starts_from_positive_zero`,
  `window_simd_matches_scalar_hostile`,
  `window_starts_from_positive_zero`
- `src/decode/synthesis_tests.rs`:
  `expand_g_avx_matches_scalar`,
  `matrixing_simd_matches_scalar`,
  `window_simd_matches_scalar`
- `src/layer12/subband_sample_requantization_tests.rs`:
  `twelfths_match_in_avx2`

## Changing this file

Adding an `unsafe` block or function requires:
a scalar oracle and a matching test,
a `// SAFETY:` comment with the bounds argument,
and an entry above.
The test `unsafe_inventory_matches_the_source` in `src/lib_tests.rs`
checks that every function containing an `unsafe` token in `src` has an entry here
and that every entry names a function containing one.
