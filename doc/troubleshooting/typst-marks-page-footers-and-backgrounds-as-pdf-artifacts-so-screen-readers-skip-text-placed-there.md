# Typst 0.15.1 marks page footers and page backgrounds as PDF artifacts, so a notice placed only there never reaches a screen reader, while poppler's text extraction still scatters background text through the page

## Status

Unapproved and non-final.
Written 2026-12-02T23:17:25-05:00 by the session that added a sanitized-copy notice
to the PII-free builds of a resume and a CV typeset in Typst,
from what it measured that evening.
The owner has not declared it complete.

## Symptom

A notice saying the document is a sanitized copy sat only in the page footer (`set page(footer: ...)`).
It rendered on every page and `pdftotext` extracted it,
yet the PDF's structure tree,
which screen readers read,
did not hold it:

```text
pdfinfo -struct-text cv.pdf | grep --count --ignore-case sanitized   ->  0
pdftotext -layout cv.pdf -  | grep --count --ignore-case sanitized   ->  6
```

A second copy drawn as large rotated text in the page background (`set page(background: ...)`)
stayed out of the structure tree as intended,
but plain `pdftotext` (no `-layout`) split its glyphs into lines of one or two letters
and put them between the body's sections,
for example lines holding only `Y`,
`P`,
`O`,
`C` after a section heading.
Anything that reads a PDF's text layer the same way,
such as a resume parser,
gets those stray letters mixed into the body.

## Root cause

Typst wraps the page header,
footer and background in artifacts when it lays out each page
([crates/typst-layout/src/pages/run.rs:218-220][run-rs]):

```rust
// crates/typst-layout/src/pages/run.rs:218
let header = header.clone().map(|h| h.artifact(ArtifactKind::Header));
let footer = footer.clone().map(|f| f.artifact(ArtifactKind::Footer));
let background = background.clone().map(|b| b.artifact(ArtifactKind::Background));
```

The documentation of `pdf.artifact` says so,
and says the marking cannot be undone for content inside it ([Typst docs, pdf.artifact][artifact-doc]):

```text
Typst will automatically mark certain content, such as page headers,
footers, backgrounds, and foregrounds, as artifacts.

Once something is marked as an artifact, you cannot make any of its contents
accessible again.
```

Artifacts are left out of the structure tree that assistive technology reads,
so text that exists only in a footer or background is never announced.
This is intended:
a footer usually repeats page furniture such as page numbers.

Poppler's `pdftotext` extracted the artifact text along with everything else in this run;
why its default reading-order mode splits rotated glyphs into short lines was not traced in poppler's source.

## Verification

Versions:
Typst 0.15.1 (commit `9dfd3a08500b7896045f907433cf7b4b02434fad`),
poppler `pdftotext` and `pdfinfo` 26.11.0,
qpdf 12.4.2.

### Probe

Five one-page documents,
each compiled with `typst compile probe-<name>.typ`,
decompressed with `qpdf --qdf --stream-data=uncompress`,
and searched for `/Artifact`:

```typst
// probe-footer.typ; the other probes swap the footer for the line named in the catalog
#set page(width: 200pt, height: 200pt, footer: [FOOTERTEXT])
BODYTEXT
```

Marked as artifacts:

- Body plus `footer: [FOOTERTEXT]`:
  `/Artifact<</Attached[/Bottom]/Subtype/Footer/Type/Pagination>>BDC`.
- Body plus `background: [BGTEXT]`:
  `/Artifact<</BBox[0 0 200 200]/Type/Background>>BDC`.
- Body plus `#pdf.artifact[ARTTEXT]` (positive control):
  `/Artifact BMC`.

Not marked:

- Body text alone,
  and two body paragraphs:
  no `/Artifact` at all (negative controls).

`pdfinfo` reported `Tagged: yes` for every probe.

### The documents after the workarounds

The PII-free CV,
built with both workarounds in `Verified workarounds`:
`pdfinfo -struct-text` holds the notice once (the in-flow banner),
`pdftotext -layout` holds it on every page (banner plus footers),
and plain `pdftotext` holds no `SANITIZED` from the watermark.
The builds without the notice were byte-identical before and after the change (`cmp`).

## Verified workarounds

### Put the notice in the page flow as well

An ordinary block placed after the header is page content,
so it is tagged and announced;
the footer copy stays for sighted readers on later pages.
The icon inside it is wrapped in `pdf.artifact` so a screen reader does not announce its private-use glyph:

```typst
// the in-flow copy; the footer and watermark copies are artifacts
#let sanitized-banner = block(
  width: 100%,
  fill: brand-bg,
  stroke: (left: 3pt + brand-dark),
  inset: (x: 8pt, y: 4pt),
  text(fill: brand-dark)[#pdf.artifact(mi(icon-info)) #h(2pt) #strong[Sanitized copy:] identifying details removed. Full version on request: <address>],
)
#if not pii {
  block(above: 6pt, below: 6pt, sanitized-banner)
}
```

Tradeoffs:
it takes vertical space on the first page
(a one-page resume stayed on one page only after the banner's own gaps were tightened),
and a screen reader announces it once,
not on every page.

### Draw a background watermark from outlines

Typeset the watermark in its own Typst file,
export it with `typst compile --format svg`,
and use the SVG as the page background
(`background: image("watermark.svg", width: 100%, height: 100%)`).
Typst's SVG export draws glyphs as paths:
the exported file held no `<text>` element and 35 `<path>` elements.
The placed SVG is still a background artifact
(`/Artifact<</BBox[0 0 612 792]/Type/Background>>BDC`) and adds nothing to the structure tree or to `pdftotext` output.

Tradeoffs:
an extra build step,
since the SVG must be exported again after its source changes,
and the watermark cannot be selected or searched,
which is the point.

## What does not work

- The notice in the footer alone:
  it is an artifact,
  so assistive technology never reads it (`Symptom`).
- Making footer content accessible again:
  the `pdf.artifact` documentation says content inside an artifact cannot become accessible;
  not tried.
- Watermark text typeset directly in the page background:
  it is an artifact for assistive technology,
  but plain `pdftotext` scatters its letters through the body.

## Upstream filing decision

1.  Upstream's fault:
    no;
    Typst documents the artifact marking of headers,
    footers and backgrounds ([Typst docs, pdf.artifact][artifact-doc]).
2.  Upstream can fix it:
    not applicable;
    it is intended behaviour.
3.  Supported use case:
    yes for the workarounds;
    the same documentation sends decorative content to artifacts
    and leaves meaningful content in the page flow.
4.  Contribution welcome:
    not assessed;
    nothing to contribute.
5.  Likely to fix:
    no;
    the behaviour is documented.
6.  Prototype:
    not applicable.

Poppler's extraction of artifact text was measured only,
not investigated,
so no poppler filing was considered.
Nothing is drafted,
filed or commented.

[run-rs]: https://github.com/typst/typst/blob/9dfd3a08500b7896045f907433cf7b4b02434fad/crates/typst-layout/src/pages/run.rs#L218-L220
[artifact-doc]: https://typst.app/docs/reference/pdf/artifact/#:~:text=Typst%20will%20automatically%20mark%20certain%20content
