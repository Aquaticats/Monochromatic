# Round 025 of 098 documentation issues with classes

This file records the reading of twenty open documentation issues of the 2026-10-31 repository review against `origin/main` at commit `ab3492243a` on 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 2945

Verdict:
`holds`.
Evidence:
The examples still restate the production notification values with no comment about mirroring.
`package/pi-plugin/agent-settled-notification/src/notification-payload.ts:28` reads "const NOTIFICATION_COMMAND = 'notify-send';",
and its `@example` blocks at lines 59 to 62,
84 to 88,
and 115 to 119 repeat `notify-send`,
`--app-name=Pi`,
and `Pi agent finished` literally.
`package/pi-plugin/agent-settled-notification/src/notification-process.ts:211-220` repeats `command: 'notify-send'`,
the same argument list,
and `timeoutMs: 6_000`,
while `package/pi-plugin/agent-settled-notification/src/settled-notification-delivery.ts:277-285` repeats the command and arguments and lines 197 to 206 repeat `timeoutMs: 6_000`.
None states that the examples mirror the constants.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The examples agree with the constants today,
so the finding is a maintenance duplicate that misleads nobody now.

### Issue 2946

Verdict:
`holds`.
Evidence:
`package/pi-plugin/ask-user-question/HANDOVER.e2e-verification.md:114` still reads "and links remain usable while Helix is open.",
although line 6 says "and Nano selected by user-level config.",
line 26 requires `{"editor":"nano"}`,
and line 50 says "a separate Ghostty window should open in Nano."
The README also still says at `package/pi-plugin/ask-user-question/README.md:176`:
"then exercise `:wq`,".
The Helix reference and the `:wq` gesture still contradict the Nano procedure.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The checklist names a Helix window and a `:wq` gesture that the Nano procedure never produces or accepts,
so a reader following the instructions checks a state that cannot occur.

### Issue 2948

Verdict:
`holds`.
Evidence:
`package/pi-plugin/ask-user-question/src/answer-channel.ts:126-127` still reads "// Keep startup referenced until helper connects or caller cancels."
and "// Detached terminal launch must not let an otherwise idle requester exit.",
sitting between the `once(server, 'listening')` wait at lines 122 to 125 and `const address = server.address();` at line 131.
A `git grep` of that file finds `startup` only on line 126,
so no identifier named `startup` exists there to keep referenced.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must inspect the surrounding code to learn what the stale keep-alive comments explain,
because no `startup` symbol exists to find.

### Issue 2950

Verdict:
`holds`.
Evidence:
`.agents/skills/testing-practices/SKILL.md:26-27` still reads "Unit tests import package behavior from built `dist`,"
and "never from sibling source files",
and lines 51 to 52 repeat "unit tests import package code from built `dist`."
with no buildless-package exemption.
The enforced rule still carries that exemption:
`package/oxlint-plugin/test-import/src/build-task.ts:4` reads "A package defining no build task ships no artifact,
so requiring its tests to".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An agent following the skill text alone is instructed that sanctioned buildless sibling-source imports are violations,
so it gets a wrong reading of valid tests and may change them wrongly.

### Issue 2953

Verdict:
`holds`.
Evidence:
`package/ide/app/mise.toml:5-6` still reads "Cargo jobs are contained in a podman container whose bound bin/container-bounds.ts computes:
by default 75 percent of the" and "host's CPUs and memory (owner decision of 2026-10-18,
doc/handover/slint-ide-0x.md)",
while `package/ide/app/bin/container-bounds.ts:31` reads "export const hostShare = 0.9;"
and `package/ide/app/README.md:5202-5204` records the raise to 90 percent.
The header still understates the bound as 75 percent.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment gives a reader the wrong default share for the containers every cargo task applies,
75 percent instead of 90 percent.

### Issue 2958

Verdict:
`holds`.
Evidence:
`doc/audit/tech-monorepo-manager-vet-2026-09-16/screening-promoted-runners.md:4` still reads "the `## Promoted` section of `screening-runners-result.md`,",
and `git grep` finds `screening-runners-result.md` nowhere else in the tree.
The committed file holding that section is `doc/audit/tech-monorepo-manager-vet-2026-09-16/screening-github-runners-category.md`,
whose line 13 reads "## Promoted (monorepo manager or component)".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The citation names a file that does not exist,
so a reader cannot follow the evidence chain to the committed category file without reconstructing the name.

### Issue 2959

Verdict:
`holds`.
Evidence:
`doc/audit/tech-monorepo-manager-vet-2026-09-16/discovery-registry.md:68-70` still shows the Q1 literal URL split across bullets:
line 68 is "- Literal URL:",
line 69 ends mid-URL with "- `<https://registry.npmjs.org/-/v1/search?text=keywords:monorepo&size=250&popularity=1.0&quality=0.0&maintenance=0.0&fro>", and line 70 is "- m=<N>`".
The same split remains for Q2 at lines 154 to 156 and for Q3 at lines 187 to 189,
with the closing backtick on a separate list bullet.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The rendered text splits each recorded URL into separate bullets,
so a reader copying the query gets a truncated URL that cannot be used intact.

### Issue 2960

Verdict:
`holds`.
Evidence:
`doc/audit/tech-monorepo-manager-vet-2026-09-16/screening-registry-chunk-1.md:1429-1448` is the `## unorepo` section:
line 1440 says "G1:"
and line 1441 says "exit (add-on or wrapper of other managers).",
then lines 1445 to 1446 record "- G4:"
and "(d) `uno watch` runs a script in modified packages.",
before line 1447 says "Final:"
and line 1448 says "exit at G1."
Line 19 still states "- Gates stop at the first failure."
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The extra G4 line breaks the evidence-recording convention but leaves the verdict unchanged and misleads nobody about the candidate.

### Issue 2961

Verdict:
`holds`.
Evidence:
`doc/audit/tech-monorepo-manager-vet-2026-09-16/discovery-github.md:513-514` still reads "Distinct screening survivors:"
and "400" with no caveat near the total.
In the candidates list,
`:1455-1470` lists "- aaryanrwt/Rivox" with stars 3,
pushed_at 2026-08-10,
q2 p5,
and line 1469 to 1470 reads "- screening note:"
and "dup of Grevix/Rivox?",
the same values recorded for Grevix/Rivox at lines 1440 to 1448.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The uncaveated headline total counts a pair the record itself flags as a suspected duplicate,
so a reader relying on 400 can get a distinct-survivor count one too high.

### Issue 2962

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/README.md:620-621` still reads "Install `rustup` with the MSVC host,"
and "the nightly pinned in the repository `mise.lock`,",
and line 645 reads "`rustup toolchain install nightly-YYYY-MM-DD-x86_64-pc-windows-gnu` with the date from `mise.lock`,".
The repository root has no `mise.lock`;
`git ls-tree --name-only origin/main` lists `browserslist-data.lock.json`,
`chromapm.lock.json`,
and `pnpm-lock.yaml`,
and the nightly pin stands at `chromapm.lock.json:421` as `"version": "nightly-2026-12-15"`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both Windows build instructions send the user to a repository file that does not exist,
so the pinned date cannot be read as written.

### Issue 2964

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/HANDOVER.md:116` says "All cargo work runs inside a Fedora podman container.",
lines 129 to 130 say "`Containerfile` builds image `localhost/monochromatic/music-player` (fedora:"
and "41 + rustup stable toolchain + gcc,",
line 138 says "The Rust toolchain is rustup's current stable (rustc 1.96 at last rebuild),",
and line 164 lists "`run` (Wayland/PipeWire/D-Bus/DRI passthrough),".
Today `package/music-player/desktop-app/Containerfile:8-9` reads `ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest` and `FROM ${CACHYOS_IMAGE}`,
`package/music-player/desktop-app/mise.toml:470` describes a host run with "no socket passthrough",
and line 167 says the toolchain is the nightly `chromapm.lock.json` records.
No superseded note covers these three facts.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A continuing reader gets a wrong model of the container base,
the toolchain,
and the run path,
following Fedora,
stable rustc,
and passthrough instructions the current tree does not use.

### Issue 2965

Verdict:
`no longer holds`.
Evidence:
Commit `2e16b7d5e4` rewrote the passage,
replacing the experimental `FlexboxLayout` attribution with a different experimental feature.
`package/music-player/desktop-app/HANDOVER.macos-perceptual-check.md:28-32` now reads "Note the build needs `SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types` because `ui/theme.slint`" and "reads `SlintInternal.accent-color`;",
with no mention of `FlexboxLayout` or `ui/app.slint`;
`git grep FlexboxLayout` finds only `package/music-player/desktop-app/ui/folders.slint:240`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The old attribution would send a reader auditing the markup to `ui/app.slint`,
which holds no `FlexboxLayout`,
instead of the file that contains it.

### Issue 2966

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/HANDOVER.windows-toolchain-and-check.md:114` still reads "1.
Run `target\debug\music-player.exe fixtures\tone.opus`."
The tree has no `fixtures` directory;
the only committed fixture is `package/music-player/desktop-app/fixture/tone.opus`,
in the singular `fixture` directory.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The first runbook command names a fixture path that is not there,
so the perceptual check fails or stalls at its first step as written.

### Issue 2967

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/DECISION.turso-facade-vs-core.md:17-20` still reads "Keep `turso = { version = \"0.6\", default-features = false }`",
"(`Cargo.toml`,",
"the cache dep) and the tokio-backed cache-service actor",
"(`src/peakcache_service.rs`)."
Today `package/music-player/desktop-app/Cargo.toml` has no `turso =` dependency entry;
its line 142 reads `truepeak-core = { path = "../truepeak-core", features = ["service", "fingerprint"], version = "=0.2.0" }`,
and `package/music-player/desktop-app/src/peakcache_service.rs:5` reads "`truepeak_core::DecisionCache` (a Turso-backed `decisions.db`)."
with the cache imported from `truepeak_core` at lines 103 to 107.
The record carries no superseded note.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record tells a future session to keep and evaluate a `turso` dependency that is no longer in the manifest,
so following its premise finds no such dependency.

### Issue 2968

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/bin/third-party-notices.mjs:109` still reads "// cargo-about comes from the repository's mise tools (mise.lock records the version)."
The repository has no `mise.lock`;
its root lock files are `browserslist-data.lock.json`,
`chromapm.lock.json`,
and `pnpm-lock.yaml`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trying to find or bump the `cargo-about` pin is pointed at a file that is not there.

### Issue 2971

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/main.rs:1114-1116` still reads "// What:
`let root = match path.parent() { Some(parent) => parent.to_path_buf(), None =>" and "//           PathBuf::from(\".\") };` is the folder that holds the path,
or `.` for a path with no" and "//           parent.",
with the same `match path.parent()` at lines 1123 to 1126.
For a bare filename `parent()` returns `Some("")`,
so the `None` fallback described there does not run.
The linked comments still stand in their split files:
`package/music-player/desktop-app/src/controller/command_dispatch.rs:74-76` says "Remember `root` as the Source Root" and `package/music-player/desktop-app/src/controller_audio_source_installation.rs:163-164` says "Remember the directory the queue is scanned from."
without mentioning the empty-parent case.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment chain tells a reader that a bare filename falls back to the current directory,
but the branch that does so never runs for that input.

### Issue 2973

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-19/lean-differential.md:91-94` still reads "The two findings this campaign reports are not in this lane's scope:",
"they are in `find_anchored` and `is_match`,",
"which diverge from the (correct) `find_all` that the Lean lane checks.",
and "The Lean result and the denotational result agree that `find_all` itself is sound."
`doc/audit/resharp-fuzz-2026-06-19/README.md:30-37` records the third finding,
"a `find_all` FALSE NEGATIVE on intersection-with-end-anchor patterns.",
and its update note says the third finding supersedes the "find_all sound" claim.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The differential document still states a soundness conclusion that the campaign's own updated record says a live false negative supersedes,
so a reader gets the wrong verdict about `find_all`.

### Issue 2983

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/src/server/api/ai-autofill.ts:11-13` still reads "Exceeds 100 lines:
borderline at ~105 lines,
but `parseAutofillResponse`,",
"`listAllLocations`,
and `handleAutofill` share the same types and validation",
and "constants;
splitting would add a module for fewer than 40 lines of code."
The file has 302 lines on `origin/main`,
so the stated size is still about three times the 100-line limit and far above the claimed ~105.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stale size rationale is an internal max-lines justification that changes no code or user-facing instruction and misleads nobody about behavior.

### Issue 2985

Verdict:
`holds`.
Evidence:
`package/done/variant-postcss/src/client/lib/task-card.ts:4` still reads "Unlike other web components that live in `components/`,
task-card is in `lib/`".
The tree has `package/done/variant-postcss/src/client/component` in the singular,
and no `components/` directory exists there.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header names a directory that is not there,
misdirecting a reader looking for the other web components to a nonexistent path.

### Issue 2987

Verdict:
`holds`.
Evidence:
The package still carries inline `typescript/no-unsafe-type-assertion` suppressions with one-line justifications and no `.md` record of the accepted pattern:
`package/done/variant-postcss/src/lib/db/task-queries.ts:64` reads "// oxlint-disable-next-line typescript/no-unsafe-type-assertion -- database prepare().get() returns the row shape",
and `package/done/variant-postcss/src/server/api/ai-autofill.ts:125` reads "/* oxlint-disable typescript/no-unsafe-type-assertion -- JSON.parse returns unknown;
shape validated below */".
A `git grep` of `oxlint-disable` directives for that rule finds 35 directives across 17 files,
and the package's only Markdown files are `FRAMEWORK_EVALUATION.md`,
`PLAN.md`,
`README.md`,
`SPEC.md`,
and `TODO.figma-audit.md`,
none of which records the accepted assertion pattern.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The suppressions are justified inline and the code works as before;
what is missing is the `.md` record rule `LN3` requires,
with no user-facing result lost.
