# Chromium does not hyphenate Catalan, so `hyphens: auto` cannot contain a long Catalan compound

Unapproved and non-final.
Written 2026-12-03 by the run of branch `fix/ssg-aquati-cat-smaller-visible-fixes`.

## Symptom

A heading whose compound word has no break point runs off the right edge of a 320px page,
and the page gains sideways scroll.
On aquati.cat,
`/ca/web-resources` grew 28px for `dissenyador/desenvolupador`
(`package/ssg/aquati.cat/SURVEY.visible-defects-of-a-build-of-main-2026-12-02.md`,
finding D5).

## What was measured

`hyphens: auto` on the element,
with `lang="ca"` on the document,
changed nothing in the Chromium agent-browser drives (158.0.8127.36,
its own version warning).

The probe is one heading in a 288px box,
rendered three ways,
each read through `Range.getClientRects()` and `scrollWidth`:

```html
<!DOCTYPE html>
<html lang="ca">
<head><meta charset="utf-8"><style>
body{margin:0;font-family:sans-serif}
.box{inline-size:288px}
[data-hyphens]{hyphens:auto}
[data-wrap]{overflow-wrap:anywhere}
</style></head>
<body>
<div class="box"><h2 id="plain">Nick Punt (lloc web personal d'un gran dissenyador/desenvolupador front-end): recomano fer-hi una ullada</h2></div>
<div class="box"><h2 id="hyphen" data-hyphens>Nick Punt (lloc web personal d'un gran dissenyador/desenvolupador front-end): recomano fer-hi una ullada</h2></div>
<div class="box"><h2 id="wrap" data-wrap>Nick Punt (lloc web personal d'un gran dissenyador/desenvolupador front-end): recomano fer-hi una ullada</h2></div>
</body></html>
```

Read in that browser at a 320px viewport:

- no declaration:
  `scrollWidth` 333 in a 288px box,
  five lines,
  widest line 333.
- `hyphens: auto`:
  `scrollWidth` 333,
  five lines,
  widest line 333,
  identical to the first.
- `overflow-wrap: anywhere`:
  `scrollWidth` 288,
  six lines,
  widest line 281,
  no overflow.

The real page,
served at 4399 with the declaration in place,
measured `scrollWidth` equal to `clientWidth` at 320px and at 1280px,
in the light and the dark scheme,
on `/ca/web-resources`,
`/en/magicbread` and `/ca/magicbread`.

Chromium hyphenates only the languages it ships patterns for,
and Catalan is not one of them here,
so the language attribute and the declaration are both correct
and neither breaks the word.

## Workaround

State both declarations,
and let an engine that carries the patterns take the first:

```css
:where(h1, h2, h3, h4, h5, h6) {
  hyphens: auto;
  overflow-wrap: break-word;
}
```

The page then stays inside the viewport everywhere.
The cost is that a word broken by the fallback carries no hyphen,
which is what a reader of `/ca/web-resources` sees in Chromium at 320px:
`dissenyador/desenvolup` and then `ador front-end`.

`overflow-wrap: anywhere` also fixes it,
but it counts its break opportunity when the browser computes an element's minimum size,
which `break-word` does not;
headings want the narrower effect of `break-word`.

## Limits

Whether Firefox ESR 140,
the project's browser baseline,
hyphenates Catalan was not measured:
no Firefox is reachable from these probes.
A run that has one should open the probe in section `Limits` and read the same three widths.
