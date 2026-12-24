# Test documents provider

A small Android DocumentsProvider used to exercise the player against folders that cannot be written,
folders that stop taking writes,
full storage and providers that never answer.
It is built by hand with the SDK tools;
it is not part of the app build.

## What it serves

Four roots are listed,
each with `FLAG_SUPPORTS_IS_CHILD` and `FLAG_LOCAL_ONLY` so the system folder picker shows it:

- `nocreate`:
  a folder with no `FLAG_DIR_SUPPORTS_CREATE`;
  every create or write is refused with `Probe provider takes no new files`.
- `writable`:
  a folder with `FLAG_DIR_SUPPORTS_CREATE`;
  its mode `allow` writes,
  `refuse` refuses creates and non-read opens with `Probe provider is now read-only`,
  `full` takes creates
  and answers every open for writing with `open failed: ENOSPC (No space left on device)`.
- `hang`:
  a folder whose mode can make it hang.
  `list` blocks a child query that asks for size or last-modified columns on the root,
  `size` blocks `queryDocument` for `hang/track-blocked.flac`,
  and `open` blocks `openDocument` for `hang/track-blocked.flac`.
Any root takes three more modes:
`opaque` answers ids that do not spell the file's path,
`bare` leaves the size,
  time and type columns out of its answers,
`sizeless` leaves out the size and time columns only,
and `mute` never answers a query and fails every open at once.
Set `bare` and `mute` after the folder is granted:
the system picker needs the answers they withhold.

- `kill`:
  lists `count.txt` virtual long tracks backed by `kill/long.flac`,
  with a physical hidden cache folder written normally.

Every call writes a timestamped line to logcat tag `ProbeProvider`
and appends it to `probe-calls.log` in the provider's external files directory.
A broadcast controls modes and clears the log:

```sh
adb -s emulator-5692 shell am broadcast -n dev.probe.files/.ProbeConfigReceiver -a dev.probe.files.CONFIG --es root writable --es mode refuse
adb -s emulator-5692 shell am broadcast -n dev.probe.files/.ProbeConfigReceiver -a dev.probe.files.CONFIG --es clear 1
```

## Build and install

Run from this folder with `ANDROID_HOME` pointing at the SDK.
The provider is signed with a throwaway key;
make one with `keytool` as the app build does.
`aapt2`,
`javac`,
`d8`,
`zipalign` and `apksigner` come from the installed build tools and chromapm JDK.

```sh
/aapt2 link -o base.apk --manifest AndroidManifest.xml -I "$ANDROID_HOME/platforms/android-37.2/android.jar" --min-sdk-version 26 --target-sdk-version 36
javac -source 8 -target 8 -classpath "$ANDROID_HOME/platforms/android-37.2/android.jar" -d classes $(find src -name '*.java')
d8 --lib "$ANDROID_HOME/platforms/android-37.2/android.jar" --output dex $(find classes -name '*.class')
zip -q -j base.apk dex/classes.dex
zipalign -f 4 base.apk aligned.apk
apksigner sign --ks probe.keystore --ks-pass pass:probe --key-pass pass:probe --ks-key-alias probe --out probe-files.apk aligned.apk
adb -s emulator-5692 install -r probe-files.apk
```

Put audio files under `/sdcard/Android/data/dev.probe.files/files/<root>/`
and `chmod -R 777` the folders so the provider process can read files pushed by the shell.
`kill/long.flac` and `kill/count.txt` hold the source audio and the number of virtual tracks.
