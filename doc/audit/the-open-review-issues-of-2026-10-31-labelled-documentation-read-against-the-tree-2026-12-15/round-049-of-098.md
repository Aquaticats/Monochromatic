# Round 049 of 098 documentation issues, with classes

This file records the verdict on the open documentation issues of round 049 of 098,
against the tree at `origin/main` commit `6c9b1fce7c` (2026-12-15).
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4011

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-11-compile-time-blowup.md:42` to `:43` still records the
pattern `[\w]{3,5}[\w]([^a]&a+)` compiling in "about 4.1 seconds".
At `:62` to `:63` the root cause still reads:
"The patterns combine bounded repeats of character classes with intersection (`&`) and small alternations."
The audit README `doc/audit/resharp-fuzz-2026-06-04/README.md:305` still lists "compile takes about 4 seconds".
At `:134` the same README says replacing the bracketed class drops the pattern "from 2.79 s to 0.0068 s".
At `doc/audit/resharp-fuzz-2026-06-04/bug-17-bracketed-perl-class-repeat-compile-blowup.md:205` the
audit says "BUG-11's cost is entirely the bracketed `[\w]`".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader triaging from the per-bug file avoids intersections and misses the bracketed-shorthand fix
that the audit's confirmed root cause names.

### Issue 4012

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-04/bug-21-lazy-dfa-cache-contamination-across-queries.md:67` still
says "The standalone harness (`/tmp/agent/contam-test`) prints:".
The block at `:70` to `:76` prints `is_match(ba) reused`,
`find_all(ba) reused = [Match { start: 1, end: 2 }]`,
and `find_anchored(ba) reused`,
without naming the pattern or the priming query.
The minimal reproducer at `:52` to `:55` uses `\B(\w&b?)` and records `Match { start: 1, end: 18446744073709551615 }`.
The document never explains the difference between the two spans.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must reconstruct which pattern and priming query produced each printed span before the two
evidence blocks can be reconciled.

### Issue 4013

Verdict:
`holds`.
Evidence:
The ALL CAPS comments remain in the tree.
`doc/audit/resharp-fuzz-2026-06-04/bug-20-findanchored-ignores-leading-begin-assertion.md:34` reads
`// FAILS: returns Some(0..1)`.
`doc/audit/resharp-fuzz-2026-06-04/bug-21-lazy-dfa-cache-contamination-across-queries.md:43` reads
`// 2nd call: FAILS, returns true`,
and `:48` reads `// FAILS, returns true`.
`doc/audit/resharp-fuzz-2026-06-04/bug-23-full-unicode-word-class-bounded-repeat-compile-blowup.md:29`
reads `// ~15.6 s to COMPILE`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comments break rule `WR3` on emphasis and mislead nobody.

### Issue 4018

Verdict:
`holds`.
Evidence:
`package/i18n-compose/core/src/locale/ca/types.ts:28` still reads:
"Imperative surface;
defaults to second-person singular present finite when unset."
The consumers still fall back to the infinitive.
`package/i18n-compose/core/src/locale/ca/render-sentence-core.ts:253` to `:256` selects
`.imperative ?? verbs[...].infinitive`.
`package/i18n-compose/core/src/locale/ca/render-fragment.ts:56` to `:58` returns
`entry.imperative ?? entry.infinitive` for the imperative form.
Real run:
`met by a run`.
The issue records the executable result "ca imperative fragment fallback:
tenir".
Lost while it stays:
`a wrong result`.
A reader relying on the documented second-person present fallback expects `tens` where the code
renders the infinitive `tenir`.

### Issue 4019

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/README.md:11` to `:13` still claims "Raster background support (JPEG,
PNG,
etc.)".
At `:15` the README still names the default background as `src/asset/default-bg.svg`.
At `:20` to `:21` it says the build script "removes its white background rect".
At `:29` to `:30` it says a raster image is set as a CSS `background-image` beneath the canvas.
The upload input at `package/doodle-widget/app/src/page-toolbar.ts:131` still accepts only `.svg,image/svg+xml`.
`package/doodle-widget/app/src/build.ts:58` and `:67` read `output_1.svg` and `output_2.svg`.
The asset folder holds `output_1.svg`,
`output_1.png`,
`output_2.svg`,
and `output_2.png`,
with no `default-bg.svg`.
`package/doodle-widget/app/src/build.ts:6` says SVG backgrounds are embedded unmodified.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README names an asset path that is not in the tree and raster or upload behavior the file input does not accept,
so a reader following it gets a missing path or a rejected upload.

### Issue 4020

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/build.ts:7` to `:8` still says the white-fill removal "happens at
runtime via size-based detection in the client background module".
At `:48` to `:50` it repeats that the removal "applies to user-uploaded SVGs at runtime via {@link setSvgBackground},
which uses size-based detection to target actual backgrounds".
The only client upload background function at
`package/doodle-widget/app/src/client/background.ts:26` to `:33` does nothing but assign
`overlay.innerHTML = svgMarkup;`.
Its module doc at `:5` to `:7` attributes transparency to `mix-blend-mode: multiply`,
and no size detection exists anywhere in the package.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The build script's comments name runtime size-based white-fill removal that no client module performs,
so a reader of the build gets a false account of what the code does.

### Issue 4030

Verdict:
`holds`.
Evidence:
All five sites still carry the annotated absent mutations.
`package/doodle-widget/app/src/page.ts:71` reads
`@mutates svgBackgrounds - JSON.stringify may invoke array accessors or proxy traps`.
`package/doodle-widget/app/src/client/export.ts:361` reads
`@mutates options - File API commit cd1d1da9 createObjectURL retains blob in host blob URL store`.
`package/doodle-widget/app/src/client/toolbar-handlers.ts:148` reads
`@mutates deps - clearBtn.addEventListener, ... change event targets and retain handlers`.
`package/doodle-widget/app/src/client/pointer-handlers.ts:48` and
`package/doodle-widget/app/src/client/pointer-handlers-zoom.ts:56` both read
`@mutates deps - canvas.addEventListener changes the event target and retains handlers`.
Rule `JCH` forbids `@mutates` for absent effects.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The annotations break rule `JCH` while changing no runtime behavior and misleading nobody about a result.

### Issue 4032

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/source-url.ts:142` to `:143` still gives the example output as
`https://github.com/Aquaticat/Monochromatic/tree/main/packages/webapp-productivity/doodle-widget`.
At `:26` the file sets `FALLBACK_DIRECTORY = 'package/doodle-widget/app'`,
and no in-place note records the package move.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The example output names a repository path that is not there,
so a reader comparing the function's output with the example gets a missing path.

### Issue 4033

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/client/drawing-config.ts:13` still reads:
"Must match the `value` attribute on `#color-picker` in page.ts."
The element with `id: 'color-picker'` is created at `package/doodle-widget/app/src/page-toolbar.ts:75`,
not in `page.ts`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the comment searches `page.ts`,
finds no picker,
and must then search for the right file.

### Issue 4036

Verdict:
`holds`.
Evidence:
`package/doodle-widget/app/src/client/drawing.ts:4` still says:
"Manages stroke data as normalized [0..1] coordinate pairs".
At `:23` the file documents `NormalizedPoint` as "Normalized coordinate pair [x,
y] in [0..1] range".
`normalizePointer` at `:216` to `:225` returns `(event.clientX - rect.left) / rect.width` and
`(event.clientY - rect.top) / rect.height` with no clamp,
so values outside the rect are stored as they are.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented [0..1] contract is false,
and a caller trusting it can persist and consume out-of-range coordinates.

### Issue 4037

Verdict:
`no longer holds`.
Evidence:
Commit `1d83d06e33` rewrote the module example.
`package/music-player/desktop-e2e/src/compositor-path.ts:15` now reads
`const path = await installedCompositorPath({ searchPath: process.env.PATH ?? '', },);`.
That names the function exported at `:121`;
no `resolveCompositorPath` remains in the package,
and the stray blank line inside the example fence is gone.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example now calls an API the module exports and there is no remaining loss.

### Issue 4043

Verdict:
`holds`.
Evidence:
`doc/decision/artifact-stores-the-archive-text.md:17` reads `OPEN TO VETO.`.
At `:50` the file reads `STORING A HASH PLUS THE CORPUS COMMIT,`.
At `:57` the file reads `STORING NOTHING,`.
At `:79` the file reads `AN ENTRY WITH FEW SLICES AND A LONG UNTOUCHED DOCUMENT would shift the ratio.`.
At `:85` the file reads `STORING MORE LICENSED MATERIAL in a file copied between machines is a policy question rather`.
All five ALL CAPS phrases remain.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The five uppercase phrases break rule `WR3` on emphasis and mislead nobody.

### Issue 4046

Verdict:
`holds`.
Evidence:
`package/logger/core/src/types.ts:54` to `:55` still reads:
"A rejected write is handled per sink and does not disable the backend;
only a failed `verify` drops a sink."
`package/logger/core/README.md:454` to `:455` still lists the bullet:
"Write failures do not disable a sink;
only verify failure does".
At `:265` to `:266` the same README says "a sink whose `flush` hook rejects is also dropped."
`package/logger/core/src/create-logger.ts:478` to `:479` says:
"A rejecting hook marks that sink unavailable and does not fail the aggregate".
At `:502` the flush hook catch calls `markEntryUnavailable({ entryIndex, },);`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The contract and design summary say only a failed verify drops a sink,
so a reader relying on them does not expect one rejected flush hook to retire the backend.

### Issue 4050

Verdict:
`holds`.
Evidence:
`package/logger/core/src/types.ts:2` still reads:
"Log severity levels ordered from least to most severe."
At `:4` the file declares `export type Level = 'debug' | 'error' | 'fatal' | 'info' | 'trace' | 'warn';`.
That union is alphabetical and places `trace` after `fatal`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc claims severity ordering that the union does not have,
so anyone deriving severity from declaration order gets the wrong order.

### Issue 4051

Verdict:
`holds`.
Evidence:
`package/logger/core/README.md:260` to `:261` still says:
"Async sinks are fire-and-forget;
the log call never blocks the caller."
`package/logger/core/src/sink/record-buffer.ts:25` to `:27` says:
"Severities that flush the buffer synchronously from inside `add`,
so every record up to and including a warning or worse reaches the backend before control returns to the caller".
At `:256` the `add` function calls `drain()` when `FLUSH_IMMEDIATELY_BY_LEVEL[entry.level]` is true.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README promises the log call never blocks while warn,
error,
and fatal records drain synchronously on the caller's stack.

### Issue 4052

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/agent-browser-assessment-download-check.md:33` labels the quoted
`mgr.set_download_behavior` line `cli/src/native/actions.rs:6767`,
`:36` labels `subscribe` `:6770`,
and `:39` labels `interaction::click` `:6773`.
At `:145` the file defines the `[download]` link as `.../actions.rs#L6722`,
reused as the citation at `:28` and `:43`.
The issue's verified read of commit `eb05921` puts those three line numbers on the comments above
the code and `#L6722` on the `handle_download` definition.
`doc/troubleshooting/agent-browser-emulation-session.md:27` still reads:
"The call at `cli/src/native/browser.rs:1854` uses:".
The issue records the `.send_command` line at `1853`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader clicking either citation lands beside the quoted code and must search upstream for the right line.

### Issue 4053

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/btrfs-scrub-start-limit-reset.md:41` to `:47` presents the join loop without an abridged marker.
At `:42` the quote reads `ret = write_scrub_device_limit(fdmnt, di_args[i].devid, sp[i].old_limit);`.
At `:44` it reads `if (sp[i].skip)`,
and at `:46` it reads `ret = pthread_join(t_devs[i], NULL);`.
The issue's comparison with upstream `cmds/scrub.c:1599` to `:1608` shows the omitted write-failure
warning block and the `devid = di_args[i].devid;` assignment at `:1607`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The omitted lines are error reporting and a variable assignment that do not change the restore then
join ordering the document explains,
so nobody is misled.

### Issue 4054

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bundling.md:154` opens `1.  **Is it really upstream's fault?`,
and `:155` puts the closing `**` at the start of the next line.
The same split remains at `:158` and `:159`,
`:162` and `:163`,
`:165` and `:166`,
and `:167` and `:168`.
All five question labels still place the closing delimiter at a line start where CommonMark does not
close the bold span.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The labels render with literal asterisks but their words stay readable and mislead nobody.

### Issue 4056

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cac-option-value-coercion.md:146` still reads `work="$(mktemp --directory)"`.
At `:153` the file says "Save this harness as `${work}/probe.mjs`:".
The harness therefore downloads,
extracts,
and writes under the system temporary directory.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The harness still produces the documented result;
only its disposable scratch location departs from rule `XTD` without misleading anyone.

### Issue 4057

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/cac-option-value-coercion.md:32` still reads:
"It has no `string` member at `src/utils.ts:42-81`:".
At `:47` it reads:
"`CAC.mri` passes this configuration to MRI at `src/cac.ts:263-282`:".
`doc/troubleshooting/cargo-1-98-inherited-default-features.md:58` still reads
"(`src/cargo/util/toml/mod.rs:1182`) compares the member's `default-features`".
At `:94` it cites `src/workspace/parser/mod.rs:1240` to `:1265`,
and at `:106` it cites `:1292` to `:1297`.
The commit hashes appear only in prose,
and none of these file citations carries a commit-pinned selection permalink.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot jump to the quoted lines because the citations are bare paths with line numbers,
so the reader must locate them by hand.
