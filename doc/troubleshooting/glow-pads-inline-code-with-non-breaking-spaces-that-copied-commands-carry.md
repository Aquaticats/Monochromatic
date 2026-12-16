# glow 3.0.0 (glamour v2.0.1) pads inline code with U+00A0, so a command copied from its rendering fails

Unapproved and non-final:
written by the session on 2026-12-06 after the owner asked for it
("This might be a `glow` issue.
If so,
that deserves a /troubleshooting-doc.").

## Symptom

The owner read `package/ssg/aquati.cat/HANDOVER.fastly-token-environment.md` in `glow`,
copied the commands of its Steps section,
and ran them.
Both answered with an HTTP 404 for a URL whose repository name ends in `%C2%A0`,
the UTF-8 bytes of U+00A0 (no-break space),
and a second attempt's copy also put one before the command name:

~~~text
failed to fetch public key: HTTP 404: Not Found (https://api.github.com/repos/Aquaticats/Monochromatic%C2%A0/environments/site-publish-fastly/secrets/public-key)
bash: command not found:  gh
failed to delete secret FASTLY_API_TOKEN: HTTP 404: Not Found (https://api.github.com/repos/Aquaticats/Monochromatic%C2%A0/actions/secrets/FASTLY_API_TOKEN)
~~~

A shell splits words at U+0020 and not at U+00A0,
so a U+00A0 copied before or after a command stays glued to the first or last word:
before `gh` it makes a command name nobody has,
and after `Monochromatic` it becomes part of the repository argument,
which `gh` percent-encodes into the URL.
Nothing changed on GitHub in either case.

What triggers it:
an inline code span (a word in single backticks),
rendered with the `dark`,
`light` or `pink` style (`dark` is the default),
copied together with the padding cells on either side of it.
A fenced code block does not trigger it in any style tested.

## Root cause

glow 3.0.0 renders with glamour v2.0.1
([glow `go.mod` line 8](https://github.com/charmbracelet/glow/blob/add5e7a1f63cf0b1de4dfb457c147986e1b1d1fb/go.mod#L8)):

~~~go
	charm.land/glamour/v2 v2.0.1
~~~

glamour turns each inline code node into a `CodeSpanElement` styled with the style's `Code` block
([`ansi/elements.go` lines 364 to 370](https://github.com/charmbracelet/glamour/blob/95c93db04489cebf252ec856584445c7e85ee276/ansi/elements.go#L364-L370)):

~~~go
	case ast.KindCodeSpan:
		n := node.(*ast.CodeSpan)
		...
			Renderer: &CodeSpanElement{
				...
				Style: cascadeStyle(ctx.blockStack.Current().Style, ctx.options.Styles.Code, false).StylePrimitive,
~~~

and writes the style's prefix,
the code and the style's suffix as one run
([`ansi/codespan.go` lines 12 to 15](https://github.com/charmbracelet/glamour/blob/95c93db04489cebf252ec856584445c7e85ee276/ansi/codespan.go#L12-L15)):

~~~go
func (e *CodeSpanElement) Render(w io.Writer, _ RenderContext) error {
	_, _ = renderText(w, e.Style, e.Style.Prefix+e.Text+e.Style.Suffix)
	return nil
}
~~~

The `dark` style sets that prefix and suffix to U+00A0,
on purpose
([`styles/styles.go` lines 247 to 254](https://github.com/charmbracelet/glamour/blob/95c93db04489cebf252ec856584445c7e85ee276/styles/styles.go#L247-L254)):

~~~go
		Code: ansi.StyleBlock{
			StylePrimitive: ansi.StylePrimitive{
				Prefix:          "\u00a0", // Use non-breaking space to prevent hard breaks
				Suffix:          "\u00a0", // Use non-breaking space to prevent hard breaks
				Color:           stringPtr("203"),
				BackgroundColor: stringPtr("236"),
			},
		},
~~~

The `light` style does the same
([lines 456 to 463](https://github.com/charmbracelet/glamour/blob/95c93db04489cebf252ec856584445c7e85ee276/styles/styles.go#L456-L463)),
and so does `pink`
([lines 654 to 661](https://github.com/charmbracelet/glamour/blob/95c93db04489cebf252ec856584445c7e85ee276/styles/styles.go#L654-L661)).
The generated `styles/dark.json` carries the character itself in its `code` block
([lines 85 to 90](https://github.com/charmbracelet/glamour/blob/95c93db04489cebf252ec856584445c7e85ee276/styles/dark.json#L85-L90)),
where it reads as a space.
The `dracula` and `tokyo-night` styles give `code` a colour and no prefix or suffix,
and `ascii` and `notty` add none either.

The padding is the background-coloured cell on each side of a code span,
and the comment gives its purpose:
a U+0020 there is a place to wrap,
so at a narrow width the padding can end one line while its code starts the next.
That is the bug [glow issue 819](https://github.com/charmbracelet/glow/issues/819) reports against glow 2.1.0:
"I would expect the space to be non-breakable".
The U+00A0 is what prevents it.
A terminal copies the characters in the cells it shows,
so a selection that takes the padding takes the U+00A0.

An earlier reading was wrong.
The session first said the character had come in with a copy from the rendered text of a Claude Code question,
which had restated the commands,
and wrote so in the message of commit `d7c280befe`.
The owner then said the copy came from `glow`,
and the evidence agrees:
the runbook file holds no U+00A0,
`glow --style dark` puts 94 into its rendering,
and `glow --style notty` none.
A comment on that commit corrects its message.

## Verification

Versions under test:
`glow version 3.0.0 (add5e7a)` at `/usr/bin/glow`,
whose source is commit `add5e7a1f63cf0b1de4dfb457c147986e1b1d1fb` (tag `v3.0.0`),
built with glamour `v2.0.1`,
commit `95c93db04489cebf252ec856584445c7e85ee276`.
Read 2026-12-06.

The harness renders one inline code span and one fenced block in each built-in style and counts U+00A0:

~~~sh
# in an empty folder of your own
printf '%s\n' 'Inline: run `gh secret list --repo Aquaticats/Monochromatic` now.' '' '```sh' 'gh secret list --repo Aquaticats/Monochromatic' '```' > catalog.md
for style in dark light pink dracula tokyo-night ascii notty; do
  glow --style "$style" --width 100 catalog.md > out.txt
  printf '%s inline=%s other=%s\n' "$style" \
    "$(rg 'Inline' out.txt | rg --count-matches '\xA0' || echo 0)" \
    "$(rg --invert-match 'Inline' out.txt | rg --count-matches '\xA0' || echo 0)"
done
~~~

What it printed:

- Fails,
  with U+00A0 on each side of the inline code span:
  `dark inline=2`,
  `light inline=2`,
  `pink inline=2`.
- Clean:
  `dracula`,
  `tokyo-night`,
  `ascii` and `notty`,
  each `inline=0`.
- The fenced block:
  `other=0` in every style.
- Two custom styles made from glamour's `dark.json`,
  one with the code prefix and suffix empty and one with U+0020:
  `inline=0` both.

The wrap trade-off,
with a file holding five `test` code spans on one line and `glow --width 30`,
colours stripped and U+00A0 shown as `<NBSP>`:

~~~text
-- dark
  <NBSP>test<NBSP> <NBSP>test<NBSP> <NBSP>test<NBSP>
  <NBSP>test<NBSP> <NBSP>test<NBSP>
-- dark with U+0020 padding
   test   test   test   test
  test
~~~

With U+0020 the fifth span's leading padding stays on the first line and its code moves to the second,
the split glow issue 819 shows.

## Verified workarounds

- Copy the raw Markdown instead of the rendering.
  In glow's pager the key `c` copies the document's `Body`
  ([`ui/pager.go` lines 167 to 172](https://github.com/charmbracelet/glow/blob/add5e7a1f63cf0b1de4dfb457c147986e1b1d1fb/ui/pager.go#L167-L172)),
  which is the file's own bytes (`md.Body = string(data)` in `ui/stash.go`),
  through OSC 52 and the system clipboard.
  Trade-off:
  it copies the whole document,
  not one command,
  and needs the pager.
- Render with `glow --style notty`,
  `ascii`,
  `dracula` or `tokyo-night`.
  Trade-off:
  `notty` and `ascii` drop the colours,
  and `dracula` and `tokyo-night` are other palettes with no background behind inline code.
- Keep `dark` but drop the code padding:
  save glamour's `styles/dark.json` with `jq '.code.prefix = "" | .code.suffix = ""'`
  and render with `glow --style <that file>`.
  Trade-off:
  the code's background ends flush against its first and last characters.
- Write commands a reader will copy as fenced code blocks,
  which no style tested pads.
  Trade-off:
  a block takes more lines than an inline span,
  and it only helps documents we write.
- Type the command instead of copying it,
  which is what the owner did to finish the Fastly runbook.

## What does not work

- Padding with U+0020 in a custom style.
  The copy comes out clean,
  but at a narrow width the padding splits from its code,
  as the wrap catalog shows.
- Blaming the text Claude Code renders for a question.
  The owner's copy came from `glow`,
  as the earlier-reading paragraph of "Root cause" records.

## Upstream filing decision

`.out-of-scope/`,
read 2026-12-06,
has no entry for glow or glamour.

Searches of 2026-12-06,
with `gh search issues` across open and closed states:
glamour,
for "non-breaking space",
"nbsp",
"copy code",
"copy paste",
"U+00A0" and "00a0",
found nothing;
glow,
for the same terms,
found only issue 819,
which asks for the non-breaking padding rather than against it.
`gh search prs` on glamour for "non-breaking" and `gh search commits` for "non-breaking" and "hard breaks" found nothing.
The newest commit touching `styles/styles.go` is `c293649244` of 2026-06-12,
a lint fix;
no open work on the code path was found.

1.  Is it really upstream's fault?
    No.
    The U+00A0 is a deliberate choice with its reason written beside it,
    and a copy that carries it is the cost of that choice,
    not a defect in the code that makes it.
2.  Can upstream fix it?
    They could change it,
    with U+0020 or no padding,
    but the wrap catalog shows U+0020 brings back the split of issue 819,
    so a change trades one report for another rather than fixing both.
3.  Are they supporting this use case?
    No document was found on copying from glow's rendering;
    the pager's `c` key copies the raw file,
    which reads as the copy path glow offers.
4.  Would the repo welcome our contribution?
    glamour's `CONTRIBUTING.md` says "Contributions are welcome!"
    and asks for tests with a fix;
    no policy on AI-assisted filings was found in it,
    in `.github/` of either repository,
    or in glow's issue template.
5.  Will they likely fix it?
    Leaning no for a revert:
    the comment states the purpose,
    and issue 819's reporters asked for exactly this behaviour.
6.  Have we prototyped a minimal fix?
    No,
    and the auto-prototype step does not apply:
    constraints 1 and 5 do not hold.

Decision:
do not file.
Filing would put the poster's account in front of maintainers with a report against a behaviour they chose on purpose,
and whether to post anything is the poster's decision alone.
No readiness check was run,
because no draft is marked fileable.
The draft in section `Upstream filing decision` is kept as a record and is not to be filed as it stands.

Draft,
do not file as-is:

~~~md
# Inline code padding is U+00A0, so a command copied from glow's rendering fails in a shell

The dark, light and pink styles pad inline code with U+00A0
(styles/styles.go lines 247 to 254, 456 to 463 and 654 to 661 at v2.0.1).
Selecting a rendered code span in glow 3.0.0 and pasting it into a shell glues a U+00A0
to the first or last word, so `gh ... --repo owner/name` sends `owner/name%C2%A0`.

The padding prevents the wrap split of charmbracelet/glow#819, so plain spaces are not the fix.
Would a documented note (or an option) for readers who copy commands be welcome,
or is the pager's `c` (copy contents) the intended route?
~~~
