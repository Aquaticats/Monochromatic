# Slint 1.19.1 skips missing glyphs in a software render of the player heading

Note added 2027-01-01:
Slint master now passes glyph zero to the software renderer as FemtoVG does,
so both renderers draw the missing-glyph box.
The numbered sample in `package/music-player/desktop-app/src/ui_deck_heading_render_tests.rs`
was therefore changed back to the unnumbered Japanese names.

## Symptom (2026-12-18T17:43:36-05:00)

At `a9d573cdf3f` the test `deck_names_wrap_before_a_cut_and_leave_equal_ink_gaps` passed
with a Japanese fallback font and failed with only DejaVu installed.
Nextest reported `夜明けのランタン LANTERN ALBUM vol.3: 239..487` on a 640 px window.
The visible margins in that frame were 239 and 152 px.
The wrapped example gave `超銀河鉄道 (Cosmic Polaris Express): 137..556`
once the first example had a visible number in front of it.

## Root cause

The test assumed the software renderer and the window would paint the same missing glyph.
For the Slint 1.19.1 sources in the desktop lockfile,
Codex checked the two renderer crates against their source commit `5d235f5fbf237c74d18c1c6af4dd1821fe46acd0`.
[The software glyph loop][software] skips a zero identifier.

```rust
// internal/renderers/software/lib.rs:3841-3844
for positioned_glyph in glyphs_it {
    let Some(id) = std::num::NonZero::new(positioned_glyph.id as u16) else {
        continue;
    };
```

[The FemtoVG renderer][gpu] passes the identifier through.

```rust
// internal/renderers/femtovg/itemrenderer.rs:1074-1080
let mut glyphs_it = glyphs_it
    .map(|glyph| femtovg::PositionedGlyph {
        x: glyph.x + dx,
        y: glyph.y + y_offset.get() + dy,
        glyph_id: glyph.id as u16,
    })
    .peekable();
```

With no Japanese face available,
the first visible marks in the software frame were the Latin letters.
The player drawn with FemtoVG showed boxes in the same space.
Changing the player's centering to match the software frame would have moved those visible boxes.

## Verification

Use a private font directory and the same installed DejaVu files for both runs.
In a checkout at `a9d573cdf3f` run the following from the repository root.
Run it again after `180f45dc2f6` with a fresh directory.
Replace the source directory if the distribution stores DejaVu elsewhere.

```bash
# Repository root, on the test host
mkdir --parents "$HOME/temp/agent"
chmod 700 "$HOME/temp/agent"
base=$(mktemp --directory "$HOME/temp/agent/deck-fonts-$(date +%F).XXXXXXXX")
mkdir --parents "$base/fonts" "$base/cache"
cp /usr/share/fonts/TTF/DejaVu*.ttf "$base/fonts/"
printf '<fontconfig><dir>%s/fonts</dir><cachedir>%s/cache</cachedir></fontconfig>\n' \
  "$base" "$base" > "$base/fonts.conf"
FONTCONFIG_FILE="$base/fonts.conf" task-run //package/music-player/desktop-app:test -- deck_names_wrap_before
```

- Working cases include the Latin names,
  the Japanese examples on a machine with matching fonts and the numeric examples with the reduced font set.
- The unnumbered Japanese names failed the software check with the reduced set.
  The corresponding Linux app at 3× gave margins of 453 and 454 px for the album and 244 and 244 px for the wrapped pair.
  Both slash gaps measured 18 px in each capture.

## Verified workaround

Use the same mixed names with an initial track or album number in the software test.
The change keeps a measurable first stroke without a download or a different tolerance.

```diff
# package/music-player/desktop-app/src/ui_deck_heading_render_tests.rs
-        ("夜明けのランタン LANTERN ALBUM vol.3", "05 Tide", false),
+        ("01 夜明けのランタン LANTERN ALBUM vol.3", "05 Tide", false),
-            "超銀河鉄道 (Cosmic Polaris Express)",
+            "02 超銀河鉄道 (Cosmic Polaris Express)",
```

Codex checked the same assertions on the ordinary and reduced font sets.
The numbered sample does not exercise a Japanese first stroke.
Keep [the first-stroke checks](music-player-deck-heading-cuts-a-folder-with-room-left.md)
in the installed application and use a font covering those characters.
Remove the fixture distinction if both renderers agree for missing glyphs.

## What does not work

Changing only the single-line case still leaves the wrapped folder without an initial visible stroke.
Checking just the x position of a layout rectangle misses the difference altogether.

## Upstream filing decision

Codex found nothing to file on 2026-12-18.
No owner review of this test change is recorded.

- The failure is in the test's assumption about two backends.
  It does not show a misplaced name in a window with the required fonts.
- Slint could choose a common missing-glyph policy.
- The glyph loops support text,
  but the evidence gives no guarantee of identical rendering when a font lacks characters.
- The [README][readme],
  [contribution guide][contribute] and [bug template][template] welcome reports.
  Codex found no restriction on reports of this kind in those files or the pull request template.
- The tracker searches for `missing glyph` with `software`,
  `glyph zero`,
  `glyph 0` and `notdef` returned a Windows fallback report involving an available Chinese font.
  That case differs from a missing font.
  The recent software renderer changes concerned paths,
  resource cleanup and image caching.
  No maintainer decision on matching missing-glyph policies was established.
- Codex verified a consumer fix.
  The test assumption does not establish an upstream defect warranting a renderer patch.
  No upstream prototype,
  filing automation check or clean-runner upstream reproduction was needed for a local fixture change.

[software]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/renderers/software/lib.rs#L3841-L3844
[gpu]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/renderers/femtovg/itemrenderer.rs#L1074-L1080
[readme]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/README.md?plain=1#L174-L179
[template]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/.github/ISSUE_TEMPLATE/1-bug-report.yaml#L4-L6
[contribute]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/CONTRIBUTING.md?plain=1#L3-L6
