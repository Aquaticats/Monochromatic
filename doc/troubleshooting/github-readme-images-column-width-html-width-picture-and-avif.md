# GitHub's README images: the column width, an HTML width, `<picture>` and AVIF from the Worker

Unapproved and non-final:
written by an agent,
and the owner has not read it.
Every fact below was measured on 2026-12-02 against github.com rendering `package/music-player/README.md`,
on a throwaway branch where the probe needed one
(`test/music-player-readme-html-image-probe` and `test/music-player-avif-readme-render-probe`,
both deleted afterwards).

## The column, and how wide an image is drawn

The README column is at most 1012 CSS px wide,
measured with windows 1440 to 2560 CSS px wide,
on both the blob and the tree view.
At a 1280 CSS px window it is 861 CSS px wide.

A Markdown image is drawn at the smaller of its natural width and the column.
So a capture 3036 px across fills the column,
and one narrower than 3036 px is drawn stretched to the column when the column is wider than the image:
at a display pixel ratio of 2,
a 1000 px desktop capture was drawn at 861 CSS px,
that is,
1722 device pixels wide for 1000 source pixels,
and even at a ratio of 1 its text was resampled to 0.861 of its size.
A Markdown image of 443 CSS px natural width was drawn at 443 CSS px.

## An HTML `width`, and a `<picture>` per colour scheme

The same page on the same throwaway branch showed both of the following through GitHub's image proxy.

- `<img src="..." width="400">` was drawn at 400 CSS px,
  so an explicit HTML width overrides the column for an image narrower than it.
- A `<picture>` element with `prefers-color-scheme` sources showed the dark AVIF to a dark-scheme browser
  and the light one to a light-scheme browser.
  A reader therefore sees one scheme per view,
  which is a way to show one image per view and still serve both schemes.

## AVIF from the LFS Worker

GitHub's image proxy serves an AVIF held by the LFS Worker:
a 1000 by 800 image from the Worker answered `content-type: image/avif` and was drawn at its natural width of 1000,
beside a PNG control that also loaded.

The same 1000 by 800 image measured 21,819 bytes as AVIF
(`avifenc`,
quality 80,
4:4:4) against 90,138 bytes as PNG.

## The linter's rule reads HTML images since `78673d8bf3`

Before that commit,
`lint:monochromatic-lint` reported no finding for `<img>` or `<picture>`,
and the `markdown/lfs-image-url` rule and the `markdown/autofix` policy read Markdown images only:
a relative `<img src>` naming an LFS file was neither reported nor rewritten,
while a relative Markdown image on the same page was both (the control).
Since `78673d8bf3` the rule reads an `img`'s `src` and the `srcset` URLs of an `img` and a `source`
through a tokenizer,
in HTML blocks and inline HTML,
with one test per form and a control that fails without the change.
The rule's own description is in `package/linter/monochromatic-lint/README.md`,
"Native Markdown rules".

## What this does not say

No probe ran on a phone or a tablet browser,
no probe ran on the file view,
and nothing here was measured at a window between 1280 and 1440 CSS px wide.
