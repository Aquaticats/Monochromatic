# Slint 1.19.1 rejects OpenType feature bindings on Text when a clock needs tabular digits

## Symptom

The owner pointed out "Inter has tabular number mode."
and requested "/troubleshooting-doc slint."
Inter Variable contains the `tnum` alternates.
The player needs them so that `1:11` and `4:44` take equal space at the same font size.

Codex reproduced both diagnostics with `slint-viewer 1.19.1`.

- `font-feature-settings: "tnum";` gives `error: Unknown property font-feature-settings in Text`.
- `font-features: "tnum";` gives `error: Unknown property font-features in Text`.

## Root cause

Slint resolves a binding against the element's declared properties.
The pinned [`internal/compiler/builtin_elements.rs:1087-1098`][properties] includes size and weight.
The `Text` declarations in this version have no OpenType feature selector.

```slint
// internal/compiler/builtin_elements.rs, Text
in property <length> font-size;
in property <int> font-weight;
```

[`internal/compiler/object_tree.rs:2470-2495`][lookup] looks up the name and diagnoses an invalid property.
The name fails before the renderer sees the string.

```rust
// internal/compiler/object_tree.rs, binding lookup
let lookup_result =
    self.lookup_property(&unresolved_name, PropertyLookupMode::ComponentLocal);
```

```rust
// internal/compiler/object_tree.rs, diagnostic for an unknown property
format!( "Unknown property {unresolved_name} in {}{hint}", self.base_type)
```

The [Parley setup in `internal/core/textlayout/sharedparley/shaping.rs:114-132`][parley] applies weight and size.
Changing weight does not select `tnum`.

```rust
// internal/core/textlayout/sharedparley/shaping.rs
builder.push_default(parley::StyleProperty::FontSize(self.pixel_size.get()));
```

## Verification

Save this component in a disposable directory and run `slint-viewer --check clock.slint`.

```slint
// clock.slint
export component Probe inherits Window {
    Text { text: "1:11"; font-features: "tnum"; }
}
```

### Working bindings

Replacing the binding with `font-weight: 400;` exits 0.
The bundled font also exposes the tabular glyphs through its character map.
Run this check from the repository root with Python and FontTools whenever the font changes.

```python
# package/music-player/desktop-app/ui/fonts/InterVariable.ttf
from fontTools.ttLib import TTFont
font = TTFont("package/music-player/desktop-app/ui/fonts/InterVariable.ttf")
cmap = font.getBestCmap()
table = font["GSUB"].table
subs = {src: dst for r in table.FeatureList.FeatureRecord if r.FeatureTag == "tnum"
        for i in r.Feature.LookupListIndex for t in table.LookupList.Lookup[i].SubTable
        for src, dst in t.mapping.items()}
for char, code in zip("0123456789:", [*range(0xe071, 0xe07b), 0xe095]):
    assert subs[cmap[ord(char)]] == cmap[code]
    print(char, hex(code), cmap[code], font["hmtx"][cmap[code]][0])
```

Codex verified all ten digits at 1328 font units each and the tabular colon at 550.
The ordinary `1` and `4` measured 833 and 1323.

### Failing bindings

The component as written and the variant with `font-feature-settings` both exit 1.
The two property names have different diagnostics under **Symptom**.

## Verified workaround

Keep ordinary clock strings for accessibility and use the bundled Inter glyphs for painting.
The adapter in `package/music-player/desktop-app/src/ui_deck_clock.rs:9-26` maps the digits and colon.
The conditional callback in `ui/deck_labels.slint` leaves other families and unwired previews alone.
This component draws `1:11` with the bundled font.

```slint
// clock.slint, beside a copy of InterVariable.ttf
import "InterVariable.ttf";
export component Probe inherits Window {
    Text {
        font-family: "Inter Variable";
        text: "\u{e072}\u{e095}\u{e072}\u{e072}";
        accessible-role: text;
        accessible-label: "1:11";
    }
}
```

The player uses the duration's rendered width for both clocks.
A track of `10:00` reserves another minute digit from the start.
The slider therefore keeps its width through `9:59` to `10:00`.
Codex verified this with the window test and checked the visible insets in a 3× desktop capture.

```bash
# From the repository root
mise run //package/music-player/desktop-app:test -- --filter-expr 'test(short_clock_digits)'
```

The private characters are specific to this font file.
A replacement font needs the character map check.
Never put these characters in copyable time strings or screen reader labels.
Remove the adapter when a shipped Slint version accepts the feature and the drawing and accessibility tests pass.

## What does not work

Layout alignment positions boxes.
It cannot select glyphs.
Reserving the width of `888:88` left unused room on short tracks,
and the original test checked only the boxes.
The duration transition test caught the unchanged slider width at `10:00` before the fix.

## Upstream filing decision

Nothing to add to [Slint draft pull request 11960][draft].
It already demonstrates `tnum` with Inter and proposes a feature property.
Codex checked the open draft and its discussion.
No external message was posted.

### Six constraints and readiness (2026-12-17T00:43:25-05:00)

- Attribution is a missing control in Slint 1.19.1.
  The bundled font provides the glyphs.
- A compiler property and renderer plumbing are feasible as shown by the upstream draft.
- Ordinary text rendering is supported.
  Arbitrary feature selection is proposed in the draft.
- Codex checked the contribution guide,
  README and GitHub templates for AI restrictions and found no matching prohibition.
  A duplicate proposal adds nothing.
- A maintainer expressed interest in the draft.
  Its API and delivery remain unsettled.
- The existing prototype covers this case.
  Codex tested the consumer adapter and did not build a competing upstream patch.

Codex checked the installed release and its pinned source,
searched issues and pull requests for `font features`,
`font-features` and `opentype`,
and checked `.out-of-scope/` for exclusions.
The Slint mention there concerns host packages.
Other maintained versions,
fork branches,
filing automation and a clean-runner upstream reproduction were not tested.
This entry makes no filing recommendation.

[properties]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/compiler/builtin_elements.rs#L1087-L1098
[lookup]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/compiler/object_tree.rs#L2470-L2495
[parley]: https://github.com/slint-ui/slint/blob/5d235f5fbf237c74d18c1c6af4dd1821fe46acd0/internal/core/textlayout/sharedparley/shaping.rs#L114-L132
[draft]: https://github.com/slint-ui/slint/pull/11960
