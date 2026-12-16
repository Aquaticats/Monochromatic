# Round 027 of 098 documentation issues with classes

This file records a verdict and loss class for each of the twenty open
`documentation` issues that round 027 of 098 of the 2026-10-31 repository review left to read,
judged against `origin/main` at commit `ab3492243abad446265856bbf73c8c88f28647fc`
without changing the repository or posting to GitHub.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.
What was done:
every named file was read at `origin/main`,
`git grep` and `git log` supplied the surrounding evidence,
and no GitHub data was fetched,
since all twenty issues carry zero comments.
What is open:
no state was reproduced on a device or in a test run,
so every `Real run` entry rests on reading the code and documents alone.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0
- `met by a run`:
  0
- `a reader's observation`:
  20
- `work`:
  0
- `a wrong result`:
  9
- `time`:
  3
- `nothing a user meets`:
  8

## Entries

### Issue 3064

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/mise.toml:230` still reads
`description = "Run instrumented tests on the connected device (pin ANDROID_SERIAL; hold the adb flock; rebuilds the native .so first)"`,
and line 233 runs `./gradlew :app:connectedDebugAndroidTest --no-daemon --console=plain` with no wrapper;
`package/music-player/android-app/task.ts:51` carries the same description
and line 53 the same bare command.
A `git grep` for `ANDROID_SERIAL` and `flock` over both files finds only those description strings;
`package/music-player/android-app/README.md:118` instead tells the user
`Set \`ANDROID_SERIAL\` when more than one device is attached.` Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
Anyone relying on the task description runs instrumented tests on a
multi-device host without the promised pinning or lock,
so the instruction is wrong and the run fails on the ambiguous device.

### Issue 3066

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/README.md:81` still lists `install` with the
release-package-name and signature-mismatch explanation,
and line 99 lists it again as
`- \`install\` rebuilds the native libraries and installs the debug APK on a connected device.` Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`.
Both bullets describe the same command and agree,
and the second repeats only what the first and the task definition already say,
so the duplicate misleads nobody.

### Issue 3068

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/HANDOVER.peak-sweep-optimization.md:124` still
says `- \`lint:rust\` task added to the android-app \`mise.toml\`:` and line 225
repeats `\`lint:rust\` task added and passing (65c54476e);`.
A `git grep lint:rust` over `package/music-player/android-app/` finds only this
handover, and `package/music-player/android-app/mise.toml` has no `lint:rust`
task (its lint tasks are `lint`, `lint:detekt` and `lint:clippy`).
The handover carries no in-place note for that removal. Real run: `a reader's observation`. Lost while it stays: `time`.
A reader following the shipped list must search for a task that no longer exists before learning what replaced it,
so the stale reference costs a search.

### Issue 3069

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/BrainPlayer.kt:64`
reads `// What:     \`import android.os.Looper\`.
A \`Looper\` is the object that OWNS a`, line 66 is `import android.util.Log` with no What/Why block, line 67 resumes the sentence with `//           thread's message loop (the forever-running "take next message,`,
and the Looper import stands at line 77. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`.
The defect is a comment block cut in two around an import in the source,
and the code compiles and runs identically,
so only a reader of the file meets it.

### Issue 3070

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:174`
still holds the What/Why block for `NAME_TARGET_MIN`,
line 181 holds the KDoc `/** Number of folder names that Page up and Page down move the focus ring by. */`
over line 182 `private const val NAMES_PAGE: Int = 10`,
and the real `NAME_TARGET_MIN` declaration is at line 188 under its own KDoc at line 187.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The What block is misplaced above another constant,
but that constant carries its own correct KDoc right above it,
so no reader is left with a wrong value or instruction.

### Issue 3071

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LibraryRoot.kt:413` still reads
`/** Reads the saved root's file in full, off the main thread, so a later main-thread read finds it in memory. */`
over `fun warmUp(context: Context)` at line 414,
whose body at line 415 is the synchronous `Log.i(ROOT_TAG, "warm-up read ${prefs(context).all.size} saved values")` with no dispatcher.
The thread hop lives only at the call site:
`MusicPlayerApplication.kt:38` starts `Thread({ warmUp() }, WARM_UP_THREAD)`
and line 49 calls `LibraryRoot.warmUp(this)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The KDoc promises an off-main-thread read the function does not perform,
so a caller who trusts it on the main looper runs the preferences load on the main thread.

### Issue 3072

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt:459` still reads
`// What:     \`import androidx.lifecycle.Lifecycle\` names the resume event that rechecks the audio permission.`,
line 467 is `import androidx.lifecycle.lifecycleScope`, lines 468 to 470 hold the three `kotlinx.coroutines` imports,
and `import androidx.lifecycle.Lifecycle` stands at line 471. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`. The detached comment and out-of-group import change no compilation or
behaviour, and the following `LifecycleEventObserver` block still states the resume rationale.

### Issue 3074

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MediaStoreSource.kt:110`
still says `Imports the \`BatchEmitGate\` class from this app's own \`core\` package`
while line 120 imports `dev.monochromatic.musicplayer.core.LibraryDeltaGate`;
lines 267 to 272 describe `BatchEmitGate(LIBRARY_BATCH_SIZE) { left,
right -> ... }` with a SAM-converted comparator while line 290 constructs `val gate:
LibraryDeltaGate<Track> = LibraryDeltaGate(LIBRARY_BATCH_SIZE)`;
the stale `nextBatch` name also stands at line 611 while `LibraryDeltaGate`
exposes `nextDelta` and `tail` at `core/LibraryDeltaGate.kt:32-39`.
`core/BatchEmitGate.kt` still exists as the legacy gate. Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
The comments name a retired class,
a constructor shape the current gate does not take and a method that does not exist on it,
so a reader following them is given the wrong API and can pick the legacy gate.

### Issue 3077

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepScheduler.kt:14`
still reads `priority (over in measureTrackPeak), so it quietly yields to playback and the UI. This`,
and `PeakSweep.kt:188` still lists `measureTrackPeak` among the helpers `measureAndCache` calls.
`measureTrackPeak` still exists at `PeakMeasurer.kt:223`,
but the sweep seam is `warmTrack` at `PeakMeasurer.kt:244-250`,
called from `PeakSweep.kt:306` as `warmTrack(context, uri, fingerprint, dispatcher)`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The two comments send a reader chasing the priority and warming seam to `measureTrackPeak`,
and the reader must search for the actual `warmTrack` path.

### Issue 3078

Verdict:
`holds`.
Evidence:
All four texts still stand:
`PeakSweepScheduler.kt:16-17` says `one worker run is capped by the platform at about ten minutes`,
`PeakSweepWorker.kt:21-22` says `WorkManager's ~10-minute foreground-service-less limit`,
`PeakSweepService.kt:3-4` says `throttled into ~10-minute charging windows`,
and `DECISION.peak-sweep-parallelism.md:64` says `capped near ten minutes per run`.
Android's current long-running-worker documentation states that a worker can
run longer than 10 minutes only by being promoted to a foreground service,
which is consistent with a plain worker's roughly ten-minute execution window.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The sentences only justify the periodic scheduling and the foreground service,
and no command,
path or instruction a user follows depends on the exact minute figure.

### Issue 3080

Verdict:
`holds`.
Evidence:
`package/pipe/core/README.md:185` still reads
`The package ships a tsdown-built \`.\` entry (neutral and node variants).`,
while the package holds `rolldown.browser.config.ts` and `rolldown.node.config.ts`
and no tsdown configuration, and root `mise.toml:511` and `mise.toml:517` run
`rolldown --configLoader native --config ...`. Real run: `a reader's observation`. Lost while it stays: `nothing a user meets`.
The sentence sits in a design rationale,
and the package's own tasks and configs show the current build tool,
so no step a reader runs fails.

### Issue 3082

Verdict:
`holds`.
Evidence:
`package/mutation-test/cli/src/engine/operator/binary.ts:25` still reads
`Arithmetic operator swap table, mirroring Stryker's ArithmeticOperator.`,
and lines 153 to 168 build an arithmetic swap for every `BinaryExpression`
whose token is in `ARITHMETIC_SWAPS` (lines 27 to 33 map `'+'` to `'-'`) with no operand-type check.
A `git grep StringLiteral` over `package/mutation-test/cli/src/engine/operator/` finds only `literals.ts`,
and neither a string guard nor a divergence note exists.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Every string concatenation generates a `'x' - y` arithmetic mutant that Stryker parity excludes,
so the tool reports noise mutants the documented mirroring does not admit.

### Issue 3083

Verdict:
`holds`.
Evidence:
`package/mutation-test/cli/README.md:62-63` still reads
`Each mutant is checked with \`tsgo --noEmit --incremental --project\` inside the shard container`,
while `package/mutation-test/cli/src/container/tsgo-check.ts:107-113` spawns
`node /baked/node_modules/typescript/lib/tsc.js --noEmit --project .` with no
`--incremental`, and lines 6 to 9 explain that incrementality comes from the
package tsconfig and a CLI `--incremental` flag would conflict with project-file configuration. Real run: `a reader's observation`. Lost while it stays: `a wrong result`. A reader who follows the README runs a check shape with `--incremental` that the implementation deliberately omits,
so the documented command is wrong.

### Issue 3091

Verdict:
`holds`.
Evidence:
`package/mutation-test/cli/src/host/run-one-shard.ts:124-142` still returns a
synthetic report whose `baseline` at lines 129 to 131 holds `green: true`,
`testsMs: 0`,
`tsgoMs: 0` and `detail: ''` with no explanatory comment,
and the `runOneShard` JSDoc at lines 41 to 49 only calls it
`a synthetic all-unrun report when the container fails without producing a usable one`.
`package/mutation-test/cli/src/host/orchestrate.ts:310-333` finalises all
`unrun` ids as `runtimeError` when `baseline.green` is false,
while lines 354 to 362 queue `unrun` ids for resharding only when it is true.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tool runs correctly and only the reason for the load-bearing `true` is uncommented,
so no reader is misled unless they edit it.

### Issue 3106

Verdict:
`holds`.
Evidence:
`package/mutation-test/cli.fixture/README.md:10-12` still says `describeSign`'s mutants `must survive (confirmed)`,
and `calc.ts:43` still says `Zero branch is deliberately untested so its mutants survive.`,
while `calc.unit.test.ts:46-47` tests `describeSign(-2)` and `describeSign(5)`,
so the `===` to `!==` swap (`binary.ts:58`) and both conditional forcings of
each `if` (`conditional.ts:120-133` and `150-177`) are killed.
`package/mutation-test/cli/src/integration-check.ts:139-147` asserts only `survived > 0`,
which `untested.ts` alone satisfies.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README states that `describeSign`'s mutants survive and calls that confirmed,
when several are killed and the surviving count comes from `untested.ts`,
so the reader gets a wrong account of the fixture's outcome.

### Issue 3110

Verdict:
`holds`.
Evidence:
`package/mutation-test/cli-unused-export/src/resolve.ts:100-137` resolves a relative specifier only through `joined`,
`${joined}.ts`,
`${joined}.tsx` and `joined/index.ts`,
so a `./x.js` specifier falls through to `null`.
`package/mutation-test/cli-unused-export/README.md:48-49` still says
`Specifier forms other than relative paths and \`@monochromatic-dev/<name>/ts[/subpath]\` are treated as external and never produce usage.`
and discloses only those non-relative forms. Real run: `a reader's observation`. Lost while it stays: `a wrong result`. A workspace using the standard TypeScript ESM `.js` specifier gets false
unused-export findings while the caveat says relative paths resolve,
so both the report and the caveat are wrong.

### Issue 3114

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/README.md:105` still reads
`~/.cache/monochromatic/deps-cube/<name>@<version>.json per catalog entry.`
and line 111 gives `rm ~/.cache/monochromatic/deps-cube/<name>@*.json`,
while `package/dependency-catalog/cli-cube/src/cache.ts:189-193` builds `join(rootDir, name, \`${version}.json\`)`. `probe-fields.ts:292-301` caches language data under `name: <owner>/<repo>` with `version:
'_repo'` and omits `ttlMs` (`never expires`). Real run: `a reader's observation`. Lost while it stays: `a wrong result`.
The documented cache path does not exist and the refresh command matches no file,
so a user forcing a refresh gets stale data and believes it was refreshed.

### Issue 3115

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/src/cache.ts:236` still shows
`const cache = createCache({ rootDir: '/tmp/cache-test-1234' });`
inside the `createCache` TSDoc example at lines 232 to 237.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example works as code and departs only from rule `XTD`,
so no reader is misled about what the function does.

### Issue 3118

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/src/deck-config.ts:183` still lists `12. Per-glyph name labels (when toggled)`,
and lines 185 to 187 say
`null returns from factories (e.g. empty unknown cluster, no threshold guides) are filtered out.`,
while the `groups` array at lines 245 to 300 has no per-glyph label layer (the
names are baked into scatter textures at `deck-scatter.ts:261-275`),
`buildUnknownClusterLayer` at `deck-scatter.ts:353-406` returns an array
(`empty when the bucket has no probes`),
and only the threshold factory uses the `NO_THRESHOLD_LAYER` sentinel at `deck-config.ts:235-241`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader wiring layer groups or counting draw order from the documented list
expects a twelfth layer that does not exist and a null convention the unknown-cluster factory does not use.

### Issue 3121

Verdict:
`holds`.
Evidence:
`package/dependency-catalog/cli-cube/src/script/controller-render.ts:24-52`
still assigns `session.visibleIndices = computeVisibleIndices(...)` at line 31
with no `@mutates` tag in its TSDoc at lines 12 to 23,
while its sibling `rerenderLayers` at lines 54 to 67 documents
`@mutates session through session.deck.setProps renderer capability` at line 61.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The function does mutate the session and its `@param` already says the session receives the computed visibility,
so only the house tag is missing and no caller is misled about the effect.
