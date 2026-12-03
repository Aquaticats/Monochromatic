# Music player on Android: a media Play key started nothing after the system killed the process (media3 1.11.1)

The owner's Pixel 6 (Android 17, targetSdk 37) played a track,
was sent home,
was paused with the media Play/Pause key,
and then had its process killed as the system kills a background app.
Android restarted the process at once with a new pid,
and the restarted media session held nothing (`dumpsys media_session`: state `NONE`,
no description).
The media Play key 6 s later started nothing.

Two separate conditions in media3 1.11.1 decide that outcome,
and both have to be met before media3 asks an app for playback resumption.
The app met neither.
The fix is in `package/music-player/android-app` (commit `465c009529`,
`SavedSessionResume`,
`core/PlaybackResumption.kt` and the manifest receiver),
and this document records what the installed release requires.

Nothing here was measured on a device:
the sources below were read from the release artifact,
and the owner's run after the merge is what confirms the behaviour.

## The two conditions media3 puts on playback resumption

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
(`MediaSessionImpl.java:1332`)
and calls `player.play()` on a player that has nothing to play.

This app's player is `BrainPlayer`,
a `SimpleBasePlayer` whose playlist is a projection of the brain;
it advertised the transport commands and the two read commands,
and neither write command,
so the resumption callback could never be reached.
Advertising `COMMAND_SET_MEDIA_ITEM` (the single item, never the whole playlist)
is what opens the path,
and `SimpleBasePlayer` then needs `handleSetMediaItems` implemented or it throws
`Missing implementation to handle COMMAND_SET_MEDIA_ITEM(S)`
(`androidx/media3/common/SimpleBasePlayer.java:3528` in
`media3-common-1.11.1-sources.jar`).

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
"Apps that add this receiver to the manifest, must implement `MediaSession.Callback#onPlaybackResumption`"
(`MediaButtonReceiver.java:55`).

## What the app does now

- `BrainPlayer` advertises `COMMAND_SET_MEDIA_ITEM` and implements `handleSetMediaItems`,
  which acknowledges an offered playlist without storing it,
  because the brain owns the playlist.
- `PlatformSessionCallback.onPlaybackResumption` asks `SavedSessionResume`,
  which reads the saved session,
  restores the track paused at its saved second through `PlayerController.resumeTrack`,
  and returns the item media3 plays.
- The manifest declares `androidx.media3.session.MediaButtonReceiver` with the `MEDIA_BUTTON` intent filter,
  which media3's receiver starts as a media-playback foreground service,
  the service type the app already declares.

## Limits

- The foreground start of `PlaybackService` by the receiver on API 34 and later has to reach `startForeground`
  within the platform's window.
  The engine reports playing once the file is open,
  which is what makes media3 call it,
  but the window was not measured on a device here.
- A `MediaButtonReceiver` in the manifest is also the signal media3 reads as "this app resumes";
  an app that declares it and does not implement the callback fails the promise.
  This app implements it.
