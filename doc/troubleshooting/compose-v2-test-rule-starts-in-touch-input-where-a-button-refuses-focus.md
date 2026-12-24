# Compose's v2 test rule starts in touch input, where `requestFocus` on a Material button does nothing

## Symptom

A Robolectric wiring test calls `requestFocus()` on a `TextButton` or `IconButton` under
`androidx.compose.ui.test.junit4.v2.createComposeRule`,
and focus stays where it was.
No error is thrown;
the test fails later,
on whatever the focus was to change.
In the music player this read as `a pill whose Undo control holds focus schedules no expiry`,
with the message's expiry never cleared.
The same test passed under the older `createComposeRule`,
which made the queued dispatcher of the v2 rule look like the cause.
It is not.

## Root cause

The v2 rule starts each test in touch input.
[`ComposeUiTestConfig`](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui-test/src/commonMain/kotlin/androidx/compose/ui/test/ComposeUiTestConfig.kt#L66) defaults to it:

```kotlin
// compose/ui/ui-test, ComposeUiTestConfig.kt
inputMode: InputMode = InputMode.Touch,
```

and the rule
[applies it to the instrumentation](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui-test/src/androidMain/kotlin/androidx/compose/ui/test/ComposeUiTest.android.kt#L835-L842) with `setInTouchMode(true)`.

A clickable is focusable only when the system says so,
which in Compose means
[not in touch input](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui/src/commonMain/kotlin/androidx/compose/ui/focus/Focusability.kt#L80):

```kotlin
// compose/ui/ui, Focusability.kt
with(node) { currentValueOf(LocalInputModeManager).inputMode != InputMode.Touch }
```

A node made with `Modifier.focusable()` takes focus in both,
so such nodes still answer `requestFocus()`.

On a device,
a person who presses Tab leaves touch mode before the app sees the key:
`ViewRootImpl`
[checks each key for that](https://github.com/aosp-mirror/platform_frameworks_base/blob/1cdfff555f4a21f71ccc978290e2e212e2f8b168/core/java/android/view/ViewRootImpl.java#L9060-L9095),
and Tab is one of its [navigation keys](https://github.com/aosp-mirror/platform_frameworks_base/blob/1cdfff555f4a21f71ccc978290e2e212e2f8b168/core/java/android/view/ViewRootImpl.java#L9026-L9043).
Keys a Compose test injects do not pass through `ViewRootImpl`.

## Verification

Compose UI 1.13.1 (BOM 2026.12.00),
Robolectric 4.18.1,
on 2026-12-23,
with the music player's host and its Undo message:

- v2 rule:
  input mode `Touch`;
  `requestFocus()` on Undo left focus on the host root.
- v2 rule after `requestInputMode(InputMode.Keyboard)`:
  the same call focused Undo.
- old rule:
  input mode `Keyboard` from the start;
  the call focused Undo.

The linked sources are the newest of each repository on that day,
not the released versions;
the released Compose sources and the Android 37.2 sources on this machine read the same.

The harness that stays is
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/FeedbackPillHoldWiringTest.kt`,
run with `./gradlew :app:testDebugUnitTest --tests '*.FeedbackPillHoldWiringTest'`.

## Verified workarounds

Switch to keyboard input before asking a button for focus,
then walk there with Tab:

```kotlin
// inside setContent
inputModes = LocalInputModeManager.current
// after the content is up
composeTestRule.runOnIdle { inputModes.requestInputMode(InputMode.Keyboard) }
composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
```

Tradeoff:
the test states the switch out of touch mode itself,
so it does not show that Android makes it on a real key.
Only a device or emulator shows that.

## What does not work

- Waiting longer (`waitForIdle`,
  `waitUntil`):
  the focus request was refused,
  not queued.
- Going back to the old rule:
  it is deprecated,
  and its inline dispatcher can crash these tests with a lost composition scope.

## Upstream filing decision

Nothing to file.
No `.out-of-scope/` entry covers Compose.
No tracker search was run,
since the behavior is the documented default.

1. Upstream's fault:
   no;
   the default is documented in the configuration's own text.
2. Can upstream fix it:
   there is nothing to fix.
3. Supported use case:
   yes,
   through the input mode of the configuration or `requestInputMode`.
4. Would a contribution be welcome:
   not examined,
   as nothing is offered.
5. Likely to be fixed:
   not applicable.
6. Prototype:
   none,
   as there is no defect.
