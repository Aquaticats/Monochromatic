# Music player on Android: a media Play key started nothing after the system killed the process (media3 1.11.1)

The owner's Pixel 6 (Android 17,
targetSdk 37) played a track,
was sent home,
was paused with the media Play/Pause key,
and then had its process killed as the system kills a background app.
Android restarted the process at once with a new pid,
and the restarted media session held nothing (`dumpsys media_session`:
state `NONE`,
no description).
The media Play key 6 s later started nothing.

Two separate conditions in media3 1.11.1 decide whether media3 asks an app for playback resumption,
and both have to be met;
the app met neither.
The fix is in `package/music-player/android-app` (commit `465c009529`,
`SavedSessionResume`,
`core/PlaybackResumption.kt` and the manifest receiver),
and this document records what the installed release requires.

That fix reached the owner's Pixel 6 on 2026-12-03 and the media key still started nothing,
which showed a third condition:
the player media3 holds must contain at least one item,
or the platform session reports `NONE` and the play acts on nothing.
The device log of that run is cited under section `The player must hold an item before the session reports anything`,
and the projection that now meets it is `PlayerController.snapshot`'s one-row answer for a resumed track the
library does not list yet.

A second repeat of the same sequence (2026-12-03T08:12-05:00)
put the saved track back and played it from the saved second,
and that run's own dump and log show the play was honoured:
`dumpsys media_session` reported `state=PAUSED` at `position=8019`,
the saved track's whole length,
and the app's log holds `track ended; advancing` 2.6 s after the media key.
What it also showed is that the app had nothing left to play afterwards:
the engine keeps its ended state until a load or a seek,
so the next Play only opened its gate into an empty ring,
silently and with no state change.
`PlayerController.stopAtScopeEnd` and `playLoadedTrack` now ready the ended track at its start,
as recorded under "What the app does now".

Nothing in this document was measured on a device by this branch:
the sources in section `Music player on Android: a media Play key started nothing after the system killed the process (media3 1.11.1)` were read from the release artifact,
the device logs quoted were captured by the owner's runs,
and the owner's run after this branch is merged is what confirms the behaviour.

## The conditions media3 puts on playback resumption

### The player must be able to take one media item

`androidx/media3.session.MediaSessionImpl#handleMediaControllerPlayRequestInternal`
decides whether a Play request can resume anything
(`androidx/media3/session/MediaSessionImpl.java:1318` and `:1321` in the
`media3-session-1.11.1-sources.jar` of Google Maven,
artifact `androidx.media3:media3-session:1.11.1`):

```java
boolean hasCurrentMediaItem =
    playerWrapper.isCommandAvailable(Player.COMMAND_GET_CURRENT_MEDIA_ITEM)
        && playerWrapper.getCurrentMediaItem() != null;
boolean canAddMediaItems =
    playerWrapper.isCommandAvailable(COMMAND_SET_MEDIA_ITEM)
        || playerWrapper.isCommandAvailable(COMMAND_CHANGE_MEDIA_ITEMS);
```

With a current item it just plays.
Without one it needs one of those two write commands,
and only then calls `MediaSession.Callback.onPlaybackResumption`
(`MediaSessionImpl.java:1343`).
Otherwise it logs
`Play requested without current MediaItem, but playback resumption prevented by missing available commands`
(`MediaSessionImpl.java:1332`) and calls `player.play()` on a player that has nothing to play.

This app's player is `BrainPlayer`,
a `SimpleBasePlayer` whose playlist is a projection of the brain;
it advertised the transport commands and the two read commands,
and neither write command,
so the resumption callback could never be reached.
Advertising `COMMAND_SET_MEDIA_ITEM` (the single item,
never the whole playlist) is what opens the path,
and `SimpleBasePlayer` then needs `handleSetMediaItems` implemented or it throws
`Missing implementation to handle COMMAND_SET_MEDIA_ITEM(S)`
(`androidx/media3/common/SimpleBasePlayer.java:3528` in `media3-common-1.11.1-sources.jar`).

### On API 31 and later a media key reaches a dead app only through a manifest receiver

`MediaSessionLegacyStub` builds the platform session's media-button `PendingIntent`.
It looks for a `MediaButtonReceiver` in the manifest first
(`MediaSessionLegacyStub.java:205`,
with the comment "Assume an app that intentionally puts a `MediaButtonReceiver` into the manifest has implemented
some kind of resumption") and falls back to the service component for the runtime case.
The platform `MediaSessionCompat` is then constructed with that receiver only below API 31
(`MediaSessionLegacyStub.java:260`:
`SDK_INT < 31 ? receiverComponentName : null`).
On API 31 and later without a manifest receiver the platform session therefore carries no media-button receiver,
so a key pressed while the app has no process has nowhere to go,
while `canResumePlaybackOnStart()` reports false
(`MediaSessionLegacyStub.java:832`).
The receiver's own class doc states the requirement from the other side:
"Apps that add this receiver to the manifest,
must implement `MediaSession.Callback#onPlaybackResumption`" (`MediaButtonReceiver.java:55`).

### The player must hold an item before the session reports anything

After `onPlaybackResumption` answers,
media3 sets those items on the player and then calls `play()`
(`MediaSessionImpl.java:1350` to `:1356`:
`MediaUtils.setMediaItemsWithStartIndexAndPosition(playerWrapper, ...)` then
`Util.handlePlayButtonAction(playerWrapper)`),
so resumption itself does reach the app.
What the platform then shows comes from the player's own state:
`MediaSessionLegacyStub.getStateCompat()` maps it with
`LegacyConversions.convertToPlaybackStateCompatState` (`MediaSessionLegacyStub.java:1908`,
`LegacyConversions.java:1024`),
and that mapping answers `STATE_NONE` for `Player.STATE_IDLE` (`LegacyConversions.java:1030`) and
`STATE_PLAYING` for `STATE_READY` while `Util.shouldShowPlayButton` is false (`LegacyConversions.java:1032`,
`Util.java:4228` in `media3-common-1.11.1-sources.jar`).
The platform's description comes from the player's current media item,
so an empty playlist leaves it empty as well.

`BrainPlayer` reports `STATE_IDLE` for an empty playlist on purpose
(`BrainPlayer.getState`:
`if (playlist.isEmpty()) Player.STATE_IDLE else Player.STATE_READY`),
and before this branch the timeline was built only from the library's queue.
A Play key that arrives before any scan has delivered the library therefore resumed the track into the engine
while the player media3 held stayed empty.
The owner's run of 2026-12-03 showed exactly that:
`SavedSessionResume: play request resumes uri=content://media/external/audio/media/1000348096 position=5.461088435374149 playback=true`,
`RustEngine.load 1000348096 play=false`,
`onPlaybackResumption playback=true`,
`set media items offered; the brain keeps its own playlist count=1`,
`getState rows=0` after every scan batch,
`RustEngine.unload` (a scan batch that did not hold the saved track cleared the loaded track),
and `dumpsys media_session` still reporting `state=NONE(0), position=0` with no description.

The app now answers through one row:
`PlayerController.snapshot` reports the loaded track as the single item while the queue names no current track
and the library does not list it,
under the display path the session store saved beside the URI,
which makes `getState` report `STATE_READY` and media3 report the playing state and the title.

## What the app does now

- `BrainPlayer` advertises `COMMAND_SET_MEDIA_ITEM` and implements `handleSetMediaItems`,
  which acknowledges an offered playlist without storing it,
  because the brain owns the playlist.
- `PlatformSessionCallback.onPlaybackResumption` asks `SavedSessionResume`,
  which reads the saved session,
  restores the track paused at its saved second through `PlayerController.resumeTrack`,
  and returns the item media3 plays.
- `PlayerController.resumeTrack` loads the saved track paused,
  and while the library does not list it the media session shows that one track:
  `PlayerController.snapshot` reports it as its single item under the saved display path
  (`Session.selectedDisplay`),
  or under the URI's last segment when the store predates that field.
- A streaming scan publishes the tracks it has found so far,
  so a batch that does not hold the resumed track keeps it loaded instead of unloading it
  (`PlayerController.reconcileBuilt` keeps a loaded track while `beginLoad`'s flag says a scan is running);
  the batch that lists it makes it current with the library's own row.
- When the resumed track plays to its last frame and the queue has nothing to ready,
  `PlayerController.stopAtScopeEnd` seeks that track back to its start,
  so the deck shows it paused at 0:00 and the next Play starts it.
- A Play that finds the playhead already at the end of the loaded track seeks to the start first
  (`PlayerController.playLoadedTrack`,
  decided by `core/PlaybackResumption.kt`'s `sitsAtItsEnd`),
  because the engine reports its natural end once and keeps it until a load or a seek,
  which makes a play at the end silent.
- The manifest declares `androidx.media3.session.MediaButtonReceiver` with the `MEDIA_BUTTON` intent filter,
  which media3's receiver starts as a media-playback foreground service,
  the service type the app already declares.

## The runs on the device that confirmed it

The fix arrived in three commits:
`89e8c23907` (2026-12-03T06:14-05:00) fills in the callback,
the set-media-item command and the manifest receiver;
`a517c1c38d` (2026-12-03T08:06-05:00) keeps the resumed track loaded while the scan runs
and shows it while the queue names no current track;
`b007c1b257` fixes the ended engine,
because a resumed track that played to its end left every later Play opening an empty ring silently:
the queue names no current track until a scan lists the saved one,
so `stopAtScopeEnd` readied nothing,
and the engine keeps its ended state until a load or a seek.

Before the last of them the device read said the play was honoured and the defect was elsewhere:
`dumpsys media_session` showed `state=PAUSED` and `position=8019`,
the track's whole length,
and the app's log held `track ended; advancing` 2.6 s after the media key.

Verified on the owner's Pixel 6 at 2026-12-03T08:53-05:00,
with a debug build of `main` at `targetSdk` 37 and a 60 s second track:
track 1 advanced to track 2 with the app in the background,
and after a pause and a `kill -9` of the process the media Play key resumed the saved track
in the restarted process with `state=PLAYING`;
`dumpsys audio` held no `AudioHardening` line for the app.
The phone was restored afterwards (media volume 11,
the test folder and the debug build removed,
the release app installed).

The kill in that check is `run-as <package> kill -9 <pid>`,
because `am kill` leaves a process that holds a foreground service alive.

How the check reaches the app at all,
and which server of the machine owns the phone while it runs,
is in `doc/troubleshooting/adb-server-of-an-emulator-run-claims-the-owners-usb-phone.md`.

## Limits

- The third condition's evidence was two device logs from the owner's runs;
  the run of 2026-12-03T08:53-05:00 is the one that confirmed the state now reads `PLAYING` with a title,
  and that a track plays again after it has reached its end.
- The second repeat's audio:
  the engine rendered the frames (its playhead reached the track's length),
  and the operator heard nothing.
  The app's log holds nothing about the phone's media volume,
  which no run recorded,
  so this document does not claim a cause.
- The foreground start of `PlaybackService` by the receiver on API 34 and later has to reach `startForeground`
  within the platform's window.
  The engine reports playing once the file is open,
  which is what makes media3 call it,
  but the window was not measured on a device here.
- A `MediaButtonReceiver` in the manifest is also the signal media3 reads as "this app resumes";
  an app that declares it and does not implement the callback fails the promise.
  This app implements it.
