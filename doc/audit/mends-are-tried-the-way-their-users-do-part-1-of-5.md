# Mends tried the way their users do, part 1 of 5

Unapproved and non-final:
a Pi writer session ran every check below on 2026-12-17,
changed no code,
closed no issue,
posted no comment,
built no release and dispatched no workflow.
The owner has not reviewed this report.

## Checks by issue

### Issue 137

The plugin package has no tracked files on `main`;
`git ls-files package/rolldown-plugin` prints nothing.
The published release of `@monochromatic-dev/config-rolldown` is 0.0.1 on pnpr (published 2026-11-05T05:11:43Z).
Its extracted source has no `experimental` or `importAttributes`:
`rg -n 'experimental|importAttributes'` on the 0.0.1 tarball prints nothing,
while `package/config/rolldown/src/index.ts`,
`index.node.ts` and `index.client.ts` on `main` now set `experimental: { importAttributes: true, }`.
The issue waits for a new release of `@monochromatic-dev/config-rolldown` on pnpr,
after its version changes from 0.0.1.

### Issue 141

`task-run //package/doodle-widget/app:build` succeeded and wrote `dist/final/index.html`.
The built page contains the touch handlers (`touchstart`,
`touchmove`,
`passive`,
`-webkit-touch-callout`),
and the README says no iOS device was available to try them.
The case needs an iOS device running Safari;
this run has none.

### Issue 304

Command:
`mise run //:watch:test:unit -- package/async-time/core/src/wait.unit.test.ts package/async-time/core/src/settle-within.unit.test.ts`

Output lines:
`watch:test:unit: running 2 test file(s)`
`[info] ... [wait] [PASS] resolves after the specified delay, resolves to undefined (22ms)`

While the watcher stayed alive,
its process subtree held one coordinator command line,
not one watcher per file.
The watcher was stopped with SIGTERM and left no process in the worktree.

### Issue 1003

Command:
`mise exec -- task-run //package/music-player/android-app:test:instrumented:build`
then `node bin/instrumented-runner.ts full` with `ANDROID_HOME=$ANDROID_HOME`,
`ANDROID_SERIAL=emulator-5644`,
`ANDROID_ADB_SERVER_PORT=5660` on a private headful host-GPU AVD copy
(Android 37.2,
x86_64).
The build succeeded in 2m22s after a first attempt hit its own 15-minute timeout.

The runner pushed and indexed the three fixtures,
passed its name check and permission check,
and ran the suite.
The device ran 20 tests with 4 failures:

```text
Error in autoAdvancesOnceOnNaturalEnd(dev.monochromatic.musicplayer.RustEngineTest):
java.lang.AssertionError: track0 duration unknown. Device decoder and playback tests need the indexed synthetic audio fixtures and READ_MEDIA_AUDIO; prepare them by running `mise run //package/music-player/android-app:test:instrumented` on a connected device.

Error in playsPausesSeeksThroughRustEngine(dev.monochromatic.musicplayer.RustEngineTest):
java.lang.AssertionError: duration not positive (dur=0.0)
```

The runner then threw:

```text
Error: instrumented run reported no executed cases; selected classes: none
```

The runner calls `adb shell am instrument -w` without `-r` (its output had no `INSTRUMENTATION_STATUS` lines),
so its parser found zero cases and did not report the four failures it had run.
A manual MediaStore query of the prepared fixtures shows why the playback case failed:

```text
Row: 0 _display_name=monochromatic-test-1.flac
Row: 0 duration=0
Row: 1 duration=10000
Row: 2 duration=10032
```

`file` calls the generated FLAC `FLAC audio bitstream data, 16 bit, stereo, 48 kHz, length unknown`;
the runner encodes all formats to `pipe:1`,
so FLAC has no total-samples header and MediaStore reports duration 0.
The two `SessionStoreTest` failures are the pre-existing null-context failures already recorded in
`doc/audit/depot-complete-android-2026-10-16.evidence.json`.

The emulator was shut down with `sync`,
an eight-second wait,
`sync`,
`adb emu kill`;
its unit is inactive and its private adb server was stopped.

### Issue 1649

The local installed image `ghcr.io/aquaticats/monochromatic-playwright:e9b2b391f614f9e4`
matches the tag computed from the current `playwright.Dockerfile` (`tag e9b2b391f614f9e4`).

Command:
`podman run --rm --cpus 2 --memory 2g --pids-limit 256 --blkio-weight 10 ghcr.io/aquaticats/monochromatic-playwright:e9b2b391f614f9e4 bun --version`

Output:
`1.4.5`.
`podman history --no-trunc` shows the layer downloads `bun-v${BUN_VERSION}` and checks
`sha256sum --check --strict` with the lock-row digests,
with no installer pipe.
`rg` finds no `| sh`,
`| bash` or `install.sh` in `playwright.Dockerfile` or `package/vm-builder/cli/Containerfile`.

For the VM builder,
the pinned archive command from its `Containerfile` was run on the host:
it downloaded `mise-v2026.12.10-linux-x64.tar.gz`,
checked `05e5e54d05d5babc491f7eae3173a55d73a17101c0391d0d9102b09578db1119` and printed:

```text
mise.tar.gz: OK
2026.12.10 linux-x64 (2026-12-16)
```

The full VM image build was not run because `package/vm-builder/cli` builds it through `sudo podman`;
this run may not run `sudo`.

### Issue 1834

Command:
`TOOLS=uv RUNNER_PLATFORM=Linux-X64 RUNNER_TEMP=<scratch> GITHUB_PATH=<scratch> GITHUB_REPOSITORY=Aquaticats/Monochromatic node package/monorepo-task/core-exec/src/repo-tools-setup.ts`

Output lines:

```text
.../uv.tar.gz: OK
uv 0.13.17 (x86_64-unknown-linux-gnu)
```

The current lock row is uv 0.13.17 (the issue comment recorded 0.13.16 before the daily lock update);
the action's code takes the version and SHA-256 from `chromapm.lock.json` at run time.

### Issue 1862

`monochromatic-lint --version` prints `monochromatic-lint 0.5.2-alpha.33`.
The latest remote lint tag is `monochromatic-lint-v0.5.2-alpha.33`,
and `git merge-base --is-ancestor 958c8420b9b monochromatic-lint-v0.5.2-alpha.33` exits 1.
The issue waits for a monochromatic-lint release after 0.5.2-alpha.33 and for the daily checks to use it.

### Issue 2145

Command:
`REGEX_AUDIT_WORK=<scratch>/audit node doc/audit/regex-necessity/build-mirror.mjs`

Output lines:

```text
candidate files: 15020
mirrored: 15020
files with neutralized directives: 1276
```

The manifest and the mirror were written under the scratch audit folder
(`audit/manifest.json` and `audit/mirror/package/config/rolldown/src/index.ts` exist),
and no directory literally named `${AUDIT}` was created in the worktree.

### Issue 2148

Command:
`REGEX_AUDIT_WORK=<scratch>/audit node doc/audit/regex-necessity/pipeline.mjs` with an empty `sites3.json`.

Output lines:

```text
  "activeIssuesToFile": 0,
  "pausedIssuesToFile": 0,
```

The old spellings `activeIssuesToFIle` and `pausedIssuesToFIle` are absent.

### Issue 2151

Command:
`PATH=<stand-in gh>:$PATH FAKE_GH_RECORD_DIR=<records> REGEX_AUDIT_WORK=<scratch>/audit node doc/audit/regex-necessity/reconcile.mjs`
with two sites on one line whose titles sort opposite to their columns.

Output lines:

```text
edited 1 #11 src/example.ts:7
edited 2 #12 src/example.ts:7
DONE edited=2 created=0 skipped=0 failed=0
```

Issue #11 received the body whose title sorts first and issue #12 the other,
and a second fixture whose filed records carried `siteId` values paired correctly by `siteId` even with swapped titles.

### Issue 2928

The package is private and used from the checkout.
After `task-run //package/agent-harness-shared/model-selection:build`,
the built package was called from the
consuming `package/agent-harness-shared/advisor` package with the mixed-case model `OpenAI/GPT-5.5`.
Output lines:

```text
openai/gpt-5.5 -> OpenAI/GPT-5.5
gpt-5.5 -> OpenAI/GPT-5.5
OPENAI/GPT-5.5 -> OpenAI/GPT-5.5
```

### Issue 2938

The first release holding the mend is `@monochromatic-dev/agent-harness-shared-session-discovery` 0.0.2 on pnpr,
published 2026-12-17T02:25:52Z.
Both 0.0.1 and 0.0.2 were installed from pnpr into throwaway consumers.
Each consumer called `findCallingSession` over real mapping files with the same mtime while the `io.readDir`
seam returned both directory orders.
Outputs:

```text
0.0.1: 100,200 -> session-100
0.0.1: 200,100 -> session-200
0.0.2: 100,200 -> session-200
0.0.2: 200,100 -> session-200
```

The workspace checkout is at package version 0.0.2;
the pnpr release tarball was the copy used.

### Issue 5872

pnpr has only `@monochromatic-dev/agent-harness-shared-text-scan` 0.0.1,
published 2026-11-05T05:10:57Z.
Its tarball README `Validation` block is:

```text
mise run //package/agent-harness-shared/text-scan:test:unit
mise run //package/agent-harness-shared/text-scan:lint
```

The README on `main` now has the build line before both.
The issue waits for the next pnpr release of the package.

### Issue 4277

pnpr has only `@monochromatic-dev/agent-harness-shared-usage-projection` 0.0.1,
published 2026-11-05T05:11:02Z.
Its tarball README `Validation` block orders `lint`,
`test:unit`,
`build`;
the README on `main` now builds first.
The issue waits for the next pnpr release of the package.

### Issue 4239

The built CLI was run with the real adb device that was connected at that moment
(`cmd appops query-op` printed `No operations.`);
the run was cancelled at the multiselect without applying changes.

```text
Found 8 third-party apps (0 currently exempted)
```

A stand-in adb returning bare package names produced:

```text
Found 2 third-party apps (2 currently exempted)
```

A stand-in adb returning an unreadable `query-op` line and an unreadable `get` line produced:

```text
[warn] ... query-op failed or printed an unrecognised format; falling back to per-app appops get: cmd appops query-op printed an unrecognised line "Unexpected: something else"; expected bare package names or "No operations."
```

and exited 1 with `AdbCommandError: cmd appops get printed an unrecognised line "unparseable appops line"`.

### Issue 5772

The first release of `@monochromatic-dev/logger-core` holding commit 9424fa43deb is 0.5.0,
on npmjs and pnpr (pnpr published 2026-12-17T02:09:20Z).
The workspace package is 0.5.0.
Both 0.4.6 and 0.5.0 were installed from registries into throwaway consumers,
which called
`createLogger` with a verifier rejecting with timeout-shaped text and with a flush hook that never settles.

Outputs:

```text
0.4.6: logger internal error: flush deadline of 30ms elapsed; abandoning in-flight sink work: Timed out after 30ms: logger flush
0.5.0: logger internal error: deadline-text-verifier sink (entry 0) verification failed; it receives no records from here on, and logging continues through the remaining sinks: Timed out after 30ms: sink 0 verify
0.5.0: logger internal error: flush deadline of 30ms elapsed; abandoning in-flight sink work
```

The 0.5.0 dist contains no `Timed out after` string;
the 0.4.6 dist does.
The issue named `package/async-time/core`,
while its comment names the release of `package/logger/core`;
this check follows the comment.
The separate 0.0.1 pnpr release of `async-time-core` predates its own 2026-12-16 `TimeoutError` change.

### Issue 3911

The package is private and used from the checkout.
Command:
`task-run //package/browserslist/core-rust:test:live`

Output lines:

```text
        PASS [   0.668s] (1/1) monochromatic-browserslist::live live_registry_and_mozilla
     Summary [   0.675s] 1 test run: 1 passed, 0 skipped
```

The live test ran against the real registry and Mozilla and passed.
The crates.io release 0.1.1 predates this test-only change and its package excludes tests.

### Issue 6054

Command:
feed JSON prompts to `node package/claude-code-plugin/correction-reminder/bundle/node/index.mjs`.

Output:

```text
PROMPT=Claude is paying attention
additionalContext empty (no reminder)
PROMPT=you're not feeling well
additionalContext empty (no reminder)
PROMPT=aren't you not paying attention
additionalContext empty (no reminder)
PROMPT=you're not paying attention
additionalContext fires (<correction-detected>
PROMPT=please be more careful
additionalContext fires (<correction-detected>
PROMPT=What's the build status?
additionalContext empty (no reminder)
```

## Guards

No code or guard was added,
removed or changed by this run,
so no guard could be shown red and restored.

## Left out and disagreements

- The full rootful `package/vm-builder/cli` image build was not run because it invokes `sudo podman`.
  Its pinned mise download and checksum step was run directly;
  the installed Playwright image was run.
- The iOS Safari case of issue 141 was not run because no iOS device is available.
- The pnpr-publish workflow was not dispatched because that would publish;
  its uv installation step was run directly in a throwaway runner temp folder.
- The Android instrumentation suite was run once on a private emulator,
  not repeated,
  and not run on a physical phone.
- `ffprobe` on the generated fixtures at 2026-12-17T03:29:10-05:00 returned `Permission denied` for each fixture path;
  the full output is kept with the run's reports.
  Reading `/var/log/audit/audit.log` also returned permission denied (`os error 13`).
  The fixture facts in issue 1003 rest on the MediaStore query
  and on `file`,
  not on ffprobe.
- Issue 1003's comment says the full route fails on skips or failures;
  on this run it failed after running the tests with `reported no executed cases; selected classes: none`,
  because `am instrument` was invoked without `-r`,
  and the prepared FLAC had duration 0,
  so both `RustEngineTest` cases still failed.
- Issue 5772 is listed with `package/async-time/core`,
  but its comment names a release of `package/logger/core`;
  this report checked `logger-core` 0.5.0 as that release requires.

<!-- monochromatic-lint-disable markdown/semantic-line-breaks, markdown/semantic-line-breaks-at-no-boundary -- the report format requires one physical line per issue -->
## One line for each issue

137 | waits | Waits for a new pnpr release of @monochromatic-dev/config-rolldown; 0.0.1 does not set experimental.importAttributes.
141 | waits | Waits for an iOS device running Safari; the built page carries the touch handlers but no iOS device was available to try them.
304 | used | Ran the watch task with two test files: it printed "watch:test:unit: running 2 test file(s)" and kept one coordinator instead of one watcher per file.
1003 | fails | The instrumented runner calls am instrument without -r and reports "no executed cases; selected classes: none"; the prepared FLAC has duration 0 and both RustEngineTest playback cases fail.
1649 | used | Ran the installed Playwright image (bun 1.4.5, built from the pinned archive) and verified the vm-builder mise archive checksum and version 2026.12.10; the rootful VM image build itself was not run because it needs sudo.
1834 | used | Ran repo-tools-setup with TOOLS=uv from the checkout: it verified the uv archive SHA-256 and installed uv 0.13.17.
1862 | waits | Waits for a monochromatic-lint release after 0.5.2-alpha.33 and for the daily checks to use it; the installed alpha.33 predates commit 958c8420b9b.
2145 | used | Ran build-mirror with REGEX_AUDIT_WORK: it mirrored 15020 files, wrote the manifest under the work folder and created no literal ${AUDIT} directory.
2148 | used | Ran the pipeline over an empty site list: its summary printed activeIssuesToFile and pausedIssuesToFile with no FIle spelling.
2151 | used | Ran reconcile with out-of-order titles and columns: each filed issue received its own site's body, and the siteId fixture paired by siteId.
2928 | used | Built model-selection and called it from the advisor consumer: openai/gpt-5.5, gpt-5.5 and OPENAI/GPT-5.5 all resolved to OpenAI/GPT-5.5.
2938 | used | Installed session-discovery 0.0.2 from pnpr and called findCallingSession: both directory orders returned session-200 on equal mtimes, while 0.0.1 returned the first entry of each order.
5872 | waits | Waits for the next pnpr release of @monochromatic-dev/agent-harness-shared-text-scan; 0.0.1 still runs test:unit before build in its README.
4277 | waits | Waits for the next pnpr release of @monochromatic-dev/agent-harness-shared-usage-projection; 0.0.1 still runs test:unit before build in its README.
4239 | used | Ran the CLI on a real device and on stand-in adb outputs: "No operations." and bare package names were accepted, and unreadable query-op fell back to appops get and failed loudly.
5772 | used | Installed logger-core 0.5.0 and ran createLogger: deadline-shaped verify rejection was reported as a verification failure and the deadline text was gone, unlike 0.4.6.
3911 | used | Ran the private package's live test from the checkout: monochromatic-browserslist::live passed against the real registry and Mozilla.
6054 | used | Ran the shipped correction-reminder bundle: "Claude is paying attention", "you're not feeling well" and the double negation no longer fired, while intended correction phrases did.
