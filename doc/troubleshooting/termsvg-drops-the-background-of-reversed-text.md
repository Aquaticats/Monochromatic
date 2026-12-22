# termsvg 0.13.0 exports reversed text without its background and dimmed

Written at 2026-12-22T01:48:14-05:00.
Unapproved and non-final:
written by this run from the release binary,
the tagged source,
and a prototype build,
with no second reader.
Each behaviour claim names its backing:
a real invocation or the producer's source.
The cast files are fixtures written by this investigation,
not captures of another program's output.

## Symptom

A recording with `ESC[7m` text loses the reversed background when `termsvg export` writes SVG.
Real invocation of `termsvg 0.13.0 (2af3376)` on a cast containing
`\u001b[7mREVERSED HEADER\u001b[0m\r\n\u001b[41m red background\u001b[0m\r\n`
wrote these elements between the window background and the clip path:

```xml
<!-- termsvg 0.13.0 output for the reversed and red-background rows -->
<rect width="100%" height="100%" fill="#282D35"/>
<rect width="480" height="100"/>
<rect class="a" y="25" width="180" height="25"/>
<text y="20" class="dim">REVERSED HEADER</text>
<text x="12" y="45">red background</text>
```

The red-background row has its own `<rect class="a" .../>` at `y="25"` and normal text.
The reversed row has no background rectangle at `y="0"`,
and its text carries the `dim` class with `opacity:0.5`.
The stylesheet holds `.a{fill:#800000}` and `.dim{opacity:0.5}`;
the text base fill is `#C0C0C0`.
Chromium,
through `agent-browser`,
computed `fill: rgb(192, 192, 192)` and `opacity: 0.5`
for the `REVERSED HEADER` text and found no background rectangle before `y="25"`.
The same output had the window chrome when `--no-window` was omitted.
The reported `top` column header uses the same SGR attribute and has the same missing background;
this run did not record `top` itself.

The defect affects the SVG export path checked here;
GIF and WebM output were not tested.
Other defects of the same release are recorded in [the termsvg vet](../audit/tech-termsvg-vet-2026-12-21.md):
`--minify` produces invalid XML for `]]>`,
XML-forbidden characters pass through,
and a bad theme name exits 0 after falling back.
This document covers reversed text only.

## Root cause

The chain runs from vt10x's SGR handling through termsvg's terminal adapter and colour catalog to the SVG row writer.

### Step 1: vt10x records SGR 7 as the reverse attribute

The SGR dispatcher calls `setAttr` at
[vt10x csi.go:164-165](https://github.com/hinshun/vt10x/blob/5011da428d0284a8c86b954d5ca9e4c4f9886975/csi.go#L164-L165):

```go
# github.com/hinshun/vt10x/csi.go:164-165
case 'm': // SGR - terminal attribute (color)
    t.setAttr(c.args)
```

`setAttr` sets the reverse mode for `ESC[7m` at
[vt10x state.go:625-626](https://github.com/hinshun/vt10x/blob/5011da428d0284a8c86b954d5ca9e4c4f9886975/state.go#L625-L626):

```go
# github.com/hinshun/vt10x/state.go:625-626
case 7:
    t.cur.Attr.Mode |= attrReverse
```

In the attribute bit table,
[vt10x state.go:13-20](https://github.com/hinshun/vt10x/blob/5011da428d0284a8c86b954d5ca9e4c4f9886975/state.go#L13-L20),
`attrReverse` is bit 0 (`1 << 0`),
`attrUnderline` is bit 1,
`attrBold` is bit 2,
and `attrItalic` is bit 4:

```go
# github.com/hinshun/vt10x/state.go:13-20
const (
    attrReverse = 1 << iota
    attrUnderline
    attrBold
    attrGfx
    attrItalic
    attrBlink
    attrWrap
)
```

That `setAttr` switch at
[vt10x state.go:606-693](https://github.com/hinshun/vt10x/blob/5011da428d0284a8c86b954d5ca9e4c4f9886975/state.go#L606-L693)
has no `case 2` for dim.
Real invocation confirmed that:
the cast row `\u001b[2mDIM SGR 2\u001b[0m` rendered as ordinary text with opacity 1.
vt10x has no dim attribute;
termsvg's `Dim` flag has another source.

### Step 2: vt10x swaps the colours but leaves the reverse bit set

When a glyph is stored,
[vt10x state.go:274-277](https://github.com/hinshun/vt10x/blob/5011da428d0284a8c86b954d5ca9e4c4f9886975/state.go#L274-L277)
swaps the glyph's foreground and background while `attrReverse` remains in `Mode`:

```go
# github.com/hinshun/vt10x/state.go:274-277
if attr.Mode&attrReverse != 0 {
    t.lines[y][x].FG = attr.BG
    t.lines[y][x].BG = attr.FG
}
```

The default colours are distinct sentinels,
`DefaultFG` and `DefaultBG`,
at [vt10x color.go:26-30](https://github.com/hinshun/vt10x/blob/5011da428d0284a8c86b954d5ca9e4c4f9886975/color.go#L26-L30):

```go
# github.com/hinshun/vt10x/color.go:26-30
const (
    DefaultFG Color = 1<<24 + iota
    DefaultBG
    DefaultCursor
)
```

So after `ESC[7m` with default colours,
vt10x stores `FG = DefaultBG` and `BG = DefaultFG`.
With `ESC[7;41m`,
it stores `FG = ANSI red` and `BG = DefaultFG`.
This swap is correct terminal behaviour.

### Step 3: termsvg maps bit 0 to `Dim` instead of a colour

termsvg copies the cell at
[termsvg terminal.go:62-73](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/terminal/terminal.go#L62-L73)
and maps the reverse bit into its `Dim` field:

```go
# github.com/mrmarble/termsvg/internal/terminal/terminal.go:62-73
func (e *Emulator) Cell(col, row int) Cell {
    c := e.term.Cell(col, row)
    return Cell{
        Char:       c.Char,
        Foreground: convertColor(c.FG),
        Background: convertColor(c.BG),
        Bold:       c.Mode&modeBold != 0,
        Italic:     c.Mode&modeItalic != 0,
        Underline:  c.Mode&modeUnderline != 0,
        Dim:        c.Mode&modeReverse != 0, // historical mapping: Dim tracks vt10x's reverse bit
    }
}
```

The same bit numbers are mirrored in termsvg's constants at
[termsvg terminal.go:19-27](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/terminal/terminal.go#L19-L27),
where `modeReverse = 1 << 0`.
The comment beside `Dim` names the historical mapping.
That mapping came from [PR 18][termsvg PR 18],
which answered [issue 16][termsvg issue 16]'s request for bold,
dim,
italic and underline styling.
Its commit `0e3727472e2dc4b7d7bb600abaa6177439478a58` implemented `isDim` as
[`g.Mode&1 != 0`](https://github.com/MrMarble/termsvg/blob/0e3727472e2dc4b7d7bb600abaa6177439478a58/internal/svg/svg.go#L273-L275),
which is `attrReverse`.
The earlier reading took bit 0 for a dim attribute,
but bit 0 in vt10x is reverse and vt10x has no dim bit.
`Dim` then flows through
[the IR processor](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/ir/processor.go#L242-L271)
into `CellAttrs.Dim`,
and the SVG renderer encodes it as `opacity:0.5` at
[termsvg attrs.go:8-17](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/renderer/svg/attrs.go#L8-L17):

```go
# github.com/mrmarble/termsvg/internal/renderer/svg/attrs.go:8-17
var textAttrs = [4]struct{ class, declaration, attribute string }{
    {"bold", "font-weight:bold", ` font-weight="bold"`},
    {"italic", "font-style:italic", ` font-style="italic"`},
    {"underline", "text-decoration:underline", ` text-decoration="underline"`},
    {"dim", "opacity:0.5", ` opacity="0.5"`},
}

func attrFlags(attrs ir.CellAttrs) [4]bool {
    return [4]bool{attrs.Bold, attrs.Italic, attrs.Underline, attrs.Dim}
}
```

`rowWriter` appends the class names at
[termsvg write_rows.go:132-140](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/renderer/svg/write_rows.go#L132-L140),
and `canvas.writePaintStyles` emits the `.dim{opacity:0.5}` rule at
[termsvg canvas.go:200-216](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/renderer/svg/canvas.go#L200-L216).
That is the dim grey text seen in Chromium.

### Step 4: both default colours collapse before the SVG background check

The second defect is in `convertColor` at
[termsvg terminal.go:85-98](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/terminal/terminal.go#L85-L98).
It maps both distinct vt10x defaults to one `color.Default`:

```go
# github.com/mrmarble/termsvg/internal/terminal/terminal.go:85-98
func convertColor(c vt10x.Color) color.Color {
    switch {
    case c == vt10x.DefaultFG || c == vt10x.DefaultBG:
        return color.Color{Type: color.Default}
    case c < 16:
        return color.FromANSI(uint8(c & 0xFF))
    case c < 256:
        return color.FromExtended(uint8(c & 0xFF))
    default:
        r := uint8((c >> 16) & 0xFF)
        g := uint8((c >> 8) & 0xFF)
        b := uint8(c & 0xFF)
        return color.FromRGB(r, g, b)
    }
}
```

`Catalog.Register` returns `DefaultID` for every `color.Default` at
[termsvg catalog.go:50-66](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/color/catalog.go#L50-L66):

```go
# github.com/mrmarble/termsvg/internal/color/catalog.go:50-56
func (c *Catalog) Register(col Color, palette *Palette) ID {
    if col.Type == Default {
        return DefaultID
    }

    rgba := col.ToRGBA(palette)
```

For reversed text whose swapped background is `DefaultFG`,
`run.Attrs.BG` is therefore `DefaultID`,
and `backgroundSpans` skips it at
[termsvg write_rows.go:61-67](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/renderer/svg/write_rows.go#L61-L67):

```go
# github.com/mrmarble/termsvg/internal/renderer/svg/write_rows.go:61-67
func (rw rowWriter) backgroundSpans(row ir.Row) []backgroundSpan {
    spans := make([]backgroundSpan, 0, len(row.Runs))
    for i, run := range row.Runs {
        endCol := runEndCol(run)
        if rw.rec.Colors.IsDefault(run.Attrs.BG) || endCol <= run.StartCol {
            continue
        }
```

For the default theme,
[termsvg theme.go:29-39](https://github.com/MrMarble/termsvg/blob/2af3376a5434267e765773311f67085ee44b9322/internal/theme/theme.go#L29-L39)
sets the default foreground to `#C0C0C0` and the window background to `#282D35`.
The reversed row paints no rectangle,
uses the default foreground `#C0C0C0` with `opacity:0.5`,
and shows the window background through it,
which is the dim grey text.
Deleting the `Dim` mapping alone would still leave that row without its background,
because both default sentinels would still become `DefaultID`.

With explicit colours the swap survives in part,
but the opacity still applies and any swapped default still collapses.
Real invocation of the fixture from the Symptom section gave:

- `\u001b[31;7mREVERSED RED FG\u001b[0m`:
  a red background rectangle at `y="75"` and `<text y="95" class="dim">`,
  so the red background survived while the text used default foreground dimmed at 0.5,
  instead of the default background colour;
- `\u001b[7;41mREVERSED RED BG\u001b[0m`:
  red text with both `a` and `dim` classes and no rectangle at `y="100"`,
  so the background that should have become default foreground was lost;
- `\u001b[7mREVERSED DEFAULT\u001b[0m`:
  no rectangle at `y="0"` and `<text y="20" class="dim">`,
  the reported failure.

## Verification

### Version under test and release checks

- `termsvg --version` printed `termsvg 0.13.0 (2af3376) built on 2026-11-09T23:19:31Z`.
- Release tag `v0.13.0` checked out at commit `2af3376a5434267e765773311f67085ee44b9322`.
- `termsvg-0.13.0-linux-amd64.tar.gz` SHA-256:
  `712e0736c3fb495e7c363af799b2e3f9c65c84c8bbf265b7cf80817176f74464`,
  matching the release checksums file and the GitHub digest.
- Extracted `termsvg` binary SHA-256:
  `f422a09cf3d4003066457c2f15f79f53ee59420d4d412101d504ce2c30a88273`.
- `go version -m` reported `go1.25.6`,
  module `github.com/hinshun/vt10x v0.0.0-20220301184237-5011da428d02`,
  commit `5011da428d0284a8c86b954d5ca9e4c4f9886975`.
- Source excerpts come from the tagged clone downloaded on 2026-12-22.

### Reproduction harness

Run from an empty directory on Linux amd64 with `curl`,
`sha256sum`,
`tar` and `xmllint`:

```sh
# doc/troubleshooting/termsvg-drops-the-background-of-reversed-text.md
work=$(mktemp --directory)
cd "$work"
curl --fail --location --silent --show-error \
  --output termsvg-0.13.0-linux-amd64.tar.gz \
  https://github.com/MrMarble/termsvg/releases/download/v0.13.0/termsvg-0.13.0-linux-amd64.tar.gz
printf '%s  %s\n' \
  712e0736c3fb495e7c363af799b2e3f9c65c84c8bbf265b7cf80817176f74464 \
  termsvg-0.13.0-linux-amd64.tar.gz | sha256sum --check
tar --extract --gzip --file termsvg-0.13.0-linux-amd64.tar.gz
printf '%s\n' \
  '{"version":3,"term":{"cols":40,"rows":4,"type":"xterm-256color"},"timestamp":0}' \
  '[0.0,"o","\u001b[7mREVERSED HEADER\u001b[0m\r\n\u001b[41m red background\u001b[0m\r\n"]' \
  > reverse.cast
./termsvg-0.13.0-linux-amd64/termsvg export reverse.cast --output reverse.svg --no-window --no-cursor
xmllint --noout reverse.svg
printf '%s\n' '--- rects ---'
grep --only-matching --extended-regexp '<rect[^>]*/>' reverse.svg
printf '%s\n' '--- texts ---'
grep --only-matching --extended-regexp '<text[^>]*>[^<]*</text>' reverse.svg
```

Real invocation on 2026-12-22 ran that block exactly as written and printed:

```text
# output of the reproduction harness
termsvg-0.13.0-linux-amd64.tar.gz: OK
--- rects ---
<rect width="100%" height="100%" fill="#282D35"/>
<rect width="480" height="100"/>
<rect class="a" y="25" width="180" height="25"/>
--- texts ---
<text y="20" class="dim">REVERSED HEADER</text>
<text x="12" y="45">red background</text>
```

`xmllint --noout reverse.svg` exited 0.
The missing rectangle at `y="0"` and the `dim` class are the failure.

### Patterns that work and patterns that fail

Every row in this section came from real invocations of the same 0.13.0 release binary
on one fixture cast exported with `--no-window --no-cursor`.
The fixture is this investigation's input,
not a stand-in for another program's output.

Patterns that work as expected:

- `\u001b[41m red background \u001b[0m` produced `<rect class="a" y="25" width="72" height="25"/>`
  and normal text with opacity 1.
- `\u001b[31m red foreground \u001b[0m` produced `<text y="70" class="a">` with fill `#800000` and no background.
- `\u001b[2m DIM SGR 2 \u001b[0m` produced ordinary text with opacity 1,
  confirming that vt10x does not store SGR 2 in the reverse bit.

Patterns that fail:

- `\u001b[7m REVERSED DEFAULT \u001b[0m` produced `<text y="20">` with class `dim`,
  fill `#C0C0C0`,
  opacity 0.5,
  and no background rectangle;
  expected background is the theme foreground `#C0C0C0`,
  with text in the theme background `#000000`.
- `\u001b[31;7m REVERSED RED FG \u001b[0m`
  produced a red rectangle at `y="75"` and dim default-colour text at opacity 0.5;
  expected a red background and text in the default background colour,
  with no dimming.
- `\u001b[7;41m REVERSED RED BG \u001b[0m` produced red text with class `a dim`,
  opacity 0.5,
  and no background rectangle at `y="100"`;
  expected a `#C0C0C0` background and red text,
  with no dimming.
- `--theme dracula` on the same cast produced base fill `#F8F8F2` and `.dim{opacity:0.5}`,
  still with no rectangle for `REVERSED DEFAULT`;
  expected background `#F8F8F2` and text `#282A36`.

### Minimal fix prototype

A fresh private clone was made from tag `v0.13.0`,
origin `https://github.com/MrMarble/termsvg.git`,
checked out at commit `2af3376a5434267e765773311f67085ee44b9322`.
The prototype diff changes `internal/terminal/terminal.go`,
`internal/color/color.go`
and `internal/color/catalog.go`.
It removes the `Dim` mapping from the reverse bit,
gives the two default colours explicit colour types,
and resolves them from the theme in `Catalog.Register`.
That keeps `Default` for ordinary default colours,
so plain cells still omit explicit colours and backgrounds,
while a reversed default becomes the opposite theme colour.

```diff
# git diff in the disposable prototype clone of termsvg v0.13.0
diff --git a/internal/color/catalog.go b/internal/color/catalog.go
index 113b294..25110f7 100644
--- a/internal/color/catalog.go
+++ b/internal/color/catalog.go
@@ -48,11 +48,18 @@ func NewCatalog(defaultFG, defaultBG color.RGBA) *Catalog {
 // If the color already exists, returns the existing ID.
 // Default colors return DefaultID.
 func (c *Catalog) Register(col Color, palette *Palette) ID {
-	if col.Type == Default {
+	var rgba color.RGBA
+	switch col.Type {
+	case Default:
 		return DefaultID
+	case DefaultForeground:
+		rgba = c.defaultFG
+	case DefaultBackground:
+		rgba = c.defaultBG
+	default:
+		rgba = col.ToRGBA(palette)
 	}
 
-	rgba := col.ToRGBA(palette)
 	key := colorKey{r: rgba.R, g: rgba.G, b: rgba.B}
 
 	if id, exists := c.lookup[key]; exists {
diff --git a/internal/color/color.go b/internal/color/color.go
index 9dd3cb0..4582bca 100644
--- a/internal/color/color.go
+++ b/internal/color/color.go
@@ -20,6 +20,10 @@ const (
 	ANSI
 	Extended
 	TrueColor
+	// DefaultForeground and DefaultBackground name the theme's default
+	// colours explicitly, so a reversed default colour stays visible.
+	DefaultForeground
+	DefaultBackground
 )
 
 func FromANSI(index uint8) Color {
diff --git a/internal/terminal/terminal.go b/internal/terminal/terminal.go
index 6804c4a..2aae19b 100644
--- a/internal/terminal/terminal.go
+++ b/internal/terminal/terminal.go
@@ -17,10 +17,10 @@ type Cell struct {
 }
 
 // Attribute bits of vt10x's Glyph.Mode. vt10x keeps them unexported
-// (attrReverse, attrUnderline, attrBold, attrGfx, attrItalic, attrBlink in
-// state.go), so they are mirrored here; keep in sync when upgrading vt10x.
+// (attrUnderline, attrBold, attrGfx, attrItalic, attrBlink in state.go), so
+// they are mirrored here; keep in sync when upgrading vt10x. vt10x already
+// swaps FG/BG for attrReverse in setChar, so reverse needs no output flag.
 const (
-	modeReverse   = 1 << 0
 	modeUnderline = 1 << 1
 	modeBold      = 1 << 2
 	modeItalic    = 1 << 4
@@ -63,12 +63,11 @@ func (e *Emulator) Cell(col, row int) Cell {
 	c := e.term.Cell(col, row)
 	return Cell{
 		Char:       c.Char,
-		Foreground: convertColor(c.FG),
-		Background: convertColor(c.BG),
+		Foreground: convertForeground(c.FG),
+		Background: convertBackground(c.BG),
 		Bold:       c.Mode&modeBold != 0,
 		Italic:     c.Mode&modeItalic != 0,
 		Underline:  c.Mode&modeUnderline != 0,
-		Dim:        c.Mode&modeReverse != 0, // historical mapping: Dim tracks vt10x's reverse bit
 	}
 }
 
@@ -82,6 +81,26 @@ func (e *Emulator) CursorVisible() bool {
 	return e.term.CursorVisible()
 }
 
+func convertForeground(c vt10x.Color) color.Color {
+	switch c {
+	case vt10x.DefaultFG:
+		return color.Color{Type: color.Default}
+	case vt10x.DefaultBG:
+		return color.Color{Type: color.DefaultBackground}
+	}
+	return convertColor(c)
+}
+
+func convertBackground(c vt10x.Color) color.Color {
+	switch c {
+	case vt10x.DefaultBG:
+		return color.Color{Type: color.Default}
+	case vt10x.DefaultFG:
+		return color.Color{Type: color.DefaultForeground}
+	}
+	return convertColor(c)
+}
+
 func convertColor(c vt10x.Color) color.Color {
 	switch {
 	case c == vt10x.DefaultFG || c == vt10x.DefaultBG:
```

The prototype built with Go `1.27.5` in a bounded CachyOS container with no network during tests.
Real invocation:

```sh
# inside the disposable prototype clone
go test ./internal/terminal ./internal/color ./internal/ir ./internal/renderer/svg
go build -o termsvg-patched ./cmd/termsvg
```

Targeted tests printed:

```text
# output of the prototype test run
ok  	github.com/mrmarble/termsvg/internal/terminal	0.002s
ok  	github.com/mrmarble/termsvg/internal/color	0.002s
ok  	github.com/mrmarble/termsvg/internal/ir	0.056s
ok  	github.com/mrmarble/termsvg/internal/renderer/svg	11.974s
```

The patched binary on the reproduction cast printed:

```text
# patched binary output for the reproduction cast
<rect class="b" y="0" width="180" height="25"/>
<rect class="c" y="25" width="180" height="25"/>
<text y="20" class="a">REVERSED HEADER</text>
<text x="12" y="45">red background</text>
<style>... .a{fill:#000000}.b{fill:#C0C0C0}.c{fill:#800000}</style>
```

`REVERSED HEADER` is now `#000000` on a `#C0C0C0` background at opacity 1.
The explicit-colour fixture rows also became black text on red for `31;7`,
and red text on `#C0C0C0` for `7;41`,
with no `dim` class.
With `--theme dracula` the patched binary painted reversed default text `#282A36` on `#F8F8F2`.
Only the targeted Go packages were run;
the full upstream test suite and the upstream linters were not run.

## Verified workarounds

### The project's chosen tool: asg 2.1.0

The project chose `asg` 2.1.0 in
[the terminal recordings plan](../planning/terminal-recordings-in-every-cli-readme.md).
A release binary was built from tag `v2.1.0` at commit `1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e`
with `cargo build --release --locked --offline -p asg` in a bounded CachyOS container.
The binary reported `asg 2.1.0`,
had SHA-256 `9cbe7a9a14a7c5b713e1552652f966c111a04a9f8e64af0e5c80eda378661b5e`,
and ran on the fixture cast with `--no-cursor` and with `--network none` in a container.

Real invocation on the same reproduction cast produced:

```xml
<!-- asg 2.1.0 output for the reversed and red-background rows -->
<rect x="0" width="150" height="22" fill="#b9c0cb"/>
<rect x="0" width="150" height="22" fill="#e88388"/>
<text y="16" class="s0">REVERSED HEADER</text>
<text x="10" y="16">red background</text>
<style>.s0{fill:#282d35}...</style>
```

`REVERSED HEADER` has a `#b9c0cb` background and `#282d35` text at opacity 1.
The red background row also kept its `#e88388` rectangle.
`asg --at 0 --no-cursor` produced the same static frame.
Source read:
`asg` resolves theme colours first and then swaps foreground and background
when `pen.is_inverse()` at
[asg renderer.rs:771-783](https://github.com/kingsword09/asg/blob/1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e/asg/src/renderer.rs#L771-L783):

```rust
# github.com/kingsword09/asg/asg/src/renderer.rs:771-783
fn effective_colors(pen: &Pen, theme: &Theme) -> (Rgb, Rgb) {
    let fallback = if pen.is_bold() {
        theme.bold
    } else {
        theme.foreground
    };
    let mut foreground = theme.resolve(pen.foreground(), fallback);
    let mut background = theme.resolve(pen.background(), theme.background);
    if pen.is_inverse() {
        std::mem::swap(&mut foreground, &mut background);
    }
    (foreground, background)
}
```

Tradeoffs:

- `asg` accepts only asciicast v3.
  Real invocation on a v2 fixture exited 1 with `unsupported asciicast version 2; only version 3 is supported`,
  matching [asg asciicast.rs:98-105](https://github.com/kingsword09/asg/blob/1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e/asg/src/asciicast.rs#L98-L105);
  v2 recordings need conversion first.
- Its theme interface differs:
  `--theme` takes a named theme or an 18-colour comma palette,
  not termsvg's 8/16-colour JSON file.
  A bad theme exited 2 with `error: invalid value 'not-a-theme' for '--theme <THEME>': unknown theme "not-a-theme"`.
- Its SVG geometry and defaults differ:
  no window chrome unless `--window`,
  different default font stack and sizes,
  and the SVG uses nested `<svg>` elements.
- There is no native GitHub release binary as of the vet;
  building from source took a Rust toolchain,
  and the vet found 144 normal/build packages in the native dependency tree,
  including TLS and font crates,
  in a young project with one maintainer.
- The input path accepts local paths,
  URLs and asciinema.org IDs,
  and compiles a network client at
  [asg input.rs:9-25](https://github.com/kingsword09/asg/blob/1a0b036f0c4e5e384dfff0f1e26daf98e8b69a1e/asg/src/input.rs#L9-L25);
  the project runs it offline in a container on local files.

### Narrow cast rewrite for a fixed theme

If the export must stay on termsvg,
rewriting the reverse sequence to explicit swapped colours avoids the opacity
and restores a background for a known palette.
Real invocation of the 0.13.0 release binary on a fixture with `ESC[30;47m` instead of `ESC[7m` produced:

```xml
<!-- termsvg 0.13.0 output for ESC[30;47mEXPLICIT SWAPESC[0m -->
<rect class="b" y="0" width="156" height="25"/>
<text y="20" class="a">EXPLICIT SWAP</text>
<style>... .a{fill:#000000}.b{fill:#C0C0C0}</style>
```

Tradeoffs:

- The rewrite needs a cast preprocessor that tracks SGR state and swaps each foreground and background,
  including 256-colour,
  truecolour,
  and theme defaults.
- It bakes the theme's colours into the cast,
  so the same rewritten cast no longer follows a different `--theme`.
- It was verified only on the simple default-theme pair this section rewrites,
  not on arbitrary stateful SGR sequences.

## What does not work

- Changing SVG paint flags does not fix it.
  Real invocations with `--svg-style=legacy` and `--svg-style=auto` produced byte-identical 757-byte SVG output,
  still with `<text class="dim">REVERSED HEADER</text>` and no background rectangle.
- Changing the SVG layout does not fix it.
  Real invocations with `--svg-layout=frames`,
  `bands`,
  `regions`,
  `scroll` and `auto` all produced the same 757-byte output for the fixture.
- `--minify` does not fix it.
  Real invocation produced 736 bytes,
  still with the `dim` class and no reversed background,
  and the vet records the separate invalid-XML defect for `]]>` under `--minify`.
- Changing the theme does not fix it.
  Real invocation with `--theme dracula` changed the default fill to `#F8F8F2`
  but still painted `REVERSED DEFAULT` with the `dim` class and no background.
- Removing only the `Dim:` line is not a complete fix.
  Source shows `convertColor` still maps both default sentinels to `color.Default`
  and `Catalog.Register` still returns `DefaultID`,
  so the reversed default background would still be skipped by `backgroundSpans`.

## Upstream filing decision

Nothing was posted:
no issue,
comment,
pull request,
fork or repository.
This section records the filing checks for a future session.

### Out-of-scope and duplicate search

Checked `.out-of-scope/` on 2026-12-22.
It lists exemptions for other tools and bug classes;
none names termsvg,
asciinema or terminal colour handling.
No exemption matched.

Searched the upstream repository on 2026-12-22:

- `gh issue list --repo MrMarble/termsvg --state all --limit 100` returned 13 issues,
  none about reversed video or missing backgrounds.
- `gh pr list --repo MrMarble/termsvg --state all --limit 100` returned 33 pull requests,
  none about reversed video.
- `gh search issues` and `gh search prs` for `reverse`,
  `reversed`,
  `inverse`,
  `background`,
  `SGR`,
  `reverse video`,
  `highlight`,
  `dim`,
  `opacity`,
  `7m`,
  `style`,
  on open and closed results,
  found no matching report.
- Related prior art is issue [#16][termsvg issue 16] and PR [#18][termsvg PR 18].
  Issue 16 requested bold,
  dim,
  italic and underline support;
  PR 18 added the style machinery and mapped vt10x mask 1 (bit 0,
  `attrReverse`) to `isDim`.
  Neither reports the reverse-background failure,
  so they are not duplicates.
- Checked default branch `main` at `2af3376a5434267e765773311f67085ee44b9322`
  and recent maintainer commits on the root-cause paths:
  the newest was the v0.13.0 refactor,
  with no later fix.
- Checked open PRs,
  upstream branches,
  and forks pushed after the release
  (`kundawang/termsvg`,
  `nonsleepr/termsvg`,
  `balcsida/termsvg`):
  no branch or commit names or shows a reverse-video fix.
- Checked repository files for a trust or blocklist system
  (`CONTRIBUTING.md`,
  `README.md`,
  `.github/`,
  `Taskfile.yml`,
  `.pre-commit-config.yaml`):
  no VOUCHED or similar list,
  no AI-acceptance ban,
  and no issue or PR templates were found.
  GitHub-side automation settings outside the repository were not visible;
  the two workflows touch lint,
  test,
  cross-compile and release only.

### Six-constraint check

1. Is it really upstream's fault?
   Yes.
   vt10x swaps the colours and keeps distinct default sentinels;
   termsvg maps `attrReverse` to `Dim` and collapses both defaults,
   so the fault is in termsvg's terminal adapter and colour catalog.
2. Can upstream fix it?
   Yes.
   The diff in "Minimal fix prototype" changes those termsvg files and passes targeted tests;
   no architectural blocker appeared.
3. Are they supporting this use case?
   Yes.
   `ESC[7m` is standard SGR reverse video used by terminal programs such as `top`;
   termsvg exports arbitrary asciicast and already added SGR style handling in PR 18.
4. Would the repo welcome our contribution?
   Yes.
   `CONTRIBUTING.md` asks for an issue with reproduction steps and a pull request referencing an existing issue,
   and asks feature proposals to be discussed first;
   it states no AI ban and no trust list was found.
   That is a written-contribution signal,
   not a guarantee a maintainer will merge.
5. Will they likely fix it?
   Plausible.
   No issue or stated non-goal opposes it,
   the maintainer answered the related style request in PR 18 and closed a burst of issues in November 2026,
   and no later fix or active work exists;
   absence of a signal is not a fail.
6. Have we prototyped a minimal fix compatible with their architecture?
   Yes.
   The diff in "Minimal fix prototype" is the complete targeted fix,
   verified to fail on the release binary and pass on the patched build with the fixture cast and targeted Go tests.

### Readiness check

1. Latest release and other maintained lines:
   reproduced on latest release `v0.13.0` on 2026-12-22;
   older tags `v0.12.0` through `v0.1.0` were listed but not tested,
   and no other maintained major line is declared in the repository.
2. Prior art:
   read issue 16 and PR 18 in full,
   plus closed PR 19 and recent commits on the root-cause paths;
   PR 18's `isDim` mapping is the historical source of the bit-0 mistake.
3. Target intake:
   read `CONTRIBUTING.md`,
   the repository file list and `.github/`;
   there is no issue template or pull request template,
   and `CONTRIBUTING.md` asks for reliable steps and OS/browser/terminal version.
   No required field only the poster can answer was identified.
4. Automation:
   the repository has two workflows,
   `golangci-lint.yml` and `release.yml`;
   neither contains triage,
   auto-label,
   auto-close or trust-list automation.
5. Day-of duplicate,
   work-in-progress and trust searches:
   run on 2026-12-22 with the queries listed in "Out-of-scope and duplicate search";
   the cited source still exists on `main` at the release commit.
6. Draft reproduction:
   the harness in Verification was run exactly as written on 2026-12-22,
   with the output recorded there.
7. Clean-runner reproduction repository with a pinned CI workflow:
   not run.
   This task forbids creating a repository or fork,
   so the two red CI runs the skill asks for were not made.
8. Verdict:
   all six upstream-filing constraints hold,
   but readiness item 7 is not done because the task forbids the needed repository.
   No recommendation to file is made,
   and the draft in "Draft issue" is marked do not file as-is until item 7 is done
   and the day-of checks are rerun.
   Filing is the poster's decision.
   It would put the poster's account in front of strangers;
   some repositories close or lock issues from unvouched accounts,
   or denounce the poster in trust lists that other projects read.
   This repository's files showed no such system on 2026-12-22,
   and the live repository should be checked again on the day of posting.

### Draft issue

Status:
do not file as-is.
Readiness item 7 (a public reproduction repository with a pinned CI workflow and two failing runs)
was not run under this task's no-repository instruction.

Title:
`fix(svg): keep background and default colours for reverse video (SGR 7)`

Labels:
none specified by the repository;
no issue template or label guidance was found.

~~~markdown
## What happens

`termsvg export` loses the background of reversed text (`ESC[7m`).
A cast with `ESC[7mREVERSED HEADERESC[0m` and red-background text
exports the reversed row with no background rectangle and with `opacity:0.5` on the text,
while the red-background row keeps its rectangle.

Reproduction on `termsvg 0.13.0`:

```sh
work=$(mktemp --directory)
cd "$work"
curl --fail --location --silent --show-error \
  --output termsvg-0.13.0-linux-amd64.tar.gz \
  https://github.com/MrMarble/termsvg/releases/download/v0.13.0/termsvg-0.13.0-linux-amd64.tar.gz
tar --extract --gzip --file termsvg-0.13.0-linux-amd64.tar.gz
printf '%s\n' \
  '{"version":3,"term":{"cols":40,"rows":4,"type":"xterm-256color"},"timestamp":0}' \
  '[0.0,"o","\u001b[7mREVERSED HEADER\u001b[0m\r\n\u001b[41m red background\u001b[0m\r\n"]' \
  > reverse.cast
./termsvg-0.13.0-linux-amd64/termsvg export reverse.cast --output reverse.svg --no-window --no-cursor
grep --only-matching --extended-regexp '<(rect|text)[^>]*>[^<]*' reverse.svg
```

Observed:

```xml
<rect class="a" y="25" width="180" height="25"/>
<text y="20" class="dim">REVERSED HEADER</text>
<text x="12" y="45">red background</text>
```

## Cause

- vt10x swaps foreground and background for SGR 7 in `state.go:274-277`,
  but leaves `attrReverse` (bit 0) set.
- termsvg reads that bit as `Dim` at `internal/terminal/terminal.go:71`.
- `convertColor` at `internal/terminal/terminal.go:85-98` collapses
  vt10x's distinct `DefaultFG` and `DefaultBG` into one `color.Default`.
- `Catalog.Register` returns `DefaultID` at `internal/color/catalog.go:51-53`,
  and `backgroundSpans` skips `DefaultID` at
  `internal/renderer/svg/write_rows.go:65-67`.
- `attrs.go:12` maps `Dim` to `opacity:0.5`.

Removing `Dim` alone would still lose the swapped default background.

## Suggested fix

- In `internal/terminal/terminal.go`,
  stop mapping the reverse bit to `Dim`,
  and keep the two default sentinels distinct.
- In `internal/color/color.go` and `internal/color/catalog.go`,
  add explicit default foreground and background colour types
  resolved from the theme's default colours.
- Add regression tests for reverse default, reverse with explicit colours,
  and ordinary dim handling.

I prototyped this change in a disposable clone of v0.13.0:
targeted `go test ./internal/terminal ./internal/color ./internal/ir ./internal/renderer/svg`
passed, and the patched binary exports reversed text with its background and opacity 1.
~~~

## What could not be checked

- Only the Linux amd64 release binary and SVG export were tested;
  GIF,
  WebM,
  other platforms and older release tags were not tested.
- The patched prototype ran targeted Go package tests only,
  not the full upstream test suite,
  upstream linters or cross-compiles.
- No public reproduction repository with two CI runs was created,
  and nothing was posted upstream,
  under the task's no-repository instruction.
- No live GitHub README rendering was checked;
  Chromium rendered the local SVG files.
- No second-vendor review of this document or the prototype was run.

[termsvg issue 16]: https://github.com/MrMarble/termsvg/issues/16#:~:text=bold%2Fdim%2Fitalic%2Funderline
[termsvg PR 18]: https://github.com/MrMarble/termsvg/pull/18#:~:text=Add%20support%20for%20text%20style
