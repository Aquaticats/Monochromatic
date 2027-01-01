# Our font axis property, offered to Slint

**Written by Claude** on 2026-12-31.
The owner had the text in front of them on 2027-01-01
and wants nothing filed at Slint before at least the next alpha is out
([issue 7390](https://github.com/Aquaticats/Monochromatic/issues/7390) reminds of it).
Nothing of it was sent to Slint.

## What is offered

Our copy of Slint has a property `font-variations`,
because the desktop player makes titles bolder without making them wider
([D218](../../package/music-player/design/decisions.md)).
The owner said yes to a pull request to Slint once the property runs in the player.
They are asked again when the time has come,
with the text as it is then.

## What Slint's own people said

- A list,
  not one string
  ([tronical on #11960, 2026-10-19](https://github.com/slint-ui/slint/pull/11960#issuecomment-6265922949)).
  Ours is a list.
- All font properties are to become one value first,
  and then font features and axes would cost less to add
  ([tronical, 2026-06-04](https://github.com/slint-ui/slint/pull/11960#issuecomment-4625190936)).
- That is not expected soon
  ([ogoffart, 2026-10-19](https://github.com/slint-ui/slint/pull/11960#issuecomment-6265628215)).
- Whoever adds a public property is to talk about it with them first
  ([`CONTRIBUTING.md`](https://github.com/slint-ui/slint/blob/master/CONTRIBUTING.md#pull-requests)).

So the text asks about the form before anything else,
and the pull request is a draft.
#11960 began the same way and was welcomed.

## Ready to be sent

The commits stand on `font-variations-in-whole-commits` in `Aquaticat/slint`,
three of them,
each for one concern,
from Slint's main branch of 2026-12-31.

Our first version drew text with Skia and Qt at other axis values than it was measured at,
also plain `font-weight: 700` in a font that bends an axis in its `avar` table.
That was mended before anybody saw it:
Skia draws such a text as it did before our change,
to the pixel,
and Qt differs in two color channels by one step
([what was found](../troubleshooting/slint-cannot-set-a-font-axis.md),
on `main` with the player's next version).

Not run:
Slint's own whole test suite,
its C++,
Node and Python tests,
and anything on Windows and the Mac.
Slint's checks do that once a pull request is open.

## The text

Title:
`Set the axes of variable fonts with new font-variations properties`

````markdown
<!-- description of the draft pull request -->
This adds `font-variations` to `Text` and `TextInput`, and `default-font-variations` to `StyledText` and `Window`. It is a draft because it adds public API: is a list property what you want now, or should this wait for the single font value you described in https://github.com/slint-ui/slint/pull/11960#issuecomment-4625190936?

```slint
Text {
    text: "Bold enough";
    font-family: "Roboto Flex";
    font-variations: ["'GRAD' 150"];
}
```

The case behind it is a list that marks its current row with bolder text. A higher `font-weight` also makes the text wider, so the row breaks or elides at another place. The `GRAD` axis of Roboto Flex thickens the strokes and keeps every width, and Slint has no way to set it.

Each entry has the syntax of one setting in CSS `font-variation-settings`. It is a list and not one string, as asked for in https://github.com/slint-ui/slint/pull/11960#issuecomment-6265922949. `font-weight` still sets `wght`, and a `wght` entry overrides it. An axis the font does not have is ignored. An empty list takes the window's `default-font-variations`.

Measuring, wrapping, eliding, the text cursor and drawing use the same axis values. `SimpleText` gets no new property.

Open: an entry that cannot be read as a setting is skipped without a message.

Tests: cases for the interpreter and Rust cover measuring, wrapping, eliding and the cursor. The software renderer, FemtoVG, Skia and Qt (6.8.3) each draw a text and compare it. Two small fonts are added with their licenses: a subset of Roboto Flex, and a Noto Sans without its `avar` mapping, which shows that Skia and Qt draw at the values the layout measured. I ran these on Linux only. Anyrender is changed and compiled but has no drawing test.
````
