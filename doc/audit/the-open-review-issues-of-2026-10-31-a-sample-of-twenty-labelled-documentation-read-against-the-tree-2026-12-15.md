# The open review issues of 2026-10-31: a sample of twenty labelled documentation, read against the tree of 2026-12-15

This is a sample check of the 3,964 issues the 2026-10-31 full-repository review filed and left open,
taken on 2026-12-15 so the size of the whole backlog pass can be estimated from a measured rate.
The sample is twenty issues labelled `documentation`,
drawn at random with a fixed seed from the 3,615 whose cited paths all still stand:
1978,
2392,
2775,
3319,
3324,
3737,
3776,
3787,
3818,
3891,
4045,
4433,
4633,
4895,
4914,
5037,
5685,
5725,
5838, 5944.
Each issue was read with `gh issue view` and its cited code or document was read in the worktree,
whose HEAD `d49a2ab2e6` is the parent of `origin/main` `8190c6ffaf`;
that newer commit adds one unrelated audit file and changes none of the paths cited below.
This document is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
A turn below is one assistant message of that run that read or verified the issue,
counted from the first view of the issue through its verdict,
and it excludes the turns that wrote,
linted and committed this document.

## Counts

- Verdict:
  15 `holds`,
  5 `no longer holds`,
  0 `cannot tell`.
- Met by a real run:
  0 issues;
  a reader's observation:
  20 issues.
- Lost while it stays:
  8 a wrong result a reader meets,
  7 time,
  5 nothing a user meets,
  0 work.
- Turns per issue:
  median 5,
  largest 6,
  smallest 4.

## 1978: emphasis: ALL CAPS emphasis in translation-repair-open-decisions-taken-without-the-owner.md violates WR3

Verdict:
**holds**.
`doc/planning/translation-repair-open-decisions-taken-without-the-owner.md` still has `EVERY` in prose at lines 55,
139 and 354,
and another ALL-CAPS line at 353.
The issue cited lines 69 and 197;
the file was rejoined by `e792b3595e` (2026-12-15),
which moved the lines but kept the text.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
nothing a user meets;
the prose style violates WR3 and no lint catches it.

Turns: 6.

## 2392: package.json: repository URL says Aquaticat, the origin is Aquaticats

Verdict:
**no longer holds**.
`package/zip-writer/core/package.json:35` now reads `https://github.com/Aquaticats/Monochromatic.git`,
and the generator `file-enforcer.config.jsonc` emits the same value at lines 77,
311 and 335.
Commit `9bd54516b0` (2026-11-25,
"feat(*):
file-enforcer owns repository and homepage in every package.json") ended it for the active workspace.
Eight manifests under the shelved `package-paused/` and `package-deprecated/` trees still carry the old spelling;
that commit's message says both trees stay outside repo-wide passes.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
while it held,
a wrong repository link in generated package metadata,
which a consumer meets;
nothing on the active tree today.

Turns: 5.

## 2775: md3-tokens summary table still lists a volume slider and a one-row mode control, both superseded

Verdict:
**holds**.
`package/music-player/design/md3-tokens.md:383-384` still lists,
in the closing table with no supersession note,
`mode control ... one row` and `seek + volume sliders`.
while `package/music-player/design/decisions.md:1247` records D43's no in-app volume control
and `package/music-player/design/material-3-compliance.md:284` records the reflow of the mode control.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
a wrong result a reader restoring the UI meets,
being led to re-add a removed control and a superseded layout;
nothing an app user meets.

Turns: 5.

## 3319: Any exception thrown while computing shared evidence for a file, including a SemanticBridgeError or an unhandled engine

Verdict:
**holds**.
`package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/readonly-rule-visitor.ts`
still catches every error at lines 109-117 and reduces it to one `rl.warn` line.
The Contract section of `package/oxlint-plugin/prefer-readonly-parameter-type/README.md`
still lists only fail-closed conditions at lines 33-38
and does not state that a throwing bridge or engine bug fails open.
The issue marked its own reviewer confidence uncertain.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
a wrong result a developer running the lint meets when the bridge throws,
since a green lint is reported with only a warn line.

Turns: 4.

## 3324: build script: TSDoc names tsdown but the pipeline bundles with rolldown

Verdict:
**holds**.
`package/syllable-break-demo/app/src/build.ts:4` and `:48` still say tsdown,
while `mise.toml:513-514` runs `rolldown --configLoader native --config rolldown.client.config.ts`,
and `tsdown` appears in the package only in those two comments.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a maintainer tracing the pipeline from the comment looks for tsdown.

Turns: 5.

## 3737: bench: WR3 italic emphasis in four prose spots

Verdict:
**no longer holds**.
`doc/audit/resharp-fuzz-2026-06-11/bench-compile-vs-match.md` now has bold spans where it had single-asterisk italics,
for example `**better**` at line 409,
and the four spans the issue named are gone.
Commit `6c45ae11e2` (2026-11-09,
"docs(audit):
bold instead of italic emphasis in eight prose spans") ended them.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
nothing a user meets.

Turns: 5.

## 3776: actions.ts: anyState doc example shows a call, but only the bare function is a Condition, and every consumer passes it bare

Verdict:
**holds**.
`package/music-player/desktop-e2e/src/actions.ts:226` still labels `anyState` a Condition,
`:232` still shows the example `anyState();`,
and `:235` still declares it as `(): boolean`.
Every consumer passes the bare function:
`wide-browse.ts:334`,
`wide-lists.ts:180` and `:186`,
and `press.ts:270`.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a reader copying the example gets a type error.

Turns: 4.

## 3787: italics: 23 prose emphasis spans use *word* instead of bold

Verdict:
**no longer holds** for the 23 spans the issue names.
All 23 named spans are gone,
ended by commit `88a09e2453` (2026-11-09,
"docs(troubleshooting):
bold instead of italic emphasis in prose"),
which changed 21 files.
Single-asterisk italics remain elsewhere under `doc/troubleshooting/`,
for example `opensnitch-drops-a-packet-it-can-name-no-process-for-while-its-ui-is-connected.md:169`,
`systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md:273`,
and `zram-live-swap-resize.md:68`,
so the rule violation persists there even though these 23 spans do not.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
nothing a user meets.

Turns: 5.

## 3818: README: plugin roster names stop-reminders and omits cost-dismissal

Verdict:
**holds**.
`package/claude-code-plugin/source/README.md:11` still lists `stop-reminders`,
and `package/claude-code-plugin/stop-reminders` does not exist;
the directory is `stop-reminder`.
The same README never mentions `cost-dismissal`,
although `package/claude-code-plugin/cost-dismissal` exists
and imports its handler from `@monochromatic-dev/claude-code-plugin-source/handler/cost-dismissal`.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a reader is pointed at a shim that does not exist and misses one that does.

Turns: 4.

## 3891: isRecord TSDoc promises a plain object but the guard accepts arrays

Verdict:
**no longer holds**.
`package/done/app/src/server/api/tasks-parse.ts:40-42` now rejects arrays with `(!Array.isArray(value,))`,
and its TSDoc at line 30 says "a non-null object that is not an array".
Commit `e1257cfe49` (2026-11-09,
"fix(done-app):
reject an array request body in the task update parser") made the change and added a unit test.

Met by a real run:
no,
a reader's observation;
the issue itself says arrays fell into the 400 branch.

Lost while it stays:
nothing a user meets;
the defect was the documented contract and a future risk.

Turns: 5.

## 4045: cargo-build-dir-host-cache decision: cites cli-git.config.ts, which is now cli-git.config.jsonc and no longer names the forbidden-strings binary

Verdict:
**no longer holds**.
`doc/decision/cargo-build-dir-host-cache.md:239-243` now keeps the original sentence
with an in-place note that the file was deleted 2026-10-13 in `642b6d72cb`,
that the settings file beside it is `cli-git.config.jsonc`,
and that it is now named `monochromatic-git-policy-cli.config.jsonc`
after the 2026-11-07 rename in `c0b4812639`.
Commit `72473e2fd5` (2026-11-10,
"docs(decision):
note where the two config paths of the target-dir record went") added the note.
The note does not say the successor stopped naming the forbidden-strings binary.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a reader tracing the config is sent to a deleted file.

Turns: 4.

## 4433: five 06-11 docs keep the retracted 0.14s/1.1s/3.3s per-repeat compile figures

Verdict:
**holds**.
The figures are unchanged in `doc/audit/resharp-fuzz-2026-06-11/bug-06-fullmode-word-class-repeat-compile-cost.md:42`,
`README.md:163-164`,
`test-coverage.md:77-78`,
`verification-2026-06-04.md:188-189`,
and `dotnet-adjudication.md:66`.
`bug-06-compile-cliff-analysis.md:29-31` still reports 517ms and 1.51s from fresh processes,
and no file reconciles the two sets;
the verification file records release with debug-assertions and overflow-checks on at lines 3-5,
while the cliff note records release builds and a fresh process per measurement at lines 16-22.

Met by a real run:
no,
a reader's observation;
the issue marked its confidence likely.

Lost while it stays:
a wrong result a reader comparing compile costs meets;
nothing an app user meets.

Turns: 5.

## 4633: doc/planning/android-search-page-refresh.md: claims the gray header band is visible in the committed android-cover-search-light.png, which the same doc records as retaken with the D126 restyle

Verdict:
**holds**.
`doc/planning/android-search-page-refresh.md:466` still says in the present tense
that the gray band is visible in the committed gallery image `android-cover-search-light.png`.
Line 42 records that the same image was retaken,
which commit `5e7647299f` (2026-10-14,
"docs(music-player):
retake the Android Search gallery image after the D126 restyle") did,
and the D126 restyle removed the band.
No in-place note stands beside line 466.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
a wrong result a reader of the planning doc meets.

Turns: 5.

## 4895: the freeze is released by a run 2 the band pair does not contain

Verdict:
**holds**.
`doc/planning/the-third-rendering.md:396` still says "Run 2 of the band pair executed the built `dist/`"
and `:398` that the run finished on 2026-08-22.
`doc/planning/the-third-rendering-band-pair-runs-8-and-9-and-wiring-blockers.md:16` and `:65`
name runs 8 and 9 as the band pair,
both finished on 2026-08-21.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a reader asking what lifted the freeze has no run 2 in the pair to check.

Turns: 4.

## 4914: the ignore rule cannot be reproduced from the figures printed for Parasail on DeepSeek Flash

Verdict:
**holds**.
`doc/planning/translation-repair-openrouter-2026-09-03-2026-09-04-0454-to-0545-utc.md:309`
still prints Parasail at 96 of 464 DeepSeek Flash streams,
which is 20.7 percent;
line 333 lists Parasail ignored for DeepSeek Flash;
lines 337-338 state the rule of a quarter or more of at least twenty streams,
or failing that share in-stream.
No in-stream share for Parasail is printed anywhere in the file;
line 286 names five in-stream failures for one other run only.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
a wrong result a reader recomputing the rule meets,
reaching the opposite conclusion from the printed table.

Turns: 5.

## 5037: src/native/language/hover_text.rs: the limit's doc justifies eight thousand characters as about forty screens, which is off by an order of magnitude

Verdict:
**holds**.
`package/ide/app/src/native/language/hover_text.rs:20` still says
"about forty screens of a 60-character popup" beside `const LIMIT: usize = 8000;` at line 22.
Eight thousand characters at sixty per line is about 133 lines,
three or four screens at forty lines each.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a maintainer sizing the limit is given a wrong measure.

Turns: 4.

## 5685: the-third-rendering-artifact-terminals: 8 further ALL-CAPS emphasis instances beyond the already-filed line 409

Verdict:
**holds**.
`doc/planning/the-third-rendering-artifact-terminals-and-renamed-keys.md` still has ALL-CAPS prose at lines 33 (`NOT`),
94 (`WHICH`),
357 (`ENDORSING`),
388 (`EVERY`),
407 (`ONCE`),
423 (`OWN`),
445 (`WHICH LANES CHANGED`),
446 (`WHO WON`),
and 466 (`VERIFIED AT THE BOUNDARY`);
none is a code identifier.
Commit `e792b3595e` (2026-12-15) moved the line numbers but kept the text.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
nothing a user meets.

Turns: 4.

## 5725: critic-attribution doc: tracker refs #65 #68 #71 #76 resolve to unrelated issues

Verdict:
**holds**.
`doc/planning/critic-attribution.md` still cites `#65` (lines 5,
30,
101,
544),
`#68` (line 169),
`#76` (line 177),
and `#71` (line 367) as its rationale with no note.
On 2026-12-15 `gh issue view` gives titles unrelated to the cited subjects:
`#65` extracts validateName between mvm and vmsync,
`#68` extracts oxlint rule scaffolding,
`#71` extracts a CSS module declaration,
`#76` consolidates tsdown client configs,
and all four were created on 2026-05-14.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
time;
a reader following a citation lands on an unrelated issue.

Turns: 5.

## 5838: package-category-rebalance: claims pnpm-workspace.yaml declares a package-deprecated glob it no longer has

Verdict:
**holds**.
`doc/planning/package-category-rebalance.md:251-252`
still says `pnpm-workspace.yaml` declares `package/*/*` and `package-deprecated/*/*` as workspace globs.
`pnpm-workspace.yaml:582-583` lists only `package/*/*` under `packages:`;
the only `package-deprecated` mention is a catalog comment at lines 474-475.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
a wrong result a reader planning a category move meets.

Turns: 5.

## 5944: audit README uses bold-label bullets and wraps the closing bold marker onto the next line

Verdict:
**holds**.
`doc/audit/README.md:20-23` still opens bold-label bullets as `- **Malware:`
with `** None detected` on the following line;
32 lines still start with `- **`.

Met by a real run:
no,
a reader's observation.

Lost while it stays:
a wrong result a reader meets,
since the rendered text shows a bold label split across two lines.

Turns: 5.
