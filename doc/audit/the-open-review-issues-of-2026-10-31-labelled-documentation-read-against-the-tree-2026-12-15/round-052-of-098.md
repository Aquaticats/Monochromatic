# Round 052 of 098 documentation issue review

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

This file holds the round 052 of 098 review of the open `documentation` issues of 2026-10-31,
read against the tree of `origin/main` at commit `6c9b1fce7c076dc3242448570fa7c99562275f92`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 4106

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/codex-in-app-browser-unavailable.md:154-157` still reads
"The exemption in Codex harness scope places Codex-specific harness bugs and integration work out of scope"
and "No upstream tracker search or source clone was performed".
`.out-of-scope/codex-harness.md:6-12` reads "This describes a maintenance commitment" and
"It does not prohibit Codex use,
configuration,
investigation,
fixes,
integration work,
or issue tracking",
and line 35 says investigations remain available when requested or authorized by the active task.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record tells a reader the linked policy puts Codex harness bugs out of scope,
so following it ends an investigation the policy explicitly leaves available.

### Issue 4107

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/codex-shell-worker-limits.md:366-368` still says the identified verification child
was stopped with its formatter output retained,
and names the log at `${HOME}/temp/agent/pi-contribution-fixture-format-20261014.log`,
with the profile beside it.
Neither that log nor `pi-fixture-format-20261014.cpuprofile` exists under `${HOME}/temp/agent` today;
commit `80b628a0ef` marked another scratch location absent on 2026-12-13 but left this one unmarked.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record sends a reader to a log path that is not there,
so the retained formatter output it claims cannot be opened.

### Issue 4108

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/commit-closes-agent-task-id.md:69-71` still says "`AGENTS.md` rule `TID` states the invariant"
that a `#N` in a commit message is a repository issue and an agent task-list ID never goes into one.
`git grep -n '\bTID\b' origin/main -- AGENTS.md` finds no occurrence of `TID`,
and `AGENTS.md:2107-2111` carries only rule `SK1` with "`Closes #N` in the commit body auto-closes on auto-push."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record attributes an invariant to an `AGENTS.md` rule code that the file does not contain,
so a reader checking the rule finds no such rule.

### Issue 4109

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/compose-material3-vertical-segmented-buttons.md:1` titles the record
"Compose Material 3 1.5.0-alpha27",
and lines 19-20 say the project pins `1.5.0-alpha27` in `package/music-player/android-app/app/build.gradle.kts:82`.
That file now takes Material 3 from `compose-bom:2026.12.00` without a version pin at line 241,
and the comment at lines 238-240 says the pre-release pin and its reason are gone.
The commands at document lines 80-83 name the `9.5.1` transform directory
`5482783770c2ea5cd3ac7fbc2b7c0ebd/transformed/material3-api.jar`,
and no `9.5.1` cache exists today.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The root cause is measured on a Material 3 version the project no longer pins and the verification
commands name an absent cache path,
so a reader reproducing it gets a wrong result.

### Issue 4110

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/container-nproc-ignores-cpu-quota.md:81` and line 108 name `bin/container-bounds.ts`,
while the repository root has no `bin` directory and the script is
`package/ide/app/bin/container-bounds.ts` with `export const hostShare = 0.9;` at line 31.
Document lines 87-88 still call the default "75 percent of 32 CPUs,
so `--cpus=24`";
at `hostShare = 0.9` a 32-CPU host floors to 28.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record names a script path that is not in the tree and a CPU share the script no longer uses,
so a reader reproducing the run gets a different bound than the record reports.

### Issue 4112

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/css-tooling.md:363` heads the section "Current state",
and lines 371-372 still describe the pipeline as "pure JS,
PostCSS only" with a custom PostCSS plugin.
Line 249 records that PostCSS was replaced by the in-house css-edit CST,
and `package/css/cli/package.json` lists no postcss dependency.
Document lines 146 and 151 still run harness commands under `package/build/css/`,
absent from the tree,
and lines 416 and 420 still say `oxc-resolver` enforces `exports`,
while `git grep -n oxc-resolver origin/main -- pnpm-lock.yaml` finds no occurrence.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Current state section describes a PostCSS pipeline that was replaced and cites
`package/build/css` paths absent from the tree,
so a reader following it gets a wrong result.

### Issue 4113

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-ci-versus-github-runner-platforms.md:70` carries "## Upstream filing decision",
and lines 84,
124 and 204 add three further H2 incidents without their own Symptom,
Root cause or Verification.
Document lines 218 and 228 cite `package/mvm/cli/src/file-transfer.ts:282` and `:409`;
the file has `await copyFile(` at line 293 and `await readFile(sharedHostPath,)` at line 418.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The extra incident sections only break the skill's structure rule,
while the drifted `file-transfer.ts` citations make a reader search for both calls,
so `time` costs more here.

### Issue 4114

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/dependencies.md:39` says the policy "declares 24 transitive utilities",
line 62 says "The decision criterion is the same across all 24",
and line 73 opens "The 24 split into four groups".
`.pnpmfile.policies.json` has 26 entries with `"action": "throw"`,
including `exa-js` at line 28,
and the four groups in the document sum to 24.
`git grep -n exa-js origin/main -- doc/troubleshooting/dependencies.md` finds no mention of `exa-js`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The live policy table carries 26 throwing entries including `exa-js` with no rationale in the record,
so the stated count and the claim of one criterion across all 24 are wrong.

### Issue 4115

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/dependencies.md:44-46` says `convert-source-map` entered the graph
"pulled transitively by StrykerJS via `@babel/core`",
and lines 1411-1435 build that chain
through `@monochromatic-dev/dev-script-mutation-test` with `pnpm-lock.yaml:6129` as the sole edge.
`pnpm-lock.yaml` has no occurrence of `convert-source-map`,
`@babel/core` or `stryker`,
line 6129 is a `specifier: workspace:*` entry,
and no `dev-script-mutation-test` package exists.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The dependency chain and lockfile pointer describe packages absent from the current graph,
so a reader checking the claim lands on an unrelated workspace specifier.

### Issue 4116

Verdict:
`holds`.
Evidence:
In `doc/troubleshooting/dependencies.md`,
lines 463 and 557 name `BUG-REPORT.vlt-build-metadata.md`,
which no tracked or working-tree file matches.
Line 553 still reads "No upstream issue filed yet as of 2026-04-04",
while line 554 records the constraint-5 prototype re-verification on 2026-05-17.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record points to a draft file that is not in the tree and dates the filing status older than
its own re-verification,
so a reader cannot tell the filing state from it.

### Issue 4117

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-desktop-e2e-display-geometry.md:134-171` still carries the second incident
"Completed session logs disappear before collection" with no own Symptom,
Root cause or Verification.
Line 22 cites `package/monorepo-task/core-exec/mise.toml:649` for the `'--size', '1920x1080'` fragment;
that file has 209 lines at `origin/main`,
and the fragment occurs nowhere under `package/monorepo-task`.
Lines 142-143 cite `session.ts:205` and `run.ts:324`,
while log naming sits at `package/music-player/desktop-e2e/src/session.ts:259`,
and base removal sits at `package/music-player/desktop-e2e/src/run.ts:485`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The root-cause citation names line 649 of a 209-line file,
and quoted code that appears nowhere under `package/monorepo-task`,
so a reader cannot verify the cause;
the second incident adds a structure break.

### Issue 4118

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-native-snapshot-registry-authentication.md` has four H2 sections,
at lines 3,
27,
53 and 81,
with no Root cause,
Verification,
Verified workarounds,
What does not work
or Upstream filing decision section,
and its title at line 1 names no CLI version.
`doc/troubleshooting/depot-sandbox-command-path.md` has H2 headings at lines 3,
16,
42 and 72 with no What does not work section.
`doc/troubleshooting/depot-job-level-continue-on-error.md:22` keeps "## Source contract and unknown backend cause",
and `doc/troubleshooting/depot-sandbox-client-exit.md:96` keeps "## What does not establish a fix".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The records keep their statements;
only required section headings and title wording depart from the skill's shape,
so nobody following them is misled.

### Issue 4119

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-toml-mutation-completion.md` has 430 lines and sixteen H2 sections starting at
line 3 "## Observed timeout and diagnosed boundary",
none of them Symptom,
Root cause,
Verification,
Verified workarounds,
What does not work or Upstream filing decision;
its title at line 1 names no CLI version.
`doc/troubleshooting/depot-historical-checkout-bootstrap.md` has no Root cause and no What does not work heading.
`doc/troubleshooting/depot-vm-runtime-paths.md` now also carries `## Upstream filing decision` at line 635
beside the H4 at line 494,
so the H2 clause no longer holds for that file alone.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The records' statements are accurate and only required heading structure and title wording depart from
the skill's shape,
so nobody following them is misled.

### Issue 4120

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-desktop-e2e-display-geometry.md:134` carries the incident heading,
and line 170 still reads "actual provider-produced archives are pending from `w21t2hzv67` and `d83q9lrgfx`".
`doc/troubleshooting/depot-historical-checkout-bootstrap.md:344-379` documents the same trial commit
`b6b44d679853c29e39a3c801b64ca66a32d30a97` and reports 16 native logs and 17 desktop logs retained,
with every file matching manifest byte count and SHA256 and issues `#1133` and `#1120` closed.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The geometry record reports provider archives as pending while the historical record reports them retained
and closed,
so a reader of the geometry record gets a false status.

### Issue 4121

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/detekt-default-config.md:78` cites "runner arguments at lines 76 to 80",
and line 83 comments the excerpt `package/linter/kotlin/build.gradle.kts:76-80`.
That file has 246 lines;
the quoted argument list sits at lines 237-243 with `--input` at line 237
and `--build-upon-default-config` at line 239,
and the flag also stands at `package/linter/kotlin/mise.toml:129`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited lines no longer hold the quoted argument list,
so a reader must search the Gradle file for the flag even though the flag is present.

### Issue 4122

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/dsh-advisor-configured-reviewer-not-tried.md:112-113` says the request sets
`maxTokens: options.config.maxAdvisorOutputTokens` and cites `advisor-client.ts:341`.
At `origin/main`,
`package/agent-harness-shared/advisor/src/advisor-client.ts:341` lies inside `userMessageFor`,
while `const requestMaxTokens = advertisedOutputTokens <= 0` sits at line 285.
Document line 152 records the request clamp as the resolution on 2026-10-29.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The cited line now holds a different function,
so a reader must search the file for the clamp block
that the same record names as the 2026-10-29 resolution.

### Issue 4123

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-github-runner-communication.md:34` cites `src/Runner.Listener/JobDispatcher.cs:758`,
while the fence comment at line 38 names the same file at line 760 for the same two statements.
The two pointers still disagree for one excerpt;
the actions/runner revision is not in this repository,
so its exact lines could not be re-read here.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The prose pointer and the fence comment disagree for one excerpt,
so a reader must check the pinned source to find the anchor.

### Issue 4124

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-logger-final-completion-gaps.md:37-38` freezes harness
`3d976fe06d22ae01c54aa206cf021a78374a3b06` for `package/logger/core.fuzz/mise.toml:614`,
and lines 48,
75 and 83 cite `:667` and `:660` there and `package/monorepo-task/core-exec/mise.toml:1187`.
Commit `3d976fe` holds 13,768 tree entries and neither a `core.fuzz` nor a `core-exec` path;
the live files are 82 and 209 lines.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Three cited paths are absent from the named frozen revision and the cited lines exceed the live files,
so a reader cannot check the authentication or clean-tree evidence.

### Issue 4125

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-toml-final-provenance-without-diagnostic.md:5-6` names frozen harness
`9cc7f28fb8db201d9774ff7cf5404ebec3ffc260`,
and lines 42 and 52 cite
`package/monorepo-task/core-exec/mise.toml:916` and `:941` with comments "frozen TOML harness".
Commit `9cc7f28` holds 13,761 tree entries and no `package/monorepo-task/core-exec/mise.toml`,
and the live file has 209 lines.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The named frozen revision has no such path and the cited lines exceed the live 209-line file,
so a reader cannot check either excerpt.

### Issue 4126

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/depot-sandbox-runtime-registry-boundary.md:45` cites `src/sandbox.ts:156` for `Sandbox.create`,
while the block comment at line 49 names `depot/sandbox-sdk/src/sandbox.ts:160`.
Lines 144 and 147 both cite `:193` for the `listSandboxes` filter;
The pinned SDK commit `0e740b788d2613128b2ba6ed9b4129333244ee56` is not in this repository,
so its lines could not be re-read here.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The create citation contradicts its own excerpt comment and the list citation lands one line early,
so a reader must check the pinned source for the correct lines.
