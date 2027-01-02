# Compose Runtime 1.13.1 forgets a layout that reads a derived state while states are written in one measurement

Unapproved and non-final (`SGO`).
Written by Pi on 2027-01-02;
no reviewer from another vendor has read this entry.
Open:
the upstream fix was not built or tested,
and no report was filed anywhere.

This is not the loss where a composable scope reads a plain and a derived state together:
that fault is [the sister page on a scope that reads plain and derived states](compose-1-13-1-loses-a-change-for-a-part-that-reads-plain-and-derived-states.md).
This page is about a layout's measurement observer in `SnapshotStateObserver.ObservedScopeMap`.

## Symptom

A layout that reads a derived state while measuring keeps the size it measured first for good,
when a child writes a state during the same measurement and something works out another derived state in that
measurement.
Afterwards a state read by the layout's derived state changes,
and the layout is never measured again.

In the music player,
the review of 2026-12-31 measured by reflection that the size was worked out twice during the first measurement,
the second time inside `recordInvalidation` within `recordRead`,
and never again while two letters were typed,
although the states it reads changed.

The test in section Verification shows this with Compose alone,
without the support code.
It also shows the same layout hearing of the change when nothing is written during the measurement.

## Root cause

The version under test is `androidx.compose.runtime:runtime-android:1.13.1`.
The source citations use the GitHub mirror pinned at commit
[`eedda75f7a05b2d6573cf135ba734aefe1e2e2cd`](https://github.com/androidx/androidx/commit/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd).
Both `SnapshotStateObserver.kt` and `DerivedState.kt` from the source jar have the same git blob hashes as at that commit.

All four steps are in `ObservedScopeMap`,
a private class in `SnapshotStateObserver.kt`.

1.  `observe` takes `currentToken` from the number of the snapshot at the start of the outermost observation.
    `recordRead` notes each read value with this token.

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt:574-582
            if (currentToken == -1) {
                currentToken = currentSnapshot().snapshotId.hashCode()
            }

            observeIndirectStateRecalculations(derivedStateObserver) {
                Snapshot.observeInternal(readObserver, null, block)
            }

            clearObsoleteStateReads(currentScope!!)
    ```

    [`recordRead`][observer-record] stores the token beside the value and,
    for a derived state,
    stores its current value and each dependency:

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt:508-522
            val previousToken = recordedValues.put(value, currentToken, -1)
            if (value is DerivedState<*> && previousToken != currentToken) {
                val record = value.currentRecord
                // re-read the value before removing dependencies, in case the new value wasn't read
                recordedIndirectStateValues[value] = record.currentValue

                val dependencyToIndirectStates = dependencyToIndirectStates

                dependencyToIndirectStates.removeScope(value)
                record.dependencies.forEach { dependency, _ ->
                    if (dependency is StateObjectImpl) {
                        dependency.recordReadIn(ReaderKind.SnapshotStateObserver)
                    }
                    dependencyToIndirectStates.add(dependency, value)
                }
    ```

2.  While children are measured,
    `onSizeChanged` and other callbacks write states.
    Working out any derived state at nesting level 0 calls `Snapshot.notifyObjectsInitialized()`,
    which starts a new global snapshot and tells the observers what changed,
    still inside the layout's observation.

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt:258-266
            if (calculationBlockNestedLevel.get()?.element == 0) {
                Snapshot.notifyObjectsInitialized()

                sync {
                    val currentSnapshot = Snapshot.current
                    record.validSnapshotId = currentSnapshot.snapshotId
                    record.validSnapshotWriteCount = currentSnapshot.writeCount
                }
            }
    ```

    [`DerivedState.kt`][derived-notify]

3.  `recordInvalidation` asks each derived state fed by a change whether it is different.
    An equal one goes to `statesToReread`.

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt:662-670
                        if (indirectState.isInvalidFor(previousValue)) {
                            valueToScopes.forEachScopeOf(indirectState) { scope ->
                                invalidated.add(scope)
                                hasValues = true
                            }
                        } else {
                            // Re-read state to ensure its dependencies are up-to-date
                            statesToReread.add(indirectState)
                        }
    ```

    [`recordInvalidation`][observer-invalidate] then calls `rereadIndirectState`,
    which notes the derived state again for its scopes with `currentSnapshot().snapshotId` as token:
    a newer number.

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt:691-716
        fun rereadIndirectState(indirectState: IndirectState<*>) {
            val scopeToValues = scopeToValues
            val token = currentSnapshot().snapshotId.hashCode()
            if (indirectState is ComputedState<*>) {
                val dependencyToIndirectStates = dependencyToIndirectStates
                dependencyToIndirectStates.removeScope(indirectState)
                Snapshot.observeInternal({ dependency ->
                    recordReadInComputedState(dependency, indirectState)
                }) {
                    recordedIndirectStateValues[indirectState] = indirectState.value
                }
                valueToScopes.forEachScopeOf(indirectState) { scope ->
                    val recordedValues = scopeToValues.getOrPut(scope) { MutableObjectIntMap() }
                    recordedValues.put(indirectState, token, -1)
                }
            } else {
                valueToScopes.forEachScopeOf(indirectState) { scope ->
                    recordRead(
                        value = indirectState,
                        currentToken = token,
                        currentScope = scope,
                        recordedValues = scopeToValues.getOrPut(scope) { MutableObjectIntMap() },
                    )
                }
            }
        }
    ```

    [`rereadIndirectState`][observer-reread]

4.  At the end of the observation,
    `clearObsoleteStateReads` removes every value whose token is not `currentToken`.

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt:589-598
        private fun clearObsoleteStateReads(scope: Any) {
            val currentToken = currentToken
            currentScopeReads?.removeIf { value, token ->
                (token != currentToken).also { willRemove ->
                    if (willRemove) {
                        removeObservation(scope, value)
                    }
                }
            }
        }
    ```

    [`clearObsoleteStateReads`][observer-clear]
    The derived state was read in this very observation and is removed all the same.
    `removeObservation` also drops its dependency links,
    so a later change of the state it reads cannot invalidate the layout:

    ```kotlin
    // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt:619-625
        private fun removeObservation(scope: Any, value: Any) {
            valueToScopes.remove(value, scope)
            if (value is IndirectState<*> && value !in valueToScopes) {
                dependencyToIndirectStates.removeScope(value)
                recordedIndirectStateValues.remove(value)
            }
        }
    ```

    [`removeObservation`][observer-remove]

The test shows this loss with Compose alone.
Its layout reads the derived state `kept` before measuring its child,
the child writes `written` while it is measured,
and the layout computes the derived state `probe` after the child.
`probe` reads `written` and forces `Snapshot.notifyObjectsInitialized()`,
which asks `kept` whether it changed.
`kept` still answers the same width,
so it is reread with the newer snapshot token,
and `clearObsoleteStateReads` removes it.
When the test later changes `words`,
Compose does not measure the layout again.

## Verification

### Version under test

- `androidx.compose.runtime:runtime-android:1.13.1`,
  resolved through `androidx.compose:compose-bom:2026.12.00` in
  `package/compose-from-slint/compose-support/support/build.gradle.kts`.
- Source jar from
  `https://dl.google.com/dl/android/maven2/androidx/compose/runtime/runtime-android/1.13.1/runtime-android-1.13.1-sources.jar`.
- Runner:
  Gradle 9.9.3 through `package/music-player/android-app/gradlew`,
  with Robolectric 4.18.1 from the module's test configuration.

### Runnable harness

`package/compose-from-slint/compose-support/support/src/test/kotlin/screensonce/runtime/ComposeLayoutReadsDerivedStateWhileMeasuringTest.kt`
holds the two Compose cases and uses no support code.
Run them with the package task's Gradle command:

```sh
# package/compose-from-slint/compose-support
cd package/compose-from-slint/compose-support
../../music-player/android-app/gradlew :support:testDebugUnitTest \
  --tests "screensonce.runtime.ComposeLayoutReadsDerivedStateWhileMeasuringTest" \
  --no-daemon --console=plain
```

Output while Compose 1.13.1 is in use:

```text
# output of the Gradle test task on 2027-01-02
ComposeLayoutReadsDerivedStateWhileMeasuringTest > aLayoutGetsItsLaterWidthWhenNothingIsWrittenWhileItMeasures PASSED
ComposeLayoutReadsDerivedStateWhileMeasuringTest > aLayoutKeepsItsOldWidthWhenAChildWritesWhileItMeasures PASSED
BUILD SUCCESSFUL in 14s
```

The first case passes while the fault is there.
When Compose mends it the layout gets `LATER_WIDTH` and the assertion fails with the message:

```text
# assertion message in ComposeLayoutReadsDerivedStateWhileMeasuringTest.kt
when this fails, Compose has mended it, and readSizesThenMeasure can go
```

### Patterns that fail

- A layout whose measuring reads a derived state,
  a child that writes a state while it is measured,
  and a derived state computed after that write in the same measurement:
  after the layout's words width changes,
  the layout keeps the first width (`40 dp` where `90 dp` was expected).

### Patterns that work cleanly

- The case `aLayoutGetsItsLaterWidthWhenNothingIsWrittenWhileItMeasures` gets the later width after `words` changes.

## Verified workarounds

### Read the sizes once more when the snapshot changed

`readSizesThenMeasure` in
`package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintSizesReadWhileMeasuring.kt:111-125`
records `Snapshot.current.snapshotId` before reading the sizes,
runs `measure`,
reads the sizes once more when the snapshot number changed during the measurement,
and asks for a new measurement when that second answer differs from the first.

```kotlin
// package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintSizesReadWhileMeasuring.kt:111-125
internal inline fun <R> readSizesThenMeasure(
    noinline read: () -> SlintSolvedCells,
    measure: (SlintSolvedCells) -> R,
): R {
    val before = Snapshot.current.snapshotId
    val solved = SlintLayoutReads.whileReading(read)
    val result = measure(solved)
    if (Snapshot.current.snapshotId != before && SlintLayoutReads.whileReading(read) != solved) {
        measureAgain()
    }
    return result
}
```

`measureAgain` in the same file at lines 75-88 makes a fresh state,
reads it for the measuring layout,
and changes it,
so Compose measures the layout again because a state it read changed.

```kotlin
// package/compose-from-slint/compose-support/support/src/main/kotlin/screensonce/runtime/SlintSizesReadWhileMeasuring.kt:75-88
internal fun measureAgain() {
    val asked = mutableStateOf(false)
    if (!asked.value) {
        asked.value = true
    }
}
```

`SlintBoxLayout.kt:528` and `SlintFlexboxLayout.kt:186` read their sizes through `readSizesThenMeasure`.
`SlintLayoutHearsOfLaterSizesTest.kt:147-172` has a case for each order:
a row and a wrapping flexbox give their words their later width when the state changes later,
and a row and a wrapping flexbox give the width a child finds out while they measure.
The brief's review measured the later-width cases green with the helper and red without it
(`40 dp` where `90 dp` was expected);
this task did not re-run the red arm or the newer order cases.

Tradeoffs:
the read side runs twice after any snapshot change during measurement,
including changes unrelated to the layout,
so it must stay pure;
the second reading also notes the newest value of each derived state
(`recordRead` stores `record.currentValue` in `recordedIndirectStateValues`),
so a size that changed while the children were measured,
and whose change Compose has not reported yet,
then counts as known and the layout would keep the old one;
the helper therefore compares the second answer with the first,
which needs `SlintSolvedCells` to be a data class,
and calls `measureAgain`,
allocating one small state only when a changed size needs another pass;
and the helper protects only layouts that use it,
not other measurement or drawing scopes observed by `SnapshotStateObserver`.

## What does not work

- Reading the sizes once more and discarding the second answer does not work.
  The second read notes the newest value of a derived state whose change Compose has not reported yet,
  so the layout keeps the old size.
  The helper compares the two answers and calls `measureAgain()` instead.
- Upgrading to `androidx.compose.runtime:runtime-android:1.14.0-alpha03`,
  the newest version on Google Maven on 2027-01-02,
  keeps the same token mismatch in source.
  `ObservedScopeMap` moved to its own file,
  and `observe` added a `currentFirstReadCount` check before `clearObsoleteStateReads`,
  but a re-read of `kept` increments that count while the scope's read set stays the same size.
  This was read from the source jar only;
  no run against `1.14.0-alpha03` was made.

  ```kotlin
  // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/ObservedScopeMap.kt:235-246
          if (currentToken == -1) {
              currentToken = currentSnapshot().snapshotId.hashCode()
          }
          currentFirstReadCount = 0

          observeIndirectStateRecalculations(derivedStateObserver) {
              Snapshot.observeInternal(readObserver, null, block)
          }

          val scopeReads = currentScopeReads
          if (scopeReads != null && currentFirstReadCount != scopeReads.size) {
              clearObsoleteStateReads(currentScope!!)
          }
  ```

  [`ObservedScopeMap.observe`][main-observe]
  `rereadIndirectState` still takes `currentSnapshot().snapshotId.hashCode()` as the token,
  and `recordRead` still replaces the stored token with it.

  ```kotlin
  // compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/ObservedScopeMap.kt:377-402
      private fun rereadIndirectState(indirectState: IndirectState<*>) {
          val scopeToValues = scopeToValues
          val token = currentSnapshot().snapshotId.hashCode()
          if (indirectState is ComputedState<*>) {
              val dependencyToIndirectStates = dependencyToIndirectStates
              dependencyToIndirectStates.removeScope(indirectState)
              Snapshot.observeInternal({ dependency ->
                  recordReadInComputedState(dependency, indirectState)
              }) {
                  recordedIndirectStateValues[indirectState] = indirectState.value
              }
              valueToScopes.forEachScopeOf(indirectState) { scope ->
                  val recordedValues = scopeToValues.getOrPut(scope) { MutableObjectIntMap() }
                  recordedValues.put(indirectState, token, -1)
              }
          } else {
              valueToScopes.forEachScopeOf(indirectState) { scope ->
                  recordRead(
                      value = indirectState,
                      currentToken = token,
                      currentScope = scope,
                      recordedValues = scopeToValues.getOrPut(scope) { MutableObjectIntMap() },
                  )
              }
          }
      }
  ```

  [`rereadIndirectState`][main-reread],
  [`recordRead`][main-record] and [`DerivedState.kt`][main-derived]
- No other workaround was tried.
  The case with no write during measurement is the working control.

## Upstream filing decision

Nothing is filed.
The owner decides whether to file,
and this page records what a report would hold.

### The out-of-scope check

`.out-of-scope/` was read on 2027-01-02.
Its files are `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`
and `typescript-project-references.md`.
None of them names AndroidX,
Compose Runtime or this fault,
so no exemption applies.

### Duplicate search

Searches run on 2027-01-02:

- `gh search issues` and `gh search prs` on `androidx/androidx` in open and closed state
  for `clearObsoleteStateReads`,
  `rereadIndirectState`,
  `SnapshotStateObserver derivedStateOf`,
  `derivedStateOf layout measure`,
  `onSizeChanged derivedStateOf measure`,
  `currentToken SnapshotStateObserver`
  and `derivedStateOf layout measure state write invalidated`:
  no hit.
- Web search with three queries:
  `"clearObsoleteStateReads" derivedStateOf SnapshotStateObserver Compose`,
  `Compose derivedStateOf layout measurement writes state same measurement stops recomposing measure`
  and
  `site:issuetracker.google.com Compose derivedStateOf measurement onSizeChanged state written during measure layout keeps old size`:
  no report of this fault.
  The nearest hits are other bugs:
  issue `402535073` (eager invalidation of derived states in `SnapshotStateObserver`'s apply observer,
  assigned and backlogged),
  issue `236618362` (derived state observations removed from a composition scope,
  fixed in `1.3.0`);
  issue `393642162` (an extra recomposition from a backwards write,
  closed as infeasible).

The Android Issue Tracker is the place `androidx/androidx` sends bug reports.
Its new-issue form at [component 192731 template 842428][android-issue-tracker] redirects to Google sign-in,
so the live form fields were not readable without an account.
The GitHub repository reports `has_issues: false`,
and its issue template config keeps blank issues off
([`.github/ISSUE_TEMPLATE/config.yml:1`][androidx-issue-config]).

### Work in progress

- After `eedda75f7a05b2d6573cf135ba734aefe1e2e2cd`,
  the newest commits touching the path on `androidx-main` were:
  - `913ef574dedcee2ab6cacce10d9d23cad5cc610f` of 2026-10-28,
    "Skip clearing obsolete reads in SnapshotStateObserver if possible";
  - `ac6d85c7d19bacc54e5d68b0978b960802e6c977` of 2026-11-03,
    "Fix reads leaked by nested observation of the same scope";
  - `dda3d49688740d497791bae6a370d2b728019203` of 2026-12-08,
    "Extract ObservedScopeMap into its own file".
  None changes the token mismatch;
  the last commit's `ObservedScopeMap.kt` has the same git blob hash as `1.14.0-alpha03`'s source jar.
- Google Maven's runtime metadata of 2026-12-16 lists `1.14.0-alpha03` as the newest version.
  That release's source jar has the same logic quoted in section What does not work.
- No open or draft pull request touching these functions was found by the searches recorded in section
  Duplicate search.

### The six constraints

1.  Upstream's fault?
    Yes.
    `observe` gives an observation one token,
    while `rereadIndirectState` re-records the same observation with a newer snapshot token,
    and `clearObsoleteStateReads` then removes that read as stale.
2.  Can upstream fix it?
    Yes.
    The observation can keep the token it started with when it re-records an unchanged derived state,
    or `rereadIndirectState` can reuse that observation's token.
3.  Are they supporting this use case?
    Yes.
    `derivedStateOf` is public API for a state computed from other states,
    and reading it in a layout measure policy while states are written is ordinary Compose code.
4.  Would the repository welcome our contribution?
    Partly.
    [`README.md:22-37`][androidx-readme] lists Compose Runtime among accepted contributions
    and says a bug fix needs a corresponding bug report in the Android Issue Tracker.
    [`CONTRIBUTING.md:123-125`][androidx-contributing] asks for a related issue,
    and its pull request conventions ask for `Test:` and `Fixes:` stanzas
    ([`CONTRIBUTING.md:174-189`][androidx-contributing-pr],
    [`.github/PULL_REQUEST_TEMPLATE.md:1-13`][androidx-pr-template]).
    No AI-filing ban was found in the files read.
    No trust or blocklist system was searched for across the whole repository,
    so the poster should check the live repository before filing.
5.  Will they likely fix it?
    Not established.
    No report and no maintainer statement about this behavior was found,
    and the code path still has the token mismatch on `androidx-main` and in `1.14.0-alpha03`.
6.  Has a minimal fix been prototyped?
    No,
    not verified.
    The draft in section The draft,
    do not file as-is keeps the observation's token,
    and it was not built or tested.
    The test pins the Maven artifact `runtime-android:1.13.1`,
    and building Compose Runtime from source belongs to a separate AndroidX checkout and build.
    Constraint 6 is unmet,
    so the draft is marked do not file as-is and no recommendation to file is made.

### Risk to the poster

A report puts the poster's Google account in a public issue tracker.
Maintainers can judge an agent-written report low effort,
and trust or blocklist systems can follow a poster across projects;
that search was not completed here.
The reproduction,
source trace and suggested change lower the risk and do not remove it.
Filing is the owner's decision.

### The draft, do not file as-is

~~~md
Title: Compose Runtime 1.13.1 forgets a layout that reads a derived state while states are written in one measurement

Component: Compose Runtime (component 192731, template 842428)
Version: androidx.compose.runtime:runtime-android:1.13.1 (compose-bom 2026.12.00)

Steps to reproduce:

1. Draw a Layout whose measure policy reads a derivedStateOf words width,
   measures a child whose measure policy writes a state written,
   and then computes a second derivedStateOf probe that reads written.
2. Change the words state and wait for the frame.

Expected: the Layout measures again and takes the new width (90 dp).

Actual: the Layout keeps its first width (40 dp).
Without the write during measure, the same Layout takes the new width.

The committed reproduction is ComposeLayoutReadsDerivedStateWhileMeasuringTest.kt
in package/compose-from-slint/compose-support/support/src/test/kotlin/screensonce/runtime.
The standalone reproduction repository and CI workflow for this report were not created.

Source trace:

- observe takes currentToken from currentSnapshot().snapshotId.hashCode()
  (SnapshotStateObserver.kt:574-582 at eedda75f7a05b2d6573cf135ba734aefe1e2e2cd).
- recordRead stores the token with each read value (SnapshotStateObserver.kt:508-522).
- A derived state computed at nested level 0 calls Snapshot.notifyObjectsInitialized()
  (DerivedState.kt:258-266).
- recordInvalidation sends an equal derived state to statesToReread
  (SnapshotStateObserver.kt:662-670).
- rereadIndirectState re-records it with currentSnapshot().snapshotId as the token
  (SnapshotStateObserver.kt:691-713).
- clearObsoleteStateReads removes every read whose token differs from currentToken,
  and removeObservation drops its dependency links
  (SnapshotStateObserver.kt:589-598, 619-625).

Suggested fix:

In rereadIndirectState, re-record the derived state for the scope with the observation's
currentToken instead of currentSnapshot().snapshotId.hashCode(), so a read made during
the observation keeps the token the observation began with.

This change was prepared but not built or tested.

Disclosure: prepared with AI assistance; the reproduction, source trace and unverified fix
need a human check before posting.
~~~

## What stays open

- The upstream fix was not built or tested.
  Constraint 6 of section The six constraints is unmet.
- Other release lines were checked by source only.
  `1.14.0-alpha03` was not run.
- A clean-runner reproduction repository and workflow were not created,
  because this page files nothing and creates nothing outside the repository.
- The live Android Issue Tracker form fields were not read,
  because the form redirects to Google sign-in.
- Trust and blocklist systems across the whole `androidx/androidx` repository were not searched.
- The red arm of `SlintLayoutHearsOfLaterSizesTest` without `readSizesThenMeasure` was not re-run here.
- The newer order cases in `SlintLayoutHearsOfLaterSizesTest` on the joined branch were read from source
  and were not run in this task.
- The music player's reflection measurement is quoted from the 2026-12-31 review
  and was not re-run in this task.

[observer-record]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L475-L538
[derived-notify]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L258-L266
[observer-invalidate]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L640-L689
[observer-reread]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L691-L716
[observer-clear]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L589-L598
[observer-remove]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L619-L625
[main-observe]: https://github.com/androidx/androidx/blob/dda3d49688740d497791bae6a370d2b728019203/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/ObservedScopeMap.kt#L228-L270
[main-reread]: https://github.com/androidx/androidx/blob/dda3d49688740d497791bae6a370d2b728019203/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/ObservedScopeMap.kt#L377-L402
[main-record]: https://github.com/androidx/androidx/blob/dda3d49688740d497791bae6a370d2b728019203/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/ObservedScopeMap.kt#L168-L210
[main-derived]: https://github.com/androidx/androidx/blob/1bad235b1d164272be21581f6585938acec3877a/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L258-L266
[android-issue-tracker]: https://issuetracker.google.com/issues/new?component=192731&template=842428
[androidx-issue-config]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/.github/ISSUE_TEMPLATE/config.yml#L1
[androidx-readme]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/README.md#L22-L37
[androidx-contributing]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/CONTRIBUTING.md#L123-L125
[androidx-contributing-pr]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/CONTRIBUTING.md#L174-L189
[androidx-pr-template]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/.github/PULL_REQUEST_TEMPLATE.md#L1-L13
