# Compose 1.13.1 throws "Reading a state that was created after the snapshot was taken" for a derivedStateOf made while a snapshot starts

Unapproved and non-final (`SGO`).
Written by Pi on 2027-01-01;
no reviewer from another vendor has read this entry.
Open:
an upstream build of the suggested fix was not run.

## Symptom

Compose throws this `IllegalStateException` while a composition is starting during measure:

```text
Reading a state that was created after the snapshot was taken or in a snapshot that has not yet been applied
```

The program in the Verification section meets it with one apply observer,
one `derivedStateOf` created in that observer,
and one `Snapshot.takeMutableSnapshot()`.
It is met in this repository when a `SubcomposeLayout` starts a composition during measuring,
and `SnapshotStateObserver` runs its apply-observer invalidation at the same moment:
a derived state made then (for example a kept layout size in a map)
cannot be read by the composition that starts in the snapshot whose start ran the observer.

## Root cause

The version used by the player and the compile test is Compose Runtime 1.13.1
from `androidx.compose:compose-bom:2026.12.00`
(`package/music-player/android-app/app/build.gradle.kts:934`,
`package/compose-from-slint/compile-test/app/build.gradle.kts:416`).
The source citations here use the GitHub mirror pinned at commit
[`eedda75f7a05b2d6573cf135ba734aefe1e2e2cd`](https://github.com/androidx/androidx/commit/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd),
whose six quoted files have the same blob hashes as
`runtime-android-1.13.1-sources.jar` and `ui-android-1.13.1-sources.jar`.

1.  Measuring starts a composition,
    which takes a mutable snapshot.
    `LayoutNodeSubcompositionsState.subcompose` calls `composition.setContent(composable)`
    ([`SubcomposeLayout.kt:724-727`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/ui/ui/src/commonMain/kotlin/androidx/compose/ui/layout/SubcomposeLayout.kt#L724-L727)).
    `CompositionImpl.setContent` calls `composeInitial`
    ([`Composition.kt:729-731`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Composition.kt#L729-L731)
    and
    [`Composition.kt:762-764`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Composition.kt#L762-L764)),
    which reaches `Recomposer.composeInitial` and its `composing` helper
    ([`Recomposer.kt:1485-1499`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Recomposer.kt#L1485-L1499)):

    ```kotlin
    // compose/runtime/runtime, Recomposer.kt
    val snapshot =
        Snapshot.takeMutableSnapshot(
            readObserverOf(composition),
            writeObserverOf(composition, modifiedValues),
        )
    ```

    Measure runs inside `SnapshotStateObserver.observeReads`
    ([`SnapshotStateObserver.kt:223-260`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L223-L260)),
    whose `scopeMap.observe` calls `Snapshot.observeInternal`
    ([`SnapshotStateObserver.kt:563-580`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L563-L580)).
    That installs a `TransparentObserverMutableSnapshot` whose `snapshotId` delegates to the current snapshot
    ([`Snapshot.kt:1806-1834`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1806-L1834)
    and
    [`Snapshot.kt:1874-1875`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1874-L1875)),
    so `Snapshot.takeMutableSnapshot` reaches `GlobalSnapshot.takeNestedMutableSnapshot`
    ([`Snapshot.kt:413-420`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L413-L420),
    [`Snapshot.kt:1917-1938`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1917-L1938)
    and
    [`Snapshot.kt:1678-1700`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1678-L1700)).

2.  The new snapshot is numbered,
    then apply observers run.
    `GlobalSnapshot.takeNestedMutableSnapshot` calls `takeNewSnapshot`
    ([`Snapshot.kt:2217-2222`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2217-L2222)),
    which calls `advanceGlobalSnapshot`
    ([`Snapshot.kt:2181-2213`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2181-L2213)).
    The new `MutableSnapshot` takes the old `nextSnapshotId`
    ([`Snapshot.kt:1688-1691`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1688-L1691)),
    and `resetGlobalSnapshotLocked` then gives the global snapshot the next number
    ([`Snapshot.kt:2161-2167`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2161-L2167)):

    ```kotlin
    // compose/runtime/runtime, Snapshot.kt
    takeNewSnapshot { invalid ->
        MutableSnapshot(
            snapshotId = sync { nextSnapshotId.also { nextSnapshotId += 1 } },
            invalid = invalid,
    ```

    ```kotlin
    // compose/runtime/runtime, Snapshot.kt
    val nextGlobalSnapshotId = nextSnapshotId
    nextSnapshotId += 1
    globalSnapshot.snapshotId = nextGlobalSnapshotId
    globalSnapshot.invalid = openNonGlobalSnapshots
    ```

    After the synchronized reset,
    `advanceGlobalSnapshot` calls the apply observers with that global snapshot
    ([`Snapshot.kt:2195-2201`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2195-L2201)).
    So the new snapshot is one number older than the global snapshot the observer sees
    (for example 145 and 146 in the trace that started this investigation).

3.  An apply observer recalculates a derived state and makes another one in a map.
    `SnapshotStateObserver.applyObserver` drains changes
    ([`SnapshotStateObserver.kt:51-54`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L51-L54)
    and
    [`SnapshotStateObserver.kt:64-77`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L64-L77)).
    `recordInvalidation` asks `isInvalidFor` of each derived state
    ([`SnapshotStateObserver.kt:640-668`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L640-L668)),
    which runs the derived calculation through `DerivedSnapshotState.isInvalidFor` and `currentRecord`
    ([`DerivedState.kt:295-298`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L295-L298)
    and
    [`DerivedState.kt:185-266`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L185-L266)).
    The calculation still sees the global snapshot's number through the transparent observer snapshot.
    When it creates another `derivedStateOf` on first use and keeps it in a map,
    that derived state is given its only record with the global number, 146.

4.  A derived state gets one record,
    not the preexisting record mutable states get.
    `DerivedSnapshotState` initializes its record list with one `ResultRecord(currentSnapshot().snapshotId)`
    ([`DerivedState.kt:81-85`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L81-L85)):

    ```kotlin
    // compose/runtime/runtime, DerivedState.kt
    private var first: ResultRecord<T> = ResultRecord(currentSnapshot().snapshotId)
    ```

    By contrast,
    `SnapshotMutableStateImpl` adds a second record under `Snapshot.PreexistingSnapshotId`
    when it is made in a snapshot that is not the global snapshot
    ([`SnapshotState.kt:150-157`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/SnapshotState.kt#L150-L157);
    the primitive states do the same in
    [`SnapshotIntState.kt:131-139`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/SnapshotIntState.kt#L131-L139)):

    ```kotlin
    // compose/runtime/runtime, SnapshotState.kt
    StateStateRecord(snapshot.snapshotId, value).also {
        if (snapshot !is GlobalSnapshot) {
            it.next = StateStateRecord(Snapshot.PreexistingSnapshotId.toSnapshotId(), value)
        }
    }
    ```

    `Snapshot.PreexistingSnapshotId` is 1 and its KDoc says all new state objects' initial records should use it
    ([`Snapshot.kt:306-311`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L306-L311)).
    In the app's path the observer's current snapshot is the transparent observer snapshot,
    which is not
    `GlobalSnapshot`,
    so `mutableStateOf` gets this second record and `derivedStateOf` does not.
    In a plain apply observer outside `Snapshot.observe`,
    the current snapshot is `GlobalSnapshot`,
    so
    `mutableStateOf` also gets only its one current-number record and fails the same way;
    the Verification
    section records both runs.

5.  Advancing the starting snapshot invalidates that record even after its number falls behind.
    When the composition starts in the new snapshot and calculates its first derived state,
    `DerivedSnapshotState.currentRecord` calls `Snapshot.notifyObjectsInitialized()`
    ([`DerivedState.kt:258-259`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L258-L259)).
    On a `MutableSnapshot` that calls `advance()`
    ([`Snapshot.kt:1005-1009`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1005-L1009)
    and
    [`Snapshot.kt:1188-1204`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1188-L1204)),
    which gives the snapshot a newer number and marks every number between its old and new numbers invalid for itself:

    ```kotlin
    // compose/runtime/runtime, Snapshot.kt
    val previousId = snapshotId
    sync {
        snapshotId = nextSnapshotId.also { nextSnapshotId += 1 }
        openNonGlobalSnapshots = openNonGlobalSnapshots.set(snapshotId)
    }
    invalid = invalid.addRange(previousId + 1, snapshotId)
    ```

    `addRange` sets every number from `previousId + 1` up to but not including the new number
    ([`Snapshot.kt:2747-2755`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2747-L2755)).
    With the snapshot started at 145 and advanced to 150,
    the record's number 146 is marked invalid.
    `readable` and `valid` therefore find no readable record for it,
    even though 146 is now less than 150
    ([`Snapshot.kt:2253-2261`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2253-L2261)
    and
    [`Snapshot.kt:2268-2285`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2268-L2285)):

    ```kotlin
    // compose/runtime/runtime, Snapshot.kt
    return candidateSnapshot != INVALID_SNAPSHOT &&
        candidateSnapshot <= currentSnapshot &&
        !invalid.get(candidateSnapshot)
    ```

    `DerivedSnapshotState.value` then reaches `readError`
    ([`DerivedState.kt:279-292`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L279-L292)
    and
    [`Snapshot.kt:2327-2332`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2327-L2332)),
    which throws the quoted message.
    The number comparison alone is therefore incomplete:
    at the moment the derived state is made,
    146 is
    higher than the new snapshot's 145,
    but after the snapshot advances to 150 the record is still
    unreadable because 146 was put in that snapshot's invalid set.

## Verification

Version under test:
Compose Runtime 1.13.1 (BOM 2026.12.00) and the newer published 1.14.0-alpha03.
Google Maven metadata read on 2027-01-01 lists 1.13.1 as the latest stable line and 1.14.0-alpha03 as
the newest published version.
The same code exists at `androidx-main` commit
[`d7a195c70c7d0cc41b9fb7859318d9448e0f7058`](https://github.com/androidx/androidx/commit/d7a195c70c7d0cc41b9fb7859318d9448e0f7058)
([`DerivedState.kt:85`](https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L85)
and
[`SnapshotState.kt:154`](https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/SnapshotState.kt#L154)).

The harness is a small Kotlin/JVM Gradle project.
Its dependency line is `implementation("androidx.compose.runtime:runtime:$composeVersion")`
with `testImplementation("junit:junit:4.13.2")`,
Kotlin 2.5.0 and JUnit 4.
The one observer,
one derived state,
one snapshot test is:

```kotlin
// DerivedMadeWhileSnapshotStartsTest.kt
package repro

import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.snapshots.Snapshot
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class DerivedMadeWhileSnapshotStartsTest {
    @Test
    fun derivedMadeInApplyObserverThrowsInStartedSnapshot() {
        val input = mutableIntStateOf(0)
        var made: State<Int>? = null
        val observer = Snapshot.registerApplyObserver { _, _ ->
            made = derivedStateOf { input.intValue + 1 }
        }
        input.intValue = 1
        val started = Snapshot.takeMutableSnapshot()
        observer.dispose()
        val error = assertThrows(IllegalStateException::class.java) {
            started.enter { made!!.value }
        }
        assertTrue(error.message!!.contains("Reading a state that was created after the snapshot was taken"))
        started.dispose()
        assertEquals(2, made!!.value)
    }
}
```

Run it in the folder holding the harness build file with:

```sh
# repository-independent harness folder
./gradlew test -PcomposeVersion=1.13.1
./gradlew test -PcomposeVersion=1.14.0-alpha03 --rerun-tasks
```

The measurements on 2027-01-01 on the rented machine gave the same results on 1.13.1 and
1.14.0-alpha03.
The harness's seven tests all passed (the failure cases assert the exception):

- Fails with the quoted exception on both versions:
  `derivedMadeInApplyObserverThrowsInStartedSnapshot`.
- Fails with the quoted exception on both versions:
  `derivedMadeInObserveInApplyObserverThrowsInStartedSnapshot`,
  whose observer creates the derived state inside `Snapshot.observe(readObserver = {})`,
  as measure's `observeReads` does.
- Fails with the quoted exception on both versions:
  `mutableMadeInApplyObserverInGlobalThrowsInStartedSnapshot`,
  because in the global snapshot `mutableStateOf` has only the current-number record.
- Works on both versions:
  `mutableMadeInObserveInApplyObserverReadsInStartedSnapshot`,
  because a mutable state made in the transparent observer snapshot gets the
  `PreexistingSnapshotId` record.
- Works on both versions:
  `derivedWithPreexistingRecordReadsInStartedSnapshotAndStillInvalidates`,
  reading 2 in the started snapshot,
  then 6 after the input changes to 5.
- Works on both versions:
  `mendedDerivedKeepsAnOlderSnapshotsView`,
  which printed older snapshot read 2 while the global snapshot read 10.
- Fails with the quoted exception on both versions:
  `recordNumberBelowTheReadersNumberStillThrows`,
  which printed `record=16 snapshotStartedAt=15 reader=17` and then threw,
  showing that a lower record number is not enough.

## Verified workarounds

Wrap a derived state made in that moment with a first record under `Snapshot.PreexistingSnapshotId`,
before anybody has read it:

```kotlin
// any Compose program, before the first read of the state
fun keptDerivedStateOf(calculation: () -> LayoutInfo): State<LayoutInfo> {
    val state = derivedStateOf(calculation)
    val records = state as StateObject
    records.prependStateRecord(
        records.firstStateRecord.create(Snapshot.PreexistingSnapshotId.toLong()),
    )
    return state
}
```

In this repository the same wrap is `keptLayoutInfo` in
`package/compose-from-slint/cli/support/Items.kt`,
added by commit `7e257c13ca6`.
It uses the public `StateObject` methods and `StateRecord.create(snapshotId)`
([`Snapshot.kt:1383-1391`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1383-L1391)).

Tradeoffs:

- It allocates one extra `ResultRecord` per kept derived state,
  even when no older snapshot reads it.
  The record has `result = Unset` and empty dependencies
  ([`DerivedState.kt:87-98`](https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L87-L98)),
  so it is a fallback record,
  not a cached result.
- An older snapshot that reads the fallback calculates the value in its own view.
  The `mendedDerivedKeepsAnOlderSnapshotsView` test measured that snapshot keeping 2 after the global
  input moved the value to 10;
  that is snapshot isolation,
  not a stale update.
- The helper must wrap the state at creation,
  before its first read.
  It depends on `StateObject.firstStateRecord`,
  `prependStateRecord`,
  `StateRecord.create(snapshotId)`
  and `Snapshot.PreexistingSnapshotId`;
  upstream could change those internals.
- It does not remove the eager recalculation in the apply observer that made the state in the first place.

## What does not work

- Comparing the record's snapshot number with the reading snapshot's number,
  and remaking the derived
  state when `madeIn > Snapshot.current.snapshotId`.
  This was the first fix at commit `162846c820b` in this repository.
  It fails after the reading snapshot advances:
  `advance` puts every number between its old and new
  numbers into its invalid set,
  so a record whose number is lower than the reader's number is still
  unreadable.
  The `recordNumberBelowTheReadersNumberStillThrows` test measured `record=16 snapshotStartedAt=15
  reader=17` on both 1.13.1 and 1.14.0-alpha03 and still threw the quoted exception.
- Creating the derived state without the `PreexistingSnapshotId` record and relying on reading it in
  the global snapshot first does not prevent the failure in the started snapshot;
  the started snapshot
  still lacks a record readable for its view.
- Reusing `mutableStateOf` in the global apply observer as a replacement does not work either:
  `mutableMadeInApplyObserverInGlobalThrowsInStartedSnapshot` failed on both versions.
  In the transparent observer snapshot of the app's measure path,
  `mutableStateOf` works only because
  its constructor adds the `PreexistingSnapshotId` record.

## Upstream filing decision

Nothing was filed in this run.
The `../../.out-of-scope/` folder has no entry for Compose.
Searches on 2027-01-01:

- `gh search issues` against `androidx/androidx` for
  `Reading a state that was created after the snapshot was taken`,
  `created after the snapshot`,
  `derivedStateOf snapshot`,
  `derivedStateOf PreexistingSnapshotId`,
  `takeNewSnapshot derivedStateOf`,
  `apply observer derivedStateOf` and
  `snapshot taken derivedStateOf throws` returned no hits.
  `androidx/androidx` has `has_issues=false`,
  and `.github/ISSUE_TEMPLATE/config.yml` sets
  `blank_issues_enabled: false` and sends reports to `issuetracker.google.com`.
- Google Issue Tracker searches
  `site:issuetracker.google.com "Reading a state that was created after the snapshot was taken" derivedStateOf`
  and `"Reading a state that was created after the snapshot was taken" "derivedStateOf" Compose`
  returned:
  issue 374244484 (duplicate feature request about the error message wording),
  issue 382564799 (the duplicate target),
  issue 346818437 (`State created in a global snapshot cannot be read in other snapshots`,
  closed WAI),
  issue 193006595 (fixed 2021 transparent-snapshot regression),
  and issue 402535073 (`SnapshotStateObserver eager invalidation of derived state in apply observer`,
  assigned,
  backlog P2,
  with triage notes that postponing derived evaluation needs a significant
  refactor).
  None reports this crash or the missing `PreexistingSnapshotId` record in `DerivedSnapshotState`.
- `gh search prs` for `PreexistingSnapshotId` and open PRs for `DerivedSnapshotState` and
  `derivedStateOf snapshot` returned no hits.
  Recent commits on `DerivedState.kt` end at `1bad235b1d16` on 2026-10-15;
  recent commits on `Snapshot.kt` end at `e39660e2867a` on 2026-11-30.
  No work in progress was found.
- Trust and blocklist check at `androidx-main` commit
  `d7a195c70c7d0cc41b9fb7859318d9448e0f7058`:
  `gh search code` for `VOUCHED` in the repository returned no hits;
  `.github/workflows` has no trust or blocklist workflow;
  `CONTRIBUTING.md` lists Compose Runtime as a group accepting GitHub pull requests and asks for a
  conversation on the AOSP issue tracker first;
  `.github/PULL_REQUEST_TEMPLATE.md` requires `Proposed Changes`,
  `Testing` and `Issues Fixed` sections.
  No AI ban was found in the files searched.
  Check the live repository again on the day of posting.

Risk to the poster:
filing puts the poster's account in front of AndroidX maintainers and is the poster's decision.
No trust or blocklist system was found in the checked files,
but absence of one does not remove the
risk that a maintainer judges an agent-assisted report low-effort.

The six-constraint check:

1.  Upstream's fault:
    yes,
    with a nuance.
    `DerivedSnapshotState` creates one record at the current snapshot number,
    while the KDoc of
    `PreexistingSnapshotId` says new state objects' initial records should use it and
    `SnapshotMutableStateImpl` does so in non-global snapshots.
    Issue 346818437 says reading a state created in a later global snapshot is by design,
    which is why
    the report must frame this as a state made inside an apply observer while a snapshot starts,
    not
    as a general request to read future snapshots.
2.  Can upstream fix it:
    yes.
    A first record under `PreexistingSnapshotId` in `DerivedSnapshotState`,
    or deferring the eager
    derived recalculation in `SnapshotStateObserver.recordInvalidation`,
    addresses the chain.
3.  Are they supporting this use case:
    yes.
    The path is reached through public `SnapshotStateObserver.observeReads`,
    `SubcomposeLayout` measure
    and derived states created lazily during measure;
    no documentation forbids it.
4.  Would the repo welcome our contribution:
    yes,
    with requirements.
    Compose Runtime is in the GitHub contribution list,
    but the policy asks for an AOSP issue tracker
    conversation first.
    No AI ban was found in the files searched;
    any filing should disclose assistance.
5.  Will they likely fix it:
    uncertain but possible.
    Issue 402535073 is open and assigned on this exact path but says it needs a significant refactor;
    no maintainer has declined this crash.
6.  Have we prototyped a minimal fix compatible with their architecture:
    partially.
    The consumer-side wrap was compiled and tested on 1.13.1 and 1.14.0-alpha03 and is the same
    record insertion an upstream change would make.
    An upstream fork or disposable clone build was not run,
    so this constraint is not complete.

Do not file as-is.
Missing before any filing:
an upstream source build of the suggested change and its tests in the
Compose runtime project,
the target tracker form fields (component and template for Compose Runtime)
and the poster's own Google account details.
Because constraint 6 is incomplete and issue 402535073 already tracks the eager invalidation,
this draft stays as an auditable record;
filing is not recommended by this run.

~~~text
Title: Compose throws "Reading a state that was created after the snapshot was taken" for a
derivedStateOf made in an apply observer while a snapshot starts

Description:
Compose Runtime 1.13.1 (BOM 2026.12.00) and 1.14.0-alpha03 throw
"Reading a state that was created after the snapshot was taken or in a snapshot that has not yet been applied"
when an apply observer creates a derivedStateOf while Snapshot.takeMutableSnapshot() starts.

Call chain in 1.13.1:
- SubcomposeLayout starts a composition during measure and Recomposer.composing calls
  Snapshot.takeMutableSnapshot:
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Recomposer.kt#L1485-L1499
- GlobalSnapshot.takeNestedMutableSnapshot calls takeNewSnapshot, which numbers the new snapshot
  inside advanceGlobalSnapshot, then calls apply observers:
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2217-L2222
  and
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2195-L2201
- SnapshotStateObserver.recordInvalidation asks isInvalidFor of a derived state; its calculation
  creates another derivedStateOf whose only record carries the global snapshot number:
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/SnapshotStateObserver.kt#L640-L668
  and
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt#L81-L85
- SnapshotMutableStateImpl adds a PreexistingSnapshotId record when made in a non-global snapshot,
  but DerivedSnapshotState does not:
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/SnapshotState.kt#L150-L157
- Reading in the started snapshot advances it with notifyObjectsInitialized; the record number is
  then in that snapshot's invalid set and readable() throws:
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L1188-L1204
  and
  https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/snapshots/Snapshot.kt#L2327-L2332

Reproduction (one apply observer, one derivedStateOf made in it, one snapshot):
Create a Kotlin/JVM test with androidx.compose.runtime:runtime:1.13.1 and JUnit 4:

val input = mutableIntStateOf(0)
var made: State<Int>? = null
val observer = Snapshot.registerApplyObserver { _, _ ->
    made = derivedStateOf { input.intValue + 1 }
}
input.intValue = 1
val started = Snapshot.takeMutableSnapshot()
observer.dispose()
try {
    val error = assertThrows(IllegalStateException::class.java) {
        started.enter { made!!.value }
    }
    assertTrue(error.message!!.contains("Reading a state that was created after the snapshot was taken"))
} finally {
    started.dispose()
}

The same test with Snapshot.observe(readObserver = {}) around derivedStateOf also throws.
mutableStateOf made inside Snapshot.observe in the same observer reads 41 in the started snapshot;
mutableStateOf made in the plain global observer throws.
Prepending ResultRecord(Snapshot.PreexistingSnapshotId) before first read makes the derived state
readable (started snapshot reads 2; after input.intValue = 5 it reads 6; an older open snapshot keeps
2 while the global snapshot reads 10).

Related existing issue: 402535073 (SnapshotStateObserver eager invalidation of derived state in apply
observer). Issue 346818437 is WAI for states created in a global snapshot after a snapshot was taken.

Suggested fix:
In compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/DerivedState.kt:85, give a
new DerivedSnapshotState a record under Snapshot.PreexistingSnapshotId when the current snapshot is
not GlobalSnapshot, matching SnapshotMutableStateImpl at SnapshotState.kt:150-157; or defer the eager
derived recalculation in SnapshotStateObserver.recordInvalidation.
Tests: add a snapshot test that takes a mutable snapshot while an apply observer creates a derived
state and reads it inside the new snapshot; check mutableStateOf behavior in non-global and global
snapshots alongside it.
~~~
