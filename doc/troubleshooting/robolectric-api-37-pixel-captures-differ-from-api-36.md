# Robolectric 4.18.1's API 37 jar reads back colours its API 36 jar does not, so the wiring tests fail at `sdk=37`

Recorded 2026-12-03T01:20:00-05:00 by the round that moved this app's Android build stack to the newest stable
releases (`music-player-android-app-newest-stable-stack-and-target-sdk-37`).

## Symptom

`package/music-player/android-app` renders its real Compose surfaces on the host JVM under Robolectric and reads
colours back with `captureToImage` (`@GraphicsMode(GraphicsMode.Mode.NATIVE)`,
`ui-test-junit4` from the Compose BOM).
With `sdk=37` in `app/src/test/resources/robolectric.properties` and the matching
`org.robolectric:android-all-instrumented:17-robolectric-16653203-i7` on the `robolectricRuntime` configuration,
three wiring classes failed colour assertions that the same code passes on the API 36 jar:

```text
AutoPlaySettingWiringTest > theDarkRowStaysOnTrueBlackWithBothStatesVisible FAILED
    java.lang.AssertionError at AutoPlaySettingWiringTest.kt:373
AutoPlaySettingWiringTest > theSwitchShowsTheStateByThumbPositionAndFill FAILED
    java.lang.AssertionError at AutoPlaySettingWiringTest.kt:314
RowAlignmentWiringTest > theCurrentRowFillReachesThePaneEdgeBesideTheCrease FAILED
    java.lang.AssertionError at RowAlignmentWiringTest.kt:309
SearchPageWiringTest > statusGlyphIsDrawnInOnSecondaryContainer FAILED
    java.lang.AssertionError at SearchPageWiringTest.kt:683
SearchPageWiringTest > glyphsAreDrawnInOnSecondaryContainer FAILED
    java.lang.AssertionError at SearchPageWiringTest.kt:676
SearchPageWiringTest > innerPanelStatusHasTheCircleAtTheContentStart FAILED
    java.lang.AssertionError at SearchPageWiringTest.kt:659
SearchPageWiringTest > resultGlyphSitsInAFortyDpSecondaryContainerCircle FAILED
    java.lang.AssertionError at SearchPageWiringTest.kt:368

1385 tests completed, 10 failed
```

The assertion messages name a theme colour the test painted with and the colour it read back
(ARGB values as the JUnit message prints them):

```text
on: the track is the accent expected:<-4340250> but was:<-5392941>    # 0xffbdc5e6 read as 0xffadb5d3
first pixel expected:<-16711936> but was:<-328966>                    # 0xff00ff00 read as 0xfffafafa
expected:<-2235655> but was:<-328966>                                 # 0xffdde2f9 read as 0xfffafafa
```

`0xfffafafa` is `lightColorScheme`'s own surface,
not any colour those tests put in their scheme,
and `0xffadb5d3` is not a colour of the test scheme either,
so the captures hold pixels the composition never painted there.

Two runs of the same arm do not agree,
which is what makes this a capture problem rather than a wrong expectation.
The same test read the switch track back as `0xff3f4d77` in one run and `0xff3e4d76` in another,
against an expected `0xff445481`;
that shift is about 1/48 of the distance between the two colours.

A full run at `sdk=37` failed 10 of 1,385 tests;
a narrower run of the same three classes at `sdk=37` failed 7 of 48.
The three cases that failed only in the full run (`dividerIsOutlineVariantInLight`,
`dividerIsOutlineVariantInDark`,
`keyboardRingSitsJustInsideARoundedRow`) are in the same class as four that failed in both,
so the set of failing cases is not stable between runs either.

The app's own build and Android Lint are green at the same stack;
only the pixel comparison under the API 37 runtime jar fails.

## Root cause

Not established.
What is measured:

- The difference is selected by the `sdk` value alone.
  Robolectric maps an API level to a runtime jar in
  `DefaultSdkProvider.populateSdks` ([`DefaultSdkProvider.java:78-79`][sdks] at commit
  `5e21663ebd93d360805c8007d18242166efa525a`,
  tag `robolectric-4.18.1`):

  ```java
  knownSdks.put(BAKLAVA, new DefaultSdk(BAKLAVA, "16", "13921718-2", "REL", 21));
  knownSdks.put(CINNAMON_BUN, new DefaultSdk(CINNAMON_BUN, "17", "16653203", "REL", 21));
  ```

  and the artifact name is that tuple joined with `robolectric` and `i` + `PREINSTRUMENTED_VERSION` (`:49`,
  `:132`),
  which yields `android-all-instrumented:16-robolectric-13921718-2-i7` and
  `android-all-instrumented:17-robolectric-16653203-i7`.

- Everything else in those two arms was identical:
  the same application and test sources,
  the same Compose BOM,
  the same Robolectric release (4.18.1),
  the same JDK (Temurin 21.0.13.1+2),
  the same Gradle 9.9.3,
  the same machine,
  and the same test task.
  Only `sdk` in `robolectric.properties` and the one jar on the
  `robolectricRuntime` configuration changed between a green run and a red one.

- The values read back are neither the expected colour nor a stable wrong colour,
  and they differ between runs of the same test,
  so the capture is intermittently taken from a frame that does not hold the finished composition
  (an animation at an intermediate value,
  or a surface not yet painted) rather than from a composition the app built wrongly.

Robolectric 4.18 and 4.18.1 changed how frames reach a capture,
which is where a next investigator should look
(read from the release bodies with `gh release view robolectric-4.18.1 --repo robolectric/robolectric` and the
same command for `robolectric-4.18`):

- 4.18,
  "Force HWUI to draw frames synced within 2ms of each other" (`#11524`) and "Test back to back hwui frames"
  (`#11543`).
- 4.18,
  "Detach PixelCopy canvases before releasing their bitmaps" (`#11596`).
- 4.18.1,
  "advances the system clock by the time spent rendering" (`#11783`),
  and "handles mouse and keyboard input
  when running headless" (`#11750`).

None of those notes names API 37,
and this round did not read the changed code paths in enough depth to say which one,
if any,
produces the difference.
An hypothesis that fits the measured values is that a capture at API 37
returns a frame taken before the composition's animation settled;
it is untested,
and nothing in this document rests on it.

## Verification

Versions under test:

- `org.robolectric:robolectric:4.18.1` (newest stable on Maven Central;
  `4.19-beta-1` is pre-release),
  `org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7` and `:17-robolectric-16653203-i7`,
  both read from `https://repo1.maven.org/maven2/org/robolectric/android-all-instrumented/maven-metadata.xml`
  and `.../org/robolectric/robolectric/maven-metadata.xml` on 2026-12-02.
- `androidx.compose:compose-bom:2026.12.00` (Compose UI 1.13.1,
  Material3 1.5.0).
- `com.android.application` 9.5.3,
  Gradle 9.9.3,
  Temurin JDK 21.0.13.1+2,
  `compileSdk` 37.2,
  `targetSdk` 37.

Harness,
run from the worktree root:

```sh
# the API 37 arm: sdk=37 in robolectric.properties and 17-robolectric-16653203-i7 on robolectricRuntime
mise run //package/music-player/android-app:test:unit
# the same three classes only
mise run //package/music-player/android-app:test:unit -- --tests "*SearchPageWiringTest" \
  --tests "*RowAlignmentWiringTest" --tests "*AutoPlaySettingWiringTest"
# the API 36 arm: sdk=36 and the 16-robolectric-13921718-2-i7 jar
mise run //package/music-player/android-app:test:unit
```

Patterns that work cleanly (API 36,
`sdk=36`,
`16-robolectric-13921718-2-i7`):

- the whole suite,
  `1385 tests completed`,
  0 failures,
  0 errors,
  0 skipped (read from the JUnit XML under `app/build/test-results/testDebugUnitTest/`);
- the three wiring classes alone,
  48 of 48 passing.

Patterns that fail (API 37,
`sdk=37`,
`17-robolectric-16653203-i7`):

- variant A,
  the whole suite:
  `1385 tests completed, 10 failed`,
  the ten named under "Symptom".
- variant B,
  the three classes:
  `48 tests completed, 7 failed`,
  the seven named under "Symptom",
  with `theSwitchShowsTheStateByThumbPositionAndFill` reading `0xff3f4d77` where variant A read `0xff3e4d76`.

Both variants are colour assertions of `captureToImage`;
no non-pixel assertion failed in either.

## Verified workarounds

Keep the unit tests on the API 36 jar and leave the app's `targetSdk` at 37,
which is what `package/music-player/android-app` does now:

```properties
# app/src/test/resources/robolectric.properties
sdk=36
application=android.app.Application
```

with `org.robolectric:android-all-instrumented:16-robolectric-13921718-2-i7` on the `robolectricRuntime` configuration.
The whole suite is then green (`1385 tests completed`,
0 failed),
and the APK still declares `targetSdkVersion='37'` (`aapt2 dump badging app/build/outputs/apk/debug/app-debug.apk`).

Tradeoffs:
the wiring tests render at API 36's framework behaviour,
so a rendering or insets regression that only API 37 introduces is invisible to them.
API 37 behaviour is covered by the on-device instrumented runs instead.
A future session that wants the wiring tests on API 37 needs the capture problem solved first,
and then `sdk=37` plus the 17 jar is a two-line change.

Second,
unverified workaround,
for whoever debugs the capture:
give the composition time to settle before reading
pixels (for example `composeTestRule.mainClock.advanceTimeBy(...)` before `captureToImage`).
It follows from the drift between two runs of one test,
and this round did not run it,
so it is a direction and not a result.

## What does not work

- Pinning the application's Compose stack back to `compose-bom:2026.09.00` with
  `androidx.compose.material3:material3:1.5.0-beta01` while keeping `sdk=37` does not isolate the capture problem.
  That arm failed all 48 cases with a different error,
  in the Compose test rule's input injection:

  ```text
  java.lang.RuntimeException at Espresso.java:18
      Caused by: java.util.concurrent.ExecutionException at FutureTask.java:122
          Caused by: java.lang.RuntimeException at InputManagerEventInjectionStrategy.java:28
              Caused by: java.lang.NoSuchMethodException at Class.java:2850
  ```

  The Compose UI test artifacts of the older BOM carry an Espresso whose `InputManagerEventInjectionStrategy` calls
  a method API 37 removed,
  so a pinned-back Compose stack cannot exercise a click at API 37 at all.
  The same classes pass on that older stack at API 36.
- Treating the failure as an application defect was rejected on the measurements:
  two runs of one test disagree,
  and the pixels read back are colours no test scheme contains.
  No application source was changed for it.

## Upstream filing decision

Nothing was filed,
and the draft in section `Upstream filing decision` is marked do not file as-is.

- `.out-of-scope/` was read (`ls .out-of-scope/`,
  then `rg -il robolectric .out-of-scope/`),
  and no entry covers Robolectric or this failure class.
- Duplicate search,
  2026-12-03:
  `gh search issues --repo robolectric/robolectric "captureToImage"` returned `#8071` (open,
  "Robolectric native graphics times out with captureToImage in Compose",
  which is a timeout,
  not a wrong colour) and `#6756` (closed,
  "Jetpack Compose Screenshot Tooling");
  `gh search issues --repo robolectric/robolectric "API 37"` returned `#11239` (closed,
  "Needed Android Api 37 Support"),
  `#11518` (closed,
  an SDK 37 permission-reporting defect) and `#11620` (closed,
  an `UnsatisfiedLinkError`).
  No open report matches "API 37 jar reads back different pixels".

The 6-constraint check:

1. Is it upstream's fault?
   Unknown,
   and that is the blocker:
   the difference is selected by the jar,
   but this round did not establish that Robolectric is wrong rather than the test's capture timing.
2. Can upstream fix it?
   Probably,
   if the cause is in its HWUI or PixelCopy path.
3. Are they supporting this use case?
   Yes:
   Compose UI testing under native graphics is a documented,
   tested use.
4. Would the repo welcome a contribution?
   Not checked in this round (no `CONTRIBUTING.md` read,
   no trust-list search),
   so this constraint is unverified.
5. Will they likely fix it?
   No signal read.
6. Has a minimal fix been prototyped?
   No. Nothing was built,
   so the constraint fails.

Constraint 6 fails and constraint 1 is open,
so the doc records the finding and files nothing.
A future session that wants to file needs:
a settled mechanism,
a minimal reproduction repository that fails on the asserting step in CI,
the trust-system search and the repository's contribution policy read on the day.

## Status

Unapproved and non-final.
The round that wrote this moved the app's Android stack and measured the two arms,
and it did not establish the root cause:
the mechanism in section `Status` is marked as untested,
one workaround is a direction rather than a result,
and the upstream filing decision rests on constraints 1 and 6 being open.

[sdks]: https://github.com/robolectric/robolectric/blob/5e21663ebd93d360805c8007d18242166efa525a/robolectric/src/main/java/org/robolectric/plugins/DefaultSdkProvider.java#L78-L79
