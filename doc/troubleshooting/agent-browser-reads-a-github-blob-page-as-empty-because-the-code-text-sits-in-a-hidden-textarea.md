# agent-browser 0.45.0: a GitHub blob permalink reads as missing lines, because off-screen code chunks are not rendered and the file text sits in a transparent textarea

## Status

Measured on 2026-11-29 between 22:15:02-05:00 and 22:55:06-05:00 against a live GitHub blob page and two fixtures under `~/temp/agent`.
Unapproved and non-final.
The file name follows the audit entry that ordered this record ("GitHub's blob page keeps the file text in a hidden textarea,
so a first read finds it empty");
"Root cause" says which part of that summary the measurements support and which they do not.

## Symptom

An agent checks a GitHub blob permalink with a line range,
the way this repository's troubleshooting skill requires before a source citation goes into a record,
and the text it looks for is not there.
Three shapes were measured,
all on the same permalink to a 2181-line file:

- A text predicate over the rendered page answers `false`
for a line the page holds.
`document.body.innerText.includes('pub struct Flags {')` is `false` while `#LC363` holds that exact text,
and `document.body.innerText.includes('assert!(flags.cli_allow_file_access);')` is `false` while the same text is in the page's copy textarea.
- `agent-browser wait --text` times out on a line the page holds:

  ```text
  $ agent-browser wait --text 'assert!(flags.cli_allow_file_access);' --timeout 3000
  Wait timed out after 3000ms
  ```

- A read taken before the code view renders accepts the page as it stood then,
which holds no copy textarea and none of the file,
so the element that holds the whole file answers that it does not exist:

  ```text
  $ agent-browser get text '#read-only-cursor-text-area'
  Element not found: #read-only-cursor-text-area. Verify the selector, role, or name is correct and the element exists in the DOM.
  ```

The session that ordered this record saw the first shape twice on 2026-11-29,
between 10:00:56Z and 11:22:32Z,
checking the `zram-generator` permalink and one other blob page:
the first read printed `false`,
and reading `#read-only-cursor-text-area` and `gh api` of the file at the pinned commit then confirmed the lines it wanted.
Those two sightings are reported by the audit ledger for this record (a second model's audit,
unapproved),
which quotes the session's continuation summaries of 10:33:03Z and 11:22:32Z;
they were not observed in this round.
What this round observed is the same page state producing the same two answers.

A fourth shape exists and is not this record's subject:
GitHub answered blob pages with its error page during the same hour,
and a read then prints that page and nothing else:

```text
$ agent-browser read 'https://github.com/vercel-labs/agent-browser/blob/<commit>/cli/src/color.rs'
# We're having a really bad day.

The Unicorns have taken over. We're doing our best to get them under control and get GitHub back up and running.
```

## Root cause

### GitHub's blob view renders the code in 60-line chunks that the browser may skip

The blob page's code is 2181 line elements (`id="LC1"` to `id="LC2181"`),
grouped into 37 containers with the class `react-no-virtualization-wrapper`,
each holding 60 lines and 1200 px tall.
Every container's computed style is `content-visibility: auto`.
Measured on the live page at scroll position 0:

```text
chunks                                 37
chunk content-visibility               auto
chunk height                           1200px
first chunk line elements              60
body.innerText.length                  2902
body.textContent.length                939724
```

`innerText` returns only what the browser rendered,
so the chunks outside the viewport are absent from it.
The same page with `content-visibility` forced to `visible` on those 37 containers answers `76365` for `document.body.innerText.length`,
and all three sampled lines appear in it.
Restored,
it falls back to `1054`.
Scrolling to `#LC1900` moves the omission instead of removing it:
`innerText` then holds `7900` characters,
the first line's text is gone,
and the lines at the end of the file are present.

The platform's own statements match that reading.
`innerText` "represents the rendered text content of a node and its descendants",
and `content-visibility: auto` skips its contents "if the element is not relevant to the user" ([innerText][mdn-innertext],
[content-visibility][mdn-content-visibility];
both links were opened in `agent-browser 0.45.0` on 2026-11-29T22:41:48-05:00 and each landed with the quoted sentence on screen).

### The whole file's text sits in a transparent textarea whose text is not rendered text

The page also holds one `<textarea>`:

```text
id                                     read-only-cursor-text-area
aria-label                             file content
class                                  reactBlobTextarea__2GCtbB react-blob-print-hide
computed position                      absolute
computed height                        43640px
computed color                         rgba(0, 0, 0, 0)
value.length                           75161
textContent.length                     75161
value holds 'pub struct Flags {'       true
value holds the file's last line       true
```

The file at that commit is 75162 bytes and 2181 lines,
so the textarea's value is the whole file.
Its characters are drawn transparently over the rendered code,
and a textarea's value is not part of `innerText`:
emptying the textarea in the fixture below leaves `innerText` at `287` characters,
unchanged,
and the far line stays absent either way.
This is where the text is,
and it is also why a rendered-text check cannot find it.

React renders that textarea with the file text as its child nodes (`textContent.length` equals `value.length` on the live page),
which matters for one of the workarounds in section `The whole file's text sits in a transparent textarea whose text is not rendered text`.

### agent-browser's text predicates read `innerText`; its DOM read serialises `outerHTML`

At tag `v0.45.0` (`f0a98351ec920bd826b22c98dacf8414f04b9832`):

`get text` calls the element's `innerText` and falls back to `textContent` ([element.rs:1466-1467][src-element]):

```rust
pub(crate) const ELEMENT_TEXT_JS: &str =
    "function() { return this.innerText || this.textContent || ''; }";
```

`wait --text` polls `document.body.innerText` ([actions.rs:9853-9859][src-wait]):

```rust
    let check_fn = format!(
        "(document.body.innerText || '').includes({})",
        serde_json::to_string(text).unwrap_or_default()
    );
```

So both predicates see only the rendered chunks,
and on the page's code container `get text` returned a single line,
`    fn test_config_merge_extensions_project_only() {`,
out of a 75310-character container.

`read` with no URL is different.
It takes the active tab's serialised DOM ([actions.rs:8295-8305][src-handle-read] calls `handle_content`,
[browser.rs:1832-1836][src-get-content] evaluates `document.documentElement.outerHTML`) and converts the HTML to text ([read.rs:1019-1021][src-markdownish],
with `script`,
`style`,
`noscript`,
`svg` and `head` blocks stripped at [read.rs:1049-1055][src-strip]).
That is why `read` does return the file,
and returns it twice:
once from the 2181 rendered line elements and once from the textarea's child text,
128557 bytes for the page.

`read <url>` never touches the browser:
it fetches the URL itself,
and GitHub's HTML carries only lines 1 to 1000 in markup (`id="LC1"` to `id="LC1000"` in the response this round downloaded),
with the rest in a JSON payload inside a `<script>` block that the extraction strips.
Measured at 2026-11-29T22:15:02-05:00:
34767 bytes,
the file's line 1 and its line 363 present,
its last line absent,
and a placeholder line,
`View remainder of file in raw view`,
where the code stops.

### Before the code view renders, the page holds only the first 1000 lines

The copy textarea is created by the page's own script.
Sampled every 25 ms from navigation (2026-11-29T22:33:21-05:00):

```text
ms 247   readyState loading   1000 line elements  textarea absent   innerText 2721
ms 926   readyState complete  2181 line elements  textarea present  value 75161
ms 7130  readyState complete  2181 line elements  textarea present  value 75161
```

A read or a text check in the first several hundred milliseconds therefore sees no file text at all,
and asking for the textarea by selector answers `Element not found: #read-only-cursor-text-area. ...`,
not an empty value.

### What the audit's summary got right, and what it got wrong

The summary's mechanical half is right:
the file's text does sit in a hidden textarea,
and reading `#read-only-cursor-text-area` is what confirmed the session's lines.

Its causal half is wrong in one respect,
and the difference changes the workaround.
The textarea does not make the page read as empty;
the chunked rendering does.
A check over rendered text fails because the browser did not render those chunks,
and it fails on a page with no textarea at all:
a two-chunk page built for this round and holding no textarea measured `innerText` 259 characters against `textContent` 497.
Reads that serialise the DOM instead of reading rendered text do find the file.

The audit also cannot have been the first to read a `read-only-cursor-text-area` as "empty":
in this round the element was either absent (before render) or held all 75161 characters (after it).
A truthful description of the first shape is "the check read rendered text,
and the line's chunk was not rendered".

## Verification

### Version under test

`agent-browser 0.45.0`,
whose release tag `v0.45.0` is commit `f0a98351ec920bd826b22c98dacf8414f04b9832` of 2026-11-25T20:44:03Z,
cloned with `gh repo clone vercel-labs/agent-browser <dir> -- --depth 1 --branch v0.45.0` and with `git remote set-url --push origin DISABLED` set before it was read.
The browser it drove reported itself as `Chrome 158.0.8127.36` and warned that the current stable release is `158.0.8127.88`.
Every `agent-browser` command ran in its own `systemd-run --user --scope --slice=agent-work.slice` scope.
The page is `https://github.com/vercel-labs/agent-browser/blob/eb05921bad874cd2a1b4fa5d1149f1ed26576cae/cli/src/flags.rs`,
which GitHub describes as `2181 lines (2032 loc) · 73.4 KB`.

One environmental failure belongs to the same family and is not the defect:
in this round `agent-browser` commands failed twice with

```text
Failed to read: Resource temporarily unavailable (os error 11) (the command reached the daemon but no response came back; it may or may not have run, so it was not retried)
```

which is the user task ceiling of [agent-browser-eagain.md](agent-browser-eagain.md),
and a batch that opens and navigates as its first two commands stops there,
so every later command in it is meaningless.
The harness in section `Version under test` checks that the page is the one it asked for before it believes anything.

### The harness

Two fixtures carry the mechanism without needing GitHub,
and one live batch carries the page as it is today.
Both fixtures are stand-ins built from the DOM this round measured on the live page:
the class names,
`content-visibility` and the textarea's attributes are copied from it,
and the file text in them is invented.

The first fixture is 47 lines and reproduces the rendered-text half.
Its two chunks hold six lines each,
the second chunk sits 2000 px below the first,
and the textarea holds all twelve lines:

```html
<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>fixture: a GitHub blob code view</title>
<style>
  body { margin: 0; font: 12px/20px ui-monospace, monospace; }
  .react-code-lines { position: relative; }
  .react-file-line { height: 20px; white-space: pre; }
  #read-only-cursor-text-area { position: absolute; top: 0; left: 0; width: 100%; height: 2600px; z-index: 1;
    margin: 0; padding: 0; border: 0; background: transparent; color: rgba(0, 0, 0, 0); }
</style>
</head>
<body>
<div class="react-code-lines">
  <div class="react-no-virtualization-wrapper" style="content-visibility:auto; contain-intrinsic-size:auto none auto 600px; height:600px">
      <div id="LC1" class="react-file-line">fixture line 01: text that only this line holds</div>
      <div id="LC2" class="react-file-line">fixture line 02: text that only this line holds</div>
      <div id="LC3" class="react-file-line">fixture line 03: text that only this line holds</div>
      <div id="LC4" class="react-file-line">fixture line 04: text that only this line holds</div>
      <div id="LC5" class="react-file-line">fixture line 05: text that only this line holds</div>
      <div id="LC6" class="react-file-line">fixture line 06: text that only this line holds</div>
  </div>
  <div style="height:2000px"></div>
  <div class="react-no-virtualization-wrapper" style="content-visibility:auto; contain-intrinsic-size:auto none auto 600px; height:600px">
      <div id="LC7" class="react-file-line">fixture line 07: text that only this line holds</div>
      <div id="LC8" class="react-file-line">fixture line 08: text that only this line holds</div>
      <div id="LC9" class="react-file-line">fixture line 09: text that only this line holds</div>
      <div id="LC10" class="react-file-line">fixture line 10: text that only this line holds</div>
      <div id="LC11" class="react-file-line">fixture line 11: text that only this line holds</div>
      <div id="LC12" class="react-file-line">fixture line 12: text that only this line holds</div>
  </div>
  <textarea id="read-only-cursor-text-area" aria-label="file content" class="reactBlobTextarea__2GCtbB react-blob-print-hide">fixture line 01: text that only this line holds
fixture line 02: text that only this line holds
fixture line 03: text that only this line holds
fixture line 04: text that only this line holds
fixture line 05: text that only this line holds
fixture line 06: text that only this line holds
fixture line 07: text that only this line holds
fixture line 08: text that only this line holds
fixture line 09: text that only this line holds
fixture line 10: text that only this line holds
fixture line 11: text that only this line holds
fixture line 12: text that only this line holds</textarea>
</div>
</body>
</html>
```

The page-side probe,
run with `agent-browser eval`,
measures what `innerText` holds and what the textarea holds:

```js
(() => {
  const textarea = document.querySelector('#read-only-cursor-text-area');
  const inner = () => document.body.innerText;
  const rows = Array.from(document.querySelectorAll('.react-no-virtualization-wrapper'));
  const asFound = {
    innerTextLength: inner().length,
    hasLine01: inner().includes('fixture line 01:'),
    hasLine10: inner().includes('fixture line 10:'),
    textContentLength: document.body.textContent.length,
  };
  const savedValue = textarea.value;
  textarea.value = '';
  textarea.textContent = '';
  const withoutTextarea = { innerTextLength: inner().length, hasLine10: inner().includes('fixture line 10:') };
  textarea.value = savedValue;
  textarea.textContent = savedValue;
  const savedVisibility = rows.map((row) => row.style.contentVisibility);
  for (const row of rows) row.style.contentVisibility = 'visible';
  const forced = { innerTextLength: inner().length, hasLine10: inner().includes('fixture line 10:') };
  rows.forEach((row, index) => { row.style.contentVisibility = savedVisibility[index]; });
  return JSON.stringify({
    chunks: rows.length,
    chunkContentVisibility: getComputedStyle(rows[0]).contentVisibility,
    textareaValueLength: textarea.value.length,
    textareaHasLine10: textarea.value.includes('fixture line 10:'),
    asFound,
    withoutTextarea,
    forced,
  });
})()
```

The batch that runs the fixture and the failing patterns:

```json
[
  ["open", "about:blank"],
  ["navigate", "file:///path/to/fixture-a-github-blob-code-view.html"],
  ["wait", "500"],
  ["eval", "<the probe above>"],
  ["wait", "--text", "fixture line 10:", "--timeout", "3000"],
  ["get", "text", "#read-only-cursor-text-area"],
  ["get", "text", ".react-code-lines"],
  ["get", "value", "#read-only-cursor-text-area"]
]
```

Run as `agent-browser batch --json < batch.json` with `--session <name>` on the outer invocation.
It printed,
on 2026-11-29T22:37:04-05:00:

```text
chunks                       2
chunk content-visibility     auto
textarea value length        575
textarea has line 10         true
as found: innerText 287, line 01 true, line 10 false, textContent 1246
textarea emptied: innerText 287, line 10 false
content-visibility forced visible: innerText 575, line 10 true
wait --text 'fixture line 10:'  ->  Wait timed out after 3000ms
get text '#read-only-cursor-text-area'  ->  575 characters, line 10 present
get text '.react-code-lines'  ->  287 characters, line 10 absent
get value '#read-only-cursor-text-area'  ->  575 characters, line 10 present
```

That output was produced again from this document's own text,
extracted and written to a file at 2026-11-29T22:50:10-05:00,
with the same seven lines and the same numbers.
An attempt at 2026-11-29T22:49:17-05:00 looked the same and meant nothing:
its `navigate` failed with the daemon's `os error 11`,
the page was still `about:blank`,
and every later command failed on a missing element.
So a harness built on this record checks `location.href` before it believes an answer.

The second fixture writes its code view after the load event,
so the first read lands before the text exists.
Its body is `<div id="root"><p>Loading the file…</p></div>` and a `setTimeout` of 1500 ms then builds the same chunks and the textarea.
It printed,
on 2026-11-29T22:37:40-05:00:

```text
after navigate:   readyState complete, innerText 'Loading the file…', 17 characters, textarea absent, 0 line elements
get text '#read-only-cursor-text-area'  ->  Element not found: #read-only-cursor-text-area. ...
after 2500 ms:    innerText 287, 12 line elements, textarea present
get value '#read-only-cursor-text-area'  ->  575 characters, line 10 present
```

That fixture's textarea is filled through `textarea.value`,
so `get text` on it answers an empty string there and `get value` answers the file;
on the live page React also fills it with child nodes,
so both answer the file.
The second run at 2026-11-29T22:37:51-05:00 measured `valueLength 575` beside `textContentLength 0`.

The live batch,
run on 2026-11-29T22:38:27-05:00,
is the same shape with GitHub's URL:

```json
[
  ["open", "about:blank"],
  ["navigate", "https://github.com/vercel-labs/agent-browser/blob/eb05921bad874cd2a1b4fa5d1149f1ed26576cae/cli/src/flags.rs"],
  ["wait", "#read-only-cursor-text-area"],
  ["eval", "<counts innerText against textContent, the chunks, and the textarea value>"],
  ["get", "value", "#read-only-cursor-text-area"],
  ["wait", "--text", "assert!(flags.cli_allow_file_access);", "--timeout", "3000"],
  ["snapshot", "-s", "#read-only-cursor-text-area"]
]
```

It printed:

```text
scrollY 0, line elements 2181, chunks 37, chunk content-visibility auto, chunk height 1200px
body.innerText.length 2902, body.textContent.length 939724
innerText holds line 1    true
innerText holds line 363  false   (pub struct Flags {)
innerText holds line 2179 false   (the file's last code line)
textarea value length 75161
get value  ->  75161 characters, line 2179 present
wait --text  ->  Wait timed out after 3000ms
snapshot -s '#read-only-cursor-text-area'  ->  235819 bytes, line 2179 present
```

`wait '#read-only-cursor-text-area'` succeeds on both the fixture and the live page,
which is what makes a batch's later commands run in order (a fresh batch with an `open` and `navigate` only stops when the daemon call itself fails).

### Every citation was loaded in `agent-browser`

The six commit-pinned source links were opened on 2026-11-29 (`cli/src/native/actions.rs#L9853-L9859` and `#L8295-L8305`,
`cli/src/native/element.rs#L1466-L1467`,
`cli/src/native/browser.rs#L1832-L1836`,
`cli/src/read.rs#L1019-L1021` and `#L1049-L1055`),
and each page was read back by line id (`document.getElementById('LC9855').textContent` and so on) after a 4 s wait for the code view,
then compared with the same lines in the clone at `f0a98351ec9`:
all six matched character for character.
The first attempt at the `element.rs` link failed inside a batch that failed its `open`,
and it was rerun alone at 2026-11-29T22:40:27-05:00.
The two MDN links were loaded at 2026-11-29T22:41:48-05:00;
the `content-visibility` one redirects to `/Web/CSS/Reference/Properties/content-visibility`,
which was then opened as written at 2026-11-29T22:55:06-05:00,
and the quoted sentence was on screen at scroll offset 1723 in both.

### Measured numbers

- `document.body.innerText` on the live page:
2902 characters at scroll 0 (2026-11-29T22:38:27-05:00),
2968 characters in an earlier run (2026-11-29T22:31:01-05:00),
7599 characters with the page scrolled to its end (2026-11-29T22:32:37-05:00),
against 939724 characters of `textContent`.
- Forcing `content-visibility: visible` on the 37 chunk containers:
`innerText` 76365 characters and all sampled lines present,
  from 2968 without it,
at scroll 0;
  77246 from 7900 with the page scrolled,
  in the same run.
- The code container's own `innerText`:
1913 characters against 75310 characters of `textContent`.
- The copy textarea:
75161 characters of value and of `textContent`,
  for a 75162-byte file.
- The page's script,
sampled every 25 ms from navigation:
  1000 line elements and no textarea at 247 ms,
2181 line elements and a 75161-character textarea at 926 ms.
- A 173-line file (`cli/src/color.rs` at the same commit),
read immediately after `navigate` at 2026-11-29T22:38:06-05:00:
  7614 bytes,
all 9 occurrences of `if is_enabled() {` present,
because the server render carries everything under 1000 lines.
Its `innerText` afterwards was 2562 characters against a 4465-character textarea.
- GitHub's HTML for the 2181-line file:
line elements 1 to 1000 and no more (`id="LC1"` to `id="LC1000"`),
while the page says `2181 lines`.

### Catalogue: patterns that fail

- A text check over the rendered page for any line outside the rendered chunks:
`agent-browser eval "document.body.innerText.includes('<line>')"` answers `false`,
and `agent-browser wait --text '<line>'` ends in `Wait timed out after 3000ms`.
- `agent-browser get text` on the code container (`.react-code-lines`):
one line of the file in this round,
  287 of the fixture's 575 characters.
- Any check taken before the code view renders:
chrome only,
  and `Element not found: #read-only-cursor-text-area` for the textarea.
- `agent-browser read <url>` for a file longer than 1000 lines:
the output ends at line 1000 with `View remainder of file in raw view`,
so a check of a permalink past line 1000 fails on that read even after waiting.
- `read` on a blob page GitHub answers with its error page:
the output is that page,
  and a check for any code line fails.

### Catalogue: patterns that work cleanly

- `agent-browser get value '#read-only-cursor-text-area'`:
the whole file,
  75161 characters on the live page and 575 in both fixtures,
after the code view has rendered.
- `agent-browser eval "document.querySelector('#read-only-cursor-text-area').value.includes('<line>')"`:
the same answer without a command that has to parse an element.
- `agent-browser snapshot -s '#read-only-cursor-text-area'`:
a `textbox "file content"` node whose text is the whole file.
- `agent-browser read` with no URL,
after the code view has rendered:
  the whole file,
  twice.
- `git log --format=%cI` and `gh api` of the file at the pinned commit:
the file's text,
  from a source that never renders a page.

## Verified workarounds

### Read the copy textarea's value

```sh
agent-browser wait '#read-only-cursor-text-area'
agent-browser get value '#read-only-cursor-text-area' | grep --fixed-strings '<the quoted line>'
```

Tradeoffs:
it depends on `#read-only-cursor-text-area`,
which is one page's element id and can change without notice;
it proves what GitHub stored for the file,
not that the rendered page shows that line,
so it does not prove a permalink's anchor scrolls anywhere;
and it needs the wait,
because the element arrives with the code view.

### Serialise the DOM after the code view renders

```sh
agent-browser wait '#read-only-cursor-text-area'
agent-browser read | grep --fixed-strings '<the quoted line>'
```

Tradeoffs:
the output is the whole page,
128557 bytes for this file and 11158 lines,
most of it navigation chrome;
the file appears twice;
and a check that greps it cannot tell the textarea's copy from the rendered line,
so it does not prove the line is rendered either.
For a file over 1000 lines this is the read to use instead of `read <url>`.

### Ask the file's own source

```sh
gh api "repos/<owner>/<repo>/contents/<path>?ref=<commit>" \
  --jq '.content' | base64 --decode | grep --fixed-strings '<the quoted line>'
```

or the same bytes from `raw.githubusercontent.com`.
Tradeoffs:
it proves the file at that commit holds the line,
never that the permalink resolves to that commit's blob page or scrolls to the line;
and it spends a GitHub API request where a page load would not.

### Scroll the line into the rendered window first

```sh
agent-browser scrollintoview '#LC<line-number>'
agent-browser wait --text '<the quoted line>' --timeout 5000
```

Tradeoffs:
it makes one chunk render and moves the omission elsewhere (the first line left `innerText` as soon as the last one entered it),
so it confirms one line at a time and cannot answer "is this line anywhere in this file".

## What does not work

- `agent-browser wait --text` for a line outside the rendered chunks.
It polls `document.body.innerText` and cannot see a line the browser did not render.
- `agent-browser get text .react-code-lines`,
or any `innerText` read of the code container.
  It returns the rendered fragment,
one line of 2181 in this round.
- Treating `agent-browser read` taken straight after `open` as the page.
Before the code view renders the document holds chrome only,
and `read <url>` for a long file stops at line 1000.
- Setting `content-visibility: visible` on the chunk containers as a workaround.
It works in the probe (76365 characters and every sampled line present) but it is a mutation of the page's DOM inside one browser session,
which the skill forbids for a citation check and which the next command does not inherit.
- Reading `document.body.textContent` on the live page as the file.
It is 939724 characters there,
  not 75161:
it carries the page's scripts and chrome as well as the code.
- Waiting longer for `wait --text` to succeed on the live page.
Measured against 3000 ms and 4000 ms in two runs;
  both timed out,
and the line it wanted was outside every rendered chunk.

## Upstream filing decision

Nothing is filed.
Filing is the owner's decision,
and this record files nothing.

### The out-of-scope check

`.out-of-scope/` was read at `af4a8315d8` of 2026-11-29,
and `git diff --stat` between that commit and `de1ee89c23` (the `main` it was then merged with) shows no change in that folder:
`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`.
None of them covers `agent-browser` or GitHub's web pages,
so no exemption applies.

There are two candidate upstreams,
and their positions differ.

GitHub's blob view is closed source:
the page's DOM and computed style are the only source.
No public tracker for github.com's web interface was found:
`gh api repos/github/github` answers `Not Found (HTTP 404)` on 2026-11-29,
and the interface's own feedback control leads to a form,
not to a repository.
Constraint 1 holds only for the rendering behaviour,
and no filing route was found for it.

`vercel-labs/agent-browser` is open source and is where the failing commands live.

### Duplicate search

Searches run with `gh` on 2026-11-29 against `vercel-labs/agent-browser`,
open and closed issues and pull requests,
terms from the symptom and the code path:

- `gh search issues --repo vercel-labs/agent-browser 'read omits'`:
one hit,
  `#2284`,
  storage keys,
  unrelated.
- `innerText`:
`#1081` (an agent using `eval` for text that `read` should give),
  `#1211`,
  `#120`,
`#1386`,
  `#1666`,
  `#2081`,
  none about unrendered content.
- `content-visibility`:
`#2021` and `#192`,
  neither about text extraction.
- `virtualized`:
none.
- `wait text`:
`#841`,
  unrelated.
- `github blob`:
`#1356`,
  unrelated.
- `hidden text`:
none.
- `rendered text`:
`#1271` and `#1970`,
  unrelated.
- `lazy load`:
`#1247` and `#853`,
  unrelated.
- Pull requests:
`#729` (merged 2026-03-12),
which is the reason `get text` prefers `innerText` over `textContent`,
  fixing `#727`;
it is prior art for the current behaviour,
  not a duplicate.
The other `read` pull requests (`#2539`,
  `#2498`,
  `#2007`,
  `#1933`) concern parsing,
envelopes and charsets.

No issue or pull request reports that `wait --text` or `get text` cannot see text that exists in the DOM but that the browser did not render.

### Work in progress

- `agent-browser`'s `main` at `3f43a2affd9944298104b7bb39d5f241aef85e91` of 2026-11-26T23:57:05Z
still holds `document.body.innerText` in `wait_for_text` (`cli/src/native/actions.rs:9938`) and `innerText || textContent` in `ELEMENT_TEXT_JS` (`cli/src/native/element.rs:1466-1467`),
so nothing on the default branch is fixing this.
- The 30 newest open pull requests (read 2026-11-29) touch providers,
the dashboard,
  CDP,
  passkeys,
  events,
  refs and WebDriver,
none of them these two predicates.
- The last three commits touching `cli/src/read.rs` are `19efb41b9a` (2026-11-20,
allowlist),
  `0207911f1b` (2026-10-08,
  private CAs) and `fa00e1ef90` (2026-06-24,
the command itself).

### The six constraints

1. Upstream's fault?
Half.
   For `agent-browser`:
not a bug in the sense of a wrong answer to a well-posed question.
`wait --text` promises the page's text and reads rendered text,
which is a scope choice made in `#729`,
   not an oversight;
a report would argue for narrowing the scope or documenting it,
   not for a defect fix.
For GitHub:
   the page is behaving as designed,
and the design hides text from rendered-text readers.
2. Can upstream fix it?
`agent-browser` can:
   `wait --text` could also match `textContent`,
or a new predicate could be added,
   and `get text` could take a flag for the same.
The change is small and touches one or two functions.
GitHub cannot be asked to render 75 KB of code in one DOM subtree for a citation check.
3. Are they supporting this use case?
Partly.
   The CLI's own documentation tells an agent to read a page's text,
and its `skills get core` guide tells an agent to wait with `wait --text`;
nothing states that text the browser did not render is out of scope.
No test in the repository covers a page whose text is unrendered.
4. Would the repository welcome it?
Not assessed in full:
`vercel-labs/agent-browser` has a bug report form (`.github/ISSUE_TEMPLATE/bug_report.yml`),
blank issues are off,
   feature requests and questions go to Discussions,
and no `CONTRIBUTING.md`,
   trust list,
   blocklist or AI-filing ban was found in the clone:
`ls` over the tree and `.github/`,
`.github/workflows/ci.yml` and `.github/workflows/release.yml` read,
and `grep --recursive --ignore-case` over `.github/`,
`AGENTS.md` and `README.md` for `vouch`,
   `blocklist` and `ai-generated` printed nothing.
That is "no ban found",
   not a welcome.
5. Will they likely fix it?
Not established.
   The behaviour comes from a merged fix for `#727`,
so a maintainer has already chosen `innerText` deliberately;
no maintainer statement about unrendered content was found either way.
6. Has a minimal fix been prototyped?
No. Constraints 1 to 5 do not all hold,
so this record stops at the draft and marks it do not file.

### Risk to the poster

A filing would put a real account in front of a project that has just merged the opposite decision in `#729`.
The report's strongest content is a reproduction (two fixtures,
a live page) and a source trace,
which lowers the risk of it being read as low effort,
and does not remove it:
a maintainer may read "make `wait --text` see unrendered text" as undoing `#727`'s fix,
and a trust or blocklist system,
if one is adopted later,
exists for filings like that.
The draft in section `Risk to the poster` is therefore the record of an argument,
not a recommendation to post.
Whether to file is the owner's decision.

### The draft, do not file

~~~md
### `wait --text` and `get text` cannot see text that exists but was not rendered

Version: agent-browser 0.45.0 (`f0a98351ec920bd826b22c98dacf8414f04b9832`), Chrome 158.0.8127.36.

Steps to reproduce:

1. Serve this fixture (47 lines, a reduced copy of a GitHub blob code view's DOM):

   ```html
   <!doctype html>
   <html lang="en">
   <head><meta charset="utf-8"><title>fixture</title>
   <style>
     body { margin: 0; font: 12px/20px ui-monospace, monospace; }
     .react-file-line { height: 20px; white-space: pre; }
     #read-only-cursor-text-area { position: absolute; top: 0; left: 0; width: 100%; height: 2600px; color: rgba(0,0,0,0); }
   </style></head>
   <body>
   <div class="react-code-lines">
     <div class="react-no-virtualization-wrapper" style="content-visibility:auto; contain-intrinsic-size:auto none auto 600px; height:600px">
       <div id="LC1" class="react-file-line">fixture line 01: text that only this line holds</div>
       <div id="LC2" class="react-file-line">fixture line 02: text that only this line holds</div>
       <div id="LC3" class="react-file-line">fixture line 03: text that only this line holds</div>
       <div id="LC4" class="react-file-line">fixture line 04: text that only this line holds</div>
       <div id="LC5" class="react-file-line">fixture line 05: text that only this line holds</div>
       <div id="LC6" class="react-file-line">fixture line 06: text that only this line holds</div>
     </div>
     <div style="height:2000px"></div>
     <div class="react-no-virtualization-wrapper" style="content-visibility:auto; contain-intrinsic-size:auto none auto 600px; height:600px">
       <div id="LC7" class="react-file-line">fixture line 07: text that only this line holds</div>
       <div id="LC8" class="react-file-line">fixture line 08: text that only this line holds</div>
       <div id="LC9" class="react-file-line">fixture line 09: text that only this line holds</div>
       <div id="LC10" class="react-file-line">fixture line 10: text that only this line holds</div>
       <div id="LC11" class="react-file-line">fixture line 11: text that only this line holds</div>
       <div id="LC12" class="react-file-line">fixture line 12: text that only this line holds</div>
     </div>
     <textarea id="read-only-cursor-text-area" aria-label="file content">fixture line 01: text that only this line holds
   fixture line 02: text that only this line holds
   fixture line 03: text that only this line holds
   fixture line 04: text that only this line holds
   fixture line 05: text that only this line holds
   fixture line 06: text that only this line holds
   fixture line 07: text that only this line holds
   fixture line 08: text that only this line holds
   fixture line 09: text that only this line holds
   fixture line 10: text that only this line holds
   fixture line 11: text that only this line holds
   fixture line 12: text that only this line holds</textarea>
   </div>
   </body>
   </html>
   ```

2. Run:

   ```sh
   agent-browser open file:///path/to/fixture.html
   agent-browser wait --text 'fixture line 10:' --timeout 3000
   agent-browser get text '.react-code-lines'
   ```

Expected: `wait --text` finds line 10 and `get text` returns the code view's text.

Actual: `Wait timed out after 3000ms`, and `get text` returns 287 characters
holding lines 01 to 06 only; line 10 is in `#LC10` and in the textarea's value.

Source trace: `wait_for_text` polls `(document.body.innerText || '').includes(...)`
([actions.rs:9853-9859](https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/native/actions.rs#L9853-L9859)),
and `get text` uses `innerText || textContent`
([element.rs:1466-1467](https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/native/element.rs#L1466-L1467)).
`innerText` is the rendered text
([MDN](https://developer.mozilla.org/en-US/docs/Web/API/HTMLElement/innerText#:~:text=represents%20the%20rendered%20text%20content%20of%20a%20node%20and%20its%20descendants)),
and `content-visibility: auto` skips content the browser judges irrelevant to the user
([MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content-visibility#:~:text=If%20the%20element%20is%20not%20relevant%20to%20the%20user%2C%20it%20also%20skips%20its%20contents)).

Suggested fix: none proposed, because `#729` chose `innerText` on purpose.
The narrower ask is a documented limit, or an opt-in predicate
(such as `wait --text --include-unrendered`) that matches `document.body.textContent`,
leaving the current default as it is.
~~~

## What stays open

- The session's exact commands for its two 2026-11-29 sightings are not in this round's evidence.
The audit ledger quotes its continuation summaries and nothing else,
and no session file was opened to recover the command lines.
What is verified is that the page state they describe answers `false` to a rendered-text check and returns the file from the textarea.
- GitHub's blob view has no source to read and no tracker to search,
so its half of the cause rests on the DOM and computed style measured here.
A change to that page would invalidate the element id and the class names this record names.
- The 503 and "Unicorn" answers of 2026-11-29T22:26-22:37 are recorded as seen,
not diagnosed.
  GitHub's status page was not read,
and whether the cause is a service incident or a limit on this address is not established.
- The `os error 11` failures of this round are the user task ceiling of
[agent-browser-eagain.md](agent-browser-eagain.md) and are not diagnosed again here.
- The draft in section `What stays open` has not been filed,
and no recommendation to file is made.

[mdn-innertext]: https://developer.mozilla.org/en-US/docs/Web/API/HTMLElement/innerText#:~:text=represents%20the%20rendered%20text%20content%20of%20a%20node%20and%20its%20descendants
[mdn-content-visibility]: https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Properties/content-visibility#:~:text=If%20the%20element%20is%20not%20relevant%20to%20the%20user%2C%20it%20also%20skips%20its%20contents
[src-element]: https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/native/element.rs#L1466-L1467
[src-wait]: https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/native/actions.rs#L9853-L9859
[src-handle-read]: https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/native/actions.rs#L8295-L8305
[src-get-content]: https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/native/browser.rs#L1832-L1836
[src-markdownish]: https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/read.rs#L1019-L1021
[src-strip]: https://github.com/vercel-labs/agent-browser/blob/f0a98351ec920bd826b22c98dacf8414f04b9832/cli/src/read.rs#L1049-L1055
