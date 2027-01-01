# Compose 1.13.1 reuses a typeface made at another font scale when a font's optical size is a text-size unit, making Android text widths depend on earlier tests

Unapproved and non-final (`SGO`).
Written by Pi on 2027-01-01;
no reviewer from another vendor has read this entry.

## Symptom

In the Android app's whole Robolectric unit suite,
four tests of `RobotoFlexTextWiringTest` failed depending on which classes ran earlier in the same process:

- `aChosenRailCellTurnsBoldWithoutChangingItsWidth` read 30 for a width that is 29.
- `drawnBodyTextIsAsWideAsSlint` read 59 for the 64 Slint draws.
- `aSearchMatchInALatinAccentedNameKeepsItsWidth` read 360 for the plain context width 358.
- `aSearchMatchInAGreekNameKeepsItsWidth` read 336 for the plain context width 334.

The class alone was green.
So was the class after `ModeControlFirstFrameWiringTest` without its `atLargestText` cases.
After one test method that calls `RuntimeEnvironment.setFontScale(2f)`,
`ModeControlFirstFrameWiringTest#onTheCoverAtLargestText`,
`RobotoFlexTextWiringTest` ran red in one process.
`RuntimeEnvironment.getFontScale()` and the application resources read 1.0 again in the next test;
the wrong width came from a cached typeface,
not from a stale text scale.

## Root cause

Compose resolves a `FontVariation.opticalSizing(textSize)` setting after its cache lookup.
[`FontVariation.SettingTextUnit.toVariationValue`](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui-text/src/commonMain/kotlin/androidx/compose/ui/text/font/FontVariation.kt#L180-L184)
returns `value.value * density.fontScale`,
and the Android loader turns that into the variation string with
[`toAndroidString`](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui-text/src/androidMain/kotlin/androidx/compose/ui/text/font/PlatformFontVariationSettings.android.kt#L30-L37)
using the application context's `Density`.

The typeface cache is global and keyed by the unresolved `Font`:
[`FontFamilyResolverImpl`](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui-text/src/commonMain/kotlin/androidx/compose/ui/text/font/FontFamilyResolver.kt#L25-L31)
defaults to `GlobalAsyncTypefaceCache`,
[`AndroidFontLoader.cacheKey`](https://github.com/androidx/androidx/blob/4e07be953c607f0a7e2f47d5137731b92baf7d2e/compose/ui/ui-text/src/androidMain/kotlin/androidx/compose/ui/text/font/AndroidFontLoader.android.kt#L31-L62)
is always `null`,
and the `Font` still holds `SettingTextUnit(opsz, 14.sp)` before density resolves it.
Loading at font scale 2 stores a typeface with `opsz` 28 under the key for `14.sp`.
A later load at font scale 1 finds that key and reuses `opsz` 28 while the text is drawn at 14 sp.
Robolectric resets the font scale between tests but keeps static caches in the shared sandbox,
so any earlier test calling `RuntimeEnvironment.setFontScale` changes later tests' widths.

The same cache survives an Android configuration change in one app process,
so a user who changes the system text size and reopens the app could see letters at the previous optical size.

## Verification

Compose UI 1.13.1 (Compose BOM 2026.12.00),
Robolectric 4.18.1,
API 36 jar,
in
`package/music-player/android-app`.
The order test is
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/RobotoFlexTextScaleCacheWiringTest.kt`:
`aDrawsBodyTextAtLargestTextScale` sets font scale 2 and draws body text,
then `bDrawsBodyTextAtTheSlintWidthAfterTheLargestTextScale` draws the same text at scale 1 and asserts width 64.
With the pre-fix app sources it failed with `expected:<64> but was:<59>`.
With the fix in `RobotoFlexFont.kt`,
both methods pass.
The failing log is `keep/scale-red.log` in the run's scratch folder.

The fix makes every handwritten style resolve its optical size axis before creating the `Font`:
`robotoFlexFamily` takes the composition `Density`,
computes `fontSize.toDp().value`,
and uses `FontVariation.Setting("opsz", opticalSize)`,
a float setting whose cache key contains the resolved value.
`playerTheme`,
`emphasisedTextStyle` and `scaledTextStyle` then remember their family by density as well.

## What does not work

- Only changing the layout's `LocalDensity` without changing the application resources does not reproduce it,
  because `AndroidFontLoader` reads the application context's density and font scale when it resolves `sp`.
- Resetting `RuntimeEnvironment.setFontScale(1f)` after the first test does not clear the global typeface cache;
  the cache key still holds `14.sp`.

## Upstream filing decision

Do not file in this run.
The cache-key behavior is Compose's and can be fixed by putting the resolved density or font scale in the cache key,
but the app fix at our boundary already removes the stale reuse;
no duplicate search or upstream prototype was run within this run's time limit.
