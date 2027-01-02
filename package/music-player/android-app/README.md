# Music player Android app

Android music-player client implemented with Jetpack Compose and a native Rust audio engine.
This package is a Gradle island with a nested Rust `cdylib` crate.
Pants owns every supported build,
test,
install,
run,
and lint command,
and chromapm owns tool provisioning.

## Architecture

Kotlin owns the Android application shell:
Compose UI,
permissions,
content URIs,
services,
media-session integration,
persistence,
and background work.
Rust owns decoding,
true-peak analysis,
the playback worker,
and the realtime AAudio output path.
Kotlin opens Android-managed media and passes file descriptors and coarse commands across JNI;
decoded samples and realtime buffers stay in Rust.

Application and native entry points:

- [`MainActivity.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt) is the launcher activity and
  Compose UI root.
- [`PlaybackService.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PlaybackService.kt) owns the media session
  and service-backed player controller so playback survives activity recreation.
- [`NativeBridge.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/NativeBridge.kt) declares the Kotlin JNI
  surface loaded from `libmusicplayer_native.so`.
- [`rust/src/lib.rs`](rust/src/lib.rs) is the nested Rust crate root and exports the JNI entry points.
- [`rust/Cargo.toml`](rust/Cargo.toml) defines the standalone `musicplayer-native` `cdylib` crate.

The committed [`BUILD`](BUILD) file is the command interface for the package.
Its native build uses `cargo-ndk` to compile `arm64-v8a` for physical devices and `x86_64` for emulators,
then places both shared libraries under `app/src/main/jniLibs` for Gradle packaging.
[`app/build.gradle.kts`](app/build.gradle.kts) defines the single Android application module and its debug and
release variants.

## Songs opened from another app

The player lists `.flac`,
`.wav`,
`.wave`,
`.mp3`,
`.ogg`,
`.oga`,
`.opus`,
`.m4a`,
`.m4b`,
`.mp4`,
`.webm`,
`.mkv`,
`.mka`,
`.aac`,
`.aiff`,
`.aif` and `.aifc` files,
in either letter case.
A WebM,
Matroska or MP4 file with a picture plays as sound:
its first audio track plays,
and a picture-only file is refused as having no audio track.
An Ogg file joined from several streams (`cat a.ogg b.ogg > c.ogg`) plays only its first one
([issue 7331](https://github.com/Aquaticats/Monochromatic/issues/7331)).
The phone's own library (MediaStore) lists no films:
that would need the permission to see videos and would put every camera video among the songs,
so films are listed only from a chosen folder (D193).
The [shared reader](../../audio-decode/core-rust/src/playback.rs) recognizes seekable files by their contents.
The [shared Rust library](../../audio-decode/core-rust/README.md) decodes audio in process.
It accepts a file descriptor through the app’s existing native bridge.
For WebM and Matroska it follows cues and cluster boundaries.
It applies Opus gain and trims encoder delay and discard padding.
It handles native and Ogg FLAC,
Ogg Vorbis,
MP3,
raw AAC,
WAVE and AIFF.
The [MP4 reader](../../audio-decode/core-rust/src/mp4.rs) handles progressive and fragmented files,
including AAC-LC,
HE-AAC,
HE-AAC v2,
ALAC and Opus.
High-efficiency AAC uses the reconstructed sample rate and channel layout.
Playback excludes the lead-in and padding cut by the M4A file.
[File details](../../audio-file-facts/core-rust/README.md) reads tags,
duration and sound information through the same native library.

A file manager or another app can hand one song or several to the player
([D171](../design/decisions.md),
[the plan](../design/plan-songs-opened-from-a-file-manager.md)):
`ACTION_VIEW`,
`ACTION_SEND` and `ACTION_SEND_MULTIPLE` with `content:` addresses of audio.
`MainActivity` is `singleTask`,
so a running player takes them.

- The first song is selected at once,
  and "Auto-play on select" decides whether it plays.
  The song that is current already goes on.
- Songs that lie in one folder the player was given open the deepest folder below that grant
  which holds them all.
- Songs of two given folders,
  or of none,
  are a virtual folder named "Opened songs":
  one page with its songs in the order the system named them,
  and the first one sounds before later providers are asked for folder names or levels.
- Two songs with one name are told apart by the supporting line,
  which names the song's folder where its provider tells it and shows nothing invented where it does not.
- A rescan asks each opened song once whether it still exists.
  A song whose provider gives no answer or returns no cursor stays;
  only an empty answer or `FileNotFoundException` drops it,
  and the playing song goes on.
- Move to trash is offered only for a song in a storage provider tree the app may write to,
  with Undo as elsewhere.
  A lent song has no trash entry and no message.
- Levels of opened songs go only to the private cache,
  keyed by the provider's display name with no folder key,
  so the same file finds its level under another address;
  nothing is written into or beside their folders.
  The person's own folder keeps measuring its songs as before.
- In the deck and the media controls the folder line is "Opened songs";
  the notification metadata carries it as the subtitle beside the artist,
  and an ordinary library keeps its artist line and no folder line.
- It is a visit:
  the chosen folder,
  the track and the position saved in it stay as they were,
  and the next ordinary start shows them.
  Only the playback mode is stored meanwhile.
- No folder page,
  letter page,
  read-only folder notice,
  folder chooser memory,
  drive rule,
  watcher,
  walk notice,
  write warning,
  media index or background scan of a folder applies while a virtual folder shows.
- A `file:` address,
  an address of the app's own providers and anything that is not audio are left out.
  When nothing is left,
  nothing changes and nothing is told.

## Shared Search and folder order

`SearchService.kt` sends display paths to [the shared index](../search-core/README.md)
and keeps track URIs in a snapshot tagged with the library number.
Search reads the published index while a scan appends tracks.
Replacing the library requires a newer number,
so a delayed writer cannot roll the index back to a discarded URI table.
The folder picker builds its rail from the shared [`folder-rail`](../folder-rail/README.md) crate through its
UniFFI-generated `dev.monochromatic.musicplayer.rail` bindings in one call for the whole list,
with each cell naming its folder names by their position in the list Android already holds.
The folder index requests the same ICU4X sort keys in one batch per group.
Ties keep the rail's first-seen order and the folder index's code point order.

`:app:generateUniffiKotlin` generates Kotlin from Rust.
The [search loader setting](../search-core/uniffi.toml),
[theme loader setting](../theme-roles/uniffi.toml),
[folder rail loader setting](../folder-rail/uniffi.toml),
[license notice blocks loader setting](../license-notice-blocks/uniffi.toml),
[play queue loader setting](../play-queue/uniffi.toml) and
[play session loader setting](../play-session/uniffi.toml)
select the application loader for every build.
[The R8 rules](app/proguard-rules.pro) keep the generated runtime,
search,
file-facts,
theme,
folder rail,
license notice blocks,
play queue and playback session bindings in release APKs.
`:app:generateUniffiKotlin` and `:app:buildHeadingHost` are cacheable Gradle tasks.
`:app:buildComposeFromSlint` and `:app:generateComposeFromSlintKotlin` are cacheable too,
keyed by the generator's sources and the `.slint` files named in [Screens generated from the desktop's Slint files](#screens-generated-from-the-desktops-slint-files).
Gradle keys them by the checkout-relative files of every local crate `cargo metadata` names,
`.cargo/config.toml`,
the lock files,
the compiler identity and active toolchain name,
and the Cargo environment variables that change the result.
Test tasks are never cached,
so their JUnit reports always come from the run.
For the app's own host tests run `pants --no-pantsd export-codegen //package/music-player/android-app:test.unit.app`,
which runs the whole `:app:testDebugUnitTest`.
The Pants `test.unit` task covers the TypeScript runner alone.
The compile-test module's suite is `//package/compose-from-slint/compile-test:test`,
run by the
`compose-from-slint-kotlin-tests` push check.

## Permissions

The app holds a permission only for something it does
([decision D151](../design/decisions.md)).
[`MergedManifestPermissionsTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/MergedManifestPermissionsTest.kt)
lists every permission the release build may hold,
with its reason,
and fails when the merged manifest holds another one or lacks a listed one.

### Asked of the person

- `READ_MEDIA_AUDIO` (`READ_EXTERNAL_STORAGE` before Android 13,
  capped at API 32):
  reads the music of the device.
  Asked only on a press of `Allow access`,
  never by the app itself.
  Without it a chosen folder plays everything;
  only the device's own library stays unread.
- `POST_NOTIFICATIONS`:
  asked once,
  at the first measuring (D107).
  Without it nothing is told (D148) and everything else works.
  While Android's question waits for an answer a snackbar says what notifications are for (D170).

### Granted at install

- `FOREGROUND_SERVICE`,
  `FOREGROUND_SERVICE_MEDIA_PLAYBACK` and `FOREGROUND_SERVICE_DATA_SYNC`:
  playing and measuring go on while another app is in front.
  Android refuses the services without them.
- `WAKE_LOCK`,
  from `androidx.work`:
  keeps the processor awake around that library's own work.
- `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` under the app's own name,
  from `androidx.core`:
  keeps other apps out of receivers registered in code.

### Taken out

The manifest removes both with `tools:node="remove"`.
The library statements below rest on the sources of `work-runtime` 2.12.0 and `media3-common` 1.11.1,
not on a run on a phone.

- `ACCESS_NETWORK_STATE`,
  asked for by `media3-common` and `androidx.work`:
  no work of the app waits for a network,
  so `androidx.work` never watches one,
  and nothing the app uses reads the kind of network.
  `media3`'s `NetworkTypeObserver` answers "unknown" when it is refused.
- `RECEIVE_BOOT_COMPLETED`,
  asked for by `androidx.work`:
  a restart of the phone no longer wakes the app,
  so the periodic background measuring rests until the app is next opened.
  At that start `androidx.work` finds Android's job list without its job and hands it in again
  (`ForceStopRunnable` and `SystemJobScheduler.reconcileJobs`).
  The library's `RescheduleReceiver` stays declared and receives nothing,
  because Android sends the boot broadcast only to holders of the permission.

The app has no permission to use the internet.

## The player without tracks

The app opens into the player itself (D148 to D151,
and the first-screen rule).
The header,
the list area and the playback controls stand from the first frame,
and the controls are switched off until there is a track.
[`TrackListPlaceholder.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt)
draws what stands where the tracks would be through the shared `FirstRunPane`
([`first_run.slint`](../desktop-app/ui/first_run.slint)),
which `compose-from-slint` generates into the app:

- a headline,
  one sentence and the buttons that lead on
  (`Allow access` and `Open a folder` before anybody was asked and after a refusal,
  else `Open a folder`),
  the headline at the place of the first track title,
  in the header's and the rows' text sizes;
- while the library is read,
  nothing for half a second,
  then `Loading your library…`.

The wrapper ties a word of one or two letters to the word after it
and breaks a two-line headline evenly with Compose's `LineBreak.Heading`;
the shared `spoken-label` property gives TalkBack the message with its ordinary spaces.

A chosen folder whose access was taken away in Android's settings stays chosen:
the player says it may no longer read the folder,
with words that are still proposed,
and concludes nothing about its files.
The library closes without telling of a removed track,
the session is not saved over,
and opening the folder again brings the list,
the levels and the place back.

While no folder is open and there is no track,
the narrow bar holds neither a word nor a caret,
only their room,
and the folder's name and its caret appear there with the tracks.
A chosen folder without tracks keeps its name,
its caret switched off.
`Open folder` keeps its words,
shortens them or drops them as for the name of Android's music folder while that room is empty,
so the bar's actions do not move when a short name arrives.
The rule beside the letter rail is drawn only with letters.
A word of one or two letters never ends a line of the headline or the sentence
([`core/ShortWords.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/ShortWords.kt)).

No message is decided before the held folder has been read,
so none flashes up and goes.
The words come from [`core/FirstRunState.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt).
When the area leaves two headline lines above two button rows,
the words scroll and the buttons stay in view under them.
When the area is too short for that,
the whole pane scrolls,
headline first.
A screen reader hears headline and sentence as one element,
once per message.

## A card or drive that is taken out

Android's volume service ends any process that still holds a file open on a volume it is taking away,
and about two thirds of a second lie between its announcement and that.

- **The announcement** is heard from the media broadcasts and `StorageManager`'s volume callback,
  whichever comes first,
  on a thread of its own and with the app in the background too
  ([`LeavingVolumeWatch.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/LeavingVolumeWatch.kt)).
- Every file of the app on that volume is let go of,
  whoever opened it:
  each open file's number is pointed at a stand-in that can be neither read nor written
  ([`files_on_a_leaving_volume.rs`](rust/src/files_on_a_leaving_volume.rs)),
  at once and again within half a second.
  A card is matched under `/storage` and under `/mnt`,
  since Android lists a file of the app under either.
- Less is open in the first place:
  the playing track and,
  once it is whole,
  the track that follows are read ahead into memory and each is closed once it is there whole,
  through [`package/file-read-ahead`](../../file-read-ahead/core-rust/README.md),
  and so is a track of a chosen folder being measured,
  where the memory limit for track levels leaves room
  ([`read_ahead.rs`](rust/src/read_ahead.rs)).
  The playing track has the room first,
  the next track's file is opened only once the playing one is whole in memory,
  so a card holds no second open file while the first is read;
  a file with a moving picture in its container gets at most a stretch of 6.5 seconds ahead of the place heard,
  never more than the room (the largest measured slow-drive wait,
  the desktop README's `A folder being read for the first time`),
  and the next film gets the same bound,
  while a song with a still cover keeps the whole room;
  the next track takes the room the playing one leaves and is refused when memory is short,
  and a track being measured shares what remains;
  a track of a cloud app's folder is thereby downloaded one song early.
  When a card leaves,
  an unfinished next track is let go and its file closed,
  a descriptor still being opened is closed when it comes,
  and none is opened on that volume until it is back,
  while a next track whole in memory holds no file and stays.
  On the crate's imitated slow drive (3 ms a read),
  the time from the end of one song to the first sound of the next was 7.6,
  7.6 and 10.8 ms without reading the next track ahead
  and 4.6,
  4.6 and 5.6 ms with it,
  three runs each (medians 7.6 ms to 4.6 ms).
- This is **written by Claude:
  the estimate and the measuring take the held bytes:**
  a second open of the same unchanged file finds the playing or next held file by device,
  inode,
  size and time
  ([`read_ahead_held_file.rs`](rust/src/read_ahead_held_file.rs)),
  so the start estimate's probe inputs,
  the content identity's head and tail,
  and a measuring pass over a song that plays now read those bytes,
  not the drive again.
  A file the engine does not hold,
  or one changed meanwhile,
  is read as before.
  The probe needs only the first four bytes for an MP3 or an Opus file,
  the ten-byte ID3v2 header and four bytes after its tag and footer for an ID3-prefixed file,
  and four bytes `fLaC` for a FLAC's lossless provenance;
  a FLAC not yet whole gives the lossless bucket without bones
  (10% coverage instead of the 7% bones dial),
  so that estimate may differ from the whole-file one,
  while a held FLAC whole in memory gives the same bones as its whole file.
  The estimate never waits for the whole file.
  On the crate's imitated slow drive (3 ms a read),
  a tapped song without a level asked the drive for 2,000,088 bytes before and 1,000,044 after;
  the first sound took 56.7,
  7.5 and 7.5 ms before and 7.5,
  7.5 and 7.5 ms after,
  and the first estimate 53.4,
  74.0 and 74.7 ms before and 3.2,
  3.3 and 6.4 ms after,
  three runs each.
- What is heard:
  a track that is whole in memory goes on to its end.
  Any other pauses at the last sound heard and keeps its place,
  with no message:
  the folder shows as not there.
  Pressing Play then says the folder could not be read.
  The player has that moment before the files are closed
  (`LeavingVolumes.runAndWait`,
  waited for at most `PAUSE_BEFORE_CLOSE_MS`),
  and a read that fails never counts as the end of a track:
  it pauses.
  When no volume is announced as leaving within `READ_STOP_GRACE_MS` of that pause (`ReadStopWatch.kt`),
  the file counts as unplayable:
  the player goes on to the next track and tells the file,
  as for one that cannot be opened.
  An announcement that comes later still finds the walk already gone on.
- When the card is back,
  the provider is asked until it answers,
  with growing waits of about twelve seconds in all;
  the track is loaded again at its place,
  paused,
  and pressing Play asks again should the provider have stayed silent.
  Facts that could not be written are written,
  and tracks passed over are measured.
- An eject that does not happen
  (the volume is still mounted a few seconds later) opens the track again and goes on playing if it was playing.
- **A track still opening** when the card leaves fails as the folder's,
  and the track that was playing keeps its place.
  A track of another volume that was asked to play goes on opening and plays.

## Trash is never listed

A memory card or USB drive opened whole holds the trash folders of whatever computer deleted files on it,
and nothing in them is a track.
The folder walk,
the media index of a chosen folder and the device library leave out:

- everything under a folder named `.Trash`,
  `.Trash-<user number>`,
  `.Trashes` or `$RECYCLE.BIN` (the last in any letter case),
  at any depth below the opened folder;
  the device library has no opened folder,
  so every folder of a track's path counts
- files named `.trashed-<number>-<name>`,
  which Android's own trash leaves where the original lay

A folder opened on purpose inside a trash still lists its songs.
The walk never asks the storage provider about a trash folder or anything below it.
A track listed before leaves at the next whole look.
The names,
their sources and what Android's sources say about trashed files are in
[`core/TrashFolders.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrashFolders.kt),
which decides it for all three listings,
by the same folder names as the [desktop app](../desktop-app/README.md).

## The library at launch

With a chosen folder on a volume Android's media index covers and `READ_MEDIA_AUDIO` granted,
the launch lists the folder from the media index ([`FolderIndexSource.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FolderIndexSource.kt)),
which answered in about a tenth of a second on the owner's Pixel 6 where the folder walk took about ten seconds for 4,414 tracks.
The library stands on the screen as soon as the index has answered,
with the same folders,
rows,
order,
search,
shuffle and saved track as after a walk.
`LOADING_NOTICE_DELAY_MS` in
[`TrackListPlaceholder.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt)
waits 500 ms before the "Loading your library…" notice appears,
so a launch whose index answer arrives first never shows it,
while the folder walk still shows it as today.
The folder walk through the Storage Access Framework follows in the background,
unseen,
and reconciles what the index lacks (hidden folders,
`.nomedia` folders,
files not yet indexed) or still lists,
without moving the viewed page,
the selection or the playing track.
The difference between the index listing and the last finished walk of a folder is remembered for the life of the process
([`core/FolderIndexWalkDifference.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderIndexWalkDifference.kt))
and laid over every later listing from the index:
what only the walk had stays in,
what only the index had stays out,
until a newer walk says otherwise.
A return to the front with an unchanged library therefore changes nothing on the screen,
in the queue or in the saved session.
Where the media index's version and generation (Android 11 and later) and the granted folder observer's report count
are the same as at the last finished walk of this process,
the return to the front leaves the folder walk out;
a missing mark or an observer report keeps the walk running.
At a launch a saved track that the index does not list stands without a selection on screen while the stored selection
is kept;
the unseen walk restores it paused at its saved second and gain as soon as it lists the track,
unless somebody chose another track meanwhile,
and a walk that finished without the track drops the wait.
A locked saved selection that opens before the walk end waits the same way,
and one that opens after the walk end restores from the walked library.
The peak cache views and the analysis receive the tracks the finished walk found,
and a walk that follows an index listing starts the analysis only once the walk ends;
a failed walk starts it with the index listing.
Each walk answers with a `FolderWalkResult` of [`core/FolderWalkResult.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderWalkResult.kt):
the tracks,
one `WalkedFile` per audio file with its path below the opened folder,
size and provider time for the music-folder cache,
and whether every folder below the opened one was listed.
A walk that left folders out keeps their tracks on the screen,
adds what it found,
keeps the playing and selected track,
counts as neither a finished walk in `FolderWalkGate` nor a complete look in `SweepLookStore`,
and never tells the cache locks or registered views that files are gone;
an incomplete walk that read nothing is not shown as an empty folder.
Only a whole walk removes tracks or marks files gone.
A folder read is left out when the app itself moved a file into or out of the folder after that read began:
a move to the trash and a put back each count once,
and the folder read that follows them brings the list up to date.

Only rows below the chosen folder on its own volume count,
compared as path parts,
never as a text prefix.
Pending and trashed rows,
rows in a [trash folder](#trash-is-never-listed),
non-audio names and AppleDouble sidecars are dropped;
names with percent signs,
quotes,
line breaks or other scripts keep their exact text.
A grant from another provider,
a missing audio permission,
an empty index answer or a failed query keeps the walk as today.

Every row becomes the same document URI,
tree-relative display path,
size and time key the walk gives the same file.
Both sources cut a modification time to its whole second ([`core/FolderIndexPath.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderIndexPath.kt)),
because the media index reports whole seconds while the document provider may report milliseconds,
so an unchanged library writes nothing to the encrypted cache at a launch and its time locks open.
An index registration records that the unseen walk follows,
so the cache stays closed and starts no generation while the walk is to end;
only time and Opus locks or the keystore's answer may open it meanwhile.
Each finished folder reports its exact times to the cache actor,
and queued reports are replaced only by one with the same folder and the same rows,
times included;
none is dropped while the cache is closed,
so memory is bounded by the listing's own rows (one whole-second copy per folder at most)
and the queue is cleared when the cache opens.
When the walk ends or fails,
every folder it reported is tried first,
then the exact times of the whole listing,
root locks included,
and only then may the normal unlock path start a new generation.
A cancelled walk ends nothing:
the newer listing that replaced it keeps the wait and what was reported so far,
and a listing of another folder ends it.
A return to the front that leaves the walk out ends the wait at once,
because an earlier walk of the process has brought every time.
The first launch after this change finds the records and locks written under millisecond times do not match:
the keystore opens the cache without a prompt and the records are rewritten once.
A changed measuring identity clears levels under the old identity,
so the first start after an update that changes the measuring code measures every track again.

`FolderIndexSourceTest`,
`FolderIndexPathTest`,
`LoadingNoticeWiringTest`,
`PlayerControllerBuiltTest`,
`FolderIndexDifferenceTest`,
`PlayerControllerPendingSelectionTest`,
`LibraryLoadSessionWalkPendingTest`,
`LockedCacheLoadTest`,
`FolderWalkResultTest`,
`SafTreeSourceWalkTest` and `PlaybackServiceIndexWalkWiringTest` pin these cases.

## The last track and position

With a chosen folder,
the app keeps the last track,
its path below the root,
the position and the time of writing in this installation's listening-state file in the music folder,
for each folder its own.
[`core/LastPlaceKeeper.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/LastPlaceKeeper.kt)
writes it when playback pauses or stops,
when the track changes and when the app leaves the front,
and not for an unchanged place.
The app's own storage is written at the same moments and once a minute while audio plays,
with the library it belongs to and the time.
Each of its saves writes the whole preference file and forces it to the flash,
so it does not follow the position by the second.

A start takes the place written last
([`core/LastPlace.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/LastPlace.kt)):
on equal times the folder's,
which needs no key store,
and the app's own only when it is newer,
whose sealed track is then waited for,
so the folder's older track never stands in.
[`FolderPlaceRestore.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPlaceRestore.kt)
loads it paused as soon as its place arrives,
even while the list is still being read,
and the list adopts its row when the list stands,
unless the person has chosen something meanwhile.
A saved song that cannot be opened before the list stands says nothing,
loads no other song,
and waits for the list again,
loading by its row once the list stands.
A folder that has not answered after `FOLDER_ANSWER_GRACE_MILLIS` leaves the app's own place in use.
A headset's or notification's play request starts with the same place.
Playback mode and the files that cannot be played stay in the app's own storage,
and so does the whole place with Android's media library.
`LastPlaceKeeperTest`,
`FolderPlaceRestoreTest`,
`SavedSessionResumeFolderTest`,
`SessionStoreLastPlaceTest` and `MusicFolderOwnerTest` pin these rules with stand-ins;
nothing of this has run on a device or an emulator.

## Music-folder cache operations

[`MusicFolderCache.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/MusicFolderCache.kt) serves truepeak-core's
`CacheFolder` and `AppFolder` traits over Android folder grants.
It resolves the topmost persisted grant that contains the remembered opened folder
and already holds the hidden `.monochromatic-music-player` folder,
or the opened folder itself;
grants of other providers are never compared as paths,
and the chosen folder is read from `LibraryRoot.rememberedRoot` rather than inferred from the grant list.
This is **written by Claude**:
each read or append asks the provider for one detached descriptor and keeps it in the returned record-file handle until that handle drops,
so one append of levels opens the file once and closes it once however many records it holds,
and the shared logic keeps no handle for the folder's life.
The store remembers the document id of each cache file it found or made until the folder changes or a provider call shows it is gone,
so one child lookup serves a file name.
A new file is written through one created handle,
closed,
then renamed;
Android's provider still asks for a media scan at creation,
at the close of a writable handle and around the rename,
and the hidden cache folder has no `.nomedia` file because its dot name already marks it hidden.
The wait between facts writes while measuring is at least half a minute (see [the facts file on a cloud drive](../design/plan-the-levels-file-on-a-cloud-drive.md)).
renames refuse an existing target,
and any provider-chosen different name removes the new file.
`music_folder_cache_folders.rs` implements the traits and the temporary-name write protocol;
`music_folder_cache_jni.rs` and `music_folder_cache_jni_store.rs` run every Kotlin call
on a dedicated `music-folder-provider` thread,
so a hanging provider blocks only the library worker that waits on it,
never the main thread,
the cache actor or a track start.
Errors keep provider words out of logs
and map a missing folder,
a provider without create support,
a refused write and a full card to distinct `io::ErrorKind` values
(`NotFound`,
`Unsupported`,
`PermissionDenied`,
`StorageFull`).
The app's own folder `music-folder-library` holds the notes and installation writer number
and stays off a new phone:
both `backup_rules.xml` and `data_extraction_rules.xml` include only the settings preference file `settings.xml`,
so the opened folder,
the saved song and its place,
caches and the ledger are not copied.
The settings are also mirrored under their 0.2.1-alpha.6 names in the session preference file.
On the first read of a process the session file wins wherever the two files differ,
a missing key included,
but only once a marker in the session file says the mirror is complete;
without that marker the mirror is written from `settings` and nothing is taken back,
so a restored backup on a new phone and a build from `main` with the split and no mirror keep their settings.
A setting write writes the session file first and `settings` second,
`0.2.1-alpha.6` leaves keys it does not know alone,
and the mirror is complete again after either path,
so going back to that release reads every setting and a change made there returns at the next update.

## The kept list of a folder of another provider

A folder whose provider is not Android's own storage cannot have track addresses built from paths,
so [`MusicFolderHeldListFiles`](app/src/main/kotlin/dev/monochromatic/musicplayer/MusicFolderHeldList.kt)
keeps the last whole walk's list under `no_backup/music-folder-lists`,
named by the hash of the folder address.
While the folder holds its own facts file,
the list is clear beside that file's clear names and the private cache and its key store stay asleep;
a folder that cannot be written keeps its list sealed with the private cache's key,
and when it turns to the private cache its clear list is deleted.
A refused write leaves a `MusicFolderHeldList` warning in the log;
the last place stands in the folder's own listening-state file,
not in this list.
A start reads that list once and shares the read between the opening and the service;
a list already held in memory answers without reading the file again.
The start compares the walked rows with the kept list in one pass without a second list,
and a song gone from the folder stays gone after a restart.
The list is written only when its digest or its sealing changed.
Reading fills packed rows from the stored document id and path without building and taking apart each address.
`MusicFolderHeldListTest`,
`MusicFolderHeldListPiecesTest`,
`KeptListHeapTest`,
`KeptListReadOnceTest`,
`RestartFromKeptListHeapTest` and `FolderStartHeapTest` pin these rules.

## The chosen folder's library in the running app

One [`MusicFolderOwner`](app/src/main/kotlin/dev/monochromatic/musicplayer/MusicFolderOwner.kt) serves the process
(`MusicFolderProcessOwner.kt`),
because two owners would mix their records in one file.
It opens the remembered folder when the playback service is created,
when a folder is picked and when a rescan runs,
and it closes that folder when another is chosen or the grant is gone.
It asks [`MusicFolderFacade`](app/src/main/kotlin/dev/monochromatic/musicplayer/MusicFolderFacade.kt),
which `MusicFolderCacheFacade.kt` provides over `MusicFolderCache`.
An answer about a failed write carries the exception,
whether an earlier write worked and how many bytes were needed,
which decide the message.

The path from a launch to the first level:

1. `PlaybackService.onCreate` asks the owner to follow the remembered folder,
   and returns at once.
2. The owner's thread reads the remembered folder and its grant.
3. The facade is made and opened,
   which asks no provider.
4. The library worker asks the provider which granted folder holds the cache,
   reads this device's files and answers "opened".
5. The levels go into the native gain table,
   which needs no key store.

A track that starts before step five starts as it does without a level.

Only the opening answers with the whole list.
The folder's last place is answered by the first run that can name its track,
without waiting for the later runs of a long list:
the very first where addresses follow paths,
and the first after the kept list stands where they do not.
A missing place waits for the last run.
A place that arrives before the list stands selects its song at once,
paused,
and the list adopts its row when it stands.
An answer to a look or to a flush of measured levels carries the rows of the tracks whose facts changed since the one before,
and a row with nothing in it says that nothing about its track counts any longer.
An answer about a written last place carries no row.
[`MusicFolderKnownLevels`](app/src/main/kotlin/dev/monochromatic/musicplayer/MusicFolderKnownLevels.kt)
applies the rows to what it holds,
so an answer takes away nothing it does not name.
A record that could not be written is named once after it was measured or seen,
and the app keeps its level privately then.
On the Rust side a batch added to the file reads none of the library's other records.
A look still goes through every file it walked,
and a write that makes the file anew still goes through every record.
`music_folder_answer_size_tests.rs` and `MusicFolderAnswerCostTest` count the entries of each answer
for libraries of 1,000,
10,000 and 100,000 invented tracks.

For a provider whose document ids say nothing about paths,
the levels reach the table with the answer to the first walk,
because only a walk pairs paths with track addresses.

Every finished walk of the chosen folder is handed over,
a walk that was not whole too
(`ChosenFolderWalks.kt`);
the media index is no walk.
Where the index has nothing for the folder,
the launch lists the file's list when it arrives before the walk has shown a track,
and the walk follows (`FirstListOfFolder.kt`).

`MusicFolderOwnerTest`,
`FirstListOfFolderTest`,
`MusicFolderNoticesTest` and `SafTreeSourceWalkTest` pin these rules with stand-ins.
Nothing here has run on a device or an emulator.

## Prepare the Android toolchain

Run commands from the repository root.
Install the repo-managed JDK,
Android command-line tools,
Rust toolchain,
and `cargo-ndk`,
then install this app's SDK and NDK components:

```bash
pants --no-pantsd export-codegen //:prepare.android
```

`prepare:android` accepts Android licenses and installs platform `android-37.2`,
build tools `37.0.0`,
the highest NDK GitHub's machines carry
([why no version stands here](../../../doc/decision/the-android-ndk-is-the-highest-one-on-githubs-machines.md)),
platform tools,
and the `aarch64-linux-android` and `x86_64-linux-android` Rust targets.
The root `prepare` task also runs `prepare:android`,
but includes unrelated workspace preparation.
The settings of the account name `ANDROID_HOME` and `ANDROID_SDK_ROOT`,
at `<data home>/monochromatic-dev/toolchain/android-sdk/current` that `chromapm install` makes,
so no machine-local `local.properties` is required.
The Gradle wrapper reads the locked JDK path from `chromapm.lock.json` when `JAVA_HOME` is unset or invalid,
so Gradle finds the JDK `chromapm` installed without a runner exporting it.

## Build, install, and run

```bash
pants --no-pantsd export-codegen //package/music-player/android-app:build.native
pants --no-pantsd export-codegen //package/music-player/android-app:build
pants --no-pantsd export-codegen //package/music-player/android-app:build.release
pants --no-pantsd export-codegen //package/music-player/android-app:install
pants --no-pantsd export-codegen //package/music-player/android-app:run.release
```

- `build:native` compiles only the release-mode Rust shared libraries for both supported ABIs.
- `build` rebuilds the native libraries and assembles the debug APK.
- `install` installs the debug APK under the release package name,
  which fails with a signature mismatch on a device
  that holds the release-signed app.
  Setting the environment variable `ORG_GRADLE_PROJECT_debugApplicationIdSuffix` to `.duck` installs it beside that app
  as `dev.monochromatic.musicplayer.duck`,
  with its own data,
  so the installed app is never replaced or wiped.
- `build:release` rebuilds the native libraries and assembles the optimized,
  non-debuggable release APK.
  The release variant uses the debug signing key so it can be installed without a separate keystore,
  unless `MUSIC_PLAYER_KEYSTORE_FILE`,
  `MUSIC_PLAYER_KEYSTORE_PASSWORD`,
  `MUSIC_PLAYER_KEY_ALIAS`,
  and `MUSIC_PLAYER_KEY_PASSWORD` are all set in the environment (or as Gradle properties),
  in which case it is signed with that key.
  Setting only some of them fails the build.
  The release workflow signs this way with the project key (`doc/runbook/release-the-music-player.md`).
  The app's `versionName` and `versionCode` come from the `version` in `../desktop-app/Cargo.toml`.
- `install` rebuilds the native libraries and installs the debug APK on a connected device.
- `run:release` builds the release APK,
  installs it on every attached device,
  and launches `MainActivity` on each device.

## Cold start

The launcher theme `Theme.MusicPlayer` paints the system starting window and,
on API 31 and later,
the splash screen with the player's own canvas:
`@color/player_canvas` is white in light and pure black in dark,
matching the `PlayerTheme` canvas (D34,
D41).
The splash icon is `@mipmap/ic_launcher`.

Until `PlaybackService` binds,
`MainActivity` draws `startingPlayerContent`
([`StartingPlayer.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/StartingPlayer.kt)),
the real player layout over an empty `PlayerContentModel`,
so the first frame has the player's shape instead of a starting gate.
While the library loads the empty-library notice stays off the player's frame.

The manifest marks the application `<profileable android:shell="true" />`,
and
[`app/src/main/baselineProfiles/baseline-prof.txt`](app/src/main/baselineProfiles/baseline-prof.txt) and
[`app/src/main/baselineProfiles/startup-prof.txt`](app/src/main/baselineProfiles/startup-prof.txt)
carry the methods a start and the first fling of the folder list,
the song list and Search executed,
recorded with `am start-activity --start-profiler` and `am profile start` and mapped back through the R8 mapping.
Run `pants --no-pantsd export-codegen //package/music-player/android-app:profile` on a connected,
unfolded device that holds an
indexed library to record them again.
It clears the app's data first;
`node bin/record-baseline-profile.ts --keep-app-data` keeps it,
for a library behind a chosen folder.
AGP packs them with the library profiles through `androidx.profileinstaller:profileinstaller` into `assets/dexopt/`,
so the profile reaches a phone that installed the APK outside a store;
ProfileInstaller writes it on the first launch and Android's background dexopt compiles with it.
The release build's `verifyReleaseBaselineProfile` task fails when the built profile names none of the functions that
draw a row:
the generated `SongRow`
and `folderNameLine` in `FolderNameList.kt`,
through [`bin/verify-built-baseline-profile.ts`](bin/verify-built-baseline-profile.ts).
On the Pixel 9 Pro Fold emulator image (`android-37.2`) on 2026-12-31,
three alternating rounds of a fresh install with and without the packed profile logged
`ProfileInstaller: Installing profile` on first launch in both arms;
after `cmd package bg-dexopt-job`,
the APK with the profile was `status=speed-profile [reason=bg-dexopt]` with a 6,800,072-byte odex,
and the same APK with `assets/dexopt/baseline.prof` and `baseline.profm` removed was
`status=verify [reason=bg-dexopt]` with a 49,920-byte odex.
Flinging the folder list,
the song list and Search gave 16 ms p50 in both arms and p90 16 to 18 ms,
so the emulator showed that the profile changes what dexopt compiles,
and no frame time outside the run-to-run spread.
A slower device shows it.
On a tablet with a Snapdragon 835 and Android 17 on 2026-12-31,
the song list of a library with 1,000 songs was flung twelve times a round,
three rounds in turns,
each after a fresh install,
one start and `cmd package compile -f -m speed-profile`:
with the profile that names the rows 90 percent of the frames were ready within 10,
10 and 11 ms,
with the profile before it within 14,
14 and 13 ms;
late frames were 0.12,
0.00 and 0.11 percent against 0.35,
0.58 and 0.23.
The start did not change (397 to 432 ms against 391 to 439).
Without any compiled profile the same tablet needed 720 to 784 ms to start,
and 3 to 4 percent of the frames were late.
Unapproved and non-final:
an agent round wrote these sentences and the owner has not checked them.

## Test

```bash
pants --no-pantsd export-codegen //package/music-player/android-app:test.unit.app
pants --no-pantsd export-codegen //package/music-player/android-app:test.unit
pants --no-pantsd export-codegen //package/music-player/android-app:test.native
pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented.build
pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented
pants --no-pantsd run //package/music-player/android-app:test.instrumented.device
```

- `test:unit:app` runs the app's JVM tests without a device or an Android native build;
  it builds the text bridge for the host with Cargo.
  It also runs the Compose wiring tests described below,
  which need JDK 21 or newer.
- `test:unit` runs the TypeScript tests of `bin/`.
- The push checks run these,
  the Rust host tests,
  detekt,
  Android Lint,
  Clippy for both ABIs
  and `test:instrumented:build`
  when the app,
  a crate it is built from or its toolchain changed,
  and once a day
  ([what the check does](../../monorepo-task/core-exec/README.md#the-android-app-check)).
  The host checks run no test on a device;
  the separate `music-player-android-device-tests` check boots a disposable headless emulator
  and runs `test:instrumented` and `test:instrumented:device`
  once a night when something it reads changed since its last green night,
  never on a push or a request
  ([what the check does](../../monorepo-task/core-exec/README.md#the-android-device-tests-check)).
- `test:instrumented:build` builds the app and instrumented-test APKs without running them.
- `test:instrumented` rebuilds the native libraries and runs the full instrumented suite on a connected device
  through `bin/instrumented-runner.ts`.
  The push check runs it on an emulator of the app's target API.
  Set `ANDROID_SERIAL` when more than one device is attached.
  The runner installs both APKs with `adb install -r` (keeping app data and grants),
  generates disposable synthetic 440 Hz ten-second `.flac`,
  `.opus` and `.mp3` fixtures with host `ffmpeg`,
  pushes them under the app-specific
  `/sdcard/Android/media/dev.monochromatic.musicplayer/MonochromaticTestFixtures` directory rather than the
  user's Music library,
  pushes `bench.opus` and `bench.flac` into the app's external files directory,
  rescans MediaStore twice,
  verifies every fixture row,
  grants `READ_MEDIA_AUDIO` and verifies the grant in `dumpsys package`.
  It parses `am instrument` output to record selected classes and skip totals and fails on any skipped case,
  failed case or missing required coverage class;
  fixture preparation is removed after the run.
  Decoder and playback instrumented cases fail loudly with the preparation command when indexed audio or a
  fixture is absent instead of skipping.
- `test:instrumented:device` uses the same fixture preparation and parsing route and installs both APKs with
  `adb install -r`,
  running the silent `PeakSweepWorkerTest` class by default while retaining app data and grants;
  pass another fully-qualified class with the `class` arg.
  Both routes use the tool-provisioned `adb` from `$ANDROID_HOME/platform-tools/adb`.
  Android's `am instrument` can exit successfully when a test fails,
  so the runner parses its status lines rather than trusting the exit status.

Core unit cases wait for observable conditions under a bounded wall-clock limit
(`app/src/test/kotlin/dev/monochromatic/musicplayer/core/WaitUntilCondition.kt`);
a fixed delay stays only where a case checks that nothing happens.

### Compose wiring tests

`app/src/test/kotlin/dev/monochromatic/musicplayer/wiring` renders the real `trackListPane` and `playerHost`
on the host JVM with Robolectric 4.18.1 and the Compose UI test rule (`ui-test-junit4`,
version from the Compose BOM;
`ui-test-manifest` in debug),
over a `PlayerController` with `FakeAudioEngine` and invented tracks.
No emulator is involved.
They cover the Compose call sites that no pure function can reach:

- which row is selected for a playing index,
  and how the marker moves on next and previous,
- where a page opens,
  what a reveal and a folder reveal scroll to,
  and that a track change alone never scrolls,
- that a track added to the shown folder gets its row and supporting line,
  and a folder change opens its page,
- that the next measure pass starts at the first visible track,
  seen through a recording content provider.
- that a reported analysis failure is a system notification and never an in-app message,
  that nothing at all appears with notifications off,
  and that the tap-time play failure still shows in the app (`AnalysisFailureWiringTest`,
  which reads the feedback queue and the notifications that the Robolectric shadow records).
- the generated Search page's restyle (D126),
  in the desktop `ui_search_restyle_tests.rs` on the shared `search.slint`
  and through the real host in `SearchPageInTheAppWiringTest` on Android:
  the field,
  Clear,
  status words,
  result rows,
  fold hop,
  keyboard ways,
  right to left and large text.
- the flush rows beside the crease (D130),
  in `RowAlignmentWiringTest` and `TemplateEditorAlignmentWiringTest`,
  which render the real right pane (title bar,
  subfolder heading,
  rows) with an upright fold reported and without one,
  with native graphics:
  the title bar,
  the subfolder heading and the row text start at one x for no clearance,
  the 22.64 dp floor,
  a 10 dp
  and a 60 dp clearance,
  the end side ends at one x under an end clearance,
  the playing row's fill begins at root pixel 0 and its keyboard ring (outer ring at pixel 0,
  near ring inside it) keeps at least 8 dp from the text,
  the playing row carries a 4 dp accent bar 8 dp left of its title on the cover,
  beside the crease and at 200% text,
  no other row and no heading carries one,
  and the
  template editor's first field row starts its text under the `Fields` heading with and without the crease inset.

- the Search field caret,
  in `SearchFieldCaretWiringTest`:
  typing after a fold change lands after the kept query,
  the Search shortcut acts in its own event and refocuses a field that lost focus,
  a caret the person placed in the middle is kept,
  it comes back after the state is saved and restored,
  and a closed page leaves no field behind,
- the Search shortcut putting the caret at the end without selecting,
  in `SearchPageInTheAppWiringTest`,
- the Search field's TalkBack name,
  in `SearchPageInTheAppWiringTest`:
  TalkBack is given `Search music` once on the empty field and once beside a typed word,
  while the field stays a typeable edit box,
- a tap on a Search result through the real host,
  in `PlayerHostWiringTest`:
  the first tap selects the track paused,
  the second starts it (D127).
- the mode control's geometry,
  in `PhoneBarsWiringTest` at the phone's width and in `DeckOwnRowWiringTest` at 650 dp where the control has a row of
  its own (D135,
  D136):
  the outer edges of the control line up with the outer edges of the elapsed and total time labels,
  in one row the Shuffle segment takes exactly the width the other three segments leave after their shared edges,
  and every segment keeps its width when the mode moves.
- where the feedback overlay floats (D29,
  D83),
  in `FeedbackOverlayPlacementWiringTest` on the folded cover:
  `theUndoMessageFloatsSixteenDpAboveTheDeck` puts an Undo message's bottom edge 16 dp above the deck's top edge,
  and `theUndoMessageKeepsItsGapOnATallerDeck` puts it the same 16 dp above a deck drawn at the 1.5 text scale,
  which stands 88 dp higher than the cover deck's 248 dp;
  `theDeckAndTheListKeepTheirBoundsWhileAMessageShows` keeps every edge of the deck and of the track viewport,
  while the message is shown and after it is dismissed,
  and `theFolderPickerKeepsItsBoundsWhileAMessageShows` keeps every edge of the folder browser's own row,
  with the picker opened through the title trigger;
  What the cases were shown failing on:
  the two gap cases,
  on the placement that put the overlay at the page's bottom edge,
  where the message's bottom edge was 232 dp below the deck's top edge,
  which is the deck's 248 dp less the message's own 16 dp inset;
  `theUndoMessageKeepsItsGapOnATallerDeck`,
  on a placement that used the cover deck's 248 dp as a constant,
  which the cover case passed,
  while on the taller deck the message's bottom edge landed 72 dp below its top edge;
  the two no-resize cases,
  on a stand-in placement that took the message's height out of the page,
  instead of floating it,
  which raised the deck's top edge by 100 dp and the folder browser's bottom edge by 100 dp.
- the player without tracks,
  in `PlayerWithoutTracksWiringTest`:
  no passage between its states moves the header,
  the playback controls or the list area
  (cover,
  unfolded and sideways),
  the controls are told as switched off,
  the message is one live element,
  Tab reaches both buttons,
  each button has a 48 dp hit area,
  the headline stands where the first track title would,
  both buttons can be brought up at the largest text size on a small phone,
  and no text stays on the tabletop hinge.
  Each case was seen failing with the code it guards taken out.
- the shared first-start pane through the real host,
  in `FirstRunWiringTest`:
  a real click and Enter press each button,
  TalkBack meets the message before its buttons and hears it once in every state,
  the sentence keeps its 24 dp line height,
  a 320 dp phone breaks the headline into lines about equally long,
  and right-to-left reading puts the message at the right edge.
- the message of the empty player in the nodes Android gives TalkBack,
  in `EmptyMessageSpeechWiringTest`:
  for every state that draws the message,
  one screen-reader-focusable heading and polite live region carries the whole text,
  has no child stop,
  and stands between the header and its first button in Android's accessibility tree.
- the narrow header's Open action,
  in `OpenActionWiringTest` at 360 dp and `OpenActionWideHeaderWiringTest` at 900 dp (D166,
  D226):
  a title that fits keeps the word `Open folder`,
  a title that fits only beside `Open` reads `Open`,
  a cut title drops its label altogether,
  also in the unfolded left pane header,
  and the picture-alone button keeps a 48 dp target and speaks `Open folder`.
  The shared header measures probes of the labelled and short actions before it decides,
  so the cases count only the placed nodes.
- the Memory for track levels setting (D144,
  D217),
  in `MemoryWiringTest` on the folded cover,
  the unfolded inner panel and the dark scheme,
  at 100 and 200 percent text,
  and in `TrackLevelMemoryLimitRuntimeTest` and `TrackLevelMemoryLimitTest`:
  the Settings row and its summary,
  the generated page and Back,
  the Automatic size,
  the power-of-two steps,
  the typed number and its selection,
  Enter,
  Done,
  leaving the field,
  Escape and Back,
  the digit-only rule,
  the range clamp,
  the reset state and its line,
  the 48 dp targets,
  the spoken names and roles,
  the keyboard reaching every control,
  the player shortcuts staying off while typing,
  the fold,
  right to left and reduced motion,
  and the one applier function called at start and at each change and not otherwise.

The waits for a scroll or for a background measure pass use `waitUntil` with a wall-clock limit,
and every `@Test` has a `timeout`,
so a mutant that stops a scroll or a frame should fail fast instead of hanging the run.
`app/src/test/resources/robolectric.properties` selects API 36 and a bare `Application`.
API 36 is the test harness's rendering API,
not the app's `targetSdk` (37):
under Robolectric 4.18.1's API 37 runtime jar the pixel captures these cases compare drift,
and a full unit run at `sdk=37` failed 10 cases while the same code passes on the API 36 jar
(`doc/troubleshooting/robolectric-api-37-pixel-captures-differ-from-api-36.md`).
Robolectric loads its framework jar for that API from `app/build/robolectric-runtime`,
which Gradle fills from the `robolectricRuntime` configuration (`org.robolectric:android-all-instrumented`),
so a run needs the network only once,
to fill the Gradle cache,
and works with `--offline` afterwards.
The test JVM also gets Robolectric's documented `--add-opens` flags (see `app/build.gradle.kts`).
The wiring cases add about 13 s to the full unit run (measured from the result files of the run that added them).

## Peak cache rule

The rule is to measure and cache on disk and cache in memory aggressively,
and only evict what doesn't fit.
[The shared core](../truepeak-core/README.md#peak-cache) names the memory cap.

`TruePeakGain.setMemoryLimit(megabytes)` takes whole megabytes or `null` for Automatic
and sends a non-waiting message to the native service actor.
The actor applies `PrivacyCacheLibrary::set_cap` and the gain table's `set_budget`
from the same `cache_budget::split` budget.
`TruePeakGain.memoryLimitSizesMegabytes()` returns the automatic whole-MB size
and the largest whole-MB size the device allows without opening the service.
A limit chosen before the service exists stays in memory
and is used from the first cache opening.
The limit is not persisted by these functions.

Lowering the limit evicts cache chunks and gain-table entries at once.
Raising it preloads cache records again at idle
and restarts the library walk when the gain table had been full.
A failed save during the change is logged
and the chosen limit stays in force.

The actor caches the startable keys of the playing and open pages
while the page,
listing,
saved track and visible Search rows stay unchanged,
so a scroll derives keys only for what changed.
A failed cache-records preload keeps held gains,
lets the library walk continue with ordinary lookups,
and retries preload at the next save.

The time and Opus locks a listing renews are built from content IDs the cache already knows.
`ActorState::finish_view` looks up only the rows whose content ID is still unknown in `PrivacyCacheLibrary::lookup`,
matched by file name,
size and time,
and stores the content ID each cache record carries;
no music file is opened to renew a lock.
That lookup logs its elapsed milliseconds and row count without names,
so a phone run can tell whether the whole-library step matters.
A new or changed file keeps no content ID until its measurement arrives through `ActorState::put`,
which carries the content ID of the file the sweep opened to measure.
When times do not fit and an Opus lock must open the store,
`Cache::fall_back` in [`truepeak-core/src/cache_flow/unlock_steps.rs`](../truepeak-core/src/cache_flow/unlock_steps.rs)
ranks each folder's Opus files by size alone,
reads only one lock's `K + EXTRA` candidates,
moves to the next lock index only when that lock does not open,
and stops after `OPUS_TRY_LOCKS` lock indices per folder.

## Early cache start and locked selections

`MusicPlayerApplication` starts the cache service on its process-start worker right after the native library loads,
the saved memory limit is applied,
and `startCacheService` calls `TruePeakGain.startEarly`.
That creates the shared native service and starts its quiet keystore ask off the main thread,
whether a window,
a media button,
the playback service,
or the analysis starts the process.
`TruePeakGain.handle` keeps the generation snapshot before service creation and the notice check after the first
view registration.
Main-thread callers use `TruePeakGain.currentHandle` instead of creating or waiting for the service.

`nativeOpenSelectedState` answers three ways,
carried through `SelectedTrackOpen` and `SessionForLoad` to `SavedSessionResume`:
opened with plaintext,
locked for now,
or unusable because an unlocked cache has no secret opening the bytes.
`SessionStore.read` keeps the sealed selection bytes apart from the plain values,
and `SessionStore.save` captures the values on the calling thread and returns at once;
it keeps a stored sealed selection only when the cache stayed locked and the save names no track,
while a track whose seal fails drops the older stored selection and saves its own place.
A locked selection waits off the main thread in `SavedSessionResume.answerAsync`,
which logs `play request waits for the cached selection to unlock`,
and ends when the cache unlocks or when the keystore's final answer or shared retry schedule ends it.
It keeps waiting while a platform keystore call still runs or an unseen walk is to end,
without holding a thread the app needs and without delaying the library,
so a late Opened answer can still restore the saved track in that session.
A request that stays locked logs `play request resumes nothing: the cache stayed locked`;
an unusable selection logs `play request resumes nothing: no unlocked cache opens the saved selection`.
A newer Play,
tap,
or pause bumps the request number and wins over a waiting request,
which logs `play request superseded while waiting for the cached selection`;
`BrainPlayer` then ignores media3's follow-up play after the empty resumption marker.
A newer request that starts no playback also logs `newer request starts no playback; removing the waiting notice`
and removes the media-button `Resuming playback` foreground notice;
a newer Play that is waiting or about to play keeps that notice in place while media3 replaces it.
Only a media-button start that finds nothing loaded in the player waits for the cache:
`MediaButtonForeground` promotes that service to a media-playback foreground with the notice `Resuming playback`.
A play key for a loaded track that does not play enters the foreground under the player's own notification,
so its controls stay;
media3 then posts that notification again,
and leaves the foreground when the player was refused the audio,
during a phone call for example.
Other keys and other start commands post nothing.

`LibraryLoadSession` resolves the saved selection without waiting for the keystore,
so the library load finishes and `sessionRestored` flips even when the cache stays locked for the retry window or
the keystore call never returns.
When the selection is still locked at that moment,
`SessionStore.save` keeps both the stored sealed selection and its saved position across saves that name no track.
After unlock,
the saved selection is restored paused at its saved second unless a newer choice or playback exists,
which logs `library load restored the saved track after the cache unlocked` or
`library load skipped the saved track because a newer choice exists`.
A wait that ends locked logs `library load kept the stored selection because the cache stayed locked` and keeps
saving with the stored selection preserved.
`PeakSweepService` refuses to plan or start when its ledger read stays locked,
logs `PeakSweepService keeps the stored ledger because the cache stayed locked` or
`PeakSweepService not started; the cache stayed locked`,
and leaves the ledger file untouched.
A gain lookup before the library views register waits for unlock on `Dispatchers.IO` and then reads the cache,
so a measured track starts at its saved level while its file opens.
A gain that arrives before a loaded track's first sample has been heard becomes the level that track starts at,
also after a seek or rebuilt output before that first sample;
once a sample has been heard a late gain moves by at most 1 dB per second,
and a rebuilt output continues from the level that was heard.
A new load clears the heard state after the old output closed,
so the old track's level never changes through the load of the next.

## Session save never waits

No session save waits on the main thread for the peak cache actor or for the disk.
`SessionStore.save` captures the session values on the calling thread and returns at once:
- A session with no selection,
  or whose selection payload matches the sealed bytes already stored and remembered from a seal or an opened selection,
  writes its preference keys at once with `apply()`.
  `apply()` updates the in-memory preference map before it returns and queues the disk write.
- Any other selection is sealed and written by one daemon thread named `session-save`.
  A newer capture replaces one still waiting,
  and an older capture whose seal finishes after a newer capture arrived is discarded,
  so the newest state always wins.

Android waits for queued `apply()` writes after `Activity.onStop`,
`Service.onDestroy` and `Service.onTaskRemoved`
(`QueuedWork.waitToFinish()` in `ActivityThread.handleStopActivity`,
`handleStopService` and `handleServiceArgs`).
`MainActivity.onStop`,
`PlaybackService.onDestroy` and `PlaybackService.onTaskRemoved` all call `saveSession()`,
and an unchanged selection's position is written with `apply()` before that callback returns.
A selection whose seal is still blocked on the cache actor when the process is killed keeps the previously stored
selection and its saved position;
nothing waits on the main thread to avoid that.
`SessionStore.awaitPendingSaves` is the bounded wait host tests use before reading the preference file;
production code never calls it on the main thread.
`SessionStoreBackgroundSaveTest` pins these cases.

## When Android refuses a foreground start

Android 12 and later throw `ForegroundServiceStartNotAllowedException` when a background app asks for a foreground
service through `startForegroundService` or promotes a started service through `startForeground`.
Neither refusal escapes the app any more.
`PeakSweepService.startIfNeeded` catches the refused start through `isForegroundServiceStartNotAllowed` in
[`ForegroundServiceStartRefusal.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/ForegroundServiceStartRefusal.kt),
logs it with its cause and remembers the sweep as waiting.
A refused promotion inside `PeakSweepService.onStartCommand` removes the analysis notification,
stops the service and remembers the sweep the same way,
so no notification is left behind.
`PlaybackService` retries a waiting sweep when the app comes to the front in `rescanOnForeground`,
and after a media3 notification update while `isPlaybackOngoing` holds.
A retry starts the service once and clears the waiting state,
and the existing ledger and cache keep a retry from measuring a track twice;
the charging sweep of `PeakSweepWorker` remains the scheduled fallback.
A media-button promotion refused by `startForeground` logs its cause and leaves media3 to handle the key.
`PlaybackService` installs media3's `MediaSessionService.Listener.onForegroundServiceStartNotAllowedException`,
which logs the refusal,
removes a waiting resume notice and stops the started service.
While music plays the service goes on for as long as Android lets it.
`PeakSweepStartRefusalTest`,
`PeakSweepServiceStartTest`,
`MediaButtonForegroundTest` and `PlaybackServiceForegroundStartTest` pin these cases.

## Folder lock reports during a listing

While the library is listed,
each finished folder's own file names,
sizes and times go to the native cache actor
through [`FolderLockReporting.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FolderLockReporting.kt),
from `SafTreeSource` and `MediaStoreSource`.
The entry `nativeReportFolderFiles` queues the report and returns without waiting,
and the actor calls `PrivacyCacheLibrary::try_folder_locks` for that folder,
so a folder lock opens the cache while the listing continues instead of after the whole scan.
The report opens no music file.
For a folder whose times carry a fraction of a second,
the SAF walk reports the provider's exact times first and then the whole seconds,
so either the millisecond locks on phones today or the whole-second locks of the index listing open it.
Unknown folders,
root reports and a folder with too few files open nothing and do no harm.
Once the cache is open,
a later report returns at once without reading its arrays,
the actor drops what is still queued,
and both library sources skip collecting folder files.
A newer scan session supersedes an older one,
and a cancelled scan stops asking.
An early lock opening queues the same quiet keystore reseal as an opening at view registration,
and the final view registration is unchanged.

## Starting gain of a track

A start reads its gain from memory and never waits for the cache.
The sources rank in this order and the start log line names the one that supplied it:
`table` from the shared gain table,
then `saved-session` from the gain the saved session sealed with the restored track's address,
then `cache-while-opening` from a lookup that answered while the file opened,
and `none` when none knew a gain,
which starts at the unknown-level gain `UNMEASURED_START_GAIN`,
0.708 (-3 dB);
the first play of such a song can go over the `-1 dBTP` ceiling.
A native lookup or measurement that cannot run answers `UNMEASURED_START_GAIN` too.

`RustEngine.load` reads the table once and starts the lookup while the descriptor opens.
At most three gain lookups decode at once.
So the playing song is measured beside two that a skip left,
and after three quick skips it waits for the first of them to end:
a lookup whose song a skip left ends before opening the file when a newer song has started and no place was free,
and one already decoding finishes and keeps its level for the next play,
while the background sweep measures the songs a listener skipped at idle.
`RustEngine.finishLoad` reads the table once more just before the native load when that first read found nothing,
without a lock and without waiting,
so a table filled during the open still supplies the starting gain with `source=table`.
A table hit asks the cache nothing further.

A resume by media key and the launch restore start from the gain the saved session keeps with the track's address.
`SessionStore.save` seals the URI,
the display path,
and the known gain in the one encrypted selection record,
so nothing about the track stands in plain text;
the gain is the optional third line of that payload,
written as raw bits and present only when the gain is known,
never for a track that played at the unknown-level start because it was unmeasured.
A lookup or a measurement that failed is the exception:
the engine answers `UNMEASURED_START_GAIN` for it,
and the app keeps that answer as it keeps a known gain,
so the next start is at the same -3 dB and asks the cache again.
`SessionStore.read` and `openSelection*` open the gain with the address,
so it is there as soon as the address is opened.
A saved gain can be out of date when the file was replaced while the app was not running,
so a start from the saved session still asks the cache as a start without a gain does;
a different answer is applied as a late gain through the engine's command queue like any other,
and an agreeing answer moves nothing.
A locked cache keeps the sealed selection and its gain,
and the gain is restored when the cache unlocks.

`StartingGainTest`,
`SessionStoreSelectedGainTest`,
`SessionStoreBackgroundSaveTest`,
`PlayerControllerResumeTest`,
`LibraryLoadSessionTest`,
`LockedCacheLoadTest`,
`SavedSessionResumeTest`,
`SavedSessionResumeLockedTest`,
`BrainPlayerEmptyResumptionTest`,
`MediaButtonForegroundTest`,
`MusicPlayerApplicationCacheStartTest`,
and Rust `service_actor::selection_tests` pin these cases.

## Peak cache reads on a wide page

`NativeBridge.nativePeekPeaks` sends one page to the native service.
When the page's records fit `Cache::prefetch_page`'s one read,
every row comes back at once and no further read happens.
When the page is wider than one read,
`ActorState::get_page_reply` in
[`rust/src/service_actor_pages.rs`](rust/src/service_actor_pages.rs) looks up the visible rows first
and queues the read-ahead window around them in
[`rust/src/service_actor_read_ahead.rs`](rust/src/service_actor_read_ahead.rs).
The window holds two screens ahead in the scroll direction
and one screen behind,
clipped to the page.
The service actor answers queued screen requests before it runs one slice of the read-ahead,
and a newer screen window replaces pending read-ahead work.

[`core/PageScrollReads.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/PageScrollReads.kt) reads the
screen rows of each visible window first,
then asks for the rows around them through `NativeBridge.nativePeekPeaksAhead`.
A newer position cancels a running read ahead and replaces one that has not started.
The page request carries one unit taken from its first row,
so a read ahead whose rows span more than one unit is
refused and logged instead of reading under that first row's unit.

On the [Pixel 6](../../../doc/planning/music-player-peak-cache-repo-plan.md#pixel-6-cache-checks)
the minified release returned the 10 screen rows of a 24,000-row test page,
then the 30 rows around them.
The device test checked the native replies.
The owner's visual check remains open.

## Lint and clean

```bash
pants --no-pantsd export-codegen //package/music-player/android-app:lint
pants --no-pantsd export-codegen //package/music-player/android-app:lint.detekt
pants --no-pantsd export-codegen //package/music-player/android-app:lint.android
pants --no-pantsd export-codegen //package/music-player/android-app:clean
```

- `lint` runs Android Lint against the debug variant and enforces the repository's Kotlin documentation rules.
- `lint:detekt` enforces the repository's Kotlin documentation rules on their own,
  and `lint:android` runs Android Lint on its own.
- The root `pants --no-pantsd export-codegen //:lint` runs the repository's Rust line-budget and rustdoc checks over the nested crate,
  and this app's Kotlin documentation check.
- `clean` removes Gradle build outputs.
  It does not remove the Rust target directory or generated JNI libraries.

## Design records

Use durable decisions for architecture and maintenance context:

- [Android port decision](../../../doc/decision/music-player-android-port.md)
- [Source Root session decision](../../../doc/decision/music-player-session-source-root.md)
- [Live-update rescan decision](../../../doc/decision/music-player-live-update-rescan.md)
- [Just-in-time shuffle decision](../../../doc/decision/music-player-jit-shuffle.md)
- [Peak-sweep parallelism decision](DECISION.peak-sweep-parallelism.md)

## Appearance in Settings

Invert theme starts off.
Turn it on to use the light palette while the system is dark and the dark palette while it is light.
The player remembers the switch in its settings preferences and follows subsequent system changes.
Text follows the system text size,
and the Text size row below Invert theme sets the four sizes of the pane titles,
the group heading letter,
the folder names and the track titles (D215).

The app draws its Compose text in the bundled Roboto Flex (D218),
with each style's text size also setting its optical size.
Every style adds no letter spacing,
and letters take fractional positions,
so the same words at the same optical size are as wide as the desktop's.
A chosen folder,
a chosen Settings row,
the playing song's title in the list or Search,
the matched letters in Search,
the current argument in the template editor help and
the chosen letter rail cell take the font's grade 150 at weight 400,
which reads as bold and changes no letter's width or line break.
All letter rail labels draw at weight 400 so the chosen cell keeps their width,
and every digit has one width so the clocks keep their width as they run.
Text outside Compose (notifications and media controls) keeps the phone's font,
as do glyphs of scripts Roboto Flex lacks,
which fall back to the phone's fonts.

## Text size in Settings

The Appearance group holds a **Text size** row below **Invert theme**.
It opens the page generated from the desktop's
[`text_size_page.slint`](../desktop-app/ui/text_size_page.slint)
([Screens generated from the desktop's Slint files](#screens-generated-from-the-desktops-slint-files)).
In a wide window the page fills Settings' right pane beside the list and the row is marked selected;
in a narrow window the page fills the window with a Back control.
The row's supporting line says **Default sizes** while all four are at their defaults and **Custom sizes** otherwise,
and TalkBack's description names each text and its size.

The page has four rows,
**Pane titles**,
**Group heading letter**,
**Folder names** and **Track titles**,
each with the shared minus button,
editable number and **sp** unit,
and plus button,
and a **Reset text sizes** row below them that is active only while a size changed.
The sizes default to the app's previous sizes (22,
22,
16 and 16 sp),
stay inside 10 to 32 sp,
and are stored under the four shared keys `text_size_pane_title_px`,
`text_size_group_heading_px`,
`text_size_folder_name_px` and `text_size_track_title_px` in the settings preferences,
where a missing key uses the default and an unreadable or out-of-range one falls back to the default of that text alone.
A size is in sp,
so it still grows and shrinks with the system text size,
and a change redraws the pane titles,
the group heading letter,
the folder names and the track titles at once.

The number field asks the keyboard for a number and a Done key:
Done applies the typed number,
an out-of-range number becomes the nearest allowed one,
an empty field keeps the old value,
only digits are accepted,
leaving the field or another Settings row applies the draft,
Escape or system Back while typing restores the old value and stays on the page,
and the minus and plus buttons are disabled and faded at 10 and 32 sp.
The page keeps rows clear of a lying fold,
mirrors right to left,
follows reduced motion,
and grows at 200 percent text.
[`TextSizeWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/TextSizeWiringTest.kt)
opens it through the real app and checks those actions,
TalkBack's words and roles,
the saved values,
right to left,
reduced motion and 100 and 200 percent text.

## Volume in Settings

The Playback group holds a **Volume** row below **Auto-play on select**.
It shows the speaker in the group's pink circle,
the title,
the percentage as text,
and a slider over the width of the text column.
At **0%** the text reads **0%,
silent** and the speaker is crossed out.
The slider moves in whole percentages from 0 to 100 and starts at 100.
A piece at each end counts as that end,
0% or 100%:
a quarter of a 48 dp touch target,
and the way a finger moves on this device before a drag starts,
because the handle stays that much behind the finger.
Between the two pieces the percentages are even,
so both ends are easy to reach and every percentage is reachable.
The arrow keys move by one percentage and Page Up and Page Down by ten,
counted in percentages and not in places on the bar,
so they leave both ends as well.
The change is heard while the slider moves through a ramp only long enough not to click,
and the percentage is written to the settings preferences under `app_volume_percent` when the drag ends.
A kept value that is missing or unreadable counts as 100%,
a value below zero counts as 100%,
and a value over 100 counts as 100.
The app's own factor is the third power of the fraction from the shared
`truepeak_core::app_volume::gain_of_app_volume` function through `NativeBridge.nativeGainOfAppVolume`,
and a message duck multiplies it;
ending a duck returns to the app's volume.
The engine applies the factor to every sample:
100% leaves them bit for bit as without the slider,
0% writes only zeros while the place and the track crossing go on,
and a song's level and measurement are the same at every percentage.
A play started without the app open,
by a headset,
notification or another app,
reads the kept value before its first sample.
Every target is at least 48 dp high;
a vertical scroll of the page over the slider scrolls the page and leaves the volume alone;
TalkBack reaches the slider once and reads it as a slider named **Volume** with its percentage,
and changes it by five whole percent per step.

## Memory for track levels in Settings

A Memory group holds the **Memory for track levels** row.
It opens the page generated from the desktop's
[`memory_page.slint`](../desktop-app/ui/memory_page.slint)
([Screens generated from the desktop's Slint files](#screens-generated-from-the-desktops-slint-files)).
In a wide window the page fills Settings' right pane beside the list and the row is marked selected;
in a narrow window the page fills the window with a Back control.
Its supporting line reads **Automatic,
up to N MB on this device** while Automatic holds the setting,
or **Up to N MB** once a size was chosen.
Automatic is the smaller of 100 MB and one hundred twenty-eighth of the device's memory,
and the setting's range runs from 1 MB to the device's memory.
The control has a minus button,
an outlined number cell with the unit MB that can be typed,
a plus button and **Reset to Automatic**,
which is active only while a size was chosen.
Minus and plus move to the next smaller or larger power of two in MB.
A tap selects the old number;
Done,
Enter,
leaving the field or another Settings row applies it;
Escape and Back put the old one back;
only digits are accepted,
an out-of-range number becomes the nearest allowed one,
and an empty field keeps the old value.
While Automatic holds,
the number shows Automatic's size,
and touching a button or typing chooses a size.
The choice is stored in the settings preferences,
where a missing or unreadable value reads as Automatic,
and is applied once at start and at each change through `applyTrackLevelMemoryLimit` in
[`TrackLevelMemoryLimitApplier.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TrackLevelMemoryLimitApplier.kt).
Every target is at least 48 by 48 dp,
TalkBack reads the number with its name,
value and unit and each button with its action and target size,
and the player's shortcuts do not fire while the number is being typed.

## Permissions in Settings

The About group holds a **Permissions** row above Licenses.
It opens a page with one entry for each permission a person can give or take (D152):
**Music on this device** and **Notifications**.
Each entry says what it is for,
what goes without it,
and **Allowed** or **Not allowed**.
Both are read anew whenever the screen comes back to the front.
From Android 13,
notifications count as allowed only with the permission and the app's notification switch on;
before it,
the switch alone counts.

A press opens Android's prompt while the permission is not held and Android still shows it.
Otherwise it opens the app's page in Android's settings for music,
and the app's notification page for notifications,
also when allowed,
so access can be taken back.
Asking for notifications here counts as the one ask of D107.

Nothing elsewhere in the app points to the page.
[`PermissionsModel.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt) holds the words
and the rules,
[`PermissionsAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PermissionsAccess.kt) reads Android,
carries out a press,
and wraps the generated page in the frame that keeps the status bar,
the navigation bar and the crease clear;
the page itself is generated from the desktop's
[`permissions_page.slint`](../desktop-app/ui/permissions_page.slint)
([Screens generated from the desktop's Slint files](#screens-generated-from-the-desktops-slint-files)).

## Licenses in Settings

Settings ends with an About group whose last row,
Licenses,
opens the license notices of the app.
The text is the APK asset `THIRD-PARTY-LICENSES.txt`;
the release notices carry Roboto Flex's SIL Open Font License 1.1 with the bundled font.
`ThirdPartyLicensesAssetTask` in [`app/build.gradle.kts`](app/build.gradle.kts) packs it into every variant:
the file from `pants --no-pantsd export-codegen //package/music-player/android-app:notices` when
`app/build/third-party-licenses/THIRD-PARTY-LICENSES.txt` exists,
else a short note,
so `build` and the instrumented tests work without cargo-about.
With `MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true` (the release workflow) a missing file fails the build.
[`LicensesAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesAccess.kt) reads the asset on the IO
dispatcher,
the shared [`license-notice-blocks`](../license-notice-blocks/README.md) crate cuts it into bounded blocks on the
default dispatcher through its UniFFI bindings,
and the page generated from the desktop's [`licenses.slint`](../desktop-app/ui/licenses.slint)
([Screens generated from the desktop's Slint files](#screens-generated-from-the-desktops-slint-files))
draws only the blocks in view in a `ListView`.
Section and subsection titles are `HeadingText` headings in the title-medium on-surface and label-large primary roles,
wrapped prose is one body-medium on-surface paragraph,
and preformatted lines keep body-small on-surface-variant and their line breaks.
Android sets `shows-about-slint` to false,
so the "Made with Slint" mark and the band it took are left out and the Notices heading closes up under the header;
the page shows Loading licenses while the asset is read and the failure message when it cannot be read.
The list is one keyboard stop and takes the keyboard when the page opens:
Up,
Down,
Page Up,
Page Down,
Home and End scroll it.
On narrow screens Back returns from the notices to the Settings list.
In a two-pane window the notices replace the editor on the right.
Select a template to switch back or use Back or Escape to close Settings.

## Settings icons

Each group uses a fixed circle with a darker symbol of the same hue.
Templates uses cyan,
Playback pink,
Appearance orange,
Memory purple and About blue.
Invert theme has a half-filled circle,
and Text size has a letter-size glyph.

The Settings rows carry the Material Symbols `queue_music`,
`play_circle`,
`autoplay`,
`volume_up` for the Volume row and `volume_off` at 0%,
`format_size` for the Text size row,
`memory`,
`license`,
`shield`,
`library_music` and `notifications` icons,
the shared number stepper draws its minus and plus bars,
and the switch thumb carries `check` and `close`,
embedded as vector path data in the shared Slint files under
[`../desktop-app/ui/`](../desktop-app/ui/settings.slint).
The icons are Apache License 2.0 material from `google/material-design-icons`,
and the license text is `LICENSES/Apache-2.0.txt` at the repository root.
The source files,
commit and style are named in the [package README](../README.md#third-party-icons).

## Custom control sizing

A requested minimum control size applies to both the visible control face and its owned layout target unless the
requirement explicitly says touch-target-only.
Transparent hit padding does not satisfy a requested visible minimum.

Custom interactive Compose controls reserve at least `48dp` by `48dp` inside layout.
Do not rely on Compose expanding touch targets outside undersized bounds,
because adjacent expanded targets can overlap.

## Theme and crease

The theme follows the system accent as its only platform color (A3,
D108).
On API 31 and later the root is the middle tone of the system accent palette,
`android.R.color.system_accent1_500`,
and below that it is the Fold baseline `#4E5E8B`.
Every role is then derived from the root in OKLCH by the shared [`theme-roles`](../theme-roles/README.md) crate,
called from Kotlin through its UniFFI-generated `dev.monochromatic.musicplayer.theme` bindings
on the same JNI backend and application loader Search uses.
[`PlayerTheme.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTheme.kt) keeps the system-accent reader,
the Material 3 slot mapping,
the day/night switch and the baseline palette used when the native library does not load.
If the native theme bindings cannot load,
the app still opens with that baseline palette.
It maps the roles onto every Material 3 slot,
so the platform's `dynamicLightColorScheme` and `dynamicDarkColorScheme` are not used,
and carries the roles Material has no slot for (the Search match fill) in `LocalThemeRoles`.
`app/src/test/resources/theme-roles-vector.txt` (written by the Rust code,
with its source hashes in the header) is checked by the shared crate's `theme_roles_fixture_tests.rs`.
Dark keeps a pure-black canvas under every root (D41) and light keeps a white canvas (D34).
Every other gray,
the dark deck included,
carries the root's hue unless the root is completely neutral (D118),
with the dark deck at `#151518` for the baseline root,
and no accent is grayer than the grays of its scheme (D121).
The track menu card is the canvas color itself,
with a 1 dp `outline-variant` outline (D119),
and every text role is fitted to WCAG AA on the surfaces it is drawn on,
for any root.
The app draws no gradient.
A future one must interpolate in OKLCH (D108),
because Android blends gradient stops in sRGB.

The crease comes from Jetpack WindowManager (D110,
E2):
[`CreaseDetection.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/CreaseDetection.kt) reads the window's
`FoldingFeature` list through `WindowInfoTracker`,
and [`core/CreaseReading.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/CreaseReading.kt) decides:
a vertical fold is a crease,
its reported width is the width of its bounds,
and the clearance is `max(7.5 mm, reported width)`.
Until the first layout report the `android.hardware.sensor.hinge_angle` system feature stands in.
The player,
Settings and Search read the same answer.

On the unfolded player each pane provides its own clearance
([`PaneClearanceLocals.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PaneClearanceLocals.kt),
rule in [`core/PaneClearance.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/PaneClearance.kt)):
text in the left pane (the folder header,
folder names,
the deck,
the undo toast) ends half of `max(7.5 mm, crease width)` before the shared edge,
text in the right pane (header,
track rows,
subfolder headers,
the message without tracks) starts that far
after it,
and backgrounds and containers still span the band.
A window with no crease keeps the ordinary insets.
Beside the crease only text dodges it (D130):
a track row's box (the current row's fill and 4 dp accent bar,
the state layers and the ring) spans the pane from edge to edge,
and its text starts in the column of the subfolder headings and the title bar;
the bar sits 8 dp left of the text,
so it stays clear of the text at every width and text size
([`core/TrackRowGeometry.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackRowGeometry.kt)).

The same split carries the tabletop band.
In tabletop posture the half-opened device puts a hinge band across the window (E3).
The same `FoldingFeature` list carries it:
a fold the platform reports horizontal and separating is the band,
and one that separates nothing (a flip opened flat) is not.
Which way the fold lies is the window's business,
not the device's:
half-opened in a portrait window the Fold reports the panel's hinge as a vertical crease at x = 1038,
which is E2's case and moves text sideways,
and the same posture in a landscape window reports `orientation=HORIZONTAL` at y = 1038,
which is E3's case.
A reported band of no height is widened to D110's physical floor,
`max(7.5 mm, folded width)` shared half above and half below the fold,
by `tabletopDodgeBand` in
[`core/CreaseReading.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/CreaseReading.kt).

[`core/TabletopRowHop.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/TabletopRowHop.kt) holds E3's rule:
a row whose text the band would touch is placed past the band,
and every row after it moves by the same distance,
so the list stays continuous with an empty strip at the hinge.
The row moves whole:
its box,
its fill,
its state layers,
its ring,
its divider line and its tap target go with its text,
so a title is never drawn inside its neighbour's row and a tap on a title always hits its own row.
Which row hops is decided by its **text** (D130):
the strip is as tall as the gap between the band's bottom edge and the crossing row's highest text,
so that text comes to rest on the band's bottom edge and the row's own padding still reaches the band.
A band that falls in the gap between two rows' text touches no glyph and moves nothing,
which is also what the opened posture does,
where the platform reports no band at all.
The strip is a placement offset,
`Modifier.tabletopRowOffset()` in
[`TabletopChildHop.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TabletopChildHop.kt),
so the list's own layout keeps its offsets and the rule never reads back what it moved.

What a reader sees is the accepted cost of the option the owner chose:
a row past the hinge holds still for one row of scroll and then moves up by one row,
and the row leaving the hinge jumps by the band's height plus its own text's height.
`TabletopHopMotionTest` measures both in the Fold's pixels
(one-line rows:
a hold of 117 px and a jump of 117 px for a row past the hinge,
169 px for the row leaving it;
rows with a supporting line:
175 px and 213 px),
and `TabletopRowHopTest` pins that no two boxes overlap and that a band touching no text moves nothing.
Bands measured from the drawn text alone,
which is what the second build did,
are rejected:
they left a title 26 px inside the box of the row below it,
so it read as that row's second line and took that row's taps.
Every text surface E3 names moves its rows this way:
the track list's rows and subfolder headers,
the folder grid's cells,
the alphabet rail's cells,
and the deck,
whose heading,
seek row and controls group each hop whole rather than laying their texts over each other.
The band reaches every surface through the `LocalTabletopBand` composition local
([`TrackListPane.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt)),
which [`PlayerContent.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt)
widens to the floor and provides.

Every other surface that draws text in the tabletop window moves its text out of the same band,
and `TabletopTextCoverageWiringTest` holds one case per surface it renders:
`theSettingsFormHopsTheRowTheBandCuts` for the Settings form on the single page and in the wide form's list pane
([`SettingsAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsAccess.kt),
which wraps the generated [`settings.slint`](../desktop-app/ui/settings.slint) form),
`theTemplateEditorHopsTheBlockTheBandCuts` for the template editor on its page and in the wide form's right pane
([`TemplateEditor.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt),
whose headings,
preview rows,
notes,
field,
field rows and reset button are numbered the same way).
`theTemplateEditorFieldDividerFollowsItsRow` and `theTemplateEditorPreviewDividerFollowsItsRow`
pin the editor's row dividers to their rows,
and the alphabet rail's section hairlines take the same row offset.
The generated Search page's result lines and status lines hop off a lying fold through the real host in
`SearchPageInTheAppWiringTest` (`aLyingFoldMovesResultTextOffItsBand` and `aLyingFoldMovesTheStatusTextOffItsBand`).
The message without tracks is covered by `theMessageHopsTheHinge` in `PlayerWithoutTracksWiringTest`.
The feedback overlay
generated from [`overlays.slint`](../desktop-app/ui/overlays.slint)
moves its message stack out of the band through the shared `RowClearOfLyingFold`,
which `FeedbackOverlayWiringTest.aLyingFoldMovesTheMessageTextOffItsBand` checks in a band.
The track menu is the generated `TrackMenu` from
[`menu.slint`](../desktop-app/ui/menu.slint),
whose heading and rows hop whole past the band through `RowClearOfLyingFold`;
[`TrackMenuPopup.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt)
hosts it in a popup window of its own,
so the band is first said in that window's pixels
(`tabletopBandInPopup`),
or its rows would be placed against another window's zero.
A surface that draws one block and has no rows to move one by one
can take `tabletopHoppedBlock`,
which moves the block whole.
A container whose children change forgets the ones it no longer draws
(`TabletopChildHop.retain`),
because a lazy list recycles an index for another item.
Chrome pinned to the window's top edge moves nothing:
the band is the fold,
across the middle of the window,
and the player's top bar and the pages' headers sit above it.
The frames that measured that,
and the per-frame count of glyph pixels inside the band,
are in [`tabletop-hinge-band-frames-2026-12-03.md`](tabletop-hinge-band-frames-2026-12-03.md)
(the round that took them is unapproved and non-final).

## Messages the system tells

What a person did is answered in the app,
by snackbar.
What came about by itself is a system notification (D148),
from one place,
[`SystemNoticeBoard.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/SystemNoticeBoard.kt),
with its words in [`core/SystemNotice.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/SystemNotice.kt).

- Measuring again because no keystore answers:
  persistent,
  on the "Keystore" channel.
  It is withdrawn once the rows on screen are measured or the analysis ends.
- A sound output lost while nobody touched the app:
  not persistent,
  on "Playback problems".
  It is withdrawn when the output opens again.
  The line under the track title says "No sound output" for as long as the output is missing (D150).
  An output that stays away after a play,
  a seek or a load is answered by snackbar instead.
- The selected track's file removed from the folder:
  not persistent,
  on "Playback problems".
  A file the person moved to the trash in the app is not reported.
- The last track that could not be reopened:
  not persistent,
  on "Playback problems".

A lasting state is posted once when it begins,
and a dismissed notification does not come back until the state has ended and begun anew.

Without the notification permission (Android 13 and later),
or with notifications or the channel switched off,
nothing takes the notification's place;
the log gets one warning.
The permission is asked for once,
when the first analysis starts while the app is on screen (D107),
so a person who never saw an analysis was never asked.

## A sound output lost while nobody touched the app

The rules are D150 and D180 in [`design/decisions.md`](../design/decisions.md).
Android reports a lost output in most cases,
and a pulled headset pauses through Android's own broadcast.
In one case nothing is reported:
the system's audio service is away for longer than Android's own retries,
and the stream stays open without ever asking for samples again.

Opening a stream does not start it.
The worker starts it on Play,
pauses it with AAudio's `request_pause` when the player is paused
and stops it with `request_stop` at the end of a track,
so a resting player runs no callback and the audio service's wake lock can go.
Starting,
pausing and stopping are asked for on the worker's thread,
never in the callback.
Pause freezes the stream without flushing its buffers,
so Play goes on with the next sample and nothing is lost or repeated.
Stop plays the buffers out first,
so the end of a track is heard.

So the output's callback counts every time it is asked,
with one relaxed atomic add,
and the worker calls the output lost when the app is playing and that count stood still for a second.
The way for every lost output then takes over:
close,
settle,
open again with growing waits,
tell once.
A resting stream,
one that plays out its last samples and one that waits for a slow drive are never called lost,
because the first two are asked about by their own state
and the third is still asked for samples and answers with silence.
A resting player waits on its command channel with a one second timeout
rather than taking a timer turn every few milliseconds,
so a paused player in the foreground service uses next to nothing;
a command wakes it at once.
One second is **Written by Claude**.

Closing the dead stream waits inside Android until the audio service is back,
or for a minute;
until then a press on Pause or Next waits too.

What each case did in an emulator,
before and after this,
is in [the record of the trial](../../../doc/audit/music-player-android-a-sound-output-lost-in-an-emulator-2026-12-25.md).

## The read-only folder message

The texts and situations for a folder the app cannot write to live in
[`core/ReadOnlyFolderNotice.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotice.kt),
and the Settings line with its link lives in
[`SettingsAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsAccess.kt)
and the shared [`folder_write_failure_notice.slint`](../desktop-app/ui/folder_write_failure_notice.slint).
The wording follows the design in
[`doc/planning/music-player-cache-in-the-music-folder.md`](../../../doc/planning/music-player-cache-in-the-music-folder.md):
Android's media library,
a folder of another app that takes no files (naming that app),
a shared folder,
a write-protected card,
anything else with the system's own reason,
and the three changes (a drive that turned read-only,
a folder that could be written before,
a full drive).
Settings shows one line with the notice's title and the same link while it is true,
on a neutral surface and in normal weight,
because it is information and no setting.

The message itself is a system notification (D147),
never part of the player's window.
[`ReadOnlyFolderNotification.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNotification.kt) and
[`core/ReadOnlyFolderNotification.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderNotification.kt)
post it:
`postReadOnlyFolderNotification` takes a folder identifier and a situation,
queues the work on one daemon worker,
and returns at once,
so the window,
playback and measuring never wait on the notification service.
The notification has the bold first line as its title,
the paragraph as its text shown whole with the expanded big-text style,
and one **Learn more** action that opens the help address of the app's build tag
(`https://github.com/Aquaticats/Monochromatic/blob/music-player-v<version>/package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md`,
built by `readOnlyFolderHelpUrl`).
Tapping the notification opens the app and closes it.
The steady-state situations use the low-importance channel `read-only-folder`,
and the three change situations use the default-importance channel `read-only-folder-change`,
so the person can switch each off alone apart from the analysis channels.

It is posted once for a folder and a situation and again only when that folder's situation changes.
The session preferences remember the last posted situation under the folder's SHA-256 fingerprint,
never under a readable path,
so the limit survives a restart.
A refused or failed post logs one warning line without a folder,
file or track name,
remembers nothing,
and shows nothing in the app.
A successful post adds one debug-style info line naming only the situation.
The notification permission is still asked for only by the first analysis (D107);
this message asks no second time.
The in-window notice placements and their `roomAtEnd` list padding were taken out.
[`MusicFolderNotices.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/MusicFolderNotices.kt) posts it
and sets the Settings line when the open folder's library answers that a write failed.
Deciding what the failure means happens on a thread of its own,
because it asks the provider.
A write that works again clears the line and the remembered situation,
and a chosen folder that has gone posts nothing.
The shade says nothing about a folder that is not open:
choosing another folder,
and finding the chosen one gone or without its access,
withdraws every notification but the one about the folder that is open,
those left by an earlier run of the app among them,
and a post still waiting for its thread is dropped.
A failed track names the chosen folder as the reason only when that folder is gone or its access was taken away;
a provider that refuses or does not answer within the time a file gets is not blamed.
Android's media library is told about when a launch finds no chosen folder and may read the media index;
`LibraryRoot` marks a folder forgotten for a lost grant,
so that one is never called the media library.

[`core/ReadOnlyFolderWriteFailure.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/ReadOnlyFolderWriteFailure.kt)
holds the pure decision that tells the situations apart,
and [`ReadOnlyFolderWriteFailureFacts.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderWriteFailureFacts.kt)
gathers Android's facts and offers the one call `readOnlyFolderWriteFailure`.
It returns the situation with the other app's provider label or the name-free system reason,
or that a remembered chosen folder is gone or lost its grant (never Android's media library text).
The full-drive text rests on less room left than the failed file needs,
not on the error alone,
except behind another app's provider,
whose volume cannot be measured and whose "no space left" is taken as said;
the two change situations need the caller's `earlierWriteWorked`;
and provider words never reach the reason because they can carry folder or track names.
The write-protected card's text needs a folder never written
on a card that the volume list or `/proc/self/mounts` shows mounted read only.
No fact tells a shared folder,
so it stays the last text.
A working write clears that folder's remembered situation through `SessionStore.clearReadOnlyFolderNoticeSituation`,
so the next failure is told anew.

`ReadOnlyFolderNoticeTest` compares every Android text,
change flag and address with the design,
`core/ReadOnlyFolderNotificationTest` covers the fingerprint,
change rule and delivery guards,
`ReadOnlyFolderWriteFailureTest` and `ReadOnlyFolderWriteFailureGatherTest` cover the new decision,
`SessionStoreReadOnlyFolderNoticeTest` covers clearing the remembered situation,
`ReadOnlyFolderNotificationTest` covers the notification,
channels,
memory and failure logs under Robolectric,
and `ReadOnlyFolderNoticeWiringTest` renders the Settings line.
Unapproved and non-final:
an agent round wrote this section,
and it stands open until the owner checks it.

## Keystore notices

The shared rule for broken-keystore notices lives in
[`truepeak-core/src/cache_keystore_notices.rs`](../truepeak-core/src/cache_keystore_notices.rs),
and the Android app asks that Rust decider through the JNI export in
[`rust/src/keystore_notice_decider_jni.rs`](rust/src/keystore_notice_decider_jni.rs).
The Kotlin side,
[`core/KeystoreNotices.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeystoreNotices.kt),
[`NativeKeystoreNoticeDecider.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/NativeKeystoreNoticeDecider.kt),
and [`KeystoreNotices.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/KeystoreNotices.kt),
forwards facts and the monotonic clock;
it writes no notice rule of its own.
The process-wide owner keeps every decider call on the main looper,
so no mutex was added around its handle.

Android's keystore answers `Opened`,
`Unreachable`,
or `Lost`
([`PeakCacheKeystore.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PeakCacheKeystore.kt)),
never `NeedsYou`,
because its wrapping key needs no user authentication.
So the waiting-for-keyring notice,
and its Unlock button,
cannot occur on Android.
`classifyKeystoreFailure` maps every failure loading the provider,
reading the key,
or using it to one of those answers:
a missing provider,
a provider runtime or connection error,
a keystore system error or an unrecognized failure is `Unreachable`,
while a missing,
corrupted,
expired or permanently invalidated key and a failed GCM unwrap are `Lost`.
Before API 33 the wrapped internal keystore error is classified by the exact framework message,
because its numeric accessors exist only from API 33.

Every quiet keystore call runs through
[`PeakKeystoreLoader.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PeakKeystoreLoader.kt):
the Rust cache actor spawns a worker for the initial ask and each retry,
the loader bounds each call at 3 seconds on its own thread,
and every answer reaches `KeystoreNotices.reportKeystoreAnswer`.
A call that passes its bound answers `Unreachable` with `still_running` set and keeps running;
the next retry joins that same call instead of starting another,
and the actor keeps asking past the retry window while the call still runs,
until the platform call answers or finishes.
The loader logs every answer and its duration,
and `PeakCacheKeystore` logs the failure class
and numeric keystore code without a secret,
key or file name.
An `Unreachable` answer starts the shared five-second retry schedule in
[`truepeak-core/src/cache_keystore_retry.rs`](../truepeak-core/src/cache_keystore_retry.rs):
calls run one second after the previous call finishes,
a lock that opens the store ends the retries,
lookups answer without measures and without waiting,
and only an answer still `Unreachable` at the end,
with no call still running,
goes on as for `Lost` and starts a new generation.
The first answer is also asked from a worker thread,
so no keystore call runs on the main thread or on the cache actor thread.

The sealed-secret wrapper also loads through host-testable key lookups.
A missing sealed file or a key that is gone answers `Lost` and logs its reason;
an unreadable file answers by its failure class,
so transient I/O stays `Unreachable`;
and sealing replaces a lost or corrupt wrapping key before writing the new sealed file.
Whenever unlock recovers a secret from a folder lock or creates a new generation's secret,
the actor pushes a reseal to a loader worker at once,
clears the pending secret only after the platform reports the seal written,
and retries a failed seal after the retry spacing,
so no later Kotlin caller event is needed to seal it.
The other three section 8a notices do:

- The measuring-again notice is a neutral feedback pill with a warning glyph,
  in the `KEYSTORE_NOTICE` slot of the feedback queue.
  `TruePeakGain.finishGenerationCheck` and `noteCacheAccess` report `NewGenerationStarted` once a new generation appears beside an older store,
  including one that starts after the quiet retry window,
  and `PlayerHost` reports `RowsChanged` from the visible page's measures.
  Its wording is `KEYSTORE_NOTICE_MEASURING_AGAIN_TEXT` in the core file.
  `finishGenerationCheck` reports `LockOpened` when the first view registration opens the old store through its folder locks without a keystore answer or a new generation.
  While a chosen folder holds its own levels,
  no view is registered with the private cache and neither call reports:
  the levels come from the folder,
  so nothing is measured again.
  When that folder stops holding them in the same run of the app,
  the registration that follows reports the new generation.
  A generation replaced in an earlier run of the app is not reported later.
- The last-track line is a neutral feedback pill with a warning glyph,
  in its own `KEYSTORE_LINE` slot so it can stand beside the measuring-again notice.
  `PlaybackService.ensureLibraryLoaded` reports `LaunchFolderReopened` when a saved sealed selection exists,
  then `LastTrackStayedSealed` once the library is listed and the saved track did not come back:
  the sealed name did not open,
  the folder's own record did not bring it back,
  and nothing was chosen meanwhile.
  `PlayerController` reports `TrackPicked` through its callback.
  Listing another folder takes down this line and the measuring-again notice
  (`KeystoreNoticeController.folderListed`).
  `TruePeakGain.openSelected` reports `SecretOpened` when a retained secret reopens a sealed payload.
  Its wording is `KEYSTORE_NOTICE_LAST_TRACK_TEXT` in the core file.
- The no-keystore line appears only in Settings,
  as a tonal row with a warning glyph and the text from `KEYSTORE_NOTICE_NO_KEYSTORE_TEXT`.
  `PeakKeystoreLoader` reports every answer from `PeakCacheKeystore.load` as `KeystoreAnswered`,
  and the settings line shows while the latest answer is `Unreachable`,
  including after the retries end with no keystore answer.

The two feedback kinds use the overlay's inverse pill roles,
and the Settings row uses the theme's secondary container role,
so both follow the system light and dark scheme and show each state through text and a warning shape rather than colour alone.
`KeystoreNoticeControllerTest` drives every Android-reachable notice through the real Rust decider with a clock the test moves,
and `KeystoreNoticeWiringTest` renders the pill and the Settings line in both schemes.
The prompt-dismissed event has an entry point on `KeystoreNotices`,
but Android never emits it because Android has no system keystore prompt.
Every feedback message shows its whole wording at any overlay width:
the shared `overlays.slint` wraps the text to as many lines as it needs,
without a line cap or an ellipsis,
where the old Android card capped most messages at two lines.
`KeystoreNoticeWiringTest` lays the measuring-again notice out at the narrowest two-pane overlay width
and checks that its last line ends at the end of its text with no ellipsis.
Unapproved and non-final:
an agent round wrote this paragraph,
and it stands open until the owner checks it.

## File details

Long press a track and choose **File details**.
The dialog is the generated `FileDetailsDialog` from the desktop's
[`file_details.slint`](../desktop-app/ui/file_details.slint),
wrapped in Android's dialog window by
[`FileDetailsDialog.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt).
It shows the name and folder within the library,
then every tag and every sound fact in the order D188 gives,
from the shared [`audio-file-facts` package](../../audio-file-facts/core-rust/README.md).
The rows come finished from the shared package through its UniFFI object,
like Search's index;
Android adds only what it knows:
size,
the modification date in English month names,
duration,
true peak and playback level.
Android leaves Created out because it does not know that date.
Playback level is taken from the same normalization decision the player applies
([`core/Normalization.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/Normalization.kt)).
The file is opened,
read and closed through one bounded descriptor call (`LimitedProviderCalls`),
and a late provider answer only releases what arrives;
`MediaExtractor` is no longer used for this dialog.
A quick read opens with everything in the list;
a slow read opens tall with `Reading the file…` while the read runs,
then fills the groups without moving the dialog,
while later measurements change only their own rows and keep the scroll place.
Facts are cells with the label above the value,
both start aligned.
Cells fill equal-width columns left to right then down in D188 order,
with one to five columns counted from how many fit the width of `Encoder settings` at the current text size;
long values and long texts take a full-width row and wrap,
and long texts over 2,000 characters are cut into bounded pieces at line breaks,
blank lines and spaces so only visible rows are laid out;
each piece is its own text for a screen reader,
with the label on the first piece only.
The width is the window or half of it minus 16 dp each side,
at most 840 dp;
with a vertical fold the dialog sits in the right half clear of the crease,
and with a horizontal hinge band it covers both halves while its title,
rows and Close leave the band free.
A fold change moves the dialog and keeps the scroll place.
The keyboard rests on Close when the dialog opens.
Use **Close**,
Back or a tap outside to dismiss it.

Run `pants --no-pantsd export-codegen //package/music-player/android-app:test.file-details` to check the file facts,
row layout,
row menu and feedback timers.

### A second crate through UniFFI

The existing generator serves every UniFFI crate in the Android Rust crate,
so File details' facts surface and the theme colors' role surface follow this pattern.
The crate enables `uniffi` behind its own feature in its `Cargo.toml`,
with the pinned `uniffi` workspace dependency and `uniffi::setup_scaffolding!()` behind the same feature.
It owns a `uniffi.toml` whose `[bindings.kotlin]` sets `package_name` for its generated package,
`android = true`,
`java_8_compatible = true` and the existing `loader_function = "dev.monochromatic.musicplayer.loadPlayerLibrary"`.
The Android Rust crate depends on it with `features = ["uniffi"]`;
`build.rs`'s `generate_scaffolding()` then includes its JNI exports,
and Gradle's `generateUniffiKotlin` task discovers the crate and its `uniffi.toml` through `cargo metadata` and its
path-crate source inputs,
so no new bindings task or bindgen binary is needed.
R8 keep rules name the new generated package:
`-keepclasseswithmembers` with `native <methods>` for its scaffolding,
`-keep class <package>.uniffi.UniffiKt { public static *; }` for its lift functions,
and `-keep class <package>.** { *; }` for its generated classes.

## Shared row templates

The template parser,
evaluator,
mistake sentences,
typing help and parsed-template cache live in the shared
[`row-templates`](../row-templates/README.md) crate.
Android reaches it through JNI entries in
[`rust/src/template_jni.rs`](rust/src/template_jni.rs)
and a thin Kotlin binding in
[`core/TemplateBridge.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateBridge.kt);
the Kotlin template engine copy is gone.
A block of thirty-two neighboring rows evaluates as one batch call when its first row is composed,
so a row that scrolls into view and every row of a list that opens in its middle have their line
and final height in their first frame,
and blocks far from the view are let go;
one template edit reads its validation,
mistakes,
preview rows,
fields,
help and Settings lines from one snapshot call.

## The feedback overlay

The transient feedback messages
are the generated `FeedbackOverlay` from
[`overlays.slint`](../desktop-app/ui/overlays.slint),
wrapped by [`FeedbackOverlay.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt):
the `Move to trash` Undo,
errors and notices.
They float over the list,
not at the player's bottom edge (D29,
D83).
Every message grows with its text and is never cut off:
the shared file wraps it to as many lines as it needs,
without an ellipsis,
where the old hand-written card capped most messages at two lines.
At 100 percent a one-line message is a 48 dp card,
and each further line makes the card one line taller;
controls that would squeeze the text below ten body text sizes move below it together (D214).
A new message fades in over `Theme.motion-enter` (120 ms);
with animator animations switched off it appears at once.
The shared card has no drop shadow,
where the old hand-written card drew a 3 dp elevation;
its 24 dp corners and colour roles stay.
On Android the message text takes Material's body line height and the Undo label its label line height;
the desktop keeps the font's own.
A tap on a message's words or empty space stays on the card:
the shared card's touch-area shield keeps it from the list row underneath,
where the old hand-written card let the tap through.
Where the room above the deck is lower than the messages,
they come down over the deck by what is missing
(`OpeningTrackWiringTest`).
[`FeedbackPlacement.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackPlacement.kt) owns that placement:
in one column the container is aligned to the bottom start edge of the page and padded
16 dp above the transport deck's **measured** top edge,
16 dp from the start and end edges,
and the messages inside it stay at their content width and left alignment.
The deck reports its own height through `Modifier.reportsDeckHeight`
(`playerContent` hands it up),
because the deck takes its content height and never caps it:
it grows when the mode control takes more rows or the text size grows,
and it grows **upward**,
because the deck sits at the page's bottom edge and the mode control is its last group.
`transportDeck` lays the deck out as the heading group,
the seek row,
then the controls group,
whose stacked form ends with the mode control,
so a fixed or stale offset is short by however much the deck grew and the message lands on the deck's top strip:
the heading and the seek row.
Before the overlay floated above the deck,
the `Undo` message covered the `Shuffle Aster Vale` and `Shuffle all` segments of the mode control on
the Fold's cover display.

The container floats over the page and reserves nothing in it,
so the deck,
the track viewport and the folder browser keep their bounds when a message appears,
expires or is dismissed (D83).
With two panes it stands at the bottom of the right one,
over the track list,
above the system's gesture bar,
and nothing lifts it (D162):
the deck or the round button is in the left pane.
It keeps that pane's clearance of the crease (E2,
D110),
and its message hops whole past the tabletop band (E3).

### How long the pill stays

The Undo and notice pill stays for its own visible time (D8):
four seconds,
which the two-line error message shares (D83).
While the user is on the pill that time stops (D8 as amended on 2026-12-04):
keyboard focus inside the card,
a pointer anywhere over the pill,
a finger held down on the pill,
and the screen reader's focus inside the pill message,
all hold the message,
and the whole visible time starts over once they have all left,
so a keyboard user who tabs to `Undo` near the end still has the whole time to read the pill.
An error card holds while keyboard focus is inside it and leaves its timing untouched by the pointer or a finger (D83).
Until that record the app hid the pill after its four seconds whatever the user was doing.

When the user has set a longer system accessibility timeout the pill follows it:
`FeedbackHostState` asks the platform through `AccessibilityManager.getRecommendedTimeoutMillis`
with `FLAG_CONTENT_ICONS` and `FLAG_CONTENT_TEXT` always,
and `FLAG_CONTENT_CONTROLS` only when the message carries an action,
which is the call Material 3's snackbar host makes
(`SnackbarDuration.toMillis` in `SnackbarHost.kt`),
so the `Time to take action` setting's ten seconds or two minutes lengthens the pill,
and the platform's answer for an indefinite timeout keeps it until the user dismisses it.
The platform is asked on API 29 and later;
an older device keeps the message's own time.
`FeedbackHostAccessibilityTimeoutTest` pins that call against the framework's own `AccessibilityManager`
under Robolectric:
a context with no accessibility service keeps the message's own time,
a notice is asked for with `FLAG_CONTENT_ICONS` and `FLAG_CONTENT_TEXT` alone,
the pill carrying `Undo` adds `FLAG_CONTENT_CONTROLS`,
a release before API 29 is not asked although the setting is longer,
and the platform's answer of `Int.MAX_VALUE` becomes `Long.MAX_VALUE`.
One test run loads one framework jar,
so the API 29 case writes `Build.VERSION.SDK_INT` through Robolectric's `ReflectionHelpers` and puts it back after,
rather than adding a seam the app would then carry.
Robolectric 4.18.1 shadows no timeout call of its own,
so the cases reach the framework's implementation and set its two answers through `ShadowAccessibilityManager`,
which is what stands in for each `Time to take action` value there.
`FeedbackHostStateTest` pins that a longer answer lengthens the pill and leaves the error on its own time,
through a stand-in for the platform call rather than the call itself.
On 2026-12-04 the debug build from the timer branch was checked on the Pixel 9 Pro Fold emulator image
(`android-37.2`,
a private copy of the AVD,
the gallery's invented library),
timing each Undo pill from the moment its dismiss control appeared in the accessibility tree until it left:
with no accessibility timeout set the pill left after 4.7 s,
and with both `accessibility_interactive_ui_timeout_ms` and `accessibility_non_interactive_ui_timeout_ms` set to 30000,
which is what `Time to take action` at 30 seconds stores,
it left after 29.0 s;
one run of each arm,
the settings deleted again after.
Neither the pause nor the longer time has been tried on a physical phone.

The shared `overlays.slint` reports each change of a card's `in-use` through `pill-in-use`:
its `in-use` covers keyboard focus inside the card and,
for a pill,
the pointer over any part of it,
a finger held down on it,
and the id the screen reader rests on (`reader-message-id`).
[`FeedbackOverlay.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt)
copies the messages,
the available width,
the tabletop band and the screen reader's message id into the generated state after composition,
sets Android's per-kind dismiss words,
and reports each change through `onInUseChange`,
which `PlayerHost` passes to the host's `hold` and `release`.
It also releases any id still held when the overlay leaves.
The shared card's `shown-id` report keeps a replacement message under the pointer or focus held too.
`core/FeedbackQueue.kt` keeps the stop on the entry itself,
so a message that is dismissed,
expired or replaced takes its stop with it,
and a held message asks the expiry effect for no wake-up at all.
`FeedbackQueueTest`,
`FeedbackHostStateTest` and `FeedbackPillHoldWiringTest` pin the pause and the restart,
`FeedbackOverlayWiringTest` pins the finger hold,
the long message growth,
the polite live regions,
two messages at once,
the callbacks and their 48 dp targets,
the lying fold hop,
right to left,
200 percent text,
the painted fade,
and the error card's keyboard hold,
and `FeedbackHostAccessibilityTimeoutTest` pins the platform call the pill's time comes from.

### What colour the Undo and notice pill takes

The Undo and notice messages take the theme's **inverse** roles (D8 as amended on 2026-12-04):
`inverseSurface` as their container,
`inverseOnSurface` for their text,
their glyph,
their dismiss icon and the dismiss control's hover and pressed layer,
and `inversePrimary` for the `Undo` label and the `Undo` control's hover and pressed layer.
Those are the roles Material 3's own snackbar pairs:
Compose's `Snackbar` provides the action's content colour,
`inversePrimary`,
around the action,
so the action's ripple takes the label's colour,
and provides `inverseOnSurface` around the dismiss icon.
So the pill is a dark pill on the light list and a light pill on the dark one,
and it stands out against the list in both.
`PlayerTheme.kt` builds the three roles from the derived ones
(the scheme's on-surface,
the scheme's canvas and the other scheme's primary),
and the shared `overlays.slint` selects them for each message kind;
`FeedbackOverlayWiringTest` reads the painted card fills in light and dark.

[D8](../design/decisions.md#d8-move-to-trash--delete-immediately-offer-undo-revised-2026-09-03)
records the raised surface colour both apps drew the pill in before that amendment.
The error message keeps its error container and the content on it (D83).

Its text and its `Undo` label hold the AA floor the theme tests already hold every other text pair to,
at rest and under the hover and pressed layers,
in both appearances and under every accent those tests sweep.
The pressed layer takes the label's colour for the contrast reason in
[the desktop app's pill colours](../desktop-app/README.md#what-colour-the-pill-takes).

The D117 focus ring around the `Undo` and dismiss controls takes `inversePrimary` near and `inverseSurface` around it
([D117 as amended on 2026-12-04](../design/decisions.md#d117-a-focus-ring-is-only-a-ring-drawn-the-way-firefox-draws-it-but-hugging-the-element-2026-10-12)).
The ring is drawn just inside the controls' edge,
as the list rows draw theirs (`FocusRingPlacement.INSIDE`),
because each control fills the 48 dp pill and a ring outside it would land on the list.
The shared `theme-roles` crate's contrast tests hold the pill's text and action pairs to AA at rest
and under both layers,
`FocusRingContrastTest` holds both rings to 3 to 1 on the pill,
and the desktop overlay colour tests measure the shared file's drawn roles.

Unapproved and non-final:
agent rounds wrote this section,
and it stands open until the owner has checked it against the running app.

## Keyboard and focus

An attached keyboard gets the D106 map.
[`core/KeyBindings.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt) is the table,
one row per chord with its scope,
and `KeyBindingsTest` has one test per chord.
The older D102 chords stay in `core/KeyboardMap.kt`;
`core/HostKeyboardModel.kt` asks the table first,
then the older classifier.
Implemented:
`Alt+Left` and `Alt+Right` seek 10 seconds (60 with `Shift`),
`Ctrl+Home` restarts,
`Ctrl+Shift+1` to `Ctrl+Shift+4` pick the mode,
`Alt+Up` and `Alt+Down` pick the previous and next folder,
`Ctrl+Shift+G` shows the playing track's folder,
`Alt+1` and `Alt+2` focus the folder names and the track list,
`Ctrl+Shift+O` opens the system folder chooser,
`Ctrl+Z` does what the `Undo` button of the message does while that message is on the screen and no text field is focused,
and is left alone otherwise (D163),
`Escape` closes the cover's folder picker,
inside a focused list the arrows,
`Home`,
`End`,
`PageUp`,
`PageDown` and `Enter`
(a letter jumps in the rail and the names),
and on a track row `Menu` or `Alt+Enter` open its menu (D114),
and `Delete`,
`Ctrl+Shift+C` and `Ctrl+Shift+E` trash it,
copy its file name and show it in the file manager (also from the open menu).
There is no rescan or re-analysis key (D113) and no `Shift+F10`.
Left out on Android:
the key hint badges,
tooltips,
`Ctrl+Q` and double `Shift`.

The folder rail,
the folder names and the track list are each one focus stop (`Tab` passes them in one step) with their own focus ring,
moved by the arrow keys;
their entries take no focus of their own,
so TalkBack still reads every entry through its semantics.
The focus indicator is a ring and nothing else (D117),
drawn the way Firefox draws `:focus-visible` but hugging the element:
a 2 dp ring in the `primary` role flush against the element's edge,
and a 1 dp ring in the `on-primary` role around it,
which keeps the ring readable on any surface.
Both rings follow the element's own shape (a pill stays a pill,
a circle a circle,
and a square corner gets a 2 dp outer radius),
reach 3 dp outside the element by default and move no content.
Every ring shows for keyboard focus only (CSS `:focus-visible`):
the element or its list has focus and the last input was a key,
which the app reads from Compose's input mode,
the same mechanism for a button,
an icon button,
a row that takes focus itself and an entry of a one-stop list.
A tap or a touch that follows a key press hides the ring even though the list still holds focus,
and the next key press shows it again.
An entry that sits flush inside a list that clips its children (a track row,
a rail cell,
a Search result,
a template editor field) draws the same two rings just inside its own edge instead (D120):
the 1 dp `on-primary` ring on the edge
and the 2 dp `primary` ring inside it,
with the same corner radii as the outside pair.
Such a list reserves no padding around its entries,
and the text keeps its place by starting 8 dp beyond the inner edge of the ring at least.
The folder names are not flush in a clipping list
(the wrapped lines have room around them),
so their rings stay outside,
and the track menu rows keep their reserved room.
Focus adds no fill,
tint,
state layer,
bold or size change;
hover and press keep their own state layers.
The deck's position slider and the Settings volume slider are one TalkBack stop each,
at the slider node itself:
the position slider says **Track position** and its elapsed and total time,
such as **0:03 of 0:12**,
and the volume slider says **Volume** and its percentage.
While a restored song's length is not known yet,
its total clock is an empty place,
the slider rests at its start,
and TalkBack hears only the elapsed time,
such as **0:36**;
when the list measure or the engine knows the length,
the total clock and the handle at the saved place appear.
While TalkBack rests on the position slider,
the spoken time stays at the moment focus arrived while the song plays on;
a seek,
another song or a jump from the media controls puts the new time there once,
and without TalkBack's focus the time follows the song.
A TalkBack slider step moves the position by a twentieth of the song and the volume by five whole percent.
The drawing is [`FocusRing.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FocusRing.kt) and the geometry,
a spec of widths,
gap and square-corner radius,
is [`core/FocusRingGeometry.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/FocusRingGeometry.kt).
The geometry also holds the placement (outside or inside) and the keyboard-only rule,
so `FocusRingGeometryTest` states both.
`FOCUS_RING_OUTSET` is the room that a clipping parent leaves for an outside ring,
which the track list rows keep in their box.
`FocusRingContrastTest` checks the `primary` ring at 3 to 1 or better against every surface a focused element sits on,
and the `on-primary` ring against the `primary` ring,
in both appearances and over a sweep of accent roots.

## Reading order for TalkBack

On the unfolded screen TalkBack reads whole regions in a fixed order,
not the left-to-right interleaving that plain layout geometry would give (D39,
D76,
D201).
[`UnfoldedReadingOrder.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/UnfoldedReadingOrder.kt)
owns the region numbers,
and `UnfoldedReadingOrderWiringTest` reads Android's traversal links to check the order.

The unfolded player reads:

- the folder area first:
  the left header and the folder browser with its alphabet rail and folder grid,
- the playback deck second,
- the track pane last:
  the right header and the track rows or the empty-player message.

The two left-pane regions stay contiguous before the track pane.
The four play orders inside the deck stay Repeat,
In order,
Shuffle folder,
Shuffle all.

The unfolded Search page reads:

- the linear Search region first:
  Back,
  the query field,
  Clear when present,
  then the current results or status,
- the retained folder region next as a whole:
  its header,
  alphabet rail and folder grid,
- the complete playback deck last.

The alphabet rail never sits between the query and the results,
and Search is not an accessibility modal or focus trap.
The cover Search page keeps only its full-width destination.

The wide Settings page reads the whole left half first:
Back,
the heading and the settings list.
The chosen row reports selected to TalkBack,
and Tab moves the keyboard ring through the Settings rows;
in the wide layout Tab leaves the last row for the right pane,
and returns to the list after the pane's last stop.
It then reads the whole right half,
with that pane's own heading first
(`Track rows`,
`Playing track`,
`Permissions` or `Licenses`)
and its contents after it.

The folded cover keeps its top-to-bottom reading order on the player,
Search and Settings,
and its cover Search page has no retained folder region or deck.

Where the floating and short-window controls come in the unfolded order:

- the message with Undo follows the whole track pane and comes last,
- the empty-player message stands inside the track pane,
  after the right header and before its Allow access and Open a folder buttons,
- the round deck button of a short window takes the deck's place:
  after the folder area and before the track pane on the player,
  and after the retained folder region at the end on Search.

The Tab key order stays the keyboard focus order and is not changed by this reading order.

## Playback modes and the track menu

`In order` plays to the end of the folder on screen and then stops,
with the first track of that folder loaded and paused (D2);
`Next` still wraps around,
and `Repeat` replays the one track.
the shared [`play-queue`](../play-queue/README.md) crate returns no next track for a natural end in `In order`,
and `PlayerController.handleNaturalEnd` turns that into the stop.
Every entry of the system playlist has its own id (`core/PlaybackEntryIds.kt`),
so a short folder in a shuffle mode can queue the same file again without the duplicate-id crash of the first review.

The media session holds only a part of a long queue (D169):
at most `QUEUE_PART_SONGS` songs around the one shown (`core/QueuePart.kt`),
and the whole queue when it is no longer than that.
The part stays where it is until the current song comes near one of its edges with more queue behind it,
so most song changes send a controller no new list,
and the next and previous songs are always in the part.
At the seam an app with a media controller sees its list replaced:
other rows,
another index for the current song,
and the same item (the same id) still playing.
A shuffle history that grows at its end moves the part by a batch of songs at a time,
so it can then hold somewhat fewer than the limit.
A row a controller names is turned into a queue position with the start of the part that row was published with
(`BrainPlayer`),
also when the app has moved on and the session has not published the new part yet.
media3 sends a jump as a row number and nothing else,
so a press that reaches the session after it published a moved part,
and before the controller received that part,
lands on the row of the new part
(read from the protocol,
not measured).
`Next` from the notification,
the lock screen,
headphones or a controller is the player's own `Next`,
whatever row media3 names:
in a shuffle mode it draws a song when the history ends at the current one,
and after the last song of the queue it goes to the first one.
A controller cannot add,
remove or reorder songs:
`BrainPlayer` does not offer that command.

The track menu has six rows,
and each has one access key taken from its own words
(`core/TrackMenuAction.kt`,
one table):
`P` for Play,
`S` for Start shuffle from here,
`D` for File details,
`F` for Show in file manager,
`C` for Copy filename
and `T` for Move to trash.
The letter is underlined in the label,
and pressing it with a hardware keyboard while the menu is open runs the row and closes the menu.
File details has no key of its own outside the menu.
The menu is drawn by the generated `TrackMenu` from
[`menu.slint`](../desktop-app/ui/menu.slint),
hosted by [`TrackMenuPopup.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt):
its state is built only while the menu is open,
its rows come from `trackMenuActionsFor()`,
and the shortcut hints show only while a hardware keyboard is attached.
On Android the access table keeps `T` in Move to trash while the desktop's uses `M`.

## Shared playback session

The session record,
stored names,
defaults,
tolerant field fallbacks and start-place rules live in the shared
[`play-session`](../play-session/README.md) crate.
Android keeps the preference files and the keystore sealing in `SessionStore` and calls the crate through its
UniFFI-generated `dev.monochromatic.musicplayer.session` bindings.
A wrong-typed preference falls back alone without losing the other values,
and a 0.2.1-alpha.6 session file loads through the released names.

## Playback resumption after process death (D86)

D86 keeps resume always on and not a setting:
launch restores the folder,
the track and the position,
paused.
After a restart of the phone itself this is untested,
and no behavior is promised either way
([D179](../design/decisions.md)).
When the system restarts `PlaybackService` after killing its process,
that restore reads the saved session (`SessionStore`) and loads the saved track paused,
and a Play request that arrives before the library scan has delivered anything
is answered from the saved session alone.

That answer is media3's playback-resumption contract;
[the troubleshooting note][resumption-conditions] has its conditions and the hooks.
`BrainPlayer` advertises `COMMAND_SET_MEDIA_ITEM`,
and `PlatformSessionCallback` overrides `MediaSession.Callback.onPlaybackResumption`
and asks `SavedSessionResume`
(`SavedSessionResume.kt`).
The decision itself is `resumptionFor` in `core/PlaybackResumption.kt`:
the saved track resumes,
a store that names no track resumes nothing,
and a saved track a finished scan no longer lists is reported gone.
Each case writes its own line under the `SavedSessionResume` log tag.
`PlayerController.resumeTrack` loads that track paused at the saved second,
selects it in the queue when the library holds it,
and leaves it loaded when the scan has not reached it yet,
which `finishBuilt` then adopts as the playing track.
The saved selection also carries the gain the track is known to have,
sealed with its address,
so that load starts at `source=saved-session` without waiting for the cache
(see [Starting gain of a track](#starting-gain-of-a-track)).
Play after the resume starts it through the same rule as the deck's Play button
(`resumesLoadedTrack`),
so the saved second is kept.
The engine also reports a sought second until its worker takes the seek up:
`Engine::seek_to` notes the second and a seek count in `Control`,
`position_sec` returns that second while the count of seeks taken up (`handle_seek`) is behind,
and only then reads the frames.
Without that the engine reads `0` between a load being taken and its seek being applied,
the refresh a finished load causes saves `0` at a newer time,
and the next launch prefers that over the place in the chosen folder.
The save keeps the restored second,
its folder time,
the track,
and the playback mode,
which `RestoredSecondSurvivesRestartTest` and Rust
`engine_tests::a_sought_second_is_reported_as_soon_as_it_is_asked_and_until_the_worker_applies_it` pin.

That paused load is not enough on its own:
`PlayerController.snapshot` reports the loaded track as its single item while the queue names no current track,
under the display path the session saves beside the track's URI (`Session.selectedDisplay`,
`PlayerController.currentDisplayPath`),
so the player's state is ready and the notification names the track;
`PlayerController.reconcileBuilt` keeps a loaded track that a scan batch does not list while a scan is still
delivering batches,
because a streaming scan publishes only the tracks it has found so far.
A store written before the display path was saved shows the last segment of the URI until the scan names the track.
The owner's Pixel 6 run of 2026-12-03 showed why,
and [the troubleshooting note][resumption-holds-item] records it.

After a resumed track plays to its last frame,
`PlayerController.stopAtScopeEnd` seeks the held track back to its start when the queue has nothing to ready,
and `PlayerController.playLoadedTrack` seeks a track already at its end to the start first
(`sitsAtItsEnd` in `core/PlaybackResumption.kt`).
[The troubleshooting note][resumption-runs] records the ended engine,
the device run and the rewind rules behind them.

The manifest carries media3's `MediaButtonReceiver`,
which the installed release documents as how a media key reaches the app
while its process is dead
(`MediaSessionLegacyStub` points the platform session's media-button intent at it,
and on API 31 and later the platform session has no other receiver).
The receiver starts the service as a media-playback foreground service
and hands it the key event,
so the key press runs the same resumption path.
A media-button start with nothing loaded in the player promotes `PlaybackService` to the foreground before
media3 handles the key,
through `promoteMediaButtonStart` in `MediaButtonForeground.kt`,
so waiting off the main thread for a locked saved selection still meets Android's foreground-service rule;
`SavedSessionResume` removes that waiting notice when nothing resumes.
A play key for a loaded track that does not play enters the foreground too,
under the notification the player shows already:
Android ends an app whose service was started for the foreground and stays out of it,
and media3 enters it only once the player is set to play,
which it is not while another app holds the audio.
Other keys and other start commands post nothing.
A saved selection that is locked waits off the main thread as described under
[Early cache start and locked selections](#early-cache-start-and-locked-selections).
`PlaybackResumptionTest`,
`PlayerControllerResumeTest`,
`PlayerControllerResumeEndTest`,
`SavedSessionResumeTest`,
`SavedSessionResumeLockedTest`,
`ResumptionItemsTest`,
`BrainPlayerResumptionCommandTest`,
`BrainPlayerResumedSessionTest`,
`BrainPlayerEmptyResumptionTest`,
`MediaButtonForegroundTest` and `SessionStoreDisplayPathTest` pin it.
The on-device run after the merge is the owner's (the Pixel 6 sequence of 2026-12-03);
nothing here was measured on a device,
and the one device log quoted is that run's.

## A track takes over only when it can start

While a track is loaded,
asking for another one (a row tap,
Next,
Previous,
the end of a track,
a headset key) leaves the loaded one playing,
shown,
saved and given to the media session,
with its own time,
until the new file has opened and its header reads as audio.
Once the open has lasted as long as the loading notice waits (`LOADING_NOTICE_DELAY_MS`),
the asked row shows a small circle inside its end inset,
clear of the window's edge and of the text,
which moves nothing,
and tells a screen reader `Opening` (proposed wording),
as a polite live region.
Another request takes the place of the one under way,
and a tap on the shown row drops it.
Play,
pause and seek act on the track that is heard;
play and pause also reach the one on its way.
A track that never opens leaves all of that as it was:
a tapped one is reported by the message,
and one the player moved to by itself is passed over as before.
With no track loaded,
the asked one is shown at once,
at its start,
and its row gets the same circle once the open has lasted as long.

## What sounds is always shown

The media key and the notification's Previous go to the track before,
as the app's button does,
however far in the playing track is.

Opening another folder stops the playing track and drops the old list at once,
and the new folder is shown with nothing playing.
The same folder opened again is only read again:
the track goes on,
and the list is swapped once the new one is whole.
A list that does not (yet) hold the heard track never forgets it:
the media session keeps its name.
`AnotherFolderTest` and `BrainPlayerPreviousTest` pin this.

The engine holds the open (`PlayerController`,
`RustEngine.loadBehindCurrent`,
`OpeningBehind.kt`),
looks at the header on the thread that opens files (`rust/src/opening_probe.rs`),
and tells the controller once the worker has taken the load.
A worker that does not take it within the load's time limit (`TakeOverWatch.kt`) makes the open a failed one.
The worker has closed the old output by then,
so the old track is shown paused at its second and opened again behind the stuck load.

Until that take is told,
a choice to stay with the old track cannot withdraw the new one,
so the old track is opened again at its second (`HandedOverBehind.kt`).
An interruption,
such as a call,
gives each of the two tracks only the wish it had (`TransportWish.kt`),
and a media key's play or pause is a word for the opening track,
not a new load of it.

## Tapping a track row (D124)

A tap,
or `Enter` on the row under the focus ring,
goes through `PlayerController.activateRow`.
On a row that is not the current track it only selects the row,
unless Auto-play on select is on (D129),
which the host passes in:
`rowActivationFor` in `core/RowActivation.kt` is the one rule,
and `activateRow` maps it to the engine calls.
With the setting off `selectIndex` makes the row current,
pauses the engine,
and loads the track paused,
so the deck shows it and nothing plays;
with it on `playIndex` selects and starts it.
On the current track,
playing or paused,
it toggles play and pause through `togglePlay`,
the call of the deck's Play button,
so a track restored from the saved session starts,
and a track whose last load failed is loaded again.
The explicit Play row of the track menu still starts a track that is not current at once (`playIndex`).
A Search result for a track follows the same rule (D127):
`PlayerHost.openSearchResult` selects a result that is not the current track (`SearchActivation.SelectTrack`,
through `activateRow`,
so it also starts with the setting on) and toggles with `togglePlay` for the current one;
`wiring/PlayerHostWiringTest` taps a result through the real host.
The setting is stored by `SessionStore` in the `settings` preferences under `auto_play_on_select`,
outside `Session`
(a missing key is on,
D133),
and `AutoPlaySettingWiringTest` covers the switch row and the taps with it on and off.
The desktop app follows the same rule.
`PlayerControllerRowTest`,
`PlayerControllerRowFailureTest` and `wiring/RowTapWiringTest` pin it.

The current song's row tells a screen reader `Current track` as its state (D40),
and every song row gives TalkBack one name of its title and the line below it,
so TalkBack reads that name once with the state and the button role.
A row's long-press action opens its track menu,
which reaches TalkBack as the `Open menu` action.
The other rows say no state,
a row being opened says `Opening` instead,
and no row reports a selected or checked state.
`wiring/CurrentTrackSpeechWiringTest` checks the Android accessibility nodes for it.

## How the heading fits

The playing folder and title can each wrap to a second line at any text size.
A short name gives space to its neighbor.
When both lines still cannot hold a name,
an ellipsis in the middle keeps both ends visible.
Tap either name to find it in the library.
The full name stays available to a screen reader.

The [paired text library](../paired-text/README.md) chooses line breaks and positions.
`HeadingMetrics.kt` measures the actual Compose typefaces,
including punctuation and fallback characters,
and `DeckLabelsHost.kt` answers the generated heading's callback with that plan at the drawn text scale.
The generated `DeckHeading` from `deck_heading.slint` aligns the baselines,
keeps the spaces beside the slash equal,
and lets a second line grow the deck upward by one line of text.
The two tap targets can use the outer margins without moving the text.

## The deck's mode control, and the examples in Settings (D135 to D139)

The mode control's Shuffle segment names the folder that shuffling is scoped to,
and its width follows the window and the arrangement,
never the folder name (D1,
D18).
The generated [`deck.slint`](../desktop-app/ui/deck.slint) and [`mode_segment.slint`](../desktop-app/ui/mode_segment.slint)
ask `DeckLabelsHost.kt` for the Shuffle cut and work out the reference label's width,
the room a label leaves for the folder name,
and whether an own-row one row still holds the reference name.
Each segment centers the check mark and label together when selected and the label alone otherwise.
The space reserved when measuring the label keeps its width and cut fixed across mode changes (D135).
In the 2×2 and one-per-row arrangements the name may use the cell's whole label width,
and only a wider name gets the middle ellipsis (D135).
Where the mode control has a row of its own it spans the deck's content width,
so its outer edges line up with the outer edges of the elapsed and total time labels,
and in one row Repeat,
In order and Shuffle all keep their natural widths while Shuffle takes the width they leave (D136).
One row is chosen only when that leftover still holds the rendered `Camellia` width;
the extra width is given to the Shuffle segment only after that choice (D136).
Where the transport buttons and the mode control share one line the control keeps hugging its content,
as the owner chose on 2026-12-03 in D136 ("Align only on its own row").
TalkBack reads each of the four play orders with its place,
from **1 of 4** to **4 of 4**,
in the reading order,
in every arrangement of the mode control.
The generated `PlayerStop` of `deck.slint` marks the group as a vertical list of four rows and each
`ModeSegment` carries its place from 0 to 3 in the group.
`PlayOrderPlacesWiringTest` checks the nodes Android receives in the one-row,
two-row and four-row arrangements.

The template editor's field list,
which Settings shows when the editor is embedded,
reads `None for this track` for a field the example track has no value for (D137).
The preview and the field list draw the first two library tracks that sit in a folder,
falling back to the first two library tracks when fewer than two do,
so a library with loose files at its root still fills every field (D138);
the choice is `PlayerHostModel.templatePreviewTracksFor`,
and it reaches the screen through `PlayerUiState.exampleTracks`.
Their lengths and peaks are read from the folder's levels file or the private cache
when Settings open or the examples change,
also while another folder is open,
and stand-in values show only while the library holds no track (D138).
The template field,
the help signature and the insert column of each field draw in the app's normal text font (D143),
not a monospace face.
With the keyboard open,
the page scrolls so the line with the caret stays above the keyboard at 130 and 200 percent text
in both orientations,
also when the template wraps past the room left.

The cover header and the unfolded left pane header shorten the Open action as the room gets less (D166,
D226):
`Open folder` shows while the folder title fits beside it,
then `Open` while the title fits beside that,
then the picture alone whenever the title is cut beside `Open` and gets more room without it,
which `bars.slint` decides from widths alone.
A folder title that still does not fit is cut in the middle in every header (D226),
while a screen reader still hears the whole name.
The picture-alone button keeps its 48 dp target and the words `Open folder` as its spoken name.

## The round button in a short window

Where the full deck would leave fewer than two usual track rows in view,
a round button stands in the lower end corner of the area the deck takes,
16 dp from its edges (D162,
`core/DeckButtonModel.kt` decides the short window and `DeckButtonStage.kt` places the pieces).
The button and its travelling card are the generated `DeckAsAButton` from the desktop's
`deck_as_a_button.slint`,
hosted by [`GeneratedDeckCard.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/GeneratedDeckCard.kt),
which fills its insets,
fold,
face and motion and draws the hand-written deck in its children slot.
The disc is 56 dp at ordinary text and grows with its letters at larger text sizes.
Its four quarters show the first shown character of the folder,
the first shown character of the title,
a status mark,
and the mode,
and the whole button is one target for a screen reader,
saying the shared sentence (`Playback controls. Playing: ...`).
Pressing it opens the full deck over the list,
at its usual place and width at the bottom,
or the bottom of the start pane when two panes show,
without covering the top row or header and without darkening the list.
The opened card keeps the shared file's 1 px `outlineVariant` edge over its top
and,
where it borders the other pane,
its end;
inside that edge it is the tall window's deck to the pixel.
A tap or scroll anywhere outside closes the deck and does there what it always does;
Back and Escape close it too,
and shortcuts work without opening it.
A message over the list stands at the bottom of the right pane when two panes show,
and over the button or open deck in one column.
The wrapper creates the generated button state only inside the card's subcomposition,
so no generated class of the button is loaded before a short window shows it;
[`DeckButtonFirstShowWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/DeckButtonFirstShowWiringTest.kt)
checks that on a fresh class loader.

With the system's less motion settings the button and the deck change places at once (D172,
`BigMotion.kt`),
following changes while the app runs.
With the window or transition animation scales at zero the big travel goes and small animations stay;
with the animator scale at zero everything goes.
The Android setting `Remove animations` sets all three scales to zero.

## The library and the analysis follow the files

There is no rescan or re-analysis action (D113).
The system library follows a `ContentObserver` on the MediaStore audio collection,
and a library from a folder grant is read again when the app returns to the front;
both go through one debounced rescan in `PlaybackService`,
and a change that arrives while a load runs is answered once the load ends (`core/RescanPlan.kt`).

The analysis service decides what to measure from a ledger of the files it has swept
(`core/SweepLedger.kt`,
stored in `sweep-ledger.bin`).
A file is new work when its address is unknown or when its size or modification time changed
(`core/TrackSignatures.kt`,
read with the rows of the scan),
so a replaced or edited file is measured again.
A file that could not be decoded is tried again at the next start and whenever the library gains new work,
and it is reported once,
in plain words,
with no retry button.

Both measuring jobs take their thread count from the phone state (`severalMayMeasure`):
the charging sweep uses one thread for every core while nobody uses the phone
or the player is in front and the only app visible,
and one thread otherwise (D173,
`PlayerInFront.kt`);
the visible sweep in `PeakSweepService` uses `max(2, cores / 2)` threads (`FOREGROUND_SWEEP_WORKERS`);
one place makes both jobs' threads (`MeasuringSweepThreads.kt`),
and both ask `takeMeasuringSeat` before each song for their priority:
nice 9 (`SEVERAL_MEASURE_PRIORITY`,
one step above `THREAD_PRIORITY_BACKGROUND` 10) while several may measure,
and `THREAD_PRIORITY_LOWEST` (nice 19) while one does.
[The decision page](DECISION.peak-sweep-parallelism.md#what-the-jobs-do-now)
has the source lines and reasons behind them.
On the owner's Pixel 6 the lowest priority was kept on the four small cores:
130.9 songs a minute at default priority with 4 threads,
55.5 at the lowest with 4,
96.7 at the lowest with 8.
At nice 9 with 4 threads on 2026-12-26,
charging,
with the forty-sample meter (D182):
113 songs a minute with the player in front and 67 with the screen off,
where the system gave the threads more processor time and got less done with it;
42 with one thread at the lowest priority while another app was in front.
No sound was missing beside it.
Both jobs measure with one thread while Android reports thermal status `THERMAL_STATUS_MODERATE` or above,
and with the count that the phone state allows otherwise (`severalMayMeasure` in `PlayerInFront.kt`;
Android before 10 reports no thermal status).
It and `PeakSweepService` never measure side by side (`SweepTurn.kt`).
[The decision page](DECISION.peak-sweep-parallelism.md) says what Android cannot tell them
and what measuring the playing song costs.

The periodic charging sweep of `PeakSweepWorker` compares the media index's version and generation
(`FolderIndexSource.mediaStoreMarkOf`,
Android 11 and later) with the mark stored on disk in the plain
`sweep_look` preferences for the chosen folder (`SweepLookStore.kt`).
The worker and `PeakSweepService` record the mark only after a complete look whose new tracks are measured;
a partial,
stopped,
cancelled or incomplete walk leaves the old record so the next run looks again,
and so does a listing without tracks.
The unseen folder walk after a launch records nothing:
what it finds is measured after it.
A background run whose mark still matches ends without listing the folder,
without opening the peak cache,
and without opening a music file (`BackgroundSweepRun.kt`).
A moved mark,
such as one from a picture another app added,
lists the chosen folder from the media index once
and compares that listing with the sweep ledger;
new or changed tracks are then measured from the index,
while the worker never walks the document tree and leaves files the index lacks to the next launch's walk.
For a folder that holds its own levels,
the worker sends the folder's file a look that names nothing,
to learn where levels belong,
and then one naming the tracks it is about to measure,
each asked of the provider once.
A file changed in place whose level the folder's file holds is measured again after the next launch's walk.
A failed file stays in the ledger's failed set and is not retried until the library changes or the app starts.
Before Android 11,
without `READ_MEDIA_AUDIO`,
for a grant from another provider,
or with no chosen folder there is no stored mark to compare,
so the background run does nothing and the launch paths keep discovering changes.
A newly chosen folder has another folder key and is looked at again even when its mark equals the old folder's.

The application's warm-up starts the peak cache only after a foreground component claims it
(`MainActivity`,
`PlaybackService` or `PeakSweepService`) or a sweep run finds work,
so a worker-only process whose library is unchanged never opens the cache
(`ProcessStartCacheGate.kt`) while an app launch claims it at once,
also when it comes later in that same process.
The fifteen-minute periodic work stays:
an unchanged run now costs one mark comparison and no listing.
The report is a system notification (D123),
posted by the analysis service when the files first fail
(`AnalysisFailures.kt`,
`AnalysisFailureNotification.kt`;
wording in `core/AnalysisFailureNotice.kt`),
never an in-app message.
It is separate from the progress notification,
on its own low-importance channel `analysis-failure`,
and tapping it opens the app.
When it cannot be posted (the notification permission is denied,
notifications or the channel are off,
or the post fails) no notification is shown:
one warning without file names goes to the log.
The failed file's row still says "Can't be played" in its second line,
as on the desktop (D122).
The tap-time message `Could not play <file>` stays in the app.
The measures that the open page shows are read again when the analysis measured their tracks (`MeasureInvalidation`).

## Search during a scan

[`SearchHost.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/SearchHost.kt) sends the newest answer to the page.
The query runs on the [Search service](#shared-search-and-folder-order) worker outside composition (D112).
The [shared index](../search-core/README.md#public-surface) keeps the answers for single characters
and narrows longer queries using word starts.

`LibraryIngest` sorts the tracks from `LibraryScanner` and prepares the pages off the main thread (D111).
The main thread receives a finished `BuiltLibrary`.
[`LibraryFeed.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/LibraryFeed.kt) sends display paths
and track URIs to Search in batches.
As new results arrive,
the page keeps the query,
caret and scroll position.
While a scan runs an empty answer reads "Still looking through your library" and the Search button stays enabled.

`SearchServiceTest` checks typing during a scan,
refreshing an open query and refusing updates from a replaced library.
`SearchServiceHostMeasurementTest` measures load and query times on a synthetic library when enabled.
The [Pixel 6 measurements][pixel-search] cover the minified build and the phone's media library.

[pixel-search]: ../../../doc/planning/music-player-shared-search-on-uniffis-jni-backend.md#8-verify-on-the-device
[resumption-conditions]: ../../../doc/troubleshooting/music-player-android-media3-playback-resumption-requirements.md#the-player-must-be-able-to-take-one-media-item
[resumption-holds-item]: ../../../doc/troubleshooting/music-player-android-media3-playback-resumption-requirements.md#the-player-must-hold-an-item-before-the-session-reports-anything
[resumption-runs]: ../../../doc/troubleshooting/music-player-android-media3-playback-resumption-requirements.md#the-runs-on-the-device-that-confirmed-it

### Search field caret

The host keeps the query across a fold change
(`rememberSaveable` next to the route),
and D66 empties it for a new visit.
The window keeps the caret the person placed across an activity recreation,
including one that follows a fold change,
and `Ctrl+F` on an open Search page puts the caret at the end and selects nothing.
The field in the shared `search.slint`,
the route in `SearchAccess.kt`,
the key handler in `HostKeyboard.kt` and `wiring/SearchFieldCaretWiringTest` carry and pin this;
[D126](../design/decisions.md#d126-the-search-page-is-restyled-on-android-within-the-earlier-decisions-2026-10-14)
records the field's type,
the key port,
the restore guard and the measurement behind the chord.

### Search field speech

D75 keeps the field's accessible name **Search music**,
separate from the current value.
The shared Slint file gives the wrapping area the `text-input` role and `accessible-role: none` to the `TextInput` inside it,
and the generator gives Compose's editable node that wrapper's name and value with the field's typing,
set-text and caret actions,
as Slint's nearest-accessible-item rule exposes the input once from the area around it.
The drawn placeholder has `accessible-role: none`,
so the nodes Android gives TalkBack carry the name once when the field is empty and once beside the typed word.
`wiring/SearchPageInTheAppWiringTest`
(`theFieldIsOneTypeableNodeNamedOnceAndFocusedOnOpen`) reads those nodes and pins both states.

### Search page style

D126 restyled the page within the earlier decisions;
the geometry is in
[`core/SearchLayout.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchLayout.kt) and the drawing in the
shared [`ui/search.slint`](../desktop-app/ui/search.slint) placed by
[`SearchAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/SearchAccess.kt).
The status strip,
the header and the results are the canvas color (pure white or pure black),
with a 1 dp `outlineVariant` divider under the 72 dp header.
A result row that is not the current track is flat on the canvas with a 40 dp `secondaryContainer` circle holding its
24 dp glyph,
centered in the same 48 dp slot as Back (D58),
and a rounded 21.3 dp shape that starts 8 dp before the content
and carries the fill,
the press indication and the keyboard ring just inside its edge (D117,
D120).
The result of the current track carries the track list's mark (D36):
the playing-row fill (`surfaceContainerLow`) on its rounded shape,
a 4 dp `primary` bar on the shape's start edge cut by its corners,
and a bold title.
Its activation pauses or resumes the music (D73,
D127).
The empty and no-result states put a 32 dp magnifier in a 72 dp `secondaryContainer` circle
above a `titleMedium` title at weight 500.
They start 72 dp under the divider on both panels,
are padded by the keyboard and navigation insets on the cover,
and scroll when the space above the keyboard is short.
The exact specification is in `package/music-player/design/decisions.md` (D126).

`./gradlew :app:testDebugUnitTest` includes the 1,000,000-track cases,
so its test JVM runs with a 1 GiB heap and the serial collector (`app/build.gradle.kts`).
On a rented 4-processor,
16 GB machine on 2026-12-26,
the highest heap in use by a test class was 729 MiB in `KnownLevelsAnswerRunsHeapTest`.
G1's loop strip mining still makes the timed short-loop tests measure the collector,
so the serial collector stays.

## Test documents provider

[`tools/invented-library-provider`](tools/invented-library-provider/README.md) serves up to millions of invented songs.
[`tools/test-documents-provider`](tools/test-documents-provider/README.md) builds a small DocumentsProvider
with roots that refuse creation,
take files and later refuse,
hang on listing,
size or opening,
and list many virtual long tracks for a kill during measuring.
Its README gives the manual SDK build commands,
the broadcast controls and the call-log location.

## Screens generated from the desktop's Slint files

The Android build runs `compose-from-slint` over
[`app_window.slint`](../desktop-app/ui/app_window.slint)
and compiles the Kotlin it writes into the app.
Nothing it writes is kept in Git:
the output goes to `app/build/generated/compose-from-slint/kotlin`
under the package `dev.monochromatic.musicplayer.generated`.

The list of components the build writes is `composeFromSlintScreens`
in [`app/build.gradle.kts`](app/build.gradle.kts).
It holds `QuarterMark`,
which no person sees,
`PermissionsPage`
and `LicensesPage`
and `TextSizePage`
and `MemoryPage`,
which the app's Settings page shows,
`FileDetailsDialog`,
which the track menu shows,
`TrackMenu`,
which draws the track menu itself,
`FirstRunPane`,
which the player without tracks shows,
`FeedbackOverlay`,
the transient messages,
`TransportDeck`,
which the player panel draws,
`SearchPage`,
which the player's Search destination shows,
`SongRow` and `HeadingRow`,
which stand as the items of the track list's `LazyColumn` in `TrackListPane.kt`,
`CoverTopRow`,
`HeaderActions`,
`UnfoldedFoldersHeader` and
`UnfoldedTrackHeader`,
which draw the player's top bars in both layouts,
`FolderPickerPane` with its `FolderNameLine` and `FolderNameHeading` rows,
which the folder picker shows,
`DeckAsAButton`,
the round button that stands for the deck in a short window,
and `AppWindow`,
the whole window with the panes,
the fold and the routes.
One generator run receives every name in that list;
the generator writes one Kotlin file for each reached `.slint` component,
global,
enum and struct,
so a component shared by screens exists once and a global keeps one Kotlin object for the whole window.
The run also passes `--heading HeadingText`,
so every title the `.slint` files wrap in that shared component is a heading for TalkBack.
Gradle tracks the list and every output file as the task's inputs and output folder.
`TrackListPane` does not become an Android screen:
the app keeps the `LazyColumn` with its keys,
scroll and keyboard handling and draws each item with the shared `SongRow` and `HeadingRow`,
so a whole-window generation names `TrackListPane` with the generator's `--app-drawn` option.
It still compiles in the compile-test check below so nothing in its file is lost unseen.
`FolderNames` is app-drawn on Android for the same reason:
the app hosts its lazy list and keyboard while its rows come from the shared `.slint` file.
The app's own generation now names `AppWindow` and passes `--app-drawn TrackListPane`,
so the whole window of the desktop is generated around Android's own `LazyColumn` for the songs.
[`PlayerHost.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt) keeps every state and hands it to the
window part by part;
each part has a file of its own (`WholeWindowDeck.kt`,
`WholeWindowFolders.kt` and so on),
and [`WholeWindow.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/WholeWindow.kt) draws it.
`wholeWindowFromSlintIsOn` in that file is the one switch,
off by default,
so the hand-written pages stay on screen until the tests are green with the window;
`-PwholeWindow=true` runs the unit tests with it on.
The window owns what no single screen owns:
the open route and how Back leaves it (player,
Search,
Settings and their pages),
whether the window is one folded column or two panes at 600 dp,
with the fold shared from `Fold`,
the reading and Tab order across the panes,
and the state that must survive a turn (route,
Search query,
folder picker flag) in saved state.
Android pads only the window's edge with `WindowInsets.safeDrawing` today,
because the shared `app_window.slint` has no inset property of its own;
what is not joined yet stands in the [handover](../../../doc/handover/music-player-current-state-and-open-work.md).
[`WholeWindowWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/WholeWindowWiringTest.kt)
and its `WholeWindowAndroidBackWiringTest` class
render the generated window over the real controller and check that the library shows,
a tap plays a song and the panel names it,
Settings opens and both its Back arrow and Android's Back return,
a turn and a fold keep the open folder,
and TalkBack walks the two-pane layout in the shared order.
Every generated screen is wrapped in
[`generatedScreenHost`](app/src/main/kotlin/dev/monochromatic/musicplayer/GeneratedScreenHost.kt),
the one place that answers what it asks its host for:
the shared theme colours and system accent,
Roboto Flex by size and axes,
the fold and its clearance,
the system text scale,
reduced motion,
window size,
insets and reading direction.
The host writes the generated `Theme`,
`Sp` and `Fold` globals,
the line-height factors of Material's text roles,
and follows each platform change while the screen stands,
including the motion scales,
the reading direction and the text size.
The `Sp` table's `to` side holds what Android's own text curve makes of each base size at the system text scale,
and the generated area draws under a density with the same pixel density and a font scale of one,
so line heights,
row heights and insets grow with the letters and no letter is enlarged twice.
The generated `TransportDeck` is drawn by `transportDeck` in `GeneratedTransportDeck.kt`,
which passes the playback snapshot and actions,
seeds the root width before the first frame,
keeps the panel's foldless height while a crossed row hops below a lying fold's band inside its scroll,
and answers the deck's heading and Shuffle-cut callbacks through `DeckLabelsHost.kt`.
It hands the reading direction to the shared deck,
and the generated window hands the same direction to its deck,
so in right-to-left reading the seek bar fills from the elapsed clock on,
its handle and end dot stand on that side,
a finger reads its place from that edge,
and the Left and Right keys follow the direction.
The shared `SongRow` and `HeadingRow` take their drawn font sizes through the same `Sp` table
and keep each Material role's line-to-size ratio,
so the rows and their letters scale as one.
The generated Permissions page mirrors its rows when the reading direction changes while it stands,
and its title stands level with the Back arrow at 100,
130 and 200 percent text.
The generated Licenses page lists the notice blocks lazily,
shows Loading licenses while the asset is read and its failure message when it cannot be read,
and leaves the "Made with Slint" band out because Android sets `shows-about-slint` false;
its section and subsection titles are TalkBack headings.
[`SearchPageInTheAppWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/SearchPageInTheAppWiringTest.kt)
opens the Search page through the real host and checks the field empty and filled,
Clear,
the no-match and scanning words,
the prompt above the keyboard at 200 percent text,
that a result row is one spoken stop,
that a long result name and folder wrap and still reach TalkBack whole,
the Search shortcut's caret,
the playing row's state and action,
Back and its returned focus,
the wide two-pane layout,
200 percent text,
right to left,
composing text,
a lying and an upright fold,
reduced motion,
and arrow keys through the results.
The generated Text size page reads its four values from the generated `TextSize` global,
which [`TextSizeAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/TextSizeAccess.kt) fills from the saved
settings and updates after every stepper press,
typed number and reset;
its own frame keeps the status bar and navigation bar clear,
and Android's Back while a number is typed restores the old number and stays on the page.
The generated FirstRunPane draws the first start from the shared `first_run.slint`;
Android gives it the pane clearance as its left and right physical insets,
the loading words while the library is read,
and the spoken words with their ordinary spaces,
while the app's wrapper ties short words and breaks the headline evenly.
[`FirstRunWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/FirstRunWiringTest.kt)
opens the first start through the real host and checks a real click and Enter on each button,
TalkBack's order and words in every state,
the sentence's line height,
an even headline break on a narrow phone,
and right-to-left alignment.
The generated FeedbackOverlay is wrapped by
[`FeedbackOverlay.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt),
which supplies the width the placement leaves,
the lying fold's band,
Android's per-kind dismiss words (`name-dismiss-by-kind`),
the screen reader's message id (`reader-message-id`,
read from `rememberScreenReaderFocusName`),
and releases any still-held timer when the overlay leaves.
The shared `overlays.slint` holds those two Android-only properties,
the finger-held pill and the explicit widths its root needs as a placed component,
with the desktop's defaults keeping its own look.
The wrapper calls `generatedScreenHost` only while a message is visible,
so no generated class of the overlay is touched before the first message appears;
[`FeedbackOverlayFirstMessageWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/FeedbackOverlayFirstMessageWiringTest.kt)
checks that on a fresh class loader.
[`FeedbackOverlayWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/FeedbackOverlayWiringTest.kt)
draws the overlay through the real host:
its touch hold,
long message growth,
polite live regions,
two messages with Undo above the error,
the action and dismiss callbacks with 48 dp targets,
the lying fold hop,
right-to-left order,
200 percent text,
the painted fade and both card fills in their theme roles in light and dark,
and the error card's keyboard hold.
The generated Memory for track levels page reads its value and limits from
[`MemoryAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/MemoryAccess.kt),
opens from the Memory group row in Settings,
sends each step,
typed number and reset through the same runtime and applier as before,
keeps Tab on the number at rest as the hand-written row did,
and keeps the control above the software keyboard while typing.
[`MemoryWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/MemoryWiringTest.kt)
opens it through the real app and checks those actions,
that another Settings row in the wide form applies an open draft and opens that row's page,
that no generated page object exists before the row opens it,
TalkBack's words and roles,
a lying and an upright fold,
right to left,
reduced motion and 100 and 200 percent text.
The generated Search page is drawn by `searchRoute` in
[`SearchAccess.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/SearchAccess.kt):
it builds each result row from the page's `SearchState`,
wraps its title and parent folder into at most two lines from measured text at the system text scale,
gives each row one spoken label of name,
kind,
parent folder and action word (and the current track's state when it is the playing result),
and reports the rows on screen to the host;
its query field takes focus and the system keyboard on opening,
its Clear hides while the field is empty,
Ctrl+F puts the caret at the end in its own event,
arrow keys move the ring and Enter opens the ringed result,
and Back returns focus to the top bar's Search button.
Its shared Slint file leaves the `TextInput` with `accessible-role: none` inside the area that carries the `text-input` role,
which both Slint and the generator speak as one field.
[`PermissionsWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/PermissionsWiringTest.kt)
opens it through the real app and checks both presses,
Back,
the change of its state words,
the keyboard,
TalkBack's words and roles,
a lying and an upright fold,
right to left,
reduced motion,
and 100 and 200 percent text.
[`LicensesWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/LicensesWiringTest.kt)
does the same for the generated Licenses page:
its row and Back,
the lazy notice blocks,
the section and subsection headings and the joined prose paragraph,
the loading and failure words,
the keyboard scroll,
the Notices heading and the absent Slint band,
a lying and an upright fold,
right to left,
reduced motion,
and 100 and 200 percent text.
The player's three top bars come from `bars.slint` too:
[`PlayerHeadersFromSlint.kt`](app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHeadersFromSlint.kt)
fills `CoverTopRow`,
`UnfoldedFoldersHeader` and `UnfoldedTrackHeader` and lays the shared `HeaderActions` over the action targets each
header reserves,
as the desktop window lays them.
What only Android has is a property in `bars.slint` that the desktop leaves at its default:
`top-inset` (the status bar and camera cutout inset,
zero on a desktop),
`show-trigger` and `trigger-enabled` on the cover header (empty or switched-off folder trigger),
`show-title` on the right unfolded header (no empty heading),
the old Material geometry (`open-pill-disc`,
`open-glyph-only-size`,
`open-pill-label-padding`,
`row-min-height`,
`vertical-padding`,
`title-line`)
on the headers that draw the Open pill or its title line,
and `title-action-gap` on the right unfolded header.
Android passes the 48 dp visible Open button and glyph-only circle,
the 24 dp glyph-only icon,
the 8 dp label padding,
the 56 dp top bar with no extra vertical room,
the Material title lines (24 dp and 28 dp at 100 percent text)
and the 8 dp gap before the right header's actions;
[`HeaderMaterialGeometryWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/HeaderMaterialGeometryWiringTest.kt)
checks those sizes through the real wrappers.
The unfolded headers write the saved pane-title size into the generated `TextSize` global.
[`GeneratedPlayerHeadersWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/GeneratedPlayerHeadersWiringTest.kt)
checks through the real player host and composition the trigger's spoken name,
role,
expanded/collapsed state and switched-off state,
the Search,
Open folder and Settings actions at 48 dp,
the camera-cutout inset,
the lying-fold hop of both unfolded headers and the absent empty heading.
[`HeaderShotsTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/HeaderShotsTest.kt)
renders pictures of the headers in light and dark,
at 100 and 200 percent text,
narrow and wide,
right to left and with a long title when `MUSIC_PLAYER_HEADER_SHOTS` names a folder.
The wiring tests
[`GeneratedScreenFromSlintWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/GeneratedScreenFromSlintWiringTest.kt),
[`GeneratedPermissionsPageHostWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/GeneratedPermissionsPageHostWiringTest.kt)
and
[`GeneratedPermissionsPageHostAnswersWiringTest`](app/src/test/kotlin/dev/monochromatic/musicplayer/wiring/GeneratedPermissionsPageHostAnswersWiringTest.kt)
draw the generated pieces and their host answers directly.
To put a screen onto the list:

1.  Name its component in `app_window.slint` or a file that file imports.
2.  Check the generator writes that component whole:
    build it with `pants --no-pantsd export-codegen //package/compose-from-slint/cli:build`
    and run it with `--component <name>` and `--list-what-is-missing`.
    An empty listing means the generator refuses no place in that component.
3.  Add the component name to `composeFromSlintScreens` in `app/build.gradle.kts`.
    Delete no generated file:
    the task regenerates every listed component into the build folder in one run,
    one file per reached component,
    global,
    enum and struct.

The compile-test module `package/compose-from-slint/compile-test` writes all twenty player screens
from the repository's `.slint` files into one Kotlin package and compiles them together.
Its `GeneratedPlayerScreensCompileTest` checks the twenty were written and compiled,
and `//package/compose-from-slint/compile-test:test` runs it with the module's other Kotlin tests in the
`compose-from-slint-kotlin-tests` push check.

`:app:buildComposeFromSlint` builds the generator from
`package/compose-from-slint/cli` and the support code in `package/compose-from-slint/compose-support`.
`:app:generateComposeFromSlintKotlin` takes as inputs
every `.slint` file under `package/music-player/desktop-app/ui`,
the embedded `package/music-player/desktop-app/asset/icon.svg`,
and the generator's source and support code.
Gradle runs it again when one of those changes and leaves it up to date otherwise.
A refusal fails the build and prints the file,
the line and the reason the generator gives.
Generated Kotlin is not linted:
Android lint sets `checkGeneratedSources = false`,
and detekt reads only `app/src`.

Unapproved and non-final:
an agent round wrote this section,
and it stands open until the owner has checked it.
