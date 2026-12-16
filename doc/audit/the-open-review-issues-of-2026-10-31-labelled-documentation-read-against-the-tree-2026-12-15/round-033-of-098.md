# Round 033 of 098, documentation issues read against `origin/main` of 2026-12-15

This file reads the 20 open documentation issues of round 033 of 098 against `origin/main` at
commit `b87ee88560` (2026-12-15T15:08:20-05:00).
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
Each entry states the verdict,
the evidence read there,
whether a real run met the state by the issue's own evidence,
and what is lost while it stays.
Evidence about repository text rests on `git show origin/main:<path>` reads.
Evidence about external pages rests on live probes on 2026-12-15:
the crates.io API for `biome_rowan`,
the AWS CloudFront certificate requirements page,
the RFC 2181 text at `rfc-editor.org`,
and the GitHub issue and pull-request pages for `oven-sh/bun` and `biomejs/biome`.

## Counts

Of the 20 issues:

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 3281

Verdict:
`holds`.
Evidence:
`doc/decision/corpus-deny-list-for-forbidden-strings.md:63` reads "Counting how many entries a
string appears in does NOT separate them,";
line 141 reads "BUT THE PRECOMPILED SLOT IS NOT REACHABLE FOR USER RULES.";
and line 161 reads "and DO NOT INSTALL IT YET."
All three are still ALL CAPS emphasis,
which rule `WR3` bans.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The three phrases break rule `WR3`'s emphasis style and mislead nobody about the decision.

### Issue 3282

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/android-agp-9-host-jvm-log-boundary.md:104` still reads
"/opt/mise --yes run --skip-tools //package/music-player/android-app:test:unit",
under the comment at line 103,
"Disposable prototype worktree;
execute inside its bounded build environment."
On this host `ls -d /opt/mise` reports "No such file or directory" and `command -v mise` reports `/usr/bin/mise`.
The comment still names no environment that provides `/opt/mise`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who copies the documented entry runs a binary path that is not there,
so the command fails and no bounded build environment is named to make it work.

### Issue 3283

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/android-trash-request-outcome-boundary.md:123` reads
"The revised fixture uses `verified-success` for explicitly authored",
line 124 continues "per-item success and rejects the retired `completed` token.",
and line 148 reads "The revised 15-test report passed with zero failures,".
The document names no branch,
path,
commit or prototype for that fixture or report.
`git ls-tree -r --name-only origin/main` finds no file named `LightFeedbackFixture`,
and `git grep verified-success origin/main` finds only the planning and troubleshooting prose,
no code or test.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A main-tree reader must search other records (`doc/planning/music-player-light-error-undo.md:538`
names prototypes `5a7232914` and `d266f3664`) and still cannot verify the fixture from this document's own text.

### Issue 3284

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/async-function-return-await-settle-tick.md:45` quotes an
`oxlint-disable eslint/require-await` comment naming `pMap`,
and line 46 quotes "export async function pMap<Element,
NewElement>(".
At `origin/main`,
the disable comment at `package/upstream-fork/p-map/src/p-map.ts:172` names `mapConcurrently`,
the async declaration with `return settlement.promise;` at line 750 is `mapConcurrently` (line 219),
and `pMap` is declared non-async at line 799.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document attributes the suppression to a non-async `pMap` that has no such disable,
so a reader placing or reading the disable there gets the wrong declaration and the wrong function.

### Issue 3285

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/audiopus-cmake4-libopus-min-version.md:112` still reads
"### Pin `opus` to opus-rs git HEAD (applied)" and line 120 still gives
`opus = { git = "https://github.com/SpaceManiac/opus-rs", rev = "559876660603dc8079a053e03e6438766f669e69" }`,
while line 133 says it "must be reverted to a `version` once a release ships".
The tree has no such git pin:
`git grep SpaceManiac origin/main -- '*.toml'` finds nothing,
`package/music-player/desktop-app/Cargo.toml:305` and
`package/music-player/android-app/rust/Cargo.toml:102` both read `opus = ">=0.4"`,
and the comment at `package/music-player/desktop-app/Cargo.toml:75` to 89 records that the 0.4.0
release replaced the pin.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states as applied a pin the tree no longer carries and tells the reader to revert an
already reverted change.

### Issue 3286

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/aws-cloudfront-mirror.md:439` reads
"RFC 2181 section 10.5.1 narrows the exception to DNSSEC sibling records (the `SIG`/`NXT` family in
the original text,",
line 449 links `https://datatracker.ietf.org/doc/html/rfc2181#section-10.5.1`,
and lines 1822 and 1823 repeat "section 10.5.1:"
and that anchor.
The RFC 2181 text read on 2026-12-15 has sections 10.1 to 10.3 only and no section 10.5 or 10.5.1;
its section 10.1 says an alias may have "SIG,
NXT,
and KEY RRs,
but may have no other data",
so the paraphrase also omits KEY.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited section and anchor point nowhere and the paraphrase states an incomplete exception,
so a reader following the citation cannot verify the claim and gets a wrong rule.

### Issue 3287

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/aws-cloudfront-mirror.md:304` reads
"plus ECDSA `prime256v1` (P-256)."
and line 305 reads "`EC_secp384r1` (P-384) is not on the supported list.".
Lines 1655 to 1657 repeat in the upstream draft that the supported set is RSA plus "ECDSA prime256v1".
The AWS CloudFront certificate requirements page read on 2026-12-15 says for ECDSA certificates:
"CloudFront supports 256-bit and 384-bit keys.
To use an ECDSA certificate in ACM to require HTTPS between viewers and CloudFront,
use the prime256v1 or secp384r1 elliptic curve."
The 2026-05-09 InvalidViewerCertificate record is an empirical event,
but the supported-set claim contradicts its cited page.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states as present fact a supported set its own AWS source contradicts,
so a reader planning a certificate is told a supported curve is unsupported.

### Issue 3288

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/aws-cloudfront-mirror.md:489` says "Retracted on 2026-10-09."
and line 1473 says "Issue 6 is retracted.",
yet the filing section at line 1562 still lists
"6 (RFC 8659 CNAME-following keeps chain safe) are RFC-mandated behaviors,"
and lines 1594 and 1595 still read "issue 6:"
and "trust the CNAME-following walk)."
with no correction note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reaching the filing decision is given the retracted CNAME-following walk as standing guidance.

### Issue 3289

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/aws-cloudfront-mirror.md:1551` reads
"Walked per issue against the 5-constraint upstream-filing check.",
and the walk at lines 1565 to 1583 has five numbered steps.
`.agents/skills/troubleshooting-doc/SKILL.md:156` reads "## The 6-constraint upstream-filing check",
and the same document's issue 7 walk includes at line 1710 "4.
**Would upstream welcome this contribution?**",
absent from the five-step walk.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document mislabels the canonical check and its walk omits the contribution-welcome constraint,
so a reader following it can reach a filing decision without that check.

### Issue 3290

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/barrel-star-export-drops-ambiguous-names.md:3` reads
"FOUND 2026-08-17 while adding a reader to `@monochromatic-dev/module-translation-repair`.",
line 8 reads "and re-exported from `src/corpus-barrel.ts`,",
and line 38 reads "reaching the package through `src/sheet-barrel.ts`.".
`git ls-tree -r --name-only origin/main` finds no `module-translation-repair` package and no
`corpus-barrel.ts` or `sheet-barrel.ts` file,
and the document carries a dated note only for the `#205` symbol rename at lines 27 to 32,
none for the package restructure.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Every incident path and the package name no longer exist,
so a reader cannot open the cited files
or locate the incident.

### Issue 3291

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/barrel-star-export-drops-ambiguous-names.md:147` still reads "## How to check,
since a type-check will not",
while lines 88 to 91 in the same file read
"So the practical rule is the opposite of what was written here:",
"RUN THE TYPE-CHECK after touching a barrel,"
and "because it does catch this,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The heading tells a reader a type-check will not catch the collision,
the opposite of the file's corrected rule.

### Issue 3292

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bash.md:58` still reads "} 2>&1 > /tmp/out" and line 59 "cat /tmp/out",
and line 70 reads "} > /tmp/out 2>&1" with line 71 "cat /tmp/out",
so both verification examples write scratch under `/tmp`,
which rule `XTD` forbids.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The examples instruct a reader to write scratch to a path the repository's own rule forbids,
and the issue records that agents following the document copy it.

### Issue 3293

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bash.md:126` starts the five-step walk "1.
**Is it really upstream's fault?"
and the fifth step ends at line 137 "** N/A.",
with no contribution-welcome step.
`.agents/skills/troubleshooting-doc/SKILL.md:156` reads "## The 6-constraint upstream-filing check".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The walk omits the contribution-welcome constraint the canonical check requires,
so a reader using it can assess a filing with one required constraint missing.

### Issue 3294

Verdict:
`no longer holds`.
Evidence:
`doc/troubleshooting/bazzite-desktop-input-stalls.md:1210` still reads
"The 01:36 scheduled cleanup had already removed timeline snapshot 964 before this change;"
and line 1215 "and timeline snapshot 964 remained afterward.",
while line 1222 says fixed retention deleted snapshot 965.
The issue's premise that Snapper IDs are not reused is contradicted by present text in the same document:
lines 713 to 720 record cleanup after cleanup deleting snapshot 964 again (for example line 714,
"The 12:28 cleanup deleted snapshot 964 at 12:31:10."),
and line 734 states
"That create-delete cycle explains repeated snapshot number 964 on Snapper 0.13.0,".
With the number reassigned after a deletion,
the 01:36 deletion and the 02:00 creation numbered 964 can both be true as written.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The document's own recorded mechanism reconciles the repeated number 964,
so the filing records no defect a user meets and nothing is lost by closing it.

### Issue 3295

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/biome-json-crates-exact-pins.md:100` still reads
"No Biome crate has a crates.io release after 2024-12-18.",
line 275 "The issue is open,",
line 292 "crates.io shows no release after 2024-12-18.",
line 296 says all crates were last updated on or before 2024-12-18,
and lines 303 to 306 conclude the crates are a "frozen,
unsupported snapshot".
Line 537 records `#5151` as "(open,".
The crates.io API read on 2026-12-15 lists `biome_rowan` 0.7.0 at 2026-09-19 and 0.7.3 at
2026-11-18 as published versions.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told the crates are frozen at 0.5.x and the issue is still open,
which contradicts the current crates.io releases and misdirects dependency and filing decisions.

### Issue 3296

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/biome-json-crates-exact-pins.md:328` to 331 list "`biome_rowan` 0.5.8,",
"`biome_parser` 0.5.8,",
and "`biome_unicode_table` 0.5.9,",
then line 332 reads "against their 0.5.7 releases" before the three checksums at lines 333 to 335,
so a reader must infer which versions the checksums belong to.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader verifying the checksums must probe crates.io to tell which release each belongs to,
as the issue's own verification had to do.

### Issue 3297

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/biome-json-parser-nesting-limit.md:50` reads
"The editor's existing structured parser uses a 512-depth boundary at `package/jsonc-edit/core-ts/src/parse.ts:21,54`."
At `origin/main`,
`package/jsonc-edit/core-ts/src/parse.ts:21` is part of an `import type` block and
line 54 is the example line "// => { node:
{ kind:
'boolean',
value:
true },
end:
4 }".
The boundary is `export const MAX_DEPTH = 512;` at line 30 and the guard `if (depth > MAX_DEPTH)` at line 66.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited lines hold no boundary,
so a reader must search the file for `MAX_DEPTH`.

### Issue 3299

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/browserslist-deno-root-read.md:85` reads
"The installed package under test is `browserslist@4.28.4`.",
line 86 reads "`pnpm-lock.yaml:4370-4371` pins the tarball and integrity:",
and lines 250 and 274 cite `node_modules/.pnpm/browserslist@4.28.4/...` paths.
`pnpm-lock.yaml` at `origin/main` pins `browserslist@4.29.6` (lines 11807 and 15942),
and its lines 4370 and 4371 hold workspace descriptors for `@monochromatic-dev/caught-value-core`.
On this host `ls -d node_modules/.pnpm/browserslist@*` also reports no such file or directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Re-running the verification recipe from the document hits a removed dependency path and fails with
module-not-found instead of reproducing the probe.

### Issue 3300

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bundling.md:5` reads "produced by `config-tsdown/.client.ts`",
line 27 reads "The client tsdown config (`config-tsdown/.client.ts`) declares",
line 54 reads "The module-es logger file sink (`t sink/t file`) was the first instance.",
and line 64 cites "`@monochromatic-dev/config-tsdown`".
At `origin/main`,
`git ls-tree` shows no `config-tsdown`,
no `@monochromatic-dev/config-tsdown` package,
and no `module-es` package;
the bundling config now lives under `package/config/rolldown`
(for example `package/config/rolldown/src/package-externals.ts` and `index.client.ts`),
and the document carries no restructure note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The config,
package and logger file sink the document explains are gone,
so a reader cannot locate the config,
reproduce the bundle,
or decode the `t sink/t file` span.

### Issue 3301

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/bun-fetch-streaming.md:74` reads "Not merged as of March 2026.",
line 81 reads "all versions up to and including 1.3.10",
lines 201 and 202 read "Waiting for upstream PR #27232 to merge:"
and "as of March 2026 it is still open;",
and line 228 says "Track #17048 and #27232.".
The GitHub pages read on 2026-12-15 show `oven-sh/bun#17048` closed (a maintainer comment says it
could not be reproduced on Bun 1.3.13 and closes it) and PR `#27232` closed without merging.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document tells a reader to wait for a closed pull request and track a closed issue against a limit of 1.3.10,
so they misjudge current Bun behaviour and keep workarounds for a state upstream no longer reports.
