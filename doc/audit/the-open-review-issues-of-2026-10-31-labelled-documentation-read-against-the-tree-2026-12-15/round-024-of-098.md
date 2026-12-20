# Round 024 of 098 open documentation issues with classes

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file records the verdict,
evidence,
real-run status and loss class for the twenty open `documentation` issues of round 024 of 098,
read against `origin/main` at commit `ab3492243a`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it on 2026-12-15,
and nobody has checked it.
The run changed nothing in the repository,
posted nothing to GitHub,
and read each cited path at `origin/main`.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2891

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:2991` still opens the D133 item with an unchecked box,
`- [ ] Auto-play on select defaults to on (D133,`,
while line 3013 records "Released in 0.1.13 (run `39899963193`,",
and line 3022 still opens the D134 item `- [ ] Android notification sounds pause the player instead of ducking (2026-10-22,` while line 3030 reads "Done as D134 (commit `5c57f658aa`,".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A session resuming from the queue re-queues or repeats the shipped D133 and D134 work.

### Issue 2892

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:569` to line 573 still calls `fix/music-player-android-load-failure-routing` `READY TO MERGE,` `NOT merged,` `not released:`,
lines 626 to 634 call the desktop licenses row `NOT merged,` `NOT released,`,
lines 697 to 702 call `feat/music-player-license-notices` `NOT merged and NOT released`,
and line 939 calls the cache branch `NOT MERGED,`.
The same file records at line 1461 `Merged earlier the same day:` the Android licenses row,
the load-failure routing and the desktop licenses row,
and at line 1405 "RELEASED `music-player-v0.1.5`" and line 1436 "RELEASED `music-player-v0.1.6`".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A session resuming from the handover repeats finished merges or waits on branches the same file records merged and released.

### Issue 2893

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:2266` still reads `- Nothing waits on the human.` in `### Open, not started`,
while line 1925 reads `Waiting on the human,` for the perception test items,
and lines 3036 to 3038 leave D134's sound check `Open:` for `the human plays music and lets a message sound arrive`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A session trusts the canonical state and skips asking the human,
leaving the listed open items blocked until the question is asked.

### Issue 2894

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-production-implementation.md:328` still reads "and the decisions D106 to D119 at the end of `package/music-player/design/decisions.md`",
and lines 2261 to 2262 still read `Decision numbers D122 to D130 are taken;` and `the next free one is D131.`.
`package/music-player/design/decisions.md:4313` records D131 and the ledger now runs to D142.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A session following the pointer stops at D119,
and one allocating the next free number reuses D131,
colliding with the recorded decision.

### Issue 2895

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-repository-extraction.md:33` to line 37 still lists four components,
`android-app`,
`desktop-app`,
`truepeak-core` and `truepeak-core.bench`,
line 219 reads `The tracked product boundary contains four components and one package-level proposal.`,
and line 491 requires `Monochromatic contains no music-player source subtree`.
The tree tracks `package/music-player/desktop-e2e`,
`package/music-player/asset`,
`package/music-player/design` and `package/music-player/readme-gallery`,
and the plan names none of them.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Executing the plan as written leaves a tracked music-player subtree that its own acceptance criterion requires gone.

### Issue 2896

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-shared-truepeak-core.md:17` to line 20 still states `Stages three through seven (the full shared service,` `desktop migration,` `Android migration,` `and cleanup) are not started.`,
while the Revised staging section records at line 1518 `- Stage three (shared surface done):`,
line 1530 `- Stage four (done):`,
line 1538 `- Stage five (done):` and line 1552 `- Stage six (done):`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header tells a reader shipped stages are unimplemented,
so a status report built on it states the wrong progress.

### Issue 2898

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-shared-truepeak-core.md:1198` still reads "The crate desktop depends on is `turso` `0.6.1`,",
while `package/music-player/truepeak-core/Cargo.toml:75` carries the optional `service` feature's `turso = { workspace = true, default-features = false, optional = true }` and line 106 of that file sets `turso = { version = ">=0.8.4", default-features = false }`.
`package/music-player/desktop-app/Cargo.toml:142` depends on `truepeak-core` with the `service` feature,
not on `turso` directly.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The no-residual-risk note names 0.6.1 and the desktop as the owner while the tree ships the 0.8 line through truepeak-core.

### Issue 2899

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-shared-truepeak-core.md:1103` still reads "- Target denominator is `887897.8663151221` decodable seconds unless the library or decoder support changed."
and line 1104 "- Target budget is `221974.46657878053` decoded seconds.",
while lines 924 to 930 record that `ffmpeg decoded the formerly-unsupported HE-AAC track plus more files`,
`tracks                 = 4114`,
`full decodable seconds = 916861` and `corrected target (/4)  = 229215`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A verifier built to that acceptance section tests against a denominator and budget the same file records as superseded.

### Issue 2901

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-shared-truepeak-core.md:1313` reads `not the oversampling filter of ITU-R BS.` and line 1314 reads `1770 true-peak metering.`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A search for `BS.1770` misses the sentence,
so a reader must find the passage another way.

### Issue 2902

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-streaming-library-load.md:612` to line 614 still reads ``There are no automated tests today for `PlayerController`, `PlaybackService`, or the two sources;``.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A session trusting the opening sentence plans regression tests that already exist.

### Issue 2903

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-template-editor.md:18` and line 505 still read `No production implementation is authorized.`,
while the tree tracks `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt` and `package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/TrackTemplateTest.kt`,
and `doc/planning/music-player-production-implementation.md:190` lists `the template editor and Settings page,` as landed.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document states a false authorization status,
so a reader of it alone treats shipped code as unapproved design.

### Issue 2904

Verdict:
`holds`.
Evidence:
`doc/planning/music-player-template-editor.md:6` to line 12 still reads ``Section 11e of `package/music-player/design/open-questions.md` leaves fields,`` through `other row-type coverage and title customization undesigned.`,
while `package/music-player/design/open-questions.md:485` reads `- Custom display templating (11e) is settled:` with the editor decisions D89 to D96,
D98 and D99.
The section at line 1029 of that ledger still repeats the details-open wording,
so the ledger contradicts itself as well as the purpose line.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The present-tense purpose line tells a reader the design is undesigned while the ledger records it settled by D89 to D99.

### Issue 2905

Verdict:
`holds`.
Evidence:
`package/async-time/core/README.md:47` to line 49 still reads `- **Source-only.`,
`** No build step;` and "consumers import directly from `src/index.ts`.".,
while `package/async-time/core/package.json:8` sets `"module": "dist/final/neutral/index.mjs"`,
lines 10 to 13 map the root export to `./dist/final/neutral/index.mjs`,
lines 14 to 15 map `./ts` to src,
and `package/async-time/core/mise.toml:1` defines `[tasks.build]`.
The Usage example at line 34 imports the package root.
`package/or-throw/core/README.md:360` to line 362 carries the same claim beside the same dist-root package setup.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer following the no-build-step claim targets an entry point the published root export does not serve.

### Issue 2908

Verdict:
`holds`.
Evidence:
`package/async-time/core/README.md:47` and line 48 split `- **Source-only.` and `** No build step;`,
and lines 50,
52 and 56 split the other bold labels the same way.
`package/or-throw/core/README.md:360` to line 362 shows the same split.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The split emphasis breaks rules MD6 and MD8 and renders awkwardly,
but the decisions stay readable and nobody is misled.

### Issue 2911

Verdict:
`holds`.
Evidence:
`package/linter/monochromatic-lint/src/binary_tests.rs:191` and line 192 still read `/// Decode JSONL:` and `///  every non-empty line must be one JSON object.`,
while lines 195 to 197 pass every `text.lines()` line to `serde_json::from_str::<serde_json::Value>(line).expect("one JSON object per line");` without skipping empty lines.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer trusting the non-empty wording passes an empty line,
hits the panic,
and reads the function to learn the real contract.

### Issue 2925

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/advisor/README.md:146` still lists `output-eligibility` under `## Moved modules` with no removal note,
while commit `91edd0b719` (`fix(*): clamp the advisor request output budget instead of gating scope on it`) deleted `package/agent-harness-shared/advisor/src/output-eligibility.ts`.
`doc/troubleshooting/dsh-advisor-configured-reviewer-not-tried.md:4` records the removal.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for the listed module finds no file and must search git history and troubleshooting docs to learn where the capability went.

### Issue 2929

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/model-selection/src/scope-patterns.ts:201` and line 202 still read ``Verified in `/tmp/pi-mono-pi-ai-audit/packages/ai/src/models.ts`, lines 86 to 93,`` and ``for pi-ai source cloned from `earendil-works/pi-mono` on 2026-05-27.``.
`/tmp/pi-mono-pi-ai-audit` does not exist on the machine.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited verification path is not there,
so a reader following the citation finds nothing to check.

### Issue 2931

Verdict:
`holds`.
Evidence:
`package/agent-harness-shared/model-selection/src/types.ts:240` and `package/agent-harness-shared/model-selection/src/scope-resolver.ts:274` still carry justified oxlint disable comments,
while `package/agent-harness-shared/model-selection/README.md` has no suppressions section and no mention of oxlint.
The sibling package records its suppressions at `package/agent-harness-shared/advisor/README.md:558` under `## Lint suppressions record`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The missing LN3 markdown record is paperwork while the inline comments already justify each disable,
so nobody is misled.

### Issue 2942

Verdict:
`holds`.
Evidence:
`package/figma/kiwi/RESEARCH.md:433`,
line 435,
line 437 and line 439 still list `/tmp/figma-research/fig-extract/canvas.decompressed`,
`/tmp/figma-research/zstd_decompressed.bin`,
`/tmp/figma-research/scholar_zstd_decompressed.bin` and `/tmp/kiwi-source/` under `## Research files`.
None of those paths exists on the machine.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The listed paths are not there,
so a reader cannot reach the referenced artifacts.

### Issue 2944

Verdict:
`holds`.
Evidence:
`package/pi-plugin/advisor/README.md:100` and line 101 still say `/advisor status` shows `scoped slugs,` and `output-eligible slugs,`,
and lines 422 and 442 tell the user to use the slug from `/advisor status`.
`package/pi-plugin/advisor/src/status.ts:110` renders only `Scoped models: ${` with the entry count,
and `package/pi-plugin/advisor/src/extension.unit.test.ts:511` and line 527 assert the status does not contain the joined slugs.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user sent to `/advisor status` for a slug finds only a count,
so the instruction is wrong and the output-eligible concept it names was retired with `91edd0b719`.
