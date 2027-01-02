# Compose Runtime 1.13.1 loses a change for a scope that reads plain and derived states together

Unapproved and non-final (`SGO`).
Written by Pi on 2027-01-02;
no reviewer from another vendor has read this entry.
Open:
the minimal upstream fix in the draft was not built or tested,
and the draft is not fileable.

## Symptom

A listener does not see a change drawn
when a composable scope reads a plain `State` beside `derivedStateOf` states
and another composable writes a state while composing.

In the music player after Search,
the song list stayed hidden.
The review of 2026-12-31 measured with reflection
that the scope's tracked value of its derived `visible` was `true`,
and that the scope had not been composed since it was `false`.

The test in section Verification shows the loss with Compose alone.
The reading scope last drew `hidden` from a plain `mutableStateOf(false)`,
a derived state that stays `0`,
and a derived state that answers `hidden` or `shown`.
A sibling composable writes the changing derived state's source and then the plain state while composing.
The reading scope composes once,
still draws `hidden` and keeps `false`,
and misses the change.
A second scope that reads only the changing derived state composes again and draws `shown`.

The shapes that meet the loss:

- A reading scope reads a plain state
  and a derived state whose value it tracks in the same scope.
- A writing composable writes the plain state while composing,
  after writing a state that changes another derived state the reading scope reads.
- The derived state fed by the plain state keeps its value equal,
  and `insertIfMissing` replaces the plain state's unconditional invalidation with that derived state's.

## Root cause

The version under test is `androidx.compose.runtime:runtime-android:1.13.1`.
The source citations use the GitHub mirror pinned at commit
[`eedda75f7a05b2d6573cf135ba734aefe1e2e2cd`](https://github.com/androidx/androidx/commit/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd).
That commit's `GapComposer.kt`,
`Composition.kt`,
`RecomposeScopeImpl.kt`,
`Recomposer.kt`,
`DerivedState.kt`,
`SnapshotState.kt` and `ComposeRuntimeFlags.kt` have the same git blob hashes
as the files unpacked from `runtime-android-1.13.1-sources.jar`.
The runtime creates `GapComposer` because `isLinkBufferComposerEnabled` is `false` by default
([`Composition.kt:662-685`][composition-create],
[`ComposeRuntimeFlags.kt:27`][runtime-flags]).

1.  A scope's reads are recorded against the state it read.
    `recordReadOf` adds the scope to `observations` for the read value;
    for a `DerivedState` it also records each dependency in `indirectStates`
    and stores the derived state's current value in the scope
    ([`Composition.kt:1163-1191`][composition-read],
    [`RecomposeScopeImpl.kt:315-321`][scope-invalid]).

    ```kotlin
    // compose/runtime/runtime, Composition.kt:1178-1188
    if (value is DerivedState<*>) {
        val record = value.currentRecord
        indirectStates.removeScope(value)
        record.dependencies.forEach { dependency, _ ->
            if (dependency is StateObjectImpl) {
                dependency.recordReadIn(ReaderKind.Composition)
            }
            indirectStates.add(dependency, value)
        }
        scope.recordDerivedStateValue(value, record.currentValue)
    }
    ```

2.  `Invalidation.instances` says that `null` means unconditional invalidation
    ([`GapComposer.kt:198-208`][gapcomposer-invalidation]):

    ```kotlin
    // compose/runtime/runtime, GapComposer.kt:198-208
        /**
         * The instances invalidating the scope. If this is `null` or empty then the scope is
         * unconditionally invalid. If it contains instances it is only invalid if at least on of the
         * instances is changed. This is used to track `DerivedState<*>` changes and only treat the
         * scope as invalid if the instance has changed.
         *
         * Can contain a [ScatterSet] of instances, single instance or null.
         */
        var instances: Any?,
    ) {
        fun isInvalid(): Boolean = scope.isInvalidFor(instances)
    ```

3.  When a state is written during composition,
    `Recomposer.writeObserverOf` calls `composition.recordWriteOf(value)`
    ([`Recomposer.kt:1475-1500`][recomposer-observer]).
    `recordWriteOf` first reports the written state to `invalidateScopeOfLocked`
    and then every derived state recorded under that state in `indirectStates`
    ([`Composition.kt:1204-1225`][composition-write]):

    ```kotlin
    // compose/runtime/runtime, Composition.kt:1218-1225
    override fun recordWriteOf(value: Any) =
        synchronized(lock) {
            invalidateScopeOfLocked(value)

            // If writing to dependency of a derived value and the value is changed, invalidate the
            // scopes that read the derived value.
            indirectStates.forEachScopeOf(value) { invalidateScopeOfLocked(it) }
        }
    ```

    `invalidateChecked` calls `tryImminentInvalidation` while the composition is composing.
    `GapComposer.tryImminentInvalidation` checks `isComposing && location >= reader.currentGroup`
    and calls `invalidations.insertIfMissing(location, scope, instance)`
    ([`GapComposer.kt:1997-2008`][gapcomposer-imminent]).
    The Recomposer reaches the same helper when it replays a previous composition's writes through `prepareCompose`
    ([`Recomposer.kt:1346-1356`][recomposer-recompose],
    [`GapComposer.kt:2580-2588`][gapcomposer-prepare]).

4.  `insertIfMissing` merges a second reason into an existing invalidation
    ([`GapComposer.kt:3300-3337`][gapcomposer-insert]).
    A plain state is not an `IndirectState`,
    so its write sets `invalidation.instances = null`
    ([`GapComposer.kt:3333-3335`][gapcomposer-insert]).
    Then `recordWriteOf` reports the derived state fed by that plain state.
    It is an `IndirectState`,
    and `oldInstance` is `null`,
    so [`GapComposer.kt:3321-3323`][gapcomposer-insert] writes `invalidation.instances = instance`:

    ```kotlin
    // compose/runtime/runtime, GapComposer.kt:3319-3335
            if (instance is IndirectState<*>) {
                when (val oldInstance = invalidation.instances) {
                    null -> {
                        invalidation.instances = instance
                    }
                    is MutableScatterSet<*> -> {
                        @Suppress("UNCHECKED_CAST")
                        oldInstance as MutableScatterSet<Any?>
                        oldInstance.add(instance)
                    }
                    else -> {
                        invalidation.instances = mutableScatterSetOf(oldInstance, instance)
                    }
                }
            } else {
                invalidation.instances = null
            }
    ```

    The scope that read both the plain state and that derived state is now invalid only if the derived state changed.
    `CompositionImpl.invalidateChecked` guards the same merge on its pending map:
    it refuses to add a conditional instance when the scope is already `ScopeInvalidated`
    ([`Composition.kt:1485-1497`][composition-checked]):

    ```kotlin
    // compose/runtime/runtime, Composition.kt:1485-1497
                        if (instance == null) {
                            // invalidations[scope] containing ScopeInvalidated means it was invalidated
                            // unconditionally.
                            invalidations.set(scope, ScopeInvalidated)
                        } else if (instance !is IndirectState<*>) {
                            // If observer is not set, we only need to add derived states to
                            // invalidation, as regular states are always going to invalidate.
                            invalidations.set(scope, ScopeInvalidated)
                        } else {
                            if (!invalidations.anyScopeOf(scope) { it === ScopeInvalidated }) {
                                invalidations.add(scope, instance)
                            }
                        }
    ```

5.  `GapComposer.recomposeToGroupEnd` tests `firstInRange.isInvalid()`
    ([`GapComposer.kt:1671`][gapcomposer-recompose]),
    which calls `scope.isInvalidFor(instances)`
    ([`GapComposer.kt:198-208`][gapcomposer-invalidation]).
    When `instances` is a single `IndirectState`,
    `isInvalidFor` asks its `checkStateInvalidatedConditionally`
    and compares the derived state's current value with the value stored by `recordDerivedStateValue`
    ([`RecomposeScopeImpl.kt:335-363`][scope-invalid]):

    ```kotlin
    // compose/runtime/runtime, RecomposeScopeImpl.kt:335-355
        fun isInvalidFor(instances: Any? /* State | ScatterSet<State> | null */): Boolean {
            // If a non-empty instances exists and contains only derived state objects with their
            // default values, then the scope should not be considered invalid. Otherwise the scope
            // should if it was invalidated by any other kind of instance.
            if (instances == null) return true
            val trackedDependencies = trackedDependencies ?: return true

            return when (instances) {
                is IndirectState<*> -> {
                    instances.checkStateInvalidatedConditionally(trackedDependencies)
                }
                is ScatterSet<*> -> {
                    instances.isNotEmpty() &&
                        instances.any {
                            it !is IndirectState<*> ||
                                it.checkStateInvalidatedConditionally(trackedDependencies)
                        }
                }
                else -> true
            }
        }
    ```

    A derived state that stayed equal makes `isInvalidFor` return `false`.
    `GapComposer` then skips `scope.compose(this)` and calls `scope.rereadTrackedInstances()`
    ([`GapComposer.kt:1706-1722`][gapcomposer-recompose]):

    ```kotlin
    // compose/runtime/runtime, GapComposer.kt:1706-1722
                } else {
                    // If the invalidation is not used restore the reads that were removed when the
                    // the invalidation was recorded. This happens, for example, when on of a derived
                    // state's dependencies changed but the derived state itself was not changed.
                    invalidateStack.push(scope)
                    val observer = observerHolder.current()
                    if (observer != null) {
                        try {
                            observer.onScopeEnter(scope)
                            scope.rereadTrackedInstances()
                        } finally {
                            observer.onScopeExit(scope)
                        }
                    } else {
                        scope.rereadTrackedInstances()
                    }
                    invalidateStack.pop()
                }
    ```

6.  `rereadTrackedInstances` walks the scope's tracked instances
    and calls `owner.recordReadOf(value)` for each
    ([`RecomposeScopeImpl.kt:365-382`][scope-reread]).
    `recordRead` returns `false` while `rereading` is set
    ([`RecomposeScopeImpl.kt:301-313`][scope-invalid]),
    so `recordReadOf` runs its `!alreadyRead` branch and stores the newest value of every derived state
    through `recordDerivedStateValue` ([`Composition.kt:1178-1188`][composition-read]).
    A change reported a moment later compares equal to that newest value,
    and the scope never composes.

7.  The test shows this loss with Compose alone.
    The reading scope reads the plain state `plain`,
    the derived state `unchanged` that stays `0`,
    and the derived state `changes` that answers `hidden` or `shown`.
    A sibling `StateWriter` reads `trigger` and,
    while composing,
    writes `other` (which `changes` reads) and then `plain`.
    `other` records `changes` as the scope's invalidation instance,
    `plain` replaces it with `null`,
    and `unchanged` replaces `null` with itself.
    The scope is skipped,
    `rereadTrackedInstances` stores `changes` as `shown`,
    and the scope stays at its first composition with `hidden` and `false`.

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

`package/compose-from-slint/compose-support/support/src/test/kotlin/screensonce/runtime/ComposePlainAndDerivedStateScopeTest.kt`
holds the two Compose cases.
Run them with the package task's Gradle command:

```sh
# package/compose-from-slint/compose-support
cd package/compose-from-slint/compose-support
../../music-player/android-app/gradlew :support:testDebugUnitTest \
  --tests "screensonce.runtime.ComposePlainAndDerivedStateScopeTest" \
  --no-daemon --console=plain
```

Output while Compose 1.13.1 is in use:

```text
# output of the Gradle test task
ComposePlainAndDerivedStateScopeTest > aScopeReadingOnlyTheChangedDerivedStateComposes PASSED
ComposePlainAndDerivedStateScopeTest > aScopeReadingPlainAndDerivedStatesLosesItsChange PASSED
BUILD SUCCESSFUL in 22s
```

`aScopeReadingPlainAndDerivedStatesLosesItsChange` passes while the loss is there.
When Compose mends the merge,
the scope composes again and its assertions fail with the message:

```text
# assertion message in ComposePlainAndDerivedStateScopeTest.kt
when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go
```

### Patterns that fail

- A scope that reads a plain state,
  a derived state fed by it whose value stays equal,
  and a derived state fed by another plain state that changes,
  while a sibling scope writes the second plain state and then the first plain state during composition:
  the scope composes once and keeps `hidden` and `false`.

### Patterns that work cleanly

- A scope that reads only the derived state that changes
  (`aScopeReadingOnlyTheChangedDerivedStateComposes`) composes a second time and draws `shown`.

### Shapes that did not reproduce the loss

- Writing `plain` in the reading scope's own parent composable,
  with or without the changing derived state,
  made the reading scope compose again in a probe.
  The committed test therefore writes from a sibling composable.
- Writing `plain` in a sibling while the changing state changed before the frame also composed the reader.
  The committed test writes the changing derived state's source before `plain` in the same composition.

## Verified workarounds

### Let a derived state count as changed for every part being composed

The loss needs a derived state that Compose judges to be unchanged.
A derived state made with `neverEqualPolicy()` is never judged so:
`isInvalidFor` answers that it changed,
and the scope composes,
whatever other reason was dropped.

`KeptValue` in `package/compose-from-slint/cli/support/KeptDerivedState.kt` does this for every kept size and every `visible`.
It holds the value in one derived state with `structuralEqualityPolicy()`,
which layouts read,
and hands it to parts being composed through a second one with `neverEqualPolicy()`.
`SlintLayoutReads.isReading` tells the two readers apart.

Verified on 2027-01-02 in the player.
Without it,
the label of the template field stayed on the left in right-to-left reading
(`TemplateEditorAlignmentWiringTest.theFieldLabelStandsAtTheStartEdgeInRightToLeft`);
with it,
the test is green,
and `WholeWindowScrollCountsWiringTest`,
which counts compositions while the song list scrolls,
is green too.

Tradeoffs:
a part that reads such a value composes again when anything behind the value changes,
also when the value comes out equal.
Each value that is read while composing costs a second derived state.
The reader has to be known,
so a layout must read inside `SlintLayoutReads.whileReading`;
one that forgets this is measured more often than needed,
and nothing is lost.

### Isolate the plain state in a scope of its own

`package/compose-from-slint/cli/support/Drawing.kt:463-485` reads only `state.visible.value` in `SlintComponent`
and hands the boolean to `SlintComponentShownOrHidden`.
The second case in the test shows a derived-only scope composing again after the change.

```kotlin
// package/compose-from-slint/cli/support/Drawing.kt:477-485
@Composable
fun SlintComponent(
    state: ItemState,
    modifier: Modifier = Modifier,
    // The written children, or null for a component that has none and only draws itself.
    content: (@Composable () -> Unit)? = null,
) {
    SlintComponentShownOrHidden(state = state, shown = state.visible.value, modifier = modifier, content = content)
}
```

Tradeoffs:
the component gains a composable function and a boolean parameter,
and only the split scope is protected;
any other scope that reads a plain state beside a derived state remains exposed to the same downgrade.

## What does not work

- Upgrading to `androidx.compose.runtime:runtime-android:1.14.0-alpha03`,
  the newest version on Google Maven on 2027-01-02,
  does not change the code path.
  Its `GapComposer.kt` has the same git blob hash as `androidx-main`,
  and `insertIfMissing` still writes `invalidation.instances = instance` in the `null ->` branch.
  This was read from the source jar;
  no run against `1.14.0-alpha03` was made.
- Isolating one state does not protect the next part.
  After `visible` had a scope of its own,
  the template field stayed too low for its text and its label stayed on the wrong side,
  for the same reason.
- Reading the plain state before the derived state does not avoid the loss.
  The test reads the plain state first and still loses the change.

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

Searches run on 2027-01-02 before the GitHub search rate limit was reached:

- `gh search issues` and `gh search prs` on `androidx/androidx` for `insertIfMissing`,
  `Invalidation instances`,
  `rereadTrackedInstances`,
  `derivedStateOf plain state invalidation`,
  `loses a change derived state`,
  `ScopeInvalidated insertIfMissing`,
  `written during composition derivedStateOf`,
  `invalidation loses plain state`,
  `insertIfMissing invalidation` and `state written during composition misses recompose`,
  in open and closed state:
  no hit.
- A later query,
  `derivedStateOf not recomposing plain state`,
  answered `HTTP 403: API rate limit exceeded` for `gh search issues` and `gh search prs`.
- Web search for `site:issuetracker.google.com Compose Runtime insertIfMissing derivedStateOf invalidation plain state 1.13.1`
  and for `Compose runtime derivedStateOf invalidation overwritten by plain state insertIfMissing GapComposer`:
  no report of this fault.
  The nearest hits are other bugs:
  issue `481750019` (nested `derivedStateOf` with `structuralEqualityPolicy`,
  fixed in `1.11.0-beta02`),
  issue `236618362` (derived state observations removed from a scope,
  fixed in `1.3.0`),
  and issue `402535073` (`SnapshotStateObserver` eager invalidation in an apply observer,
  assigned and backlogged).

The Android Issue Tracker is the place `androidx/androidx` sends bug reports.
Its new-issue form at [component 192731 template 842428][android-issue-tracker] redirects to Google sign-in,
so the live form fields were not readable without an account.
The GitHub repository reports `has_issues: false`,
and its issue template config keeps blank issues off
([`.github/ISSUE_TEMPLATE/config.yml:1`][androidx-issue-config]).

### Work in progress

- The newest commit touching `GapComposer.kt` on `androidx-main` was `18b3b3fa5d07` of 2026-11-17,
  "Fix dropped forget in tail slots after keyed group".
  `androidx-main` still holds `null -> invalidation.instances = instance` in `insertIfMissing`,
  and `Composition.kt` still holds the `anyScopeOf(scope) { it === ScopeInvalidated }` guard.
- Google Maven's runtime metadata of 2026-12-16 lists `1.14.0-alpha03` as the newest version.
  That release's source jar has the same `GapComposer.kt` blob hash as `androidx-main`,
  so `insertIfMissing` is unchanged there.
- No open or draft pull request touching these functions was found by the searches recorded in section Duplicate search.

### The six constraints

1.  Upstream's fault?
    Yes.
    `CompositionImpl.invalidateChecked` keeps an unconditional `ScopeInvalidated` invalidation from being turned
    conditional ([`Composition.kt:1485-1497`][composition-checked]),
    while `GapComposer.insertIfMissing` replaces `null` with the derived state
    ([`GapComposer.kt:3316-3335`][gapcomposer-insert]).
    The result is a skipped scope with the newest derived value stored.
2.  Can upstream fix it?
    Yes.
    Keeping `null` unconditional in `insertIfMissing`,
    as `invalidateChecked` does,
    is a local change in one function.
3.  Are they supporting this use case?
    Yes.
    `derivedStateOf` is public API for a state computed from other states,
    and reading it beside a plain state in one composable is ordinary Compose code.
4.  Would the repository welcome our contribution?
    Partly.
    [`README.md:22-37`][androidx-readme] lists Compose Runtime among accepted contributions
    and says a bug fix needs a corresponding bug report in the Android Issue Tracker.
    [`CONTRIBUTING.md:123-125`][androidx-contributing] asks for a related issue,
    and its pull request conventions ask for `Test:` and `Fixes:` stanzas
    ([`CONTRIBUTING.md:174-189`][androidx-contributing-pr],
    [`PULL_REQUEST_TEMPLATE.md:1-13`][androidx-pr-template]).
    No AI-filing ban was found in the files read.
    No trust or blocklist system was searched for across the whole repository,
    so the poster should check the live repository before filing.
5.  Will they likely fix it?
    Not established.
    No report and no maintainer statement about this behavior was found,
    and the code path is unchanged on `androidx-main` and in `1.14.0-alpha03`.
6.  Has a minimal fix been prototyped?
    No,
    not verified.
    The draft in section The draft,
    do not file as-is keeps `null` unconditional,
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
Title: Compose Runtime 1.13.1 loses a change for a scope that reads plain and derived states together

Component: Compose Runtime (component 192731, template 842428)
Version: androidx.compose.runtime:runtime-android:1.13.1 (compose-bom 2026.12.00)

Steps to reproduce:

1. A composable scope reads a plain mutableStateOf(false),
   a derivedStateOf { plain.value; 0 } that stays equal,
   and a derivedStateOf { if (other.value) "shown" else "hidden" }.
2. A sibling composable reads a trigger state and, while composing, writes other.value = true
   and then plain.value = true.
3. Compose the trigger change and wait for the frame.

Expected: the reading scope composes again and draws "shown" and true.

Actual: the reading scope composes once and keeps "hidden" and false.
A second scope that reads only the changing derived state composes again and draws "shown".

The committed reproduction is ComposePlainAndDerivedStateScopeTest.kt
in package/compose-from-slint/compose-support/support/src/test/kotlin/screensonce/runtime.
The standalone reproduction repository and CI workflow for this report were not created.

Source trace:

- Invalidation.instances is null for unconditional invalidation
  (GapComposer.kt:198-208 at eedda75f7a05b2d6573cf135ba734aefe1e2e2cd).
- recordWriteOf reports the written state, then each derived state recorded under it
  (Composition.kt:1218-1225).
- insertIfMissing replaces a null instance with a later IndirectState
  (GapComposer.kt:3321-3323).
- CompositionImpl.invalidateChecked refuses to add a conditional instance when the scope is already ScopeInvalidated
  (Composition.kt:1485-1497).
- isInvalidFor compares the derived state with its stored value (RecomposeScopeImpl.kt:335-355),
  and recomposeToGroupEnd skips composition and calls rereadTrackedInstances when it is false
  (GapComposer.kt:1706-1722).
- rereadTrackedInstances calls recordReadOf, which stores the newest derived value
  (RecomposeScopeImpl.kt:365-382, Composition.kt:1178-1188).

Suggested fix:

In GapComposer.insertIfMissing, leave invalidation.instances as null when it is already null,
as CompositionImpl.invalidateChecked keeps ScopeInvalidated:

    if (instance is IndirectState<*>) {
        when (val oldInstance = invalidation.instances) {
            null -> {
                // The scope is already unconditionally invalid; keep that reason.
            }
            is MutableScatterSet<*> -> {
                @Suppress("UNCHECKED_CAST")
                oldInstance as MutableScatterSet<Any?>
                oldInstance.add(instance)
            }
            else -> {
                invalidation.instances = mutableScatterSetOf(oldInstance, instance)
            }
        }
    } else {
        invalidation.instances = null
    }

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
- The GitHub duplicate search stopped when `gh search` answered a rate limit.
- The music player's reflection measurement is quoted from the 2026-12-31 review
  and was not re-run in this task.

[composition-create]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Composition.kt#L662-L685
[composition-read]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Composition.kt#L1163-L1191
[composition-write]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Composition.kt#L1204-L1225
[composition-checked]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Composition.kt#L1485-L1497
[gapcomposer-invalidation]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/GapComposer.kt#L191-L209
[gapcomposer-insert]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/GapComposer.kt#L3300-L3337
[gapcomposer-imminent]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/GapComposer.kt#L1997-L2008
[gapcomposer-recompose]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/GapComposer.kt#L1671-L1722
[gapcomposer-prepare]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/GapComposer.kt#L2580-L2588
[recomposer-recompose]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Recomposer.kt#L1346-L1356
[recomposer-observer]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/Recomposer.kt#L1475-L1500
[scope-invalid]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/RecomposeScopeImpl.kt#L301-L363
[scope-reread]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/RecomposeScopeImpl.kt#L365-L382
[runtime-flags]: https://github.com/androidx/androidx/blob/eedda75f7a05b2d6573cf135ba734aefe1e2e2cd/compose/runtime/runtime/src/commonMain/kotlin/androidx/compose/runtime/ComposeRuntimeFlags.kt#L27
[androidx-readme]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/README.md#L22-L37
[androidx-contributing]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/CONTRIBUTING.md#L123-L125
[androidx-contributing-pr]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/CONTRIBUTING.md#L174-L189
[androidx-issue-config]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/.github/ISSUE_TEMPLATE/config.yml#L1
[androidx-pr-template]: https://github.com/androidx/androidx/blob/d7a195c70c7d0cc41b9fb7859318d9448e0f7058/.github/PULL_REQUEST_TEMPLATE.md#L1-L13
[android-issue-tracker]: https://issuetracker.google.com/issues/new?component=192731&template=842428
