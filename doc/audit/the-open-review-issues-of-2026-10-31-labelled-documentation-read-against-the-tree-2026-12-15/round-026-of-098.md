# Open review issues of round 026 of 098, labelled documentation, read against the tree of 2026-12-15

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file is a reading of twenty open issues labelled `documentation` from the 2026-10-31 repository review,
round 026 of 098 of the documentation pass.
Unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each issue was read from the exported issue texts,
and its named paths and symbols were read at `origin/main` commit `ab3492243a`;
no build and no test suite ran.
Nothing in the repository was changed,
and nothing was posted to GitHub.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2990

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/advisor/src/message-map.ts:191` still reads "Attachment,
tool-call,
and reasoning blocks project to placeholder text so review context keeps a truthful account of what the model saw",
while the loop at `:211-227` handles only text,
image or file,
and tool-call blocks with no reasoning branch,
and `package/dsh-plugin/advisor/src/message-map.unit.test.ts:161`
still names `drops reasoning and tool-registration blocks from display text`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the TSDoc expects reasoning placeholders,
and must read the loop and its test to find that reasoning blocks are dropped.

### Issue 2991

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/advisor/README.md:188-190` still reads "Image and file blocks render as placeholder text
(`[image: name (WxH, mime)]`,
`[file: name (N bytes)]`)",
while `package/dsh-plugin/advisor/src/request-map.ts:127`
still renders a user image block as `` `[image: ${block.mimeType}]` `` without the name or dimensions.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The one-shot request sends a placeholder missing the name and dimensions the README promises,
so the model receives a different rendering than documented.

### Issue 2992

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/advisor/README.md:230` still reads
"Tests import the built artifact from `../dist/final/node/index.mjs` and cover every exported module";
there is still no unit test file for `provider.ts`,
`provider-stream.ts` or `provider-stream-chunk.ts`,
and `createDshAdvisorProvider`,
`startDshAdvisorStream` and `publishAdvisorChunkEvent` appear only in source files,
never in tests.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer trusting the coverage claim must inspect the test files
to learn that the provider and stream paths are untested.

### Issue 2994

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/cost-dismissal/package.json:1-21` still has no `license` field,
and the package has no `LICENSES/` directory,
while `file-enforcer.config.jsonc:343-348` lists `package/*/*/package.json`
among the manifests the `package-licenses` rule governs,
`package/file-enforcer/core-rust/src/kind_package_licenses.rs:9` says
"A manifest with no license expression is not managed at all",
and the twin `package/claude-code-plugin/cost-dismissal/package.json`
declares `LGPL-3.0-or-later` with both license texts.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A packed or copied plugin ships without the license declaration and texts the repository rule requires,
so a recipient cannot learn its license terms.

### Issue 2995

Verdict:
`holds`.
Evidence:
`package/dsh-plugin/neuralwatt/README.md:87-88` still says `accepted_efforts` serves as the effort source "only when `supported_efforts` is missing",
while the shared code at `package/agent-harness-shared/neuralwatt-listing/src/listing.ts:257-264`
chooses the supported list only when `supported.length > 0`
and otherwise falls back to accepted efforts,
so a present but unusable supported list still falls back;
`package/agent-harness-shared/neuralwatt-listing/src/listing.unit.test.ts:390` still proves the wider fallback.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the README mapping rule predicts no offered effort
where the code offers accepted spellings.

### Issue 2996

Verdict:
`holds`.
Evidence:
`package/search-fetch/cli/README.md:123` and `:140` still link
`[doc/decision/cli-output-and-exit-codes.md](../../doc/decision/cli-output-and-exit-codes.md)`
and `[doc/decision/cli-arg-validation.md](../../doc/decision/cli-arg-validation.md)`;
from `package/search-fetch/cli/` those paths resolve to `package/doc/decision/`,
which does not exist,
while both files exist at `doc/decision/cli-output-and-exit-codes.md`
and `doc/decision/cli-arg-validation.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both cited decision paths do not resolve,
so a reader on GitHub or a renderer reaches a dead path instead of the decision records.

### Issue 3001

Verdict:
`holds`.
Evidence:
`package/open-code-review-issue/cli/src/input-guidance.ts:198` still shows the TSDoc example `await buildInputGuidance({ homeDirectory: '/tmp/home' });`
for disposable verification.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example breaks rule `XTD` by using `/tmp`
and misleads nobody about behavior.

### Issue 3003

Verdict:
`holds`.
Evidence:
`package/open-code-review-issue/cli/src/cli-output.ts:16-33` still defines `HELP_TEXT`
with only the long `--interactive` and `--non-interactive` usage lines and no `-i`,
while `package/open-code-review-issue/cli/src/cli-args.ts:60-63` declares `interactive` with `short: 'i'`,
`package/open-code-review-issue/cli/README.md:65` says "Short form `-i` is available.",
and `cli-entry.ts:91` prints `HELP_TEXT`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A user reading `--help` does not see the short form
and must consult the README to find it.

### Issue 3015

Verdict:
`holds`.
Evidence:
`package/android-exempt-unused/cli/src/parse.ts:23` still reads
"Report whether `name` is a syntactically valid Android application id.",
while `:18-20` is only an allow-list of letters,
digits,
underscore and dot,
and `:41-51` returns true for any non-empty string of those characters,
so `123` and `a..b` pass.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader taking the summary for the Android grammar must read the implementation
to learn the actual allow-list contract.

### Issue 3027

Verdict:
`holds`.
Evidence:
`package/terminal/app/src/demo.rs:8` still says "The prototype feeds deterministic VT content until PTY I/O is added.",
`:16` exports `pub fn demo_vt() -> Vec<u8>`,
`package/terminal/app/src/lib.rs:18` declares `pub mod demo;`,
no caller outside `demo.rs` and no test for `demo_vt` exists,
and `package/terminal/app/src/main.rs:521` already runs `PtySession::spawn_shell`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer reading the comment is told PTY I/O is not yet present,
and must trace `main.rs`,
while an exported path stays untested.

### Issue 3028

Verdict:
`holds`.
Evidence:
`package/terminal/app/README.md:252` still lists "Replace fixed cell metrics with measured monospace font metrics."
under known remaining work,
while `package/terminal/app/ui/app.slint:50` measures
`cell-width: max(terminal-metric-probe.preferred-width / 32, 1px)`,
`:51` keeps `cell-height: 18px`,
and `package/terminal/app/src/main.rs:509` reads `app.get_effective_cell_width()`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A planner following the list would redo an already-finished width measurement,
and must inspect the UI to learn that only cell height remains fixed.

### Issue 3039

Verdict:
`holds`.
Evidence:
`package/nested-wayland-session/cli/src/backend_select.rs:109-113`
stores only whether each display variable is present,
and `:123-125` returns `self.wayland_display || self.wayland_socket || self.x11_display`,
never checking that the display is live,
while `:196-202` `nested_failure_message` returns
`winit backend init failed: {cause}` alone when `any_display()` is true.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A user behind a stale display variable sees the bare failure
and must search the README for the `--headless` remedy.

### Issue 3042

Verdict:
`holds`.
Evidence:
`package/mvm/cli/src/cli.ts:75` and `:142` still open
the `extractInfra` and `args` TSDoc bodies with `TODO: deprecate Optique`,
and `package/mvm/cli/rolldown.node.config.ts:147-149` still reads
"`node:fs/promises`/`node:path`/`node:child_process` and" followed by `TODO: deprecate Optique`
and "the bin uses `@optique/run`".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The spliced markers corrupt comment prose and break rule `TD4`,
while the code and build still explain themselves.

### Issue 3044

Verdict:
`holds`.
Evidence:
`package/hall-monitor/daemon/src/analyze/llama.ts:211` still carries
`@mutates resolve through child listener retention and invocation`
on the promise executor's `resolve` parameter of `waitForEnd` at `:213`,
where registering the callback in `child.once` and invoking it reads the callback without mutating it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The TSDoc claims an absent effect,
breaking rule `JCH`,
and misleads nobody about runtime behavior.

### Issue 3048

Verdict:
`holds`.
Evidence:
`package/file-manager/app/README.md:11` still reads "Enter or double-click opens a file with the OS default.",
and `package/file-manager/app/src/types.rs:42` repeats "Enter/double-click opens it.",
while `package/file-manager/app/src/strip.rs:378-382` spawns a `Preview` pane for any non-directory entry,
and the package contains no default-application call
(`xdg-open`,
`show_uri`,
`FileLauncher`).
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user pressing Enter on a file expecting the OS default application gets a preview pane instead.

### Issue 3053

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-electron/src/main.ts:169`,
`:199` and `:263` still carry `@mutates ... JSON.stringify may invoke record accessors or proxy traps`,
and `package/file-manager/variant-electron/src/preload.ts:122` still carries
`@mutates state - ipcRenderer.send serializes state and may invoke caller-owned property accessors while copying it.`;
the main-process payloads arrive through Electron IPC structured-clone deserialization,
which cannot carry accessors or proxy traps,
and the preload state is a fresh object from `observeState`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The contracts claim effects that cannot occur,
breaking rule `JCH`,
and mislead nobody about runtime behavior.

### Issue 3055

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-electron/README.md:11` still reads "No script runs during scrolling.",
and `package/file-manager/variant-electron/src/styles.css:8-9` still says
the scroll-follow behavior is sticky containment
"so no script runs during scrolling",
while `package/file-manager/variant-electron/src/renderer.ts:181-188`
registers a passive `scroll` listener that calls `reportState({ session, })` on every scroll event.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the README or stylesheet account of the prototype's central design claim
gets a false picture of shipped behavior,
since every scroll runs script and sends IPC.

### Issue 3056

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-electron/src/listing-sort.ts:36-38` still says "using plain code-unit order,
matching the Rust original's `to_lowercase().cmp()`
so both apps show one deterministic order",
and `:81-85` compares UTF-16 code units,
while `package/file-manager/app/src/fs.rs:128` sorts with `left.name.to_lowercase().cmp(&right.name.to_lowercase())`,
which orders by code point,
so an astral name and a name in U+E000 to U+FFFF sort differently in the two apps.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two apps order names containing astral characters differently,
so the documented single deterministic order does not hold.

### Issue 3062

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/bench/min2syncloader.qml:1-2` still reads "2 levels,
but the inner ListView is wrapped in an async Loader.
Isolates whether the async Loader (not the 3rd level) is the crash trigger.",
while `:25` sets `asynchronous: false`;
sibling `min2loader.qml:25` keeps `asynchronous: true`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the header runs this synchronous control believing it is the async arm,
and can misattribute the crash trigger.

### Issue 3063

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/Cargo.toml:25-26` still says
"cxx is pinned to the same 1.0.176 the cxx-qt workspace uses
so the generated bridge stays compatible.",
while `:52` sets `cxx = ">=1.0.206"`
and `package/file-manager/variant-qt/Cargo.lock:195-196` resolves `version = "1.0.206"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader auditing bridge compatibility must check `Cargo.lock` and the catalog floor
to learn the resolved version and that the constraint is a floor,
not a pin.
