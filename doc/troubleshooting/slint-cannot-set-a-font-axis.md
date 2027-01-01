# Slint 1.20 cannot set a variable font axis from a Text element

Slint 1.20,
at upstream `master` commit `a7967b37456d3f8ff7cea60d966fe47f87928636`,
rejects a `font-variations` property on `Text` and `TextInput`,
and has no `default-font-variations` on `Window` or `StyledText`,
so a variable font axis such as Roboto Flex's `GRAD` cannot be set from `.slint` markup.

## Symptom

Compiling a `.slint` file that sets a variation axis fails with:

```text
error: Unknown property font-variations in Text
  --> internal/renderers/software/tests/font_variations.rs:48:17
   |
48 |                 font-variations: ["'GRAD' 150"];
   |                 ^^^^
```

The same failure occurs for:

- `font-variations` on `Text` and `TextInput`,
  whether the value is a literal or a property binding.
- `default-font-variations` on `Window` and `StyledText`.
- A `Text` whose font has no such axis,
  because the compiler never declares the property.

Setting `font-weight` works,
but on Roboto Flex it moves the `wght` axis,
and `wght` changes glyph widths,
so bold text changes line breaks and elision.
`letter-spacing` changes spacing rather than stroke width.
Neither is a substitute for `GRAD`.

## Root cause

The Slint compiler's builtin text API has no variation property.
`ComplexText` declares `font-family`,
`font-italic`,
`overflow`,
`wrap` and `letter-spacing`,
and stops there:

```rust
// internal/compiler/builtin_elements.rs:1119-1148, upstream a7967b37
item! { ComplexText: SimpleText {
    in property <string> font-family;
    @since("1.1") in property <bool> font-italic;
    in property <TextOverflow> overflow;
    in property <TextWrap> wrap;
```

The link for that citation is
[builtin_elements.rs lines 1119 to 1148](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/compiler/builtin_elements.rs#L1119-L1148).

The `StyledTextItem` defaults at
[lines 1256 to 1265](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/compiler/builtin_elements.rs#L1256-L1265)
have `default-font-family` and `default-font-size` only,
and `WindowItem` at
[lines 2281 to 2285](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/compiler/builtin_elements.rs#L2281-L2285)
has `default-font-family`,
`default-font-size` and `default-font-weight`.
The compiler therefore emits `Unknown property font-variations in Text`
before any layout or rendering runs.

The runtime request type also drops variation settings.
`FontRequest` carries only family,
weight,
size,
letter spacing and italic:

```rust
// internal/core/graphics.rs:109-122, upstream a7967b37
pub struct FontRequest {
    pub family: Option<SharedString>,
    pub weight: Option<i32>,
    pub pixel_size: Option<LogicalLength>,
    pub letter_spacing: Option<LogicalLength>,
    pub italic: bool,
}
```

The link for that citation is
[graphics.rs lines 109 to 122](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/core/graphics.rs#L109-L122).

`WindowItem::resolved_font_request` at
[items.rs lines 1467 to 1513](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/core/items.rs#L1467-L1513)
builds that request from the local and window font properties,
so there is no field through which a variation list could reach shaping.

Shaping pushes only the existing style properties.
`ranged_builder` in
[shaping.rs lines 124 to 140](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/core/textlayout/sharedparley/shaping.rs#L124-L140)
pushes `FontFamily`,
`FontWeight` and `FontStyle`;
no `StyleProperty::FontVariations` is pushed.

Metrics and font selection use only `fontique::Synthesis`:

```rust
// internal/core/textlayout/sharedparley.rs:61-71, upstream a7967b37
fn variation_location(
    face: &skrifa::FontRef,
    font: &fontique::QueryFont,
) -> skrifa::instance::Location {
    face.axes().location(
        font.synthesis
            .variation_settings()
            .map(|(tag, value)| (skrifa::Tag::new(&tag.to_bytes()), value)),
    )
}
```

The link for that citation is
[sharedparley.rs lines 61 to 71](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/core/textlayout/sharedparley.rs#L61-L71).

`font.synthesis.variation_settings()` holds the axes that fontique derives
from weight,
width,
slant and italic attributes;
it cannot carry an arbitrary axis such as `GRAD`.
`char_size` at
[sharedparley.rs lines 760 to 795](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/core/textlayout/sharedparley.rs#L760-L795)
uses that same location,
so even if shaping alone were changed,
measuring would diverge from drawing.

The renderers are not the missing piece.
The software renderer's `VectorFont` already keys glyphs on `coords_hash` at
[vectorfont.rs lines 64 to 65](https://github.com/slint-ui/slint/blob/a7967b37456d3f8ff7cea60d966fe47f87928636/internal/renderers/software/fonts/vectorfont.rs#L64-L65),
FemtoVG hashes `normalized_coords` in its glyph key,
and Skia has `font_cache::font_with_variations`.
The fix belongs in the language properties,
`FontRequest`,
`FontQueryKey`,
shaping,
and the renderer calls:
Skia and Qt take design-space coordinates,
while FemtoVG and the software renderer take normalized coordinates.

## Verification

Tested against upstream Slint `master` at commit `a7967b37456d3f8ff7cea60d966fe47f87928636`
and the fork `https://github.com/Aquaticat/slint` branch `font-variations`,
whose head is commit `5e1dad729d`,
and branch `font-variations-in-whole-commits` at commit `eaa50f1863`,
which holds the same tree in three commits against `a7967b37`.

The red test is commit `0d02582644` on the fork,
which contains only the tests and font fixture.
Running:

```sh
cargo test -p i-slint-renderer-software --test font_variations
```

failed to compile with the `Unknown property font-variations in Text` errors quoted in Symptom.
The full log is `keep/red-test-unknown-property-2026-12-31.log`
in the session scratch folder.

A second red state is commit `f8a008cda8` on `font-variations`,
which adds an `avar`-bent Noto Sans subset and its flat-`avar` reference.
Skia's `font_weight_700_draws_the_same_instance_as_font_variations` failed there,
and running the Qt case `font_variations_draw_at_measured_axes` on that commit's library
made it differ from the flat reference
in 1252 pixel channels by up to 9 levels.
Commit `3cb235a8b3` on `font-variations`,
or `8f8d227b73` on `font-variations-in-whole-commits`,
mends it.

The interpreter and Rust text suites,
the software renderer,
FemtoVG,
Skia and Qt pass on a rented Beam machine
running Ubuntu 24.04,
with Qt 6.8.3 installed under `/opt/qt` and `QT_QPA_PLATFORM=offscreen` for Qt:

- `SLINT_TEST_FILTER=text/ cargo test --manifest-path tests/Cargo.toml -p test-driver-interpreter --all-features`:
  43 text cases passed,
  including `test_interpreter_text_font_variations` and its default variant.
- `SLINT_TEST_FILTER=text/ cargo test --manifest-path tests/Cargo.toml -p test-driver-rust --all-features --test text`:
  49 text cases passed.
- `cargo test -p i-slint-renderer-software` text test binaries passed,
  including `font_variations_change_weight_without_changing_width`.
- `SLINT_TEST_REQUIRE_WGPU=1 cargo test --manifest-path tests/renderers/Cargo.toml --no-default-features --features femtovg --test femtovg`:
  all shared cases passed on llvmpipe (Vulkan).
- `cargo test --manifest-path tests/renderers/Cargo.toml --no-default-features --features skia --test skia`:
  all shared cases passed,
  and `cargo test -p i-slint-renderer-skia --features x11 --test text_layout_cache --test rendering`
  passed.
- `QT_QPA_PLATFORM=offscreen cargo test --manifest-path tests/Cargo.toml -p test-backends --test qt`:
  24 Qt backend cases passed,
  including `font_variations_draw_at_measured_axes`.
- `cargo test -p i-slint-backend-qt --lib` passed.
- `cargo clippy` on the touched core,
  renderer,
  backend and test crates passed with only
  pre-existing warnings,
  and `rustfmt --edition 2024 --check` on the touched files passed.

The Skia measurement at 24 px for `"Hamburgefonstiv"` in Noto Sans on the `font-variations` series:

- At upstream `a7967b37`,
  `font-weight: 700` drew row ink 373192,
  the sum of 255 minus red over the row.
- At `f8a008cda8` on the branch,
  the same `font-weight: 700` drew 375919,
  and so did `font-variations: ["'wght' 700"]` when the `avar` double-mapping was present.
- At `5e1dad729d` after the fix,
  both draw 373192 again,
  matching the flat-`avar` reference `font-variations: ["'wght' 705.02"]`.
  Noto Sans 700 normalizes through `avar` to 9995/16384,
  which the flat font at 705.02 reaches without `avar`.
- `GRAD` 150 on the Roboto Flex subset drew 295032 in both the pre-fix and fixed branch,
  and Noto Sans without `GRAD` stayed identical with and without `font-variations: ["'GRAD' 150"]`.

On Qt 6.8.3 after the fix,
the `font-weight: 700` row differs from the flat reference in at most two pixel channels
by one level,
caused by antialias rounding between the two font files,
while the pre-fix row differed by 1252 channels up to 9 levels.

Patterns that work cleanly with the fork,
as measured by `tests/cases/text/font_variations.slint` and the renderer tests:

- `font-variations: ["'GRAD' 150"]` on Roboto Flex draws denser glyph ink
  in both the software and FemtoVG renderers,
  while `preferred-width` stays equal to the unvaried text.
- At 24 px the test string `"Hamburgefonstiv"` has preferred width 183 px
  at default,
  at `GRAD` 150 and at `wght` 400;
  `wght` 900 gives 202 px,
  and a `wght` 400 entry in `font-variations` wins over `font-weight: 900`
  and gives 183 px again.
- `wdth` 25 gives 161 px,
  wraps the long test string into fewer lines,
  and changes `TextInput` cursor positions and elided widths at the same coordinates as drawing.
- `font-variations: []`,
  a binding to a `[string]` property,
  and `default-font-variations` on `Window` and `StyledText` are accepted.
- Noto Sans,
  which has no `GRAD` axis,
  draws pixel-identical rows with and without `font-variations: ["'GRAD' 150"]`,
  and its width is unchanged.

Patterns that fail on unmodified upstream `master`:
every property form above fails with the same compiler diagnostic,
because the property is absent from the builtin declarations.
No runtime error is reachable.

## Verified workarounds

The minimal upstream-compatible fix is the fork branch `font-variations`,
commits `0d02582644..5e1dad729d` against `a7967b37`,
or `font-variations-in-whole-commits`,
commits `60903fa182`,
`8f8d227b73` and `eaa50f1863` against `a7967b37`.
Fetch it with:

```sh
git fetch https://github.com/Aquaticat/slint.git font-variations-in-whole-commits
```

The change adds `font-variations` as a list of CSS variation settings
parsed by `parley::style::FontVariation::parse_css_list`,
stores it in `FontRequest.variations`,
includes it in `FontQueryKey`,
pushes `StyleProperty::FontVariations` in shaping,
stores the shaped `skrifa::instance::Location` in `ResolvedFont`,
and passes `normalized_coords` to FemtoVG,
Anyrender and the software renderer.
Skia and Qt take design-space coordinates,
so the explicit `font-variations` and synthesized axis values travel to them
through `GlyphRenderer::draw_glyph_run`;
`variation_design_settings` filters them to axes the font has
and lets explicit settings win.
Its tradeoffs:

- It adds a public Slint API of one property type plus window and styled-text defaults,
  so upstream API review may ask for a different combined font struct
  as discussed on [slint-ui/slint#11960](https://github.com/slint-ui/slint/pull/11960).
- It is a downstream fork until upstream accepts it;
  consumers must pin the fork and rebase it.
- An earlier fork revision inverted normalized coordinates through the linear `fvar` range only.
  That moved axes with a non-identity `avar` mapping:
  Noto Sans `font-weight: 700` drew near design 705 in Skia and Qt.
  The fix carries the font's own axis values instead,
  so `font-weight` and `font-variations` stay at the shaped location for an `avar` table,
  and `GRAD` is unchanged.
- A consumer-side alternative is baking the axis into a static font file
  with `fontTools.varLib.instancer`;
  its tradeoffs are a second font payload,
  a different family or file name in markup,
  and no run-time axis changes.
  That alternative was not verified in a Slint test here,
  and D218 rejected it for the player.

## What does not work

- Setting `font-weight` to simulate bold:
  Roboto Flex's `wght` changes widths,
  so wrapping and elision change.
- Setting `letter-spacing`:
  it widens spacing,
  not strokes,
  and does not match `GRAD`.
- Passing variations through `font-family` or a font file alias:
  Slint uses the family name only to query a face's default instance.
- Waiting for PR #11960:
  it adds a single `font-features` CSS string using `font-feature-settings` syntax,
  not variable axes,
  and is still a draft;
  maintainers asked for a list-based axis API.

## Upstream filing decision

`.out-of-scope/` has no Slint or font entry.
No issue or pull request was opened,
by instruction of the work item;
this document is the audit record and the fork branch is the prototype.

The six-constraint check:

1. It is upstream's fault:
   Slint 1.20 genuinely has no API for arbitrary OpenType variation axes.
   This is a missing capability,
   not a wording issue.
2. Upstream can fix it:
   the missing pieces are finite property plumbing,
   shaping,
   metrics and renderer coordinate conversion,
   as implemented in the fork branch.
3. Upstream supports the use case:
   maintainers responded to PR #11960 with a request for a list-based axis API;
   variable fonts are already parsed and shaped by Slint's parley,
   fontique and skrifa stack.
4. Upstream welcomes contributions:
   `CONTRIBUTING.md` welcomes issues and pull requests,
   asks that public API changes be discussed first,
   and has no rule against AI-assisted filings.
   GitHub search `gh search prs 'font-variations repo:slint-ui/slint' --repo slint-ui/slint --limit 10`
   returned no open variation-axis pull request;
   PR #11960 is the related draft.
5. Upstream is likely to fix it:
   maintainers asked for the capability on #11960;
   no maintainer declined a variation-axis API in the material read.
6. Minimal fix prototyped:
   yes,
   the fork branch contains the complete fix and passing tests for the requirement.

The draft is not filed;
the owner instructed no pull request,
comment or issue for this work.
The `font-variations-in-whole-commits` branch gives reviewers the same tree
in buildable commits with messages from the Slint commit template.
If filed later,
the poster's risk is ordinary public-repository exposure from maintainers
and trust or blocklist systems;
check the live repository rules on the day.
