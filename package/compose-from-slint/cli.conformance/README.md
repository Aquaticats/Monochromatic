# @monochromatic-dev/compose-from-slint-cli.conformance

Conformance bench for the Slint-to-Compose generator of
[`package/compose-from-slint/cli`](../../../doc/planning/compose-screens-from-slint-files.md).
It draws every example `.slint` file in Slint and in Compose with the same Roboto Flex font file and window size,
at 100,
130 and 200 percent text in light and dark,
and right to left where the example asks for it.
It compares places and sizes in logical pixels first,
then what a screen reader gets,
and fails with one line naming the file,
the element,
both places and both sizes while keeping both pictures and
their difference beside the failure.
A case whose side throws while drawing
is reported as not drawn with one line naming the missing picture and the reason,
adds no differing lines to the report,
and still ends the command nonzero;
the other cases still draw.
A drawn case whose side leaves a picture of one solid colour
or takes more than thirty seconds to draw
fails with one line naming that side and the reason.
Both sides wait for each example's animations to end before they measure and capture it,
so a screen that never comes to rest does not hold up the cases after it.

Status:
**unapproved and non-final**.
Written by Claude on 2026-12-31.
The bench is proven with two right hand-written examples,
one made-wrong fixture,
an animation example,
a never-resting example,
a variant example,
and with the generator's own
`cli/example/open_pill.slint` drawn labeled and icon-only through the generated Kotlin at every text scale,
palette and
reading direction.

## Running

```sh
pants --no-pantsd export-codegen //package/compose-from-slint/cli.conformance:test.unit
```

The command inside the test is `node src/cli.ts`:

```sh
node package/compose-from-slint/cli.conformance/src/cli.ts \
  --examples package/compose-from-slint/cli.conformance/examples \
  --fixtures package/compose-from-slint/cli.conformance/test-fixtures \
  --output some/scratch/folder
```

The player's nineteen screens (the whole window included;
`TrackListPane` is left out because Android draws that
list itself) live in `examples-player` and are drawn at 411 by 891 logical pixels,
at 100 and 200 percent text in light and dark:

```sh
node package/compose-from-slint/cli.conformance/src/cli.ts \
  --examples package/compose-from-slint/cli.conformance/examples-player \
  --output some/scratch/folder
```

`--generator FILE` names the built `compose-from-slint` program that writes a generated example's Kotlin;
it defaults to `package/compose-from-slint/cli/target/release/compose-from-slint`.

It prints one `PASS`,
`FAIL` or `NOT DRAWN` line per example and variant,
one `TIME` line per example,
one `TIME gradle` line for the single Gradle build,
and a `SUMMARY` line.
A variant whose side did not draw has `notDrawn` with the reason and an empty `failures` list in `report.json`,
so a sum of differing lines leaves that screen out.
It ends nonzero when any variant failed,
whether by a differing line or a missing picture.
The single Gradle invocation compiles and draws every example under Robolectric native graphics.

## How each side is measured

- **Slint** (`src/slint.ts`):
  `monochromatic-nested-wayland-session --headless --gpu software` hosts `slint-viewer`
  with `SLINT_EMIT_DEBUG_INFO=1` and its MCP server on.
  After the example's state is applied it waits 600 ms,
  longer than the longest animation the player's screens write,
  then reads `get_element_tree` for each named element's
  logical place,
  size,
  role,
  label,
  value and state,
  and `take_screenshot` for the picture.
  It runs from `slint-viewer 1.19.1` as installed by the repository's tool lock.
  The examples under `examples/` use no fork-only property,
  and the fork's 1.20 viewer lays `open_pill` out differently from right to left than the locked viewer and Compose do,
  so this check does not use the fork's viewer.
  GitHub's package tests job installs the locked `slint-viewer` and `monochromatic-nested-wayland-session`
  through its runner needs (`package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts`).
  A rented machine installs the Ubuntu packages its runner needs name
  and runs the same lock with
  `TOOLS='nested-wayland-session slint-viewer' node package/monorepo-task/core-exec/src/repo-tools-setup.ts`,
  then puts the two folders its `GITHUB_PATH` names first on `PATH`,
  so a fork-built viewer left on `PATH` does not shadow the locked one.
- **Compose** (`renderer/app/src/test/kotlin/.../ComposeBenchTest.kt`):
  one Robolectric test draws every case from
  `cases.json`,
  walks the unmerged semantics tree,
  writes each element's `boundsInRoot`,
  role,
  label,
  value and state,
  and captures the root `Box` to a PNG.
  The player's screens take the bench's `BenchText` table in their generated `Sp` global
  and draw under a density with font scale one,
  so line heights and rows grow with the letters and no letter is enlarged twice;
  the hand-written examples use `sp` under `LocalDensity(fontScale = variant text scale)`.
  The test turns the test clock's automatic advance off
  and advances it three fixed 1,000 ms steps after each case is composed,
  so animations have ended and a screen that never rests is still captured without blocking later cases.
  The shared text style sets `TextMotion.Animated`,
  which turns on Android's linear and subpixel text flags,
  so both sides add the same fractional advances instead of Android's default whole-pixel ones.
  The Kotlin file comes from the example's case file;
  the registry
  of entries is generated by `src/compose.ts`.

After both sides draw an example's variants,
the bench checks each side separately
that a dark variant's background corner colour differs from its light partner
and that a larger text-scale variant measures at least one text differently from 100 percent.
A variant whose wrapper ignores the bench setting fails with an `element=background`
or `element=text` line.

## Example contract

Each folder under an examples root holds `case.json` and its files:

```json
{
  "component": "Right",
  "width": 320,
  "height": 160,
  "rtl": false,
  "entry": "examples.right.ExampleContent"
}
```

- `entry` is the fully qualified Compose function `(dark: Boolean, rtl: Boolean, textScale: Float) -> Unit` that draws the screen.
- The Compose file is `<folder>.kt`;
  `kotlin` in `case.json` names another file relative to the folder.
- The Slint file is `<folder>.slint`;
  `slint` names another file relative to the folder.
- `generated: true` makes the bench generate the Compose window with `compose-from-slint` instead of using the hand-written Kotlin;
  `generateSlint` names the Slint source relative to the example (defaulting to `slint`),
  and
  `generateComponent` names the exported component (defaulting to `component`).
  Examples whose entry shares one Kotlin package and one generator source are generated in a single generator run,
  so screens sharing globals keep one set of generated globals.
- `variants` lists the variant names the example draws (such as `["text-100-light-ltr"]`);
  leaving it out draws the three text scales in light and dark,
  and right to left too when `rtl` is true.
- `edition` passes `--edition` to `slint-viewer`,
  and `experimentalFeatures` sets `SLINT_ENABLE_EXPERIMENTAL_FEATURES`
  for it,
  so the player's markup (which needs the fork's `font-variations` and reads `SlintInternal`) compiles in a
  viewer built from that fork.
- Every `.slint` example declares `in property <bool> bench-dark: false`,
  `in property <float> bench-text-scale: 1.0` and `in property <bool> bench-rtl: false`.
  It imports the repository's Roboto Flex file
  (`../../../../font/roboto-flex/android-res/font/roboto_flex.ttf` from `examples/<name>/`)
  and scales text with `BenchText.of(size, root.bench-text-scale)` from `shared/bench_text_scale.slint`.
- Every compared element has an `id :=` in Slint and the same string as a Compose `testTag`.
- `rtl: true` adds right-to-left variants;
  otherwise only left-to-right is drawn.
- `state: { "kind": "hovered" | "pressed" | "focused", "element": "id" }` asks an example for one state;
  the bench applies it with the viewer's MCP tool and with Compose test input before drawing.

## Tolerance and its measurement

Measured on 2026-12-31 with the right examples at 100,
130 and 200 percent text after both sides draw with fractional advances:

- boxes:
  place and size delta 0.00 px,
  tolerance 0.5 px in `src/compare.ts` (`BOX_TOLERANCE_PX`);
- fixed places:
  delta 0.00 px,
  tolerance 0.5 px (`PLACE_TOLERANCE_PX`);
- text sizes:
  width delta 0 px and height delta 1 px,
  tolerance 1 px (`TEXT_SIZE_TOLERANCE_PX`);
  a text's left edge may move by the same width gap when it is
  anchored to the end edge in a right-to-left layout.

To find where the earlier 5 px width gap came from,
one short text ("Hello world" at 20) and one long text
("The quick brown fox jumps over the lazy dog" at 20)
were measured at the three scaled sizes on both sides,
and each cause was removed in turn:

- Android's default whole-pixel text advances:
  Compose drew `Text` with
  `isSubpixelText` false and `isLinearText` false,
  which rounds each glyph advance;
  Slint's parley drew fractional advances.
  This was the whole gap:
  1,
  3 and 2 px on the short text,
  1,
  5 and 1 px on "42% done",
  2,
  7 and 5 px on the long text at 100,
  130 and 200 percent.
  With `TextMotion.Animated` on the Compose side every one of those gaps is 0 px.
- optical size (`opsz`):
  both sides in this bench draw Roboto Flex at its default axis value 14,
  so 0 px.
  If Compose instead sets `opsz` from the text size
  (the Android player sets one in `RobotoFlexFont.kt`,
  though its sp conversion multiplies by the linear font scale rather than Android's large-text table),
  the widths differ from Slint's default by
  3,
  6 and 17 px on "Hello world",
  0,
  2 and 8 px on "42% done",
  and 11,
  21 and 64 px on the long text at 100,
  130 and 200 percent.
- weight:
  both sides use 400,
  so 0 px;
  setting 700 widens the three texts by 8,
  7 and 11 px (short),
  1,
  4 and 5 px ("42% done") and 28,
  30 and 43 px (long) at those sizes.
  `GRAD` 150 changes none of their widths (0 px).
- Android's large-text scale table:
  both sides use the same rows and the same linear interpolation
  (`shared/bench_text_scale.slint` and Compose's `FontScaleConverterTable`),
  so 0 px.
- letter spacing:
  the bench sets 0 on both sides,
  so 0 px;
  Material 3's body large style brings 0.5sp tracking,
  which would add
  5,
  5 and 5 px on "42% done" and 22,
  21 and 22 px on the long text
  at 100,
  130 and 200 percent.
- kerning:
  both sides keep it on,
  so 0 px;
  turning it off changed the long text at 34 px by 1 px.

A box is arithmetic and gets no such slack;
text uses 1 px for the measured 1 px line-height rounding.
On a failure both pictures are copied to `<output>/failures/<example>/<variant>/slint.png` and `compose.png`,
and their difference is written as `diff.png`.

## What is not done

- Only `cli/example/open_pill.slint` is wired through the generator;
  the other hand-written examples stay hand-written.
- `ListView` examples wait for the generator to accept `ListView`.
- RTL in Slint has no built-in mirroring,
  so a hand-written example mirrors with `bench-rtl` itself in Slint while its Compose screen mirrors its
  relative offsets under `LocalLayoutDirection.Rtl`;
  a generated example whose `.slint` source mirrors itself with `bench-rtl` wraps its Compose side in
  `LocalLayoutDirection.Ltr` so the generated layout is not mirrored twice.
