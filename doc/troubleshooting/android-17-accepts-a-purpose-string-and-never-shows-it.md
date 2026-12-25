# Android 17 (API 37.2): an app with `android:purposeString` installs, and the permission dialog never shows the text

Written by Claude from the evidence of a trial made on 2026-12-24;
unapproved.

## Symptom

An app declares why it wants a permission:

```xml
<!-- AndroidManifest.xml of the trial app -->
<uses-permission android:name="android.permission.POST_NOTIFICATIONS" android:purposeString="@string/purpose_n"/>
<uses-permission android:name="android.permission.READ_MEDIA_AUDIO" android:purposeString="@string/purpose_a"/>
```

It builds and installs,
and the system's dialog is the same as without the attribute:
"Allow <app> to send you notifications?"
with `Allow` and `Don't allow`,
and no text of the app's.

## Root cause

The SDK declares the attribute behind a feature flag.
`platforms/android-37.2/data/res/values/attrs_manifest.xml` of SDK platform 37.2 revision 2,
in the comment before the attribute:

```xml
<!-- attrs_manifest.xml, lines 2726 to 2736 (excerpt) -->
<!-- Optional: The resource ID for the purpose string. [...] This string may appear in the runtime
     permission grant dialog [...]
     @FlaggedApi(android.permission.flags.Flags.FLAG_PPD_MANIFEST_ENABLED)-->
<attr name="purposeString" format="reference" />
```

"May appear" is all the text promises.
In the emulator image
(`google_apis_playstore_ps16k` 37.2 revision 7,
build `CP41.260831.015`)
the flag's method in `framework.jar` returns false,
as `dexdump -d` prints it:

```text
# framework.jar, class com.android.internal.hidden_from_bootclasspath.android.permission.flags.Flags
ppdManifestEnabled:()Z
  |0000: const/4 v0, #int 0 // #0
  |0001: return v0
```

`framework.jar` calls that method in three places
(which methods those are was not recorded),
and the dex of the permission dialog's app (PermissionController) holds no reference to
`requestedPermissionsPurposes` or `getPurposeStringResource`.
So in this image nothing in the dialog's app asks for the text.

## Verification

Versions tried:
Android 17 QPR2 (API 37.2,
the image named under `Root cause`)
and the Canary image of 2026-12-09,
both on the emulator.
No phone was tried.

The trial app had one button for each of the two permissions,
each calling `Activity.requestPermissions`,
and three product flavors with `compileSdk = 37`,
`compileSdkMinor = 2`,
`targetSdk = 37`,
`minSdk = 33`,
built with Android Gradle plugin 9.5.3:

- `none`:
  the two `uses-permission` lines without the attribute;
- `brief`:
  with a text of one short sentence each;
- `full`:
  with a text of two sentences each.

Shows the dialog without the app's text:
all three flavors,
for notifications and for audio files,
on API 37.2;
`none` and `full` on the Canary image.
No flavor showed a text.

## What does not work

- A shorter text:
  `brief` and `full` give the same dialog.
- A newer image:
  the Canary of 2026-12-09 gives the same dialog.
- Waiting for the next SDK:
  decision D170 of the music player records that the SDK of Android 18 Beta 2 has the attribute no more.
  That reading was not repeated for this page.

## Verified workarounds

The app says what the permission is for itself,
in its own window,
while the system's dialog waits:
the music player shows a snackbar (decision D170,
`package/music-player/design/decisions.md`).
Tradeoff:
the sentence is not part of the dialog,
it stands on the darkened window behind it,
and a screen reader is on the dialog while it shows.

## Upstream filing decision

Nothing is filed and nothing was posted:
the task that produced this page rules out reporting to anybody outside.
The constraints were not walked for a filing,
and there is no draft.
`.out-of-scope/` was listed and searched for `purposeString`;
no page there is about Android permissions.
