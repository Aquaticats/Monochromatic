# Invented library provider

A test app with one DocumentsProvider that serves libraries of invented songs,
up to millions,
so the player can be measured without storing them.
It is not part of the player's build.

## What it serves

Two roots,
`a` and `b`,
which share no file name.
Each has top folders spread over the letters A to Z,
ten albums in a top folder and twelve songs in an album.
Names,
sizes and times are computed from a song's number.
Every song is the same half second of a square wave as an 8 kHz WAV file.
Files the player makes (its cache folder) are kept in the app's own folder.

## Build and use

```sh
# the worktree's root
pants --no-pantsd export-codegen //package/music-player/android-app:build.test-tool.invented-library
adb install -r package/music-player/android-app/tools/invented-library-provider/dist/invented-library.apk
adb shell content call --uri content://dev.probe.library.docs --method set --arg a --extra count:i:1000000
```

A library holds no song until its count is set.
`--extra extra:i:1` adds one song to a library,
in its first album.
In the player,
choose the folder "Invented library a" or "Invented library b" in the system's picker.
