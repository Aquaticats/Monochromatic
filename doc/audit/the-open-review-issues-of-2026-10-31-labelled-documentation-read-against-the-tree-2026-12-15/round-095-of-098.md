# Round 095 of 098 documentation issues against today's tree

This file records the review of the twenty open review issues of round 095 of 098 labelled `documentation`,
against the tree of `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds` has 19 issues.
- `no longer holds` has 1 issue.
- `cannot tell` has 0 issues.

## Entries

### Issue 6121

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:313-316`,
the text still reads:
"The final native recapture must also apply D36:
no invented track ordinals,
no saturated current-row fill,
and a leading play icon as the current-track cue."
`package/music-player/design/decisions.md:1134`,
the text reads:
"Remove the play icon and its reserved leading slot from every row."
`package/music-player/design/decisions.md:1145`,
the rejected list includes:
"play icon or reserved state column".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Round 10 still instructs a leading play icon that D36 explicitly rejects,
so a reader following it applies a treatment D36 rejects.

### Issue 6123

Verdict:
`holds`.
Evidence:
At `package/music-player/design/candidates.md:803-805`,
fold-d and fold-e are still called "interactive fold-state demos with props".
`package/music-player/design/candidates/fold-d.dc.html:83`,
`package/music-player/design/candidates/fold-e.dc.html:80` declare `data-props` with only `$preview`;
both scripts import `artists.js` and set `state = { groups: [], letters: [], total: 0 };`,
with no fold-state control.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog promises interactive fold-state demos with props,
but both files are static layouts with no fold-state control or prop,
so a reader following it gets a wrong result.

### Issue 6124

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/fold-f.dc.html:75`,
`package/music-player/design/candidates/fold-g.dc.html:80` close `</x-dc>` with no caption div before them;
`fold-d.dc.html:80` carries a caption reading "FOLD D:
list-detail with the wrapped targets kept",
and `fold-e.dc.html:77` carries one beginning "FOLD E:
stacked".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader sent to compare the pair must leave the renders,
and search the catalog for what each half holds.

### Issue 6125

Verdict:
`holds`.
Evidence:
`package/env-local-json/core/src/identity.ts:2` says:
"Decryption identity resolution that mirrors mise's sops/age configuration."
`identity.ts:238` says:
"Resolves the decryption identity by the same precedence mise uses."
`package/env-local-json/core/src/bin/env-local-json.ts:35`,
the identity "is resolved like mise",
and `package/env-local-json/core/README.md:98` says "The decryption identity mirrors mise,".
`resolveSopsIdentity` at `identity.ts:254-356` reads only four environment variables,
and the configuration directory's `age.txt`,
with no `sops.age_key` setting source.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A developer whose identity exists only in mise settings follows the documented mise precedence,
and gets `EnvLocalJsonMissingIdentityError`,
a failing command.

### Issue 6128

Verdict:
`holds`.
Evidence:
`package/git-clone-size/cli/src/format.ts:99-100` says:
"Negative or fractional inputs are floored to a non-negative integer first.",
while `package/git-clone-size/cli/src/format.ts:117` computes `Math.round(bytes,)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller following the doc expects flooring,
but receives a rounded value for fractional input.

### Issue 6129

Verdict:
`holds`.
Evidence:
`package/async-time/core/README.md:18`,
`package/async-time/core/README.md:22` list only `wait` and `withTimeout` in the Helpers table;
`package/async-time/core/package.json:4` describes the package as:
"Async timing primitives:
wait (sleep) and withTimeout (deadline-bounded race)."
`package/async-time/core/src/index.ts:41` still exports `settleWithin`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A consumer scanning the README or npm metadata cannot discover `settleWithin`,
and must search the source for it.

### Issue 6130

Verdict:
`holds`.
Evidence:
`package/async-time/core/src/settle-within.ts:7` says "This resolves either way",
and `package/async-time/core/src/settle-within.ts:26` says:
"@returns Which side finished first",
with no `@throws`.
Lines 81-85 race the deadline against an inner async function at line 83 that does `await promise;`,
so an input rejection propagates to the caller.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller reading the contract expects every outcome as a value,
but gets an unannounced rejection from an input promise.

### Issue 6133

Verdict:
`no longer holds`.
Evidence:
`package/ide/app/task.ts:534` now reads:
"Check native ripgrep records and editord-compatible filename matching".
`package/ide/app/design/README.md:36` uses "editord's packing",
and `package/ide/app/README.md:190` has the heading "Differences from editord",
so editord is the component name rather than a misspelling;
issue 6134 retracts the typo claim.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The text is a correct component name,
not a typo,
and acting on the false finding would rename a proper noun;
no user meets a difference.

### Issue 6134

Verdict:
`holds`.
Evidence:
`package/ide/app/task.ts:534` still reads:
"Check native ripgrep records and editord-compatible filename matching".
`package/ide/app/design/README.md:36`,
`design/README.md:63`,
`design/README.md:104`,
`design/README.md:108`,
and `design/README.md:123` use editord as the component name,
and `package/ide/app/README.md:190` reads "Differences from editord".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The issue records a correct retraction and asks for no change,
so no user meets a defect.

### Issue 6137

Verdict:
`holds`.
Evidence:
`package/figma/to-penpot/src/index.ts:43` still reads:
"@param figmaFile - decoded Figma file from {@link parseFigmaFile}".
The file imports only the `FigmaFile` type at line 11,
and exports no `parseFigmaFile`,
which is defined at `package/figma/kiwi/src/parse.ts:51`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader following the generated docs must search `@monochromatic-dev/figma-kiwi` for `parseFigmaFile`.

### Issue 6139

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/oklch.rs:469-470` gives pseudocode with no achromatic takeover:
`const diff = ((to.hue - from.hue + 540) % 360) - 180;`,
while lines 479-482 set `hue_from` and `hue_to` to the other color's hue when chroma is below `1e-4`;
lines 461-462 say "A color with no chroma has no hue,
so it takes the other color's hue."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the pseudocode writes a mixer that takes the wrong hue path,
for gray-to-color mixes.

### Issue 6141

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/theme_roles_tests.rs:896-897` reads:
"outlines and text variants,",
followed by a line holding only ".",
after line 892 "D118 names them:".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stray punctuation is wording in a doc comment and misleads nobody.

### Issue 6142

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/library.ts:96` calls `OMEGA_TONE_FILE`:
"Name of the long tone in the tones folder that the seek checks use."
Lines 434-436 set `last` to `join(library, TRASH_FOLDER,)`,
and lines 459-463 write `join(last, OMEGA_TONE_FILE)`.
At `package/music-player/desktop-e2e/src/library.unit.test.ts:112`,
the test asserts `TRASH_FOLDER` holds `[OMEGA_TONE_FILE, TRASH_TONE_FILE]`,
and no other code outside `library.ts` and its unit test references `OMEGA_TONE_FILE` or "01 Omega".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the doc looks for `01 Omega tone.wav` in `Aaa Tones`,
and finds it absent,
a path that is not there.

### Issue 6143

Verdict:
`holds`.
Evidence:
`package/music-player/truepeak-core.bench/analysis/variants.mjs:3` calls clip density:
"fraction of heard bins at digital full scale".
At `package/music-player/truepeak-core.bench/analysis/variants.mjs:302`,
the code sets `const CLIP_LINEAR = 0.985;`,
and line 299 describes the band as "at/above near-full-scale".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader skimming the header expects bins at exactly full scale,
and misreads the near-full-scale feature and its correlation.

### Issue 6147

Verdict:
`holds`.
Evidence:
`package/cloudflare-worker/rand/README.md:34` says:
"Only `GET` and `HEAD` are served.",
while line 50 lists "`OPTIONS` on any path",
and lines 108-109 say any method other than `GET`,
`HEAD` and `OPTIONS` is a 405.
At `package/cloudflare-worker/rand/src/respond.ts:37`,
the code sets `ALLOWED_METHODS = 'GET, HEAD, OPTIONS'`,
and `src/index.ts:180` answers `OPTIONS`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the README believes `OPTIONS` is not served,
and gets a wrong expectation against a route that answers 204.

### Issue 6148

Verdict:
`holds`.
Evidence:
`package/browserslist/core-rust/src/js_number.rs:2` calls the file:
"Rust ports of the three JavaScript number readers browserslist leans on".
Lines 39-50 describe `parse_float` decimal forms and note only the `Infinity` deviation,
while lines 59-65 start at an optional sign and digits without skipping leading whitespace,
so lines 78-79 return `f64::NAN` for `" 5"` or `"\t12.1"`.
`package/browserslist/core-rust/src/js_number_tests.rs:51-54` lists no whitespace case.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A caller trusting the module's JavaScript-port contract passes untrimmed text,
and gets `NaN` instead of a number,
though lock-pinned data never does.

### Issue 6155

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/rust/src/lib.rs:316` says:
"`use jni::objects::{JClass, JString};` imports two handle types from the `jni` crate."
Line 320 says:
"The `{A, B}` braces import several names in one line."
Lines 331-335 import `JClass`,
`JFloatArray` and `JString`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader learning the file from the doc block must inspect the actual import line to learn `JFloatArray` exists;
code behavior is unaffected.

### Issue 6159

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/src/deck-layers-ticks.ts:81` says:
"Tick mark length on the X axis in world units;
reused for Z ticks since both share the X extent."
Line 83 defines `tx` from `g.dx`,
and line 88 defines `ty` from `g.dy`;
the Y-axis tick uses `tx` at lines 146-156,
while the Z-axis tick uses `ty` at lines 162-171.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the comment gets a false rationale,
and must inspect the code to learn that Z ticks use `ty`.

### Issue 6162

Verdict:
`holds`.
Evidence:
`doc/audit/flagged-slice-replacement-rate.md:9` reads:
"THE ANSWER IS NO EFFECT THIS DATA CAN RESOLVE".
At line 42,
the text reads:
"Flagged slices replace LESS often".
Lines 54 through 107 add ten more all-caps spots in prose and headings.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The issue is all-caps emphasis breaking rule `WR3` in prose and headings,
and misleads nobody.

### Issue 6163

Verdict:
`holds`.
Evidence:
`doc/audit/git-usage.2026-06-05.md:152` is headed:
"`.git` is 82 MB because binaries were committed then deleted".
At lines 172 and 187 and 277,
the text repeats the 82 MB figure and the advice:
"At 82 MB it probably is not worth it yet",
and:
"only reach for `filter-repo` if 82 MB starts to hurt".
`du -sh .git` in the main checkout on 2026-12-15 printed `4.6G`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader deciding whether history bloat needs a rewrite follows stale 82 MB advice,
while `.git` measured 4.6G.
