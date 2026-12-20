# Starship 1.27.0 to 1.28.1: `$fill` prints its symbol once with no column left, so a prompt line that exactly fits wraps

Diagnosed 2026-12-20T08:40:12-05:00 by a Claude Code session working for the owner.
No second reviewer checked this record.
The owner's words on the behavior,
from that conversation:

> I would expect a better prompt to be able to intelligently wrap the entire clock.

The record cites no acceptance of a fix,
because it proposes none upstream.

## Symptom

In bash under OdyTTY 0.17.5,
in a pane 97 columns wide,
the clock that ends the first prompt line loses its last character to the next row:
the first row ends `08:13:1`,
and the next row holds `3` alone.
Starship prints no warning and no error.

The configuration that showed it:

```toml
# ~/.config/starship.toml
format = "$all$fill$time$line_break$jobs$battery$status$container$netns$os$shell$character"

[fill]
symbol = " "

[time]
disabled = false
format = "[$time]($style)"
```

The trigger is a line whose text,
everything on it except its fills,
is as wide as the terminal or wider.
There are two variants:

- Text exactly as wide as the terminal:
  the line comes out one fill symbol too wide,
  and the terminal wraps that much.
- Text wider than the terminal:
  the line is too wide by the excess and by one fill symbol.

## Root cause

1.  The bash integration gives Starship the width bash holds in `COLUMNS`,
    at [`src/init/starship.bash#L70`][bash-init] (1.28.0):

    ```bash
    # starship/src/init/starship.bash:70
    local -a ARGS=(--terminal-width="${COLUMNS}" --status="${STARSHIP_CMD_STATUS}" --pipestatus="${STARSHIP_PIPE_STATUS[*]}" --jobs="${STARSHIP_NUM_JOBS}" --shlvl="${SHLVL}")
    ```

2.  The function that paints one line states the rule in its own comment,
    at [`src/painted.rs#L86-L88`][paint-line-rule]:

    ```rust
    // starship/src/painted.rs:86-88
    /// Paints one line. Fills share the width the rest of the line leaves, with
    /// remainder columns going to the first fills. Without a width, or without
    /// room for each fill, they keep their natural width.
    ```

3.  It gives the fills a width only when each one gets a column,
    at [`src/painted.rs#L109-L114`][fill-widths]:

    ```rust
    // starship/src/painted.rs:109-114
    let mut widths = width.filter(|_| fills > 0).and_then(|width| {
        let available = width.checked_sub(text_width(segments))?;
        let share = available / fills;
        (share > 0)
            .then(|| (0..fills).map(move |fill| share + usize::from(fill < available % fills)))
    });
    ```

    With no column available,
    `share` is zero and `widths` is `None`.
    With text wider than the terminal,
    `checked_sub` has already returned `None`.

4.  A fill that got no width keeps its pattern as written,
    at [`src/painted.rs#L132-L137`][fill-arm]:

    ```rust
    // starship/src/painted.rs:132-137
    Kind::Fill => {
        let pattern = printable(value);
        let text = match widths.as_mut().and_then(Iterator::next) {
            Some(width) => stretch(pattern, width),
            None => pattern,
        };
    ```

5.  So 97 columns of text in a pane 97 columns wide become a line of 98 columns,
    and the terminal moves the last character to the next row.

The user documentation says what a fill does with extra space,
and nothing about a line that has none,
at [`docs/config/README.md#L1680-L1684`][fill-docs]:

```markdown
<!-- starship/docs/config/README.md:1680-1684 -->
## Fill

The `fill` module fills any extra space on the line with a symbol. If multiple `fill` modules are
present in a line they will split the space evenly between them. This is useful for aligning
other modules.
```

### The first reading, that the terminal drew a symbol too wide, was wrong

The first reading was that OdyTTY draws one of the prompt's symbols a column wider than Starship counts.
Three measurements disproved it:

- A probe inside a detached OdyTTY 0.17.5 session printed each symbol at column one
  and asked the terminal for the cursor position (`CSI 6n`).
  OdyTTY advanced one column for the branch icon `U+E0A0` and for `U+2718`,
  and two columns for `U+2601` followed by `U+FE0F` and for `U+1F95F`.
  Starship counted the same widths,
  measured with `format = "<symbol>$fill|"` at `--terminal-width=20`.
- In an OdyTTY window whose pty reported 80 columns,
  the cursor reached column 80,
  and a line of 80 characters left it at column 80 of the same row.
- The live panes reported 97 columns to `stty size`,
  and the first row of the reported prompt holds 97 columns.

## Verification

Versions under test,
each printing the same four lines:

- 1.27.0:
  the archive `starship-x86_64-unknown-linux-gnu.tar.gz` of release `v1.27.0`,
  whose sha256 equalled the published `.sha256` file.
- 1.28.0:
  the Arch package at `/usr/bin/starship`,
  built from the commit the links in section `Root cause` pin.
- 1.28.1:
  the binary at `~/.local/share/monochromatic-dev/toolchain-global/bin/starship`.

The source in section `Root cause` was read at 1.28.0 alone.
`src/painted.rs` dates from 2026-11-21,
after release 1.27.0,
so 1.27.0 and 1.28.1 are covered by their output,
not by their source.

The harness,
run as written against 1.28.0:

```sh
# Any directory. The text of the line is "abcde" and "|", six columns.
probe=$(mktemp --directory "${HOME}/temp/agent/starship-fill-probe.XXXXXXXX")
printf 'add_newline = false\nformat = "abcde$fill|"\n' > "${probe}/starship.toml"
for width in 5 6 7 8; do
  printf 'width=%s => ' "${width}"
  env -i HOME="${probe}" STARSHIP_CONFIG="${probe}/starship.toml" TERM=xterm-256color \
    /usr/bin/starship prompt --terminal-width="${width}" | sed --regexp-extended 's/\x1b\[[0-9;]*m//g'
  echo
done
```

```text
width=5 => abcde.|
width=6 => abcde.|
width=7 => abcde.|
width=8 => abcde..|
```

### Clean catalog

- Width 7:
  `abcde.|`,
  seven columns,
  the fill taking the one column left.
- Width 8:
  `abcde..|`,
  eight columns.

### Failing catalog: text exactly as wide as the terminal

- Width 6:
  `abcde.|`,
  seven columns in a terminal of six.

### Failing catalog: text wider than the terminal

- Width 5:
  `abcde.|`,
  seven columns in a terminal of five.

### The reported prompt, rebuilt

A fixture repository in a folder named `Monochromatic`,
on branch `main`,
with a stash,
a modified file,
a deleted file and a `bun.lock`,
gives the reported status `[$✘!]`.
With the owner's configuration and `starship prompt --terminal-width=<width>`,
the first line is 98 columns at every width tried:

- Width 98:
  the line fits,
  with one fill column.
- Width 97:
  the line is one column too wide,
  which is the reported state.
- Width 96:
  the line is two columns too wide.

## Verified workarounds

### Keep the text of the line narrower than the terminal

Dropping the region from the Google Cloud segment removes ten columns:

```toml
# ~/.config/starship.toml
[gcloud]
format = 'on [$symbol$account(@$domain)]($style) '
```

In the fixture at width 97 the line is then 97 columns,
ten of them fill.

Tradeoff:
the region is no longer shown,
and the wrap returns whenever the text reaches the terminal's width again,
in a narrower pane or with a longer branch name.

### Take the clock off the filled line

```toml
# ~/.config/starship.toml
format = "$all$line_break$jobs$battery$status$container$netns$os$time $shell$character"
```

In the fixture the first line is 89 columns at widths 96,
97 and 98,
because no fill is left on it.

Tradeoff:
the clock is no longer right-aligned,
and the first line still wraps as ordinary text in a pane narrower than its text.

## What does not work

- **Blaming the terminal's symbol widths.**
  Section `The first reading, that the terminal drew a symbol too wide, was wrong` holds the measurements.
- **Masking the account at the same length.**
  A custom module that prints the account with `*` between its first and last characters keeps the width,
  so the fixture's line is still 98 columns at width 97.
- **An empty fill symbol.**
  With `symbol = ""` the harness prints `abcde|` at widths 6 and 12:
  the overflow is gone,
  and so is the alignment.
- **Asking Starship to move or hide the clock.**
  The `fill` module's options are `symbol`,
  `style` and `disabled`;
  none acts on a segment that does not fit.

## Upstream filing decision

`.out-of-scope/` has no entry for Starship
(`rg --ignore-case starship .out-of-scope/` on 2026-12-20 matched nothing),
so the search and the six constraints apply.

### Duplicate and work-in-progress search

Run on 2026-12-20 with `gh search issues --repo starship/starship --include-prs`:

- `fill` returned results,
  which shows the search ran.
  The nearest ones measure the width of escaped or joined text,
  not a line without room:
  issues [#7854][issue-7854],
  [#7420][issue-7420] and [#7744][issue-7744],
  and pull requests [#7907][pr-7907],
  [#7743][pr-7743],
  [#7747][pr-7747] and [#7738][pr-7738].
- Pull request [#7575][pr-7575] stops a hang with a zero-width symbol,
  [#7111][pr-7111] adds a second fill module with a space as its symbol,
  and [#7482][pr-7482] lets a fill read the style of the segment after it.
  The descriptions of #7111 and #7482 and the report in #7854 were read;
  none changes or mentions what a fill prints without room.
- `fill wraps`,
  `fill extra line`,
  `fill overflow width`,
  `fill one character too wide`,
  `fill module width`,
  `fill newline`,
  `fill terminal width wrap` and `right align wraps` each returned nothing.
- `gh pr list --repo starship/starship --state all --search 'fill in:title'` listed the pull requests already named,
  and `gh api repos/starship/starship/commits --method GET -f path=src/painted.rs` listed two commits,
  of 2026-11-21 and 2026-12-06,
  neither about a line without room.

### The six constraints

1.  **Is it really upstream's fault?**
    No.
    The behavior is the rule the source states
    ("without room for each fill,
    they keep their natural width"),
    and three releases behave alike.
    A report would ask for different behavior,
    not for a defect to be repaired.
2.  **Can upstream fix it?**
    Yes.
    The width is known in this case,
    so a fill could print nothing when no column is left.
3.  **Are they supporting this use case?**
    Yes.
    The documentation presents the fill for aligning other modules.
4.  **Would the repo welcome our contribution?**
    Not assessed for this release.
    [`doc/troubleshooting/starship-cli-git-command-timeout.md`](starship-cli-git-command-timeout.md)
    quotes the contribution and AI policies as they stood at 1.26.0.
5.  **Will they likely fix it?**
    No signal either way was found in the searches.
6.  **Have we prototyped a minimal fix compatible with their architecture?**
    No.
    Constraint 1 fails,
    so the prototype requirement does not apply.

### Filing result

Nothing to file,
and no draft is kept.
Filing a request for changed behavior would be the poster's decision,
and an agent-written report that a maintainer judges low-effort can follow the poster's account to other projects.
No filing is recommended.

[bash-init]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/init/starship.bash#L70
[paint-line-rule]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/painted.rs#L86-L88
[fill-widths]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/painted.rs#L109-L114
[fill-arm]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/src/painted.rs#L132-L137
[fill-docs]: https://github.com/starship/starship/blob/ba231256ab937d08262f9081103eae88081d343f/docs/config/README.md?plain=1#L1680-L1684
[issue-7854]: https://github.com/starship/starship/issues/7854
[issue-7420]: https://github.com/starship/starship/issues/7420
[issue-7744]: https://github.com/starship/starship/issues/7744
[pr-7907]: https://github.com/starship/starship/pull/7907
[pr-7743]: https://github.com/starship/starship/pull/7743
[pr-7747]: https://github.com/starship/starship/pull/7747
[pr-7738]: https://github.com/starship/starship/pull/7738
[pr-7575]: https://github.com/starship/starship/pull/7575
[pr-7111]: https://github.com/starship/starship/pull/7111
[pr-7482]: https://github.com/starship/starship/pull/7482
