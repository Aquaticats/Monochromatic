# Open issues outside the 2026-10-31 review, part 07 of 12, read against the tree

This file records one reading of 95 open issues on 2026-12-15:
issues 954 to 1107 in the part 07 list of the owner's backlog cut,
each read with `gh issue view` and against `origin/main` at `e901d647c1`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.
The run built nothing,
tested nothing,
changed no file in the repository,
and posted nothing to GitHub.

## Counts

- `holds`: 73.
- `no longer holds`: 19.
- `cannot tell`: 3.

Overtaken by the split of the Git wrapper's crate: 0.
Overtaken by the checkout move to ZFS on 2026-12-13: 0.
Overtaken by `chromapm` replacing `mpm-shadow`:
2,
issues 1011 and 1012.

## Entries

### 954

Still holds:
`package-paused/webapp-edu/paper2vn/tsdown.client.config.ts` still holds `/^pdfjs-dist/u` under a `no-regex` disable.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
none.

### 955

Still holds:
`package-paused/webapp-edu/paper2vn/src/client/parse/pdf.ts` still holds `/\n{3,}/gu` in the join chain.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
#956,
the other regex on the same line and chain.

### 956

Still holds:
`package-paused/webapp-edu/paper2vn/src/client/parse/pdf.ts` still holds `/[ \t]+/gu` in the join chain.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
#955,
the other regex on the same line and chain.

### 957

Still holds:
`package-paused/webapp-edu/paper2vn/src/client/dialogue/generator.ts` still holds `/```\s*$/u` in `stripJsonFence`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
#958,
the companion fence prefix regex.

### 958

Still holds:
`package-paused/webapp-edu/paper2vn/src/client/dialogue/generator.ts` still holds `/^```(?:json)?\s*/u` in `stripJsonFence`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
#957,
the companion fence suffix regex.

### 959

Still holds:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackTemplate.kt` still holds the hexadecimal `Regex`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the lint suppression remains.
Overtaken:
none of the three.
Duplicate:
related to #960,
#961 and #962,
the other patterns in the same block.

### 960

Still holds:
`TrackTemplate.kt` still holds the octal `Regex`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the lint suppression remains.
Overtaken:
none of the three.
Duplicate:
related to #959,
#961 and #962,
the other patterns in the same block.

### 961

Still holds:
`TrackTemplate.kt` still holds the binary `Regex`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the lint suppression remains.
Overtaken:
none of the three.
Duplicate:
related to #959,
#960 and #962,
the other patterns in the same block.

### 962

Still holds:
`TrackTemplate.kt` still holds the decimal `Regex`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the lint suppression remains.
Overtaken:
none of the three.
Duplicate:
related to #959,
#960 and #961,
the other patterns in the same block.

### 963

Still holds:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchMatcher.kt` still holds `Regex("\\s+")`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the lint suppression remains.
Overtaken:
none of the three.
Duplicate:
none.

### 974

Still holds:
`package/music-player/design/questions/template-editor.template.html` still holds `/^preview-(title|supporting)-/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #975 to #982 in the same `roleWords` block.

### 975

Still holds:
`template-editor.template.html` still holds `/^preview-note$/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 and #976 to #982 in the same `roleWords` block.

### 976

Still holds:
`template-editor.template.html` still holds `/^(field-label|template)$/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974,
#975 and #977 to #982 in the same `roleWords` block.

### 977

Still holds:
`template-editor.template.html` still holds `/^(error|help)-/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 to #976 and #978 to #982 in the same `roleWords` block.

### 978

Still holds:
`template-editor.template.html` still holds `/^section-/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 to #977 and #979 to #982 in the same `roleWords` block.

### 979

Still holds:
`template-editor.template.html` still holds `/^field-(name|value|insert)-/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 to #978 and #980 to #982 in the same `roleWords` block.

### 980

Still holds:
`template-editor.template.html` still holds `/^reset$/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 to #979 and #981 to #982 in the same `roleWords` block.

### 981

Still holds:
`template-editor.template.html` still holds `/^entry-/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 to #980 and #982 in the same `roleWords` block.

### 982

Still holds:
`template-editor.template.html` still holds `/^page-title$/`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the design fixture keeps its regexes.
Overtaken:
none of the three.
Duplicate:
related to #974 to #981 in the same `roleWords` block.

### 983

Still holds:
`doc/secret-management-caveman.html` still holds `/>/g` in `escapeHtml`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the documented example keeps its regexes.
Overtaken:
none of the three.
Duplicate:
#984 and #985,
the other replacements on the same line.

### 984

Still holds:
`doc/secret-management-caveman.html` still holds `/</g` in `escapeHtml`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the documented example keeps its regexes.
Overtaken:
none of the three.
Duplicate:
#983 and #985,
the other replacements on the same line.

### 985

Still holds:
`doc/secret-management-caveman.html` still holds `/&/g` in `escapeHtml`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the documented example keeps its regexes.
Overtaken:
none of the three.
Duplicate:
#983 and #984,
the other replacements on the same line.

### 986

Still holds:
`package-paused/dev-script/inference-canary-viewer/docker-compose.yml` still holds `/^\/$/` in its inline `Bun.serve` call.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
none.

### 987

Still holds:
the old `package/module/test-expect` path moved to `package/test-harness/core-expect/src/expect-matchers-core.ts`,
where `toMatch` still compiles a string with `new RegExp(expected)` under a suppression.
Met by the regex-necessity audit and the triage note,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the owner's choice between string and regex semantics stays open.
Overtaken:
none of the three.
Duplicate:
none.

### 988

Still holds:
`package-paused/module/es/src/types/t object/t regexp/f/t string/r s/p n/index.ts` still holds `/[$()*+.?[\\\]^{|}]/g`.
Met by the regex-necessity audit,
a static observation and not a runtime failure.
Loss:
nothing a user meets;
the paused package stays outside lint.
Overtaken:
none of the three.
Duplicate:
none.

### 989

Still holds:
no rule on absence,
broken-mechanism or stale-model claims was added to `AGENTS.md`,
and the owner's choice between tightening existing rules and adding one is still open.
Met by a real session:
the issue records nine wrong confident claims caught by the user or a later probe.
Loss:
wrong recommendations reach the user,
and time goes to correcting them.
Overtaken:
none of the three.
Duplicate:
none.

### 994

No longer holds:
`doc/troubleshooting/starship-noninteractive-command-noise.md` records the verified guard that initialises Starship only in interactive shells and marks the stderr mute as superseded.
Met by a real run:
the issue records the noise from login shells,
and the document records the probes of the replacement.
Loss:
none now that the guard is documented and verified.
Overtaken:
none of the three.
Duplicate:
none.

### 1002

Still holds:
`package/music-player/android-app/app/src/androidTest/kotlin/dev/monochromatic/musicplayer/SessionStoreTest.kt` still uses `InstrumentationRegistry.getInstrumentation().context`,
and `SessionStore.prefs` reads `context.applicationContext`.
Met by a real run:
the unfiltered Android suite and the complete replay recorded both `SessionStoreTest` failures.
Loss:
Android instrumentation coverage stays red or skipped,
and time goes to reruns.
Overtaken:
none of the three.
Duplicate:
none.

### 1003

Still holds:
the Android suite still uses `assumeTrue` when indexed audio is absent,
and the package tasks do not prepare and verify disposable fixtures and permissions automatically.
Met by a real run:
the first trial instrumentation run reported five assumption skips.
Loss:
decoder and playback coverage can silently drop out while a run looks green.
Overtaken:
none of the three.
Duplicate:
related to #1002 in the same instrumentation trial,
distinct failure.

### 1005

No longer holds:
commit `5885e077ab` and `package/music-player/desktop-e2e/src/folder-choice.ts` select the folder by name through the folder list,
with no pixel coordinate.
Met by a real run:
run `38830049770` timed out in the wide session at the fixed-coordinate fixture selection.
Loss:
none now that selection follows the folder list.
Overtaken:
none of the three.
Duplicate:
none;
#1006 is the separate session-loop failure.

### 1006

No longer holds:
commit `86086b337f` and `runChosenSessions` in `package/music-player/desktop-e2e/src/run.ts` record a stopped session as a failure and continue with the next,
while safety stops still end the run.
Met by a real run:
run `38830049770` let the wide-session abort hide later session outcomes.
Loss:
none now that later sessions report their coverage.
Overtaken:
none of the three.
Duplicate:
none;
#1005 is the separate fixture-selection failure.

### 1007

Still holds at its remaining causal boundary:
`doc/troubleshooting/depot-desktop-e2e-display-geometry.md` establishes the display-geometry mismatch and the direct headless workaround,
but records no root cause for the nested parent route,
and the issue comment leaves that boundary open.
Met by a real run:
runs `38826827023` and the later controls recorded the nine failing assertions and their conversion to passes under direct headless.
Loss:
the default headless route avoids the failure,
but the nested parent route stays unexplained and time goes to diagnosing it.
Overtaken:
none of the three.
Duplicate:
related to #1005 and #1006,
distinct boundaries.

### 1010

No longer holds:
commit `8dfe14ffdc` and `package/music-player/desktop-app/src/folder_chooser.rs` distinguish cancel,
missing chooser and failure,
run `zenity` directly to keep its stderr,
and `logging.rs` installs the log bridge.
Met by a real run:
run `38832349057` retained the log that proved the shortcut and backend probes but not the failure.
Loss:
none now that chooser failures reach the user and the log.
Overtaken:
none of the three.
Duplicate:
none.

### 1011

No longer holds:
commit `a5cdc3158d` removed the `[tools]` block,
and `doc/troubleshooting/previous-tool-manager-toolchain-migration.md` records both warnings as coming from retired tool declarations;
`cmake` is now a `github:Kitware/CMake@latest` archive row in `chromapm.plan.jsonc`.
Met by a real run:
run `38832349057` emitted the `vfox` cmake metadata warning.
Loss:
none now that no Mise tool declaration or vfox plugin takes part.
Overtaken:
yes,
by `chromapm` replacing `mpm-shadow`.
Duplicate:
none;
#1012 is the other warning from the same trial.

### 1012

No longer holds:
commit `a5cdc3158d` removed the `[tools]` block,
commit `4cb480344f` deleted `mise.lock`,
and `doc/troubleshooting/previous-tool-manager-toolchain-migration.md` records the sidecar as never tracked and the tool now installed through the `chromapm` plan.
Met by a real run:
run `38832349057` and run `hgqj2nstwq` emitted the missing `pipx-slopo` sidecar warning.
Loss:
none now that no Mise lockfile or sidecar takes part.
Overtaken:
yes,
by `chromapm` replacing `mpm-shadow`.
Duplicate:
none;
#1011 is the other warning from the same trial.

### 1014

Cannot tell:
the installed `gh` is 2.107.0,
while the tree traces only the 2.102.0 selector in `doc/troubleshooting/github-release-transfer-quota.md` and its patch;
what is missing is the current upstream source or a reproduction on 2.107.0.
Met by a real run:
the cloud diagnostic observed the misleading message,
and the source-extracted reproduction proved the selector defect.
Loss:
a quota or server failure can still read as `release not found`,
costing time on the workaround.
Overtaken:
none of the three.
Duplicate:
none.

### 1018

No longer holds:
commit `4ddfdfe229` removed the rate-limit gate and its admission job from `.github/workflows/scorecard.yml`,
leaving one scheduled analysis job with no capacity accounting.
Not met by a real run:
the issue rests on a missing-analysis fixture and states no live budget overrun was observed.
Loss:
nothing a user meets;
the accounting question and CI compute are gone with the gate.
Overtaken:
none of the three.
Duplicate:
none;
#1019 to #1021 are other accounting questions on the same removed gate.

### 1019

No longer holds:
commit `4ddfdfe229` removed the rolling-window gate that computed age from workflow creation time.
Not met by a real run:
the issue is a documented accounting boundary with no measured live violation.
Loss:
nothing a user meets;
the approximation no longer exists.
Overtaken:
none of the three.
Duplicate:
none;
#1018,
#1020 and #1021 concern the same removed gate.

### 1020

No longer holds:
commit `4ddfdfe229` removed the gate that excluded cancelled analyses from rolling usage.
Not met by a real run:
the issue is a retained fixture and a policy question,
with no live budget violation.
Loss:
nothing a user meets;
the refund question no longer exists.
Overtaken:
none of the three.
Duplicate:
none;
#1018,
#1019 and #1021 concern the same removed gate.

### 1021

No longer holds:
commit `4ddfdfe229` removed the latest-check accounting and the rolling budget.
Not met by a real run:
the issue is a source-level completeness limit,
not an observed excess execution.
Loss:
nothing a user meets;
the gate and its accounting are gone.
Overtaken:
none of the three.
Duplicate:
none;
#1018 to #1020 concern the same removed gate.

### 1022

Cannot tell:
the installed `gh` is 2.107.0,
while `doc/troubleshooting/gh-completed-job-logs.md` traces the whole-run gate at 2.102.0;
what is missing is a completed job in an active workflow tested with the installed CLI.
Met by a real run:
run `38819692881` returned the whole-run-in-progress refusal for a completed job.
Loss:
time and convenience on that CLI path;
the documented `gh api` endpoint works meanwhile.
Overtaken:
none of the three.
Duplicate:
none.

### 1023

Still holds:
the push-checks catalogue in `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts` runs no native `music-player`,
`truepeak-core`,
`terminal` or `ide` tests or lints.
Not met by a run as an event:
the issue is an inspection of workflow coverage,
a plan-level gap.
Loss:
a regression in those native checks can merge uncaught.
Overtaken:
none of the three.
Duplicate:
none;
#1024 and #1025 are separate CI coverage gaps.

### 1024

Still holds:
the push-checks catalogue runs no Android JVM unit,
lint,
Detekt,
native Clippy or instrumented-APK task.
Not met by a run as an event:
the issue records an inspection of workflow coverage.
Loss:
Android host and native regressions can merge uncaught.
Overtaken:
none of the three.
Duplicate:
none;
#1023 and #1025 are separate CI coverage gaps.

### 1025

Still holds:
the push-checks catalogue runs no Playwright browser or end-to-end task,
though `playwright.browser.config.ts` and `playwright.e2e.config.ts` exist in the tree.
Not met by a run as an event:
the issue records an inspection of workflow coverage.
Loss:
browser storage,
DOM and interaction regressions can merge uncaught.
Overtaken:
none of the three.
Duplicate:
related to #1026,
which covers missing browser assertions rather than their execution.

### 1026

Still holds:
`package/done/app` still has unit tests only,
and neither Playwright configuration selects `done`.
Not met by a run as an event:
the issue is a test inventory showing missing user-flow coverage.
Loss:
task,
timer,
search and persistence flows can ship wrong without a browser test.
Overtaken:
none of the three.
Duplicate:
related to #1025;
distinct work.

### 1027

No longer holds:
commit `23344eba5e` replaced the per-push workflows with `push-checks`,
whose `ci-push-checks-manifests.ts` closes the `workspace:*` and Cargo `path =` graph and whose tests read manifests from commit blobs and compare against the merge base.
Not met by a run:
the issue records a selection gap from inspection and planning.
Loss:
none now that changed-package and transitive-consumer selection exists and is tested.
Overtaken:
none of the three.
Duplicate:
none.

### 1028

Still holds:
commit `23344eba5e` deleted `.github/workflows/readonly-semantic-bridge.yml`,
but the replacement `ci-push-checks-catalogue.data.ts:503` still lists `package/ownership-markers/foreign-borrowed/`,
and its test still expects that path,
while the package is `package/ownership-marker/foreign-borrowed/`.
Not met by a run:
the issue is an inspection of the workflow filter.
Loss:
a change to the active foreign-borrowed package can leave the semantic-bridge checks unselected.
Overtaken:
none of the three.
Duplicate:
none.

### 1029

No longer holds:
commit `23344eba5e` deleted the logger-fuzz and toml-edit-fuzz workflows,
commit `4a0994eb2b` deleted the music-player-windows workflow,
and the push-checks catalogue now lists `pnpm-lock.yaml`,
`pnpm-workspace.yaml`,
`mise.toml`,
`chromapm.lock.json` and other root inputs as shared inputs every check reads.
Not met by a run:
the issue is an inspection of workflow filters.
Loss:
none now that shared-input changes select the checks.
Overtaken:
none of the three.
Duplicate:
none.

### 1031

Still holds:
`package/forbidden-strings/cli/Cargo.toml` at version 0.6.2 still has no `[package.metadata.binstall]`,
and `.github/workflows/cargo-publish.yml:449` still creates the `forbidden-strings-v${VERSION}` tag.
Met by a real run:
the `cargo-binstall --dry-run` reproduction failed discovery for `forbidden-strings@0.5.0`.
Loss:
prebuilt discovery fails and the install falls back to compiling,
costing time.
Overtaken:
none of the three.
Duplicate:
none.

### 1034

No longer holds:
commit `38cb13b4d1` eliminated Mise from every workflow,
and `.github` now holds no `jdx/mise-action` use or `minimum_release_age` input.
Met by a real run:
run `38821765989` stopped in mise setup on the HTTP 403.
Loss:
none now that no workflow uses that action path.
Overtaken:
none of the three.
Duplicate:
none.

### 1041

Still holds:
`package/music-player/desktop-e2e` still passes no `--accessibility` to the nested compositor,
so the isolated chooser accessibility surface remains unexercised and the owner's decision remains open.
Met by a real run:
run `38833901553` reported that no accessibility bus was provided.
Loss:
accessibility integration stays unverified and time goes to deciding or exercising it.
Overtaken:
none of the three.
Duplicate:
none;
#1042 and #1043 are separate diagnostics from the same session.

### 1042

Still holds:
the private session bus still provides no dconf service and the folder chooser has no deliberate dconf backend;
the owner's decision about persistence remains open.
Met by a real run:
run `38833901553` retained the dconf commit warning.
Loss:
the settings persistence boundary stays untested and undecided.
Overtaken:
none of the three.
Duplicate:
none;
#1041 and #1043 are separate diagnostics from the same session.

### 1043

Still holds:
`package/music-player/desktop-app/src/folder_chooser.rs` runs `zenity` with `--no-markup --file-selection --directory` and passes no transient-parent option,
and the ownership contract is still undecided.
Met by a real run:
run `38833901553` retained the GTK message about mapping without a transient parent.
Loss:
ownership-dependent dialog behavior stays untested and undecided.
Overtaken:
none of the three.
Duplicate:
none;
#1041 and #1042 are separate diagnostics from the same session.

### 1044

Still holds:
`package/music-player/desktop-e2e/src/wide-double-shift.ts` still skips `double-shift/repeat` as not injectable,
and the scenario table still expects that one skip.
Met by a real run:
run `38833901553` recorded the skip with 117 passes.
Loss:
held-Shift repeat through the UI adapter stays outside interactive coverage.
Overtaken:
none of the three.
Duplicate:
none.

### 1045

Still holds:
`pnpm-lock.yaml` resolves `@playwright/test` and `playwright` to 1.66.0,
while `playwright.Dockerfile` pins `mcr.microsoft.com/playwright:v1.65.2-noble`.
Met by a measurement:
the issue measured the earlier 1.64.0 against 1.63.0,
and the drift remains in the present pair.
Loss:
browser and end-to-end runs risk an engine mismatch,
costing CI time.
Overtaken:
none of the three.
Duplicate:
none.

### 1052

Still holds:
`package/logger/core/src/sink/opfs.browser.test.ts` still has `verify detects OPFS availability` assert `true` unconditionally.
Met by a real run:
the Depot browser runs failed that assertion under WebKit.
Loss:
a refused or unavailable OPFS storage turns into a false logger test failure.
Overtaken:
none of the three.
Duplicate:
none.

### 1055

Still holds:
the compositor is still built on locked Smithay 0.7.0,
and no tree record identifies the wrapped EGL operations behind the generic warning.
Met by a real run:
Depot run `p5rp4p0wvp` retained the `Erroneous EGL call` warnings while rendering passed.
Loss:
nothing a user meets;
diagnostic uncertainty and time remain.
Overtaken:
none of the three.
Duplicate:
none.

### 1063

No longer holds:
commit `438bc434e4` moved the watcher tests from `std::env::temp_dir()` to the build-directory `scratch_root`,
so the `/var` against `/private/var` fixture prefix mismatch no longer arises.
Met by a real run:
the macOS action run `38843527788` failed the rename watcher test on that prefix mismatch.
Loss:
none now that the fixture and watcher share one canonical root.
Overtaken:
none of the three.
Duplicate:
none;
#1064 and #1065 are separate assertions in the same run.

### 1064

Still holds in its remaining part:
commit `438bc434e4` ended the path prefix mismatch,
but `watch_tests.rs` still expects the burst report to name the files with structural flags false,
and the macOS flag mismatch has no later pass.
Met by a real run:
macOS run `38843527788` reported both structural flags `true`.
Loss:
the macOS watcher suite fails or stays unverified,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1065;
#1081 uses the same test name on Linux but fails on an extra report instead.

### 1065

Still holds in its remaining part:
commit `438bc434e4` ended the path prefix mismatch,
but the in-place write test still expects structural flag false and no later macOS pass exists.
Met by a real run:
macOS run `38843527788` reported structural flag `true`.
Loss:
the macOS watcher suite fails or stays unverified,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1064.

### 1066

Cannot tell:
the present lock resolves `oxlint` 1.97.0 with `oxlint-tsgolint` 7.0.2009 and the config names `typescript/no-empty-object-type`,
not the panicking `no-generated-empty-object-type`;
what is missing is a current full-package Oxlint run at HEAD.
Met by a real run:
Depot run `hgqj2nstwq` panicked on the historical source and older tool versions.
Loss:
time and lost lint coverage if the panic recurs.
Overtaken:
none of the three.
Duplicate:
none.

### 1067

No longer holds:
`package/toml-edit/core.fuzz/coverage-baseline.json` presently records `src/values.ts` at 305 lines,
and commit `124b26ae1e` records the gate passing after the baseline refreeze in `7092e58387`.
Met by a real run:
Depot run `hgqj2nstwq` and the development repeat failed the old 332 to 304 comparison.
Loss:
none now that the baseline and source agree.
Overtaken:
none of the three.
Duplicate:
none.

### 1069

No longer holds:
`package/music-player/truepeak-core/src/cache_tests.rs` now wraps the assertion in a `const { assert!(SCHEMA_VERSION >= 2, ...) }` constant block,
the form Clippy suggested.
Met by a real run:
Depot run `j80v9dqfb4` reported `clippy::assertions_on_constants`.
Loss:
none now that the guard takes the accepted compile-time form.
Overtaken:
none of the three.
Duplicate:
none.

### 1071

Still holds for the historical checkout:
commit `525d2e09` still carries `.lfsconfig` naming `monochromatic-lfs.an1298.workers.dev`,
while the present `.lfsconfig` names `monochromatic-lfs.aquaticat.workers.dev`,
and archived payload availability is unverified.
Met by a real run:
Depot run `d1jgjp62lg` failed its worktree add on DNS for the old endpoint.
Loss:
checking out the historical generated-file fixture still fails or needs the smudge skip,
costing time.
Overtaken:
none of the three.
Duplicate:
none.

### 1076

Still holds:
`package/vmsync/cli/src/lifecycle.expensive.unit.test.ts:48` builds `join(PKG_ROOT, '..', 'mvm', 'src', 'cli.ts')`,
which resolves to `package/vmsync/mvm/src/cli.ts`,
while the mvm CLI is `package/mvm/cli/src/cli.ts`.
Met by a real run:
Depot runs `99tl7zjfgp` and `7gxcgml68r` failed after the build with `MODULE_NOT_FOUND`.
Loss:
the vmsync end-to-end lifecycle task fails after its build,
costing time.
Overtaken:
none of the three.
Duplicate:
none.

### 1077

No longer holds:
commit `db02fa4c92` kept the changed-config down mark off the reserved bits,
and the current test changes `ExemptMark` from 100 to 200.
Met by a real run:
Depot run `cwkngc2w7g` rejected `ExemptMark = 9999` as overlapping `0x2000`.
Loss:
none now that the fixture uses a valid changed mark.
Overtaken:
none of the three.
Duplicate:
none.

### 1078

No longer holds:
the historical native consumer file `domain-frontier.test.mjs` is absent from the present tree,
and commit `6fb4ad4ec1` removed the retired native dependencies from `package/pi-plugin/auto-mode`,
which now holds only plugin source and docs.
Met by a real run:
Depot run `04pjg1sw9j` failed the native serializer system-input derivation assertion.
Loss:
none now that the retired native path is gone.
Overtaken:
none of the three.
Duplicate:
none.

### 1079

Still holds:
`package/music-player/desktop-app/src/engine_tests.rs` still waits for the initial `Queue(1)` with no source fix,
though issue comments and `doc/troubleshooting/music-player-linux-watcher-test-failures.md` record a later full pass at the same source.
Met by a real run:
Depot run `ssvlvk57k4` failed it;
later run `xf4hhngdqg` passed all 1,460 tests.
Loss:
the Linux suite can fail on an initial queue wait,
costing a rerun and time.
Overtaken:
none of the three.
Duplicate:
none;
#1080 and #1081 are separate assertions.

### 1080

Still holds:
`engine_tests.rs` still waits for the initial `Queue(2)` with no source fix,
and the later pass at the same source leaves the cause unidentified.
Met by a real run:
Depot run `ssvlvk57k4` failed it;
later run `xf4hhngdqg` passed all 1,460 tests.
Loss:
the Linux suite can fail on an initial queue wait,
costing a rerun and time.
Overtaken:
none of the three.
Duplicate:
none;
#1079 and #1081 are separate assertions.

### 1081

Still holds:
`watch_tests.rs` still expects the burst to produce only one report,
and the later pass at the same source leaves the extra report unexplained.
Met by a real run:
Depot run `ssvlvk57k4` failed it;
later run `xf4hhngdqg` passed all 1,460 tests.
Loss:
the Linux suite can fail on an extra watcher report,
costing a rerun and time.
Overtaken:
none of the three.
Duplicate:
related to #1064 by test name only;
distinct failure.

### 1082

No longer holds:
the issue comment records the exact walk-order test passing on macOS Intel at later source `3434eaa4` in run `38847322559`,
and the present `walk_order_tests.rs` keeps the test.
Met by a real run:
the earlier source `cb95cf6d` failed it in run `38847322477`.
Loss:
none in the recorded macOS replay;
no later failure is recorded.
Overtaken:
none of the three.
Duplicate:
none.

### 1083

Still holds:
the present `watch_tests.rs` keeps the same new-folder test,
and the later scratch-root change does not address the extra `x.flac` entry that both macOS runs reported.
Met by a real run:
macOS runs on both `cb95cf6d` and `3434eaa4` failed with `album`,
`x.flac` and `b.flac` named.
Loss:
the macOS watcher suite fails or stays unverified,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1064 and #1065 in the macOS watcher suite.

### 1084

Still holds:
`ui_focus_ring_pages_tests.rs` still opens Settings with a `Ctrl` chord and expects route 2,
while `ui_keys::platform()` returns `Mac` on macOS and `held_modifiers` notes that its swap is unverified.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time and hiding later tests.
Overtaken:
none of the three.
Duplicate:
#1085 to #1087,
#1105 to #1107 and related macOS key-chord issues share this assertion.

### 1085

Still holds:
the test still opens Settings with `Ctrl` and expects route 2 on macOS under the same unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084,
#1086,
#1087 and #1105 to #1107 share this assertion.

### 1086

Still holds:
the test still opens Settings with `Ctrl` and expects route 2 on macOS under the same unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084,
#1085,
#1087 and #1105 to #1107 share this assertion.

### 1087

Still holds:
the test still opens Settings with `Ctrl` and expects route 2 on macOS under the same unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084 to #1086 and #1105 to #1107 share this assertion.

### 1089

Still holds:
the test still searches for the accessible description `Ctrl+Shift+E`,
while `keymap_bindings_chord_text.rs` writes macOS chords with Command and Shift glyphs.
Met by a real run:
both macOS runs reported that the row was not described by its shortcut.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1102 and #1103,
the same macOS chord-text mismatch.

### 1090

Still holds:
the test still opens Settings with `Ctrl` and expects route 2 on macOS under the same unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084 to #1087 share this assertion.

### 1091

Still holds:
the test still uses a `Ctrl` chord between the Shift taps,
and the macOS map reads Command as its primary modifier.
Met by a real run:
both macOS runs found the key between the taps unused.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1092

Still holds:
the test still holds `Ctrl` and expects the badge `Left`,
while the macOS map reads Command as primary.
Met by a real run:
both macOS runs left the badge empty.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1093

Still holds:
the test still opens Settings with `Ctrl`,
and the macOS mismatch leaves the template line unreachable.
Met by a real run:
both macOS runs failed with the template line missing.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1094

Still holds:
the test still opens Settings and presses `Ctrl+F` on macOS under the same key-convention mismatch.
Met by a real run:
both macOS runs ended on route 1 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1095

Still holds:
the test still presses `Ctrl+F`,
`Ctrl+Alt+S` and `Ctrl+O` on macOS under the same key-convention mismatch.
Met by a real run:
both macOS runs ended on route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1096

Still holds:
the test still presses `Ctrl+Left` and `Ctrl+Right` on macOS under the same key-convention mismatch.
Met by a real run:
both macOS runs recorded no previous or next command.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1097

Still holds:
the test still presses `Ctrl+M` on macOS under the same key-convention mismatch.
Met by a real run:
both macOS runs left the mode unchanged.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1098

Still holds:
the test still opens Settings with `Ctrl` and sends `Ctrl+Shift+Backspace` on macOS under the same mismatch.
Met by a real run:
both macOS runs found the editor could not reset.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1099

Still holds:
the test still sends `Ctrl+G` and `Ctrl+Shift+G` on macOS,
and the macOS map expects Command for the primary modifier.
Met by a real run:
both macOS runs stayed on folder `Beck` instead of `Abba`.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1100

Still holds:
the test still opens Settings with `Ctrl` before the double Shift on macOS under the same mismatch.
Met by a real run:
both macOS runs ended on route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084 to #1087 share this assertion.

### 1101

Still holds:
the test still opens Settings with `Ctrl` and leaves with `Ctrl+Enter` on macOS under the same mismatch.
Met by a real run:
both macOS runs ended on route 0 instead of 3.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1102

Still holds:
the test still expects `Ctrl+Shift+E` and `Ctrl+Shift+C`,
while the macOS writer produces the Command and Shift glyphs `⌘⇧E` and `⌘⇧C`.
Met by a real run:
both macOS runs reported the glyph strings instead.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1103 and #1089,
the same macOS chord-text mismatch.

### 1103

Still holds:
the test still expects tooltips such as `Ctrl+F`,
while the macOS writer produces `⌘F`.
Met by a real run:
both macOS runs reported `⌘F` as the tooltip.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1102 and #1089,
the same macOS chord-text mismatch.

### 1104

Still holds:
the test still opens Settings with `Ctrl` and sends editor chords on macOS under the same key-convention mismatch.
Met by a real run:
both macOS runs found the editor could not reset.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
related to #1084,
the same macOS key convention.

### 1105

Still holds:
`settings_window` still opens Settings with `Ctrl+Alt+S` and expects route 2 on macOS under the unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084 to #1087,
#1106 and #1107 share this assertion.

### 1106

Still holds:
`settings_window` still opens Settings with `Ctrl+Alt+S` and expects route 2 on macOS under the unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084 to #1087,
#1105 and #1107 share this assertion.

### 1107

Still holds:
`settings_window` still opens Settings with `Ctrl+Alt+S` and expects route 2 on macOS under the unverified modifier swap.
Met by a real run:
both macOS runs failed with route 0 instead of 2.
Loss:
the macOS native suite fails,
costing time.
Overtaken:
none of the three.
Duplicate:
#1084 to #1087,
#1105 and #1106 share this assertion.
