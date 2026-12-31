# theme-roles

Shared theme color roles and OKLCH color math for the desktop and Android music players.

The desktop music player used to keep its OKLCH color math,
role tables,
role derivation and contrast fit in `package/music-player/desktop-app`.
This crate is now the single owner of that behavior.
The desktop app depends on it by path.
The crate knows neither Slint nor Android;
its optional `uniffi` feature exports the records,
`derive_roles` and `contrast_ratio` to Kotlin through UniFFI's JNI backend,
while the desktop build compiles no UniFFI code.
Android calls the same crate through the generated bindings.

Status:
unapproved and non-final.
The crate holds the theme color code shared by both apps;
checks and measurements live in the round's report.

## Public surface

- `oklch`:
  `Srgb8`,
  `SrgbUnit` and `Oklch` color values,
  sRGB and OKLCH conversion for both 8-bit and unquantized float channels,
  gamut mapping by chroma reduction at constant lightness and hue,
  WCAG relative luminance and contrast,
  alpha-layer compositing,
  OKLCH mixing and OKLab distance.
- `RoleSet`,
  `ThemePalette` and `Scheme`:
  the color roles of one scheme and both schemes derived from one root.
- `derive_roles` and `derive_scheme`:
  turn a root accent,
  or the baseline root when none exists,
  into every role of both schemes,
  fitting text and outline lightness to hold WCAG AA on every surface and state layer.
- `fit_lightness` and `FitCheck`:
  the lightness search itself and the contrast test a role passes to it.
- `root_terms`,
  `BASELINE_ROOT`,
  `ROOT_CHROMA_CAP`,
  `TEXT_TARGET_RATIO`,
  `NON_TEXT_TARGET_RATIO`,
  `HOVER_ALPHA`,
  `PRESSED_ALPHA` and `TEXT_LAYER_ALPHAS`:
  the root facts,
  contrast targets and state-layer strengths the derivation uses.
- `uniffi_ffi` (feature `uniffi`):
  `derive_roles` and `contrast_ratio`,
  exporting `RoleSet`,
  `ThemePalette` and `Srgb8` as UniFFI records for Android.

## Shared fixture

`src/theme_roles_fixture_tests.rs` compares every line of
`package/music-player/android-app/app/src/test/resources/theme-roles-vector.txt` against the derivation,
and the Android app calls this same crate through UniFFI,
so there is no Kotlin port to drift.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/theme-roles:<task>`.
