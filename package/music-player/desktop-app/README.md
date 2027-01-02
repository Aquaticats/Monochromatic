# music-player

A minimal native music player built with the Slint GUI toolkit.
On Linux it pairs a Wayland winit window with a native PipeWire client;
on macOS (Apple Silicon) and Windows it pairs a winit window with the OS audio engine through cpal (CoreAudio on macOS,
WASAPI on Windows).
The window layer is winit on every platform,
so only the audio backend differs by target.
Scope is deliberately small:
a single watched Source Root and broad codec coverage.

## Scope

- Output:
   the platform's native stack.
   Linux uses a winit window and PipeWire audio (no PulseAudio backend).
   Builds made with the `alsa-fallback` cargo feature
  (the Alpine build,
   see [Alpine Linux](#alpine-linux)) also open the default ALSA device when no PipeWire daemon answers.
   The window runs on Wayland only
   ([no X11](../../../doc/decision/no-x11.md)):
   Slint's `backend-winit-wayland` feature turns on winit's Wayland backend without
  winit's X11 backend.
   Started with neither `WAYLAND_DISPLAY` nor `WAYLAND_SOCKET` set,
  the program says in plain words that Music Player needs a Wayland desktop and ends with a failing status;
  `DISPLAY` is never used.
   macOS and Windows use a winit window and the OS audio engine via cpal (CoreAudio on macOS,
   WASAPI on Windows).
   The window is winit on every platform,
   so only the audio backend is platform-specific.
- Source:
   a single Source Root directory.
   The queue is whatever audio files exist under that root (subfolders scanned recursively),
   re-derived from disk rather than built up by hand.
   Nothing in a trash folder below the root is listed:
   `.Trash`,
   `.Trash-<user number>`,
   `.Trashes` and `$RECYCLE.BIN` (this last one in any letter case),
   at any depth,
   on every system,
   because a drive travels between systems
   (names and their sources in `src/trash_folders.rs`).
   Other hidden folders are listed,
   except the player's own `.monochromatic-music-player`.
   A root that itself lies in a trash folder lists its songs;
   a change inside a trash folder refreshes nothing,
   and a song put back out of the trash is listed again.
   Opening a folder makes it the new Source Root.
   The root is watched while the app runs,
   so files added,
   removed,
   or renamed on disk are reflected live by a debounced refresh of the paths that changed,
   and a full rescan on launch (after the watch is registered) self-corrects the restored queue.
- Transport:
   play/pause,
   seek,
   next/prev,
   and one playback mode of four:
   Repeat,
   In order,
   Shuffle (the folder on screen),
   and Shuffle all.
   The mode control takes the fewest rows whose labels fit,
   and on a row of its own its edges line up with the elapsed and total time labels (D136).
   Both clocks use Roboto Flex's equal-width digits and reserve just the minute places in the track duration.
   The slider stays put while that track plays.
   A screen reader hears the seek bar as `Track position` with the time,
   such as `0:03 of 3:20`.
   While a song's length is not known yet,
   the total clock is an empty place and the screen reader hears only the elapsed time,
   such as `0:36`,
   the same as the eye sees.
   While a song plays it does not speak every second;
   Left and Right move five seconds,
   Page Up and Page Down a tenth of the song,
   and Home and End jump to the ends,
   and each speaks the new time once.
   in one row the Shuffle segment takes the width the other three leave,
   and in the 2×2 block and the one-per-row arrangement the folder name may use the cell's whole label width (D135).
   Each button centers the check and label together when selected and the label alone otherwise.
   Every label keeps the same width and cut when the check moves to another button.
   No button width follows the folder name (D18).
   The deck has no volume control (D43);
   the volume of the app itself is under Playback in Settings (D194):
  the operating system's mixer still sets the system level.
- Playback scope:
   the mode also chooses what playback walks.
   Repeat replays the current track when it ends.
   In order and Shuffle the folder confine playback to
  the current page (the track's top-level folder under the opened folder,
   or the letter page named by the first letter,
  A to Z or `#`,
  for a track directly in the opened folder);
   In order plays the page in name order,
   Shuffle the folder shuffles it.
   Shuffle all spans the whole queue,
   shuffled.
   In order stops at the end of the folder
   ([D2](../design/decisions.md#d2-the-mode-control-also-defines-end-of-folder-behaviour)):
   the player pauses with the first track of the folder loaded,
   and Play starts the folder again.
   No later decision supersedes D2 or D6.
   A manual Next at the last track still wraps to the first.
   Shuffle the folder and Shuffle all start a new cycle when every track has played.
   Play with nothing selected starts the first track of the folder on screen.
   This deliberately cannot express non-shuffle with whole-queue repeat:
   when playing in order,
   playback stays inside the current folder rather than jumping to another artist once the folder ends.
- Metadata:
   filesystem path only,
   with no tag parsing and no album art.
   A track row shows a title cleaned from the file name (D86) and a supporting line from the track rows template
  (the length and the true peak by default,
  `$tf(mi(len), m:ss)$ $mi(peak)$`,
  editable in Settings).
   The seek bar's position and duration come from the decoder (frame count over sample rate),
   not from tags.
   When the decoder reports no length yet (as a held Ogg or Opus file on restore),
   the deck shows the length the folder's facts already recorded for the track,
   without opening the music file for it;
   when neither knows it,
   the total clock is an empty place and the slider stays at its start until the length arrives.
- Sample rate:
   each track is opened at its own native rate,
   and the OS audio server resamples to the device
  (PipeWire on Linux,
   CoreAudio on macOS,
   WASAPI on Windows),
   so the player itself never resamples.
   Playback is gapless between tracks of the same sample rate and channel count:
  the next track is opened a moment before the current one ends and follows it in the same stream.
- Output safety:
   per-track true-peak normalization,
   always on.
   Each track's true (inter-sample) peak is measured by oversampling,
   and the track plays at the gain that brings that peak down to a
  -1 dBTP ceiling (the EBU R128 / ATSC A/85 true-peak ceiling).
   A new track,
   a staged next track and a reload start at their own gain at once;
   a gain that arrives during a track moves the playing level by at most 1 dB per second of played sound,
   up or down.
   A track whose level is not yet known starts at -3 dB,
   so its first play can go over the ceiling.
   Normalization is attenuate-only:
   tracks already below the ceiling are left untouched,
   and a quiet track is never boosted (which would risk a sudden loud level).
   A hard clamp to the valid range backstops measurement error and any residual overshoot.
- Peak cache:
   the rule is to measure and cache on disk and cache in memory aggressively,
   and only evict what doesn't fit.
   A library also holds the device's own music-folder cache in its hidden `.monochromatic-music-player` folder:
   the files are readable beside the music,
   opening or restoring a library shows that file's saved list and levels at once,
   then makes one walk to edit the list in place,
   send the look to the worker,
   take over another device's records and flush once.
   A folder that can be listed only in part keeps the shown tracks of what could not be listed,
   marks nothing gone and counts what it found;
   a library without the file opens as before and its one walk's flush creates the hidden folder and file.
   A look that the watcher made stale is started again once changes settle,
   at most three times;
   after that the last look's result is taken.
   Measured levels and the files a watcher or full rescan added,
   changed or removed go to the library facts;
   they are written when measuring ends,
   when a rescan ended,
   when another library opens,
   when the app quits,
   and while measuring runs when truepeak-core finds a write due,
   which is the more seldom the larger the file is.
   The worker's opening answer carries the whole library once,
   with the list already in walk order and the facts already in their map;
   each later answer carries only the tracks whose facts changed,
   so its cost on the controller's thread,
   which also feeds the sound,
   follows the changes and not the library.
   A level is read from those facts before the peak cache's table,
   and nothing waits for the cache's thread to store or forget one.
   A look that changed nothing starts no new measuring sweep.
   A rescan never holds up a click in the window for long,
   however large the library:
   the folder is walked,
   compared with the list and made into pages on a thread of its own,
   and a walk that finds the list changed since it began is compared with the newer list on another,
   keeping what was added or removed meanwhile,
   instead of walking again.
   The files that failed to decode are copied,
   looked for and sorted into the one message about them away from the controller too.
   The controller asks the cache to seal the selected track's name when the track loads,
   and a pause or a restore takes the answer when it comes.
   Only quitting waits for it,
   for at most a quarter of a second,
   and then stores no name rather than another track's.
   The worker of the library left behind is stopped on the next worker's thread.
   While the facts file can be written it is the only place for levels:
   a level only in the private cache is measured again,
   and a level missing from the file is measured when the folder can be written again,
   with nothing moved between the two.
   When a write fails the unwritten records stay in the private cache and its values are used,
   each kept record entering the private cache once and staying there through later working writes;
   writability is what the last write said,
   nothing is measured before the first write after the look answers,
   and a successful write tells the notifier to forget the folder's situation so a later failure is told anew.
   Rows whose facts stand in the file,
   including a length known from it,
   are reported from the file at a start,
   at a refresh and in the visible lookup without asking the private cache or opening the music file;
   a track with a level but no length is opened once and its length stored in the file.
   The Settings line shows the decided text while a write fails and is cleared when a write works.
   After a failed write the folder is asked again five minutes later,
   trying the kept levels and the last place kept on this computer,
   so a folder that takes writes again clears the warning and receives them even while the listener does nothing.
   True-peak decisions are kept in an encrypted cache under `config_dir/peak-cache/`,
   sealed by the operating system keystore and by time and Opus locks built from the scan's listings and the content IDs the cache already holds;
   building or renewing a lock opens no music file.
   The cache stores no readable track names,
   paths or tags.
   While a folder's library stands in the folder,
   this private cache sleeps:
   it is fed no listing,
   tries no lock,
   opens no store and asks no keystore,
   only its table of gains in memory is kept,
   and the session file names no track.
   It wakes when a write to the music folder fails (facts or listening state),
   when the library cannot be opened,
   or when the session holds a sealed track name newer than the folder's place,
   and then walks the folder once on a thread of its own to get its listing;
   it stays awake until the next folder is opened.
   A folder that refused a write is remembered in `folders-that-refused-writes.json` in the app's folder,
   by a hash of its path.
   Its next opening starts with the private cache awake and opens as before the cache learned to sleep:
   the saved track shows while the folder is walked,
   and the one walk feeds the cache.
   A write that works takes the folder out of that record,
   and the opening after it sleeps again.
   Only the first opening of a read-only folder waits for a failed write before its levels and saved track come.
   A folder opened for the first time shows the rows it has found while it is walked;
   see [A folder being read for the first time](#a-folder-being-read-for-the-first-time).
   During a folder listing each finished folder's time locks are tried.
   At the end of the listing the keystore answer and then Opus locks are tried when none opened.
   A restore asks the keystore alongside the walk and opens the saved track from whichever secret arrives first.
   Rows load a page's cached peaks together when its records fit one read of 512 KiB.
   Visible-row lookups answer by message on the controller's thread,
   which never waits for the cache while the list scrolls.
   The answer names its tracks by path,
   so it still fills them when the list changed on the way.
   A closed or locked cache leaves the rows as they are,
   and a newer request replaces an older one that has not been answered.
   A locked or closed cache leaves the rows as they are.
   On a wider page they read the folders on screen,
   with read-ahead two screens in the scroll direction and one behind.
   Writes save about two seconds after the last change and at most ten seconds after the first.
   The cache actor fills an in-memory table of measured track gains as soon as the cache unlocks,
   in this order:
   the saved track,
   the folder being played,
   the open page,
   visible search results,
   then the rest of the library in slices that visit a bounded number of rows
   and leave other actor requests answered in between.
   The table is bounded by its share of the cache cap from `truepeak_core::cache_budget::split`,
   keys each track by its path bytes so names with invalid bytes stay apart,
   keeps the tracks that can start next at the bound,
   and is read on a track start's own thread without waiting for the actor.
   The startable message names the current track and one open-page anchor and carries only visible rows;
   a cached page is not looked up again,
   and a scroll adds at most newly visible rows.
   A new measurement replaces its entry when it ranks at least as high:
   a whole measurement goes before an estimate,
   and a level recorded from the music folder stays when the private cache offers only an estimate or no decision.
   A file that was replaced or removed drops it.
   A locked cache leaves the table empty and never records an unmeasured answer.
   A lookup that finds the cache locked keeps the remembered startable order,
   so the unlock fills the tracks that can start next before the library walk.
   Raising the limit after a lower one restarts the walk and requeues the missing startable tracks first,
   without looking up a track that is still held.
   The sweep's page reads already fill the table from the decisions the cache returns.
   At idle after the first screen and the gains of the tracks that can start next,
   the actor calls `Library::preload` one bounded slice at a time,
   and again at idle after a save,
   then fills the rest of the table from the records it brought in without restarting a finished walk.
   A failed preload read keeps the held gains and retries at the next save.
   A track start never waits for the cache actor.
   A start that finds its saved gain in the table begins at that gain and asks the cache for the cached peak
   by message so the deck line still shows it.
   On a table miss it starts at once at the unknown-level start gain,
   -3 dB,
   while a dedicated worker asks the cache
   and measures the file only when the cache has nothing (`src/peak_swap.rs`).
   At most three such measurements decode at a time.
   So the playing song is measured beside two that a skip left,
   and after three quick skips it waits for the first of them to end:
   a worker whose song a skip left ends before opening the file when a newer song has started and no place was free,
   and one already decoding finishes and keeps its level for the next play,
   while the background sweep measures the songs a listener skipped at idle.
   A gain that lands after the start moves the playing level through `LateGainChange` by at most 1 dB per second;
   already-buffered samples drain at their own level.
   A seek discards the buffered audio and continues the level from the last frame heard,
   still moving at no more than 1 dB per second.
   The staged next track takes its gain from the table when it is staged and is not moved by the current track's
   late gain;
   a seek back to the audible track resumes its limited level change from that track's last heard frame,
   counting only its unheard tail and not the next track's frames,
   instead of jumping to its table gain.
   A rebuilt output returns the same way for the loaded track's discarded ring and pending chunk.
   The background sweep measures the queue's non-current tracks at idle scheduling priority,
   reading each file once and asking the storage for no more files at a time than makes it faster
   (see the section "Background measuring and what is heard"),
   skips exact cached results,
   reports each page's cached decisions and header lengths first,
   and rebuilds the folder locks after measuring,
   always for every listed track of the folder,
   also when the sweep looked at a part of it.
   Once a listing has its locks,
   they are written again only when at least one track in sixteen changed,
   so a few changes wait for the next start.
   The lock renewal reads the actor's held listings and the cache's records in bounded slices,
   opens no music file,
   leaves a file the cache does not know yet out of the Opus locks until it is measured,
   and does nothing when the unit is unchanged since its last relock.
   When the keystore cannot open the cache the app keeps running,
   rows show their peaks after unlocking,
   and the shared keystore notices explain the state.

## A drive that is slow, hangs or is away

The saved folder is never replaced by another one unless one is chosen.
A chosen folder is saved at once,
so a player that is ended before it can quit opens it again.
While it is not there,
the window says "The folder “Music” is not there right now.
It opens by itself when its drive is back.",
with the folder's name,
with no button in the message,
because the folder opens by itself;
"Open folder" in the header still offers another folder.
The saved folder,
track and position stay in the session,
and the folder opens paused when it is back.
A folder that has not answered for two seconds gets "The folder “Music” is not answering yet.
It opens by itself when its drive answers."
A song whose file does not answer is waited for on the player's thread,
and a newer command that changes what is to be heard or a quit ends that wait at once (`src/drive_wait.rs`).
The one table is `what_a_command_ends` in `src/drive_wait_watching.rs`:
an opening is ended by `OpenRoot`,
`OpenNamed`,
`OpenNamedWithSavedSettings`,
`Restore`,
`RestoreWhenThere`,
`RestoreDefault`,
`Next`,
`Prev`,
`SelectIndex`,
`PressRow`,
`TogglePlay`,
`Pause` and `Quit`;
a seek is ended by all of these and `Seek`;
`Play` ends nothing,
and `Seek` does not end an opening.
The wait is ended and the wish counted before the command is queued,
so an awake engine cannot take the new command first and have it cancelled afterwards.
The count of such sent wishes lets the two-second watchdog end a wait the engine has not yet begun when a newer wish is already queued silently,
without telling the window;
an opening that hangs with no newer wish still gets the notice.
A song given up that way is dropped without a message and is never marked unplayable;
after `Pause` or `TogglePlay` ended the opening,
the song stays selected and paused,
and `Play` opens it again.
Playback mode,
page,
page scope,
visible tracks,
rescans,
source changes,
a lost front window,
sweep reports and keystore retries wait their turn and do not end a wait;
when the opening is quick they apply after it.
A slow drive has no time limit:
when nothing newer is asked,
the song plays when its pieces answer.
After two seconds without an answer the window shows the folder's existing notice
"The folder “name” is not answering yet.
It opens by itself when its drive answers.",
naming the folder of the waiting song,
with a long name cut in the middle.
A hang while the next song is fetched or staged does not hold the playing song:
when the next song's first two pieces are not held yet,
the decoder stays before the drain and the next turns ask again,
waking when the held file has news,
while the sound ring still holds frames to play;
the ring drains only when it holds no frames,
or when the next song is known to fail.
A file shorter than two pieces counts as ready once it is whole.
A ready held next song is checked for a replacement through `drive_call`,
so a replaced next song is read anew and a hanging drive does not hold the thread.
Opening a song on a thread of its own would move the whole open,
install,
queue cursor and playback state off the engine thread,
with asynchronous answers for every failure and cancellation,
ordering against later commands,
and tests for every path that opens a track;
that was not built.
A folder that is there but empty,
while a position or a track is saved in it,
counts as not there,
because an unplugged drive leaves an empty folder where it was mounted.
The music folder of the system opens only for a player that never had a folder.

### The saved folder is found by its drive, not by its path alone

Beside the session,
in the player's own folder,
`drive-of-the-music-folder.json` keeps what was learnt at the last open
(`src/drive_of_the_folder.rs`):
the path,
the drive's identity from [`monochromatic-fs-id`](../../fs-id/core-rust/README.md) and whether it lasts over a restart,
the folder's place below the mount point,
and a mark.
The mark is 32 random hex digits in `library-mark` in the hidden folder of the music folder.
It is written in every opened folder that holds something and can be written,
and it says nothing about this computer or its user.
The identity stays on this computer.
The identity is learnt on a thread of its own beside the opening.

At a start,
while the folder is waited for,
and after the open folder went away (`src/looking_for_the_saved_drive.rs`),
the folder at the saved path is left alone only when something says it is another one:

- The saved mark opens it at once.
  No identity is asked then.
  A copy of the library under the saved path carries the mark and counts as the library.
- Another mark in its hidden folder refuses it,
  unless the drive under the path has the saved lasting identity:
  two computers that synchronize a folder can each write a mark,
  and one of the two stays.
- Without a mark to compare,
  another lasting identity refuses it.
  The identity is asked before opening,
  once for each change of what is mounted.
- Otherwise it opens as before the record:
  a mark that was deleted or restored away,
  a share or a folder that cannot be written,
  an identity that cannot be had.
  An empty folder is the exception,
  since an unplugged drive leaves one where it was mounted.
- A refused folder gets nothing written into it,
  and is not read again until something is plugged in or out.

On a distant SMB share,
two folders asked at once can gain nothing because the kernel's SMB client holds a small request until the one before is answered ([why and the `tcpnodelay` mount option](../../../doc/troubleshooting/linux-smb-client-holds-back-small-requests-until-the-one-before-is-answered.md));
the player cannot set a mount's options.

When the saved path does not fit,
the folder is searched for,
and only there a match has to be shown:
on the mount points of the volumes with the saved identity,
with the saved mark where one was saved,
or,
without a lasting identity,
on every mount point,
where the mark decides.
A search runs again only when
[what is mounted](../../mounted-volumes/core-rust/README.md#whether-anything-changed) changed,
which is read without asking any volume.
A folder found under another path opens at its saved track and place,
and the session takes the new path.
Two folders that fit are not guessed between:
"Two drives hold a folder that looks like your “Music”."
Those words are proposed and undecided.

A session without the record opens by its path once,
and that open writes the record.
A folder opened by name on the command line is not checked against the record.

Known limits:
a folder reached through a bind mount of a subfolder is not found under another path;
a Flatpak portal folder is not searched for under `/run/flatpak/doc`.

A folder or file named on the command line is waited for the same way,
under the first name given.
Only a file that is there opens the folder it is in:
a path that is missing,
denied or silent never does,
so that a drive that is gone does not open the folder that lists every drive.

## A folder being read for the first time

While a folder without a saved list is read for the first time,
the songs found so far appear in the window while the walk goes on,
also when the walk waits for a folder,
and a pressed row plays at once.
[D157](../design/decisions.md#d157-what-the-desktop-window-shows-while-a-folder-is-walked-for-the-first-time-2026-12-24)
records the rest,
including the measured wait on an imitated distant share.

## Songs and folders opened from outside

A file manager hands the songs you open to the player on its command line,
and `music-player` takes any number of songs and folders there.

- One folder opens as it is.
- One song opens the folder it is in,
  with the song selected.
- Several open the deepest folder that holds them all,
  with the first song selected.
- The named song is loaded at once and plays or waits paused as chosen below,
  while the folder's list is still being read.
  When the list arrives the same song stays current,
  the sound does not stop and the position does not jump,
  and the row is marked on the page where the song is.
  A song that vanished or cannot be decoded is answered as a pressed row is.
- While the list is not there yet,
  Next,
  Previous and the end of the song wait for it,
  as they do for a row pressed while the walk still runs.
- Whether the selected song plays follows "Auto-play on select" in Settings,
  as when you pick a song in the list.
  `--start-playing` plays it in any case.
- It is a visit.
  The folder you chose with "Open folder",
  and where you stopped in it,
  are there at the next start without songs.
  Choosing a folder with "Open folder" during a visit makes that one yours.
  Your settings are saved as always,
  and the folder you visit keeps its own record of where you were.
- Songs of the folder that is already yours are not a visit:
  your place moves to them.
- Songs on different drives have no folder in common.
  They open as one list named "Opened songs" on one page,
  with the file names as shown paths,
  and Next,
  "In order" and "Shuffle the folder" walk all of them.
  The list keeps no walk,
  watcher,
  library file or place in the songs' folders.
- A song the document portal lent,
  one directly below its own document's folder under `$XDG_RUNTIME_DIR/doc/`,
  makes the whole opening that same list named "Opened songs",
  even beside a folder or a song below `~/Music`,
  because the portal's own mount is not a folder anyone chose (Written by Claude).
  A lent song's track menu offers Play,
  Start shuffle from here,
  File details and Copy filename only:
  no trash and no "Show in file manager",
  because nothing may be written beside it and its folder cannot be shown.
  A folder chosen in the file dialog is a document directory,
  not a lent song:
  its own name and its songs lie deeper in the mount,
  and they stay an ordinary folder with its own menu.
- The header,
  the deck's folder line and the system media controls name the list "Opened songs".
- A rescan and a change told by the drive ask each remembered song once whether it is there,
  off the window's thread and on one thread for each drive,
  grouped like the named paths (`named_paths.rs`) so a silent drive holds up no other.
  A drive still answering is not asked again until its thread ends,
  and a refresh asked for meanwhile runs once when that drive ends.
  A song is gone only when the folder it lay in still answers as a folder,
  so a pulled-out drive keeps its songs and the playing song goes on;
  a folder deleted with its songs keeps its rows until they are played (the lesser wrong).
  One without an answer stays,
  and a song put back comes back at its place in the list.
- "Move to trash" with Undo is offered for a song of the list only where its folder may be written:
  the drive's own thread asks each folder once when the list arrives and at each refresh,
  and the menu reads that answer without touching the disk,
  offering the entry until an answer says no.
  A move that fails still says why,
  and in an ordinary folder nothing changes.
  A move or its Undo asks the list to refresh.
- Two songs shown under one name are told apart by their folder in the supporting line,
  counted once when the list arrives,
  only for those names,
  and no folder is invented where the path has none.
- A path that is not there and a file that is no song are passed over when something else opens.
  When the answered songs make a list,
  a song whose drive has not answered after a second and a half stays in the list at its named place,
  and the first song that answered is selected and sounds meanwhile.
  A path that is not a song is passed over.
- On Linux every start goes to the player already running on the session bus
  ([`opened-files`](../../opened-files/core-rust/README.md),
  Written by Claude;
  D175):
  with songs or a folder it sends them through `org.freedesktop.Application.Open`,
  and without songs it sends `Activate`,
  then ends successfully before it opens a window,
  a cache or a sound output.
  A folder named on the command line is handed over like a song and opens as that folder,
  as a first start does.
  The running player takes the files as a visit with its own Auto-play on select setting and playback mode,
  and plays at once when the later start passed `--start-playing`;
  a later start with `--start-playing` and no songs sends that wish in `Activate`'s platform data,
  and the running player goes on playing what stands in its deck when paused,
  and does nothing when it already plays;
  it gives the bus name up as the first step of its quit.
  `--licenses` prints the notices and exits before asking the session bus.
  A holder that refuses the call or does not answer within the bound leaves the later start its own program,
  so a hung player locks nobody out.
  For songs the running player brings its window to the front on Wayland with the caller's activation token through `xdg_activation_v1.activate` (`src/wayland_activation.rs`,
  on a second `wayland-client` connection over winit's display);
  for `Activate` it does the same with the token the call carried.
  A token that is absent,
  empty or only whitespace is not sent;
  after one second without a focus event the window calls `request_user_attention` so a person sees something happen,
  and a focus event cancels that wait.
  Both desktop entries set `DBusActivatable=true` and ship a D-Bus service file:
  the native entry `monochromatic.music-player.desktop` with `share/dbus-1/services/monochromatic.music-player.service`,
  and the Flatpak entry `dev.monochromatic.musicplayer.desktop` with its service file installed at `/app/share/dbus-1/services/`.
  A file manager activating the entry therefore sends `Open` or `Activate` directly,
  with no command-line length limit.
  The native archive's service file carries `/usr/bin/music-player` as its full path;
  `INSTALL.txt` writes the user's `~/.local/bin/music-player` path in its place.
  The player was tried on GNOME 46 under Ubuntu 24.04 on a rented machine:
  opening a song in Files brought the player forward and played it,
  also from minimized and with several songs;
  a later start from a terminal without a token showed the "one" is ready notice,
  and the shell's own activate of that notice brought the player forward;
  with the player already in front no notice appeared (Written by Claude,
  2026-12-25,
  not approved);
  X11 was not shown (no window manager activation in the plain Xvfb attempt).
  `src/wayland_activation.rs` stays in this crate beside `src/ui_window_focus.rs`:
  it wraps winit's window and one standing-window request,
  and no other package consumes it.
- On macOS Finder does not start a second program:
  it sends `application:openURLs:` to the running app's delegate.
  `macos/Info.plist` declares the player's audio document types and folders
  with `LSHandlerRank` `Alternate` (Written by Claude),
  so Finder's Open With and a drop on the Dock icon offer the running player;
  `src/playback_tests.rs` keeps the plist's types equal to `AUDIO_EXTENSIONS`.
  The plist refers only to types macOS itself declares,
  listed under "macOS" in the [plan](../design/plan-songs-opened-from-a-file-manager.md#macos).
  After Slint makes its event loop and before the app runs,
  `songs_from_a_later_start::listen_for_files_opened_in_finder` (Written by Claude)
  adds the method to winit's delegate class through [`opened-files`](../../opened-files/core-rust/README.md#on-macos);
  the method hands the file addresses' path bytes to the same delivery state as on Linux,
  so a song,
  a folder,
  spaces,
  non-ASCII letters and non-UTF-8 names arrive as paths.
  If winit's class or the delegate is not there under that name,
  the player starts as today and logs one line.
  A trial on a GitHub `macos-15` runner (macOS 15.8.3,
  2026-12-25,
  Written by Claude) built and ad-hoc signed the bundle,
  installed it in `/Applications` and registered it with `lsregister`,
  and showed `application:openURLs:` reaching the player for the cases and with the two pictures
  in [the plan's macOS trial](../design/plan-songs-opened-from-a-file-manager.md#macos);
  the runner had no sound device and showed `No sound output`.
  Not yet shown on the Mac:
  Finder itself with a signed and notarized bundle,
  a drop on the Dock icon,
  and the privacy question for a song in Downloads,
  Desktop or Documents;
  the steps are in the plan's list under "macOS".
- On Windows every start goes to the player already running through a local named pipe named for the application,
  the Windows session and the person's SID,
  with a DACL that allows only that person
  ([`opened-files`](../../opened-files/core-rust/README.md),
  Written by Claude;
  D171,
  D175):
  a later start gives the pipe's owner process the foreground right (`AllowSetForegroundWindow`),
  sends its paths as exact UTF-16 code units and `--start-playing` or sends nothing,
  waits for the one-byte answer within the crate's bound and ends,
  and a hung owner leaves the start its own player.
  A later start with `--start-playing` and no songs asks the running player to go on playing its paused deck,
  and the running player does nothing when it already plays.
  The owner gathers one burst of later starts and its own paths into one sorted list,
  with a 100 ms quiet window after the last arrival and a 2 s longest window,
  so Explorer starting one process for each selected song opens one list instead of one visit after another.
  The running window is restored when minimized,
  brought forward with `SetForegroundWindow`,
  or flashed in the taskbar when Windows refuses.
  No setup and no registry entry are needed for this hand-over.

On a quit the window closes and the sound stops,
and the session is saved by the engine thread,
or after one second without it when a call to a drive holds that thread.
The music folder then has half a second to take what was measured and not yet written;
what it does not take is measured again later.
The private cache of a folder that cannot be written then builds the locks it was still to build and saves,
within what is left of the engine thread's second for the save and three quarters of a second for its end;
what it does not write is measured again later.
Three seconds after the window closed the process is told to end.
A thread that waits for an answer of a file system in user space,
such as a cloud mount,
keeps the process until that answer comes:
the kernel does this and the player cannot change it.
A second start beside such a rest of a process takes a writer number of its own
(`a_second_running_copy_takes_its_own_number`).

### A folder the system denies

Denied is neither gone nor silent:
the system says the player may not read
(missing rights,
or macOS privacy protection).
`what_a_failure_says` in `package/drive-answer/core-rust` is the one place that tells the three apart.

- A denied folder or file inside the opened one keeps the tracks listed before,
  and the levels known of the files in it,
  so nothing is measured again once it may be read.
  Tracks the player never saw cannot be listed,
  and after a restart the list of a denied folder holds only the saved track.
  Everything else the look found deleted still counts as gone,
  so a `lost+found` folder at the root of a drive holds nothing else back.
- Choosing a track that may not be read is answered in the window:
  "Your system does not let the player read a.flac."
  No notification is posted about it.
- When the opened folder itself is denied,
  the window says "Your system does not let the player read “Music”.
  It opens by itself once the player may read it.",
  with the button "Open a folder".
  The player asks every three seconds whether it may list the folder;
  a refusal comes from the permission check,
  before anything in the folder is read.
  On macOS,
  nothing tells the player of a change in privacy settings,
  so this is how it notices.

These words are proposed and not decided.

## Flatpak

The player installs as a Flatpak from [the package README's install steps](../README.md#install);
the installed app starts with `flatpak run dev.monochromatic.musicplayer`.

Each release adds its build to the repository
([how it is run](../../../doc/runbook/music-player-flatpak-repository.md)).
The two description files [`flatpak/music-player.flatpakrepo`](flatpak/music-player.flatpakrepo) and
[`flatpak/music-player.flatpakref`](flatpak/music-player.flatpakref)
hold a placeholder where the release step puts the public signing key before the upload.
The public key the single file trusts,
and the release step checks the secret against,
is [`flatpak/music-player-release-signing-key.pub.asc`](flatpak/music-player-release-signing-key.pub.asc).

`pants --no-pantsd export-codegen //package/music-player/desktop-app:build.flatpak` builds the commit checked out
into the repository folder `dist/flatpak/repo`
and `dist/flatpak/dev.monochromatic.musicplayer.flatpak` (the single file),
with the license notices inside.
Uncommitted changes are not built.
A second build adds a commit to the repository folder already there and keeps the earlier ones,
which is what an installation updates from;
the single file is replaced and holds only the newest.
Remove `dist/flatpak/repo` to start a repository over.
It needs `flatpak`,
`flatpak-builder`,
`git`,
`cargo` (host cargo only resolves the Slint,
glutin and accesskit Git forks' manifests)
and a network for the runtime and the crates of `Cargo.lock`;
compiling has no network.
The release job also sets `FLATPAK_GPG_PRIVATE_KEY`,
whose public halves must be the committed key file,
so the commit in the single file is signed by the repository key;
without it a local build makes a single file without updates and without an embedded key.
The task writes the license notices first,
with `cargo-about` of the repository's tools
(`pants --no-pantsd run //:chromapm.install`),
and ends before it builds anything when that is not on `PATH`.
`flatpak-builder` runs the host's `appstreamcli compose`,
which needs the host's loader for SVG pictures:
on Ubuntu 24.04 without recommended packages,
install `appstream-compose` and `librsvg2-common`,
or the build ends with `file-read-error`,
"Unrecognized image file format" for the icon.
One crate is patched while it builds:
[zbus and older D-Bus proxies](../../../doc/troubleshooting/zbus-6-inside-a-flatpak-with-xdg-dbus-proxy-before-0-1-6.md).
The runtime and SDK go into `target/flatpak/installation` (about 5.5 GB),
not into the person's own installation.
The release workflow's job `build-flatpak` builds the released file with this task's script,
runs the package's tests on the Flatpak runtime
and starts the built file before it uploads it
([what it checks](../../../doc/runbook/release-the-music-player.md#dry-run)).
It passes `--keep-build-dirs`,
which keeps the folder the player was built in for those tests.
The manifest and what each permission is for:
[`flatpak/dev.monochromatic.musicplayer.yml`](flatpak/dev.monochromatic.musicplayer.yml).
What the sandbox changes:
[the study](../../../doc/planning/music-player-desktop-as-a-flatpak.md).
"Move to trash" goes through the desktop's trash portal,
so the track is in the trash the file manager shows.
The portal has no way back:
Undo copies the track out of `~/.local/share/Trash`,
for which the package has `xdg-data/Trash` and nothing more of the data folder
([`package/trash-and-put-back/core-rust`](../../trash-and-put-back/core-rust/README.md) does both).
A track of a folder chosen in the system's dialog,
which the portal of Ubuntu 26.04 refuses,
the player copies into that same trash itself
([why](../../../doc/troubleshooting/xdg-desktop-portal-trash-refuses-files-of-document-portal-folders.md)),
also from another drive:
such a track takes room on the home drive until the trash is emptied.
On a system whose document portal does not tell a sandbox where a chosen folder lies
(xdg-desktop-portal 1.18.4 of Ubuntu 24.04),
neither way can move such a track to the trash:
the player says so before it asks the trash portal,
and tells the person to move the song in the file manager,
or to put it in `~/Music` and open that folder in the player
([why](../../../doc/troubleshooting/xdg-desktop-portal-trash-refuses-files-of-document-portal-folders.md)).

A second start inside the Flatpak was tried on a rented Ubuntu 24.04 machine with `Xvfb` and `SLINT_BACKEND=software`
([the record](../../../doc/audit/music-player-desktop-second-start-inside-the-flatpak-2026-12-26.md)).
A second start with no song or one song goes to the running player in 18 to 105 ms;
two starts at the same moment or while the first is still starting leave one player;
a start right after `SIGKILL` takes over;
and MPRIS play,
pause and next work inside the sandbox.
One `Open` with up to 200 songs from the desktop entry Exec line works:
20 songs in 86 ms and 200 songs in 225 ms,
with the first named song playing.
`gio open` with many files sends one single-URI `Open` per file;
rapid calls stalled one holder because a read-ahead thread waited for the document portal's FUSE filesystem to answer the first piece of a lent song
([the portal trial](../../../doc/troubleshooting/xdg-document-portal-a-read-that-is-never-answered.md)).
The player ends that wait separately;
a standalone reader did not hang the portal in 200 rounds each outside and inside the sandbox.
**Written by Claude**:
the session says `gio open` with many files stays as it is,
since that is how that command works.
The native player beside the Flatpak one was not measured.

## Alpine Linux

The player builds and runs on Alpine Linux (musl libc),
on x86_64 and aarch64.
The decision and every measurement behind it are
in [`doc/decision/music-player-alpine.md`](../../../doc/decision/music-player-alpine.md).
The binary is dynamically linked against Alpine's musl and runs only on musl systems.
A fully static binary is not possible:
the PipeWire,
fontconfig and freetype static libraries do not exist on Alpine,
and a static musl program cannot `dlopen` the Wayland,
xkbcommon and EGL libraries a window needs.

### Install the runtime packages

```sh
apk add fontconfig font-dejavu pipewire-libs libgcc wayland-libs-client wayland-libs-egl libxkbcommon mesa-egl mesa-gles mesa-dri-gallium alsa-lib
```

- `fontconfig` and a font:
  with no font installed the player panics at startup,
  so install one (`font-dejavu` is the small one;
  any font package works).
- `pipewire-libs`,
  `libgcc`,
  `wayland-libs-client`,
  `wayland-libs-egl`,
  `libxkbcommon`:
  libraries the binary links or opens at run time.
- `mesa-egl`,
  `mesa-gles`,
  `mesa-dri-gallium`:
  the OpenGL ES stack the window draws with
  (the software rasterizer on a machine with no GPU).
- `alsa-lib`:
  the ALSA fallback when no PipeWire daemon runs.

You also need a Wayland compositor,
and for sound either PipeWire with a session manager or an ALSA device:

```sh
apk add pipewire wireplumber
```

Optional:
`dbus` (a session bus,
for notifications and the appearance setting),
`zenity` (the folder chooser when no desktop portal runs),
and `xdg-desktop-portal`.

### Run

Alpine does not create `XDG_RUNTIME_DIR` unless `elogind` runs.
Wayland and PipeWire need it,
so create it by hand when it is unset:

```sh
sh -c 'export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp/runtime-$(id -u)}"; mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"; music-player path/to/music-folder'
```

### What to expect

- Sound:
  the player uses PipeWire when a daemon answers,
  otherwise the default ALSA device (set it in `/etc/asound.conf` or `~/.asoundrc`).
  With neither,
  the player starts,
  posts a desktop notification "No sound output" with the sentence of the system it runs on,
  and stays silent,
  with "No sound output" under the track title.
  Pressing Play shows the same sentence in the window.
  The player keeps looking for an output,
  see "Without a sound output".
- Folder chooser:
  "Open folder" needs a desktop portal or `zenity`.
  Without either,
  the window says "This computer has no folder chooser for the player to open.
  Install zenity,
  or start the player with a folder:
  music-player /path/to/music".
- Notifications and the appearance setting need a D-Bus session bus.
  Without one the player logs a warning and runs.
- Settings,
  the session and the encrypted peak cache are written under `$XDG_CONFIG_HOME/musicplayer`
  (`~/.config/musicplayer` by default).

### Build from source on Alpine

```sh
apk add rust cargo git ca-certificates-bundle build-base pkgconf linux-headers clang21-libclang pipewire-dev alsa-lib-dev fontconfig-dev freetype-dev
cd package/music-player/desktop-app
env SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types cargo build --release --locked --features alsa-fallback
```

Unit tests also need `cargo-nextest dbus font-dejavu nodejs`.
The license checks use Node.js.
Run them with nextest only,
which gives every test a process of its own:
under `cargo test` the tests share one process's measuring gate,
counters and session file,
and fail where nothing is wrong with the player.

```sh
env SLINT_EMIT_DEBUG_INFO=1 SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types cargo nextest run --locked --features alsa-fallback
```

### Checking the Alpine build

`pants --no-pantsd export-codegen //package/music-player/desktop-app:test.alpine` builds `Containerfile.alpine` with podman,
runs the unit tests,
builds the app and the repository's nested compositor,
and runs the app inside that compositor in three scenarios (no sound,
ALSA,
PipeWire),
with explicit memory and CPU bounds.
The `music-player-alpine` action runs the same commands on x86_64 and aarch64,
on a release or a manual run of that workflow.

## Codecs

The current desktop build requires AVX2 on x86.
On Arm the supported performance baseline is Apple M1 or Tensor G1 and newer.
The [shared Rust decoder](../../audio-decode/core-rust/README.md) runs inside the app.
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
The [shared reader](../../audio-decode/core-rust/src/playback.rs) recognizes seekable files by their contents.
The same code reads complete files and the parts already available during read-ahead.
It returns samples to playback and true-peak measurement.

- WAVE and AIFF support integer and floating-point PCM and G.711.
  WAVE also supports Microsoft and IMA ADPCM.
- The [FLAC reader](../../audio-decode/core-rust/src/flac_playback.rs) handles high bit depths and sample rates.
  The Ogg readers support FLAC,
  Opus and Vorbis.
- The MPEG readers handle MP3 and the earlier audio layers.
  The raw AAC reader follows ADTS packet headers.
- [Matroska and WebM](../../audio-decode/core-rust/src/matroska.rs) use cues and cluster boundaries for seeking.
  Codec delay and discard padding determine the audible interval.
- [MP4 and M4A](../../audio-decode/core-rust/src/mp4.rs) support progressive and fragmented tracks.
  The player respects edit lists,
  validated iTunes gapless information and the audio duration of a short final packet.
- Opus uses `opus1` at 48 kHz for mono and stereo.
  It applies output gain and excludes the encoder delay and end padding.

### Play an HE-AAC file

Open an HE-AAC or HE-AAC v2 song as you would any other song.
The desktop and Android players decode it in process.
They apply the same packet trims and use the reconstructed sample rate and channel count for playback and measurement.
A v2 song with a mono AAC core can play in stereo.
The player needs neither `ffmpeg` nor `ffprobe` installed.

File details uses the [shared metadata reader](../../audio-file-facts/core-rust/README.md).
When the reader cannot identify a file,
the dialog still shows what the app already knows and uses “Unknown” for missing information.

If no decoder can open the track,
the row says "Can't be played".

Decode tests cover WAV,
FLAC,
MP3,
Ogg Vorbis,
Opus,
AAC-LC and ALAC over the committed `fixture/` tones,
plus seeking to the first frame of `offset.opus`.
The Opus end tests use `fixture/tone-opus.mp4` and the `fixture/tone-short-2.5.*` files in Ogg,
Matroska and MP4,
beside `tone.opus`,
`tone.mka`,
`tone.mkv` and `tone.webm`.
The HE-AAC tests use `fixture/tone.he-aac.m4a`,
a synthetic stereo tone with a change in level,
and `fixture/ticks.he-aac-v2.m4a`,
a parametric stereo test signal.
They check playback,
both peak paths,
the position reached by a seek and the sound after a rewind.
The mended-file tests use `fixture/invented-matroska.mka`,
a synthetic Matroska tone carrying every element the old list named.
Each missing-element file opens and plays through the shared reader,
seeks,
and measures the same peak as the fixture without the fault.
A Matroska file with junk after an unknown-size Segment header opens the same way.
The WAV IMA ADPCM test uses `fixture/invented-ima-adpcm-3bits.wav`,
which declares 3 bits but stores 4-bit codes.
The block layout distinguishes it from actual 3-bit recordings.
A truncated copy stays refused.
The 32-bit FLAC test uses `fixture/loud-32-bit-mid-side.flac`,
a synthetic mid-side stereo tone that decodes near full scale,
and checks playback,
seeking and both peak paths.
The 768 kHz FLAC test uses `fixture/invented-flac-768khz.flac`,
which the native FLAC reader handles directly.
[The AIFF tests](../../audio-decode/core-rust/src/aiff_tests.rs) generate PCM and floating-point samples in memory.

## Background measuring and what is heard

Code:
`src/measure.rs`,
its folder and `src/what_is_heard_goes_first.rs`.
What follows rests on the tests in `src/measure/drive_in_memory_tests.rs`
and `src/measure/how_many_readers_tests.rs`,
which use a drive in memory and made-up rates.
No real slow storage was run.

- A newer sweep takes over:
  the earlier one takes no further track.
  What it has in hand is finished,
  is reported to the newer one,
  and is not read again.
  Files already measured in this run of the app are reported from memory.
- The number of files read at once starts at one,
  doubles while the bytes per second of all readers rise by at least a quarter of what the added readers would bring,
  stops at one per logical core,
  and is taken down again when fewer are as fast or the rate falls.
  A window lasts at least 200 ms,
  so where the rate rises with each added reader,
  28 cores are all at work after about five windows.
  Nothing is remembered across starts or folders.
- A reader that has not moved for ten seconds is not counted,
  so another takes its place.
  The sweep ends without it,
  and the file is not reported as unplayable.
  Its result counts if it arrives.
  An error that arrives after such a silence says nothing about the file:
  nobody is told,
  and a later sweep reads it again.
- When every reader of a sweep is stuck,
  the sweep ends although tracks are left.
  The stuck readers go on through its list once the drive answers,
  without the progress bar.
- A report that arrives under a newer load for a file of another folder is dropped.
- While the sign "what is heard goes first" is raised,
  no measuring thread asks the drive for its next piece.
  Opening a track,
  seeking
  and reading ahead raise it;
  it is lowered when the sound ring is full,
  the track ends
  or playback stops.
  Other code raises it with `let _heard = HeardFirst::shared().raise();`,
  and dropping the guard lowers it.
- Not covered:
  the measurement of the playing track itself,
  which is not held back,
  and a file that hangs while its length is looked up before the sweep starts.

## What plays is read ahead into memory

The file that plays is read from its start in pieces of 128 KiB and kept in memory
(the crate `monochromatic-file-read-ahead`,
[`package/file-read-ahead/core-rust`](../../file-read-ahead/core-rust/README.md),
arranged by `src/read_ahead.rs`).
The decoder,
the estimate of the level and a whole measurement of that track read those bytes,
each with a place of its own,
so the drive gives each piece once.

- A reader waits for the piece it needs and no other.
  A seek to a place that is not there yet reads that place first and the rest afterwards.
- When the playing file is in memory whole,
  the track that can come next is fetched in the same way.
  On repeat that is the playing file,
  which is held once.
- The room is the larger of a quarter of the memory limit and a quarter of the memory that is free
  when the track starts.
  A file whose container holds a moving picture gets at most a stretch of 6.5 seconds ahead of the place heard,
  never more than the room:
  the stretch is the largest measured slow-drive wait (`A folder being read for the first time`),
  and the next track's film gets the same bound.
  A song with a still cover keeps the whole room.
  A file that does not fit keeps one piece behind the place heard and what lies ahead of it.
  The next track gets what the playing one leaves.
- While bytes are still coming,
  the player asks the decoder for nothing and its thread does not sleep in a read.
  A failed read is tried again after 0.1 s,
  then twice as long,
  up to every second.
  A read that works at the second or third try is not noticed.
  A piece whose three tries failed,
  or whose failed tries took about a second together,
  is known to fail:
  a read of it,
  such as after a seek to it,
  answers an error at once.
  The track ends only when what was decoded has been heard.
- A file whose size or time changed while it was read gets no further bytes;
  opening it again reads it anew.
- The file is closed once it is in memory whole.

What still waits for the drive:

- Opening a track waits for the pieces its start needs,
  on the player's thread,
  as before;
  a newer command that changes what is to be heard or a quit ends that wait at once,
  silently,
  and the held file lets go after its one unanswered read returns.
- A seek to a place that is not in memory yet waits for that place,
  and the same newer commands end that wait with a `WouldBlock` read and leave the file usable;
  `Interrupted` would make Rust's `read_exact` retry at once.
- A freshness question about an already held file runs on a helper thread,
  so the same newer commands end its wait too.
- Staging the next song waits on nothing:
  it opens the next file only when the pieces its start needs are already held.

## Cold-scan Ogg opens

Each uncached Ogg/Opus track on a cold sweep is opened twice:
once by `duration_probe.rs` for its header length,
and once by the true-peak worker through `truepeak.rs` and `decode.rs`.
A cache hit skips both opens;
the warm-cache control opened the audio file zero times.
This is a known restriction,
not a defect:
reusing the initialized reader across the two scans was measured and not built.

Measured 2026-12-15T21:16:28-05:00 on a release build of this package,
with 32 uncached Opus tracks
(24 of 90 s and 8 of 180 s at 128 kbit/s) in one Source Root
and a fresh player cache for every run.
The unchanged sweep took 1,259 to 1,406 ms over 7 untraced runs
(range 147 ms,
median 1,366 ms from the first warming-sweep start to the last finish),
and peaked at 47 open descriptors and 64,152 to 64,972 KiB of `VmHWM` over the 8 cold runs.
The duration-probe pass over all 32 tracks took 6 to 43 ms (median 11 ms).
One probe alone cost a median 0.14 ms (0.10 to 0.35 ms over 36 probes)
against a single full scan of 106 to 145 ms for a 90 s track and 206 to 221 ms for a 180 s track.
Reusing the reader would save the worker's second open,
measured at a median 0.12 ms,
and could overlap at most the whole probe pass;
even charging all 43 ms of the slowest probe pass as a gain leaves it below
the 147 ms run-to-run range of the unchanged sweep,
and visible duration timing does not improve because the duration stage still opens every track first.
A file-specific `strace` of one track recorded two successful `openat` calls on a cold run
and none on the warm-cache control.

## Layout

The crate is a library plus a thin binary so the pure logic is unit-testable without audio or a GUI.

- `src/lib.rs`:
   module root.
- `src/command.rs`:
   the UI-to-engine `Command` and engine-to-UI `Update` message enums,
   plus `PlaybackMode` (Repeat,
   In order,
   Shuffle the folder,
   Shuffle all).
- `src/queue.rs`:
   the play-queue model (load order,
   the current scope's playback order,
   cursor,
   and the one playback mode),
   with a seedable PRNG for deterministic shuffle tests.
   The playback scope is the current track's page (In order and Shuffle the folder,
   computed via `pagination`) or the whole queue (Shuffle all).
   In order stops at the end of its page;
  a manual Next wraps.
   `display_paths` builds the UI list as each track's path relative to the opened folder (via `relpath`),
  so a library with one top-level folder keeps that folder's name.
- `src/session.rs`,
  `src/session_record.rs`,
  `src/session_file_replacement.rs`:
   save and restore of the last session under the platform config directory
  (the Source Root,
   the selected track as a sealed relative path in `selected_sealed` when a cache secret is open,
   the position,
   the playback mode,
  the two template texts,
  the Auto-play on select flag,
  `auto_play_on_select`,
  which is on
   when the field is missing (D133),
  and the four text sizes,
  `text_size_pane_title_px`,
  `text_size_group_heading_px`,
   `text_size_folder_name_px` and `text_size_track_title_px`,
  each at its default when its field is missing or wrong;
   it keeps no queue,
   so nothing is pruned or remapped:
  the launch restore rebuilds the queue).
   The record shapes,
  stored names,
  defaults and tolerant reader live in the shared
   [`play-session`](../play-session/README.md) crate;
  `session_record.rs` converts this app's value to and from them,
   the atomic replacement of the file is in `session_file_replacement.rs`,
   and `session.rs` reads and saves the file through them.
- `src/waiting_for_a_folder.rs` and `src/controller_waiting_for_the_folder.rs`:
  a start asks nothing of the music's drive on the window's thread.
  A thread of its own looks for the saved folder,
  the music folder or the path the command line named,
  one look at a time,
  every three seconds while the folder is away.
- `src/engine_quit.rs`:
  what a quit saves and how long it waits.
- `src/error.rs`:
   `PlayerError`,
   the single error type all fallible functions return.
- `src/decode.rs`:
   probing and decoding to interleaved `f32` PCM behind a `Source` trait (`AudioSpec`,
   `open`).
- `src/opus.rs`:
   the `Source` connecting packet timing to the shared Opus decoder.
- `src/output_pipewire.rs` and `src/output_cpal.rs`:
   the audio-output boundary,
   selected by target in `lib.rs` (PipeWire on Linux;
   cpal on every non-Linux target,
   driving CoreAudio on macOS and WASAPI on Windows).
   Both expose the identical `Output` surface (`new`,
   `set_playing`,
   `rest_when_quiet`,
   `open`,
   `is_lost`);
   `open` builds an output stream at a track's native format around the read end of a lock-free ring buffer
  that the controller owns and fills.
  The controller holds either one as a `SoundOutput` from the sound engine crate,
  which is `package/sound-engine/core-rust/src/output.rs`,
  and opens it again after a loss through `OutputKeeper`
  (`package/sound-engine/core-rust/src/output_keeper.rs`);
  `src/controller_lost_output.rs` builds the ring and maps its notices to window messages.
  An output opened while paused rests at once:
   PipeWire connects the stream inactive and cpal leaves it
  unstarted.
   A pause keeps the stream running until half a second of silence has been written,
   so the
  sound already handed to the system has played out and nothing is cut off,
   then calls PipeWire's
  `set_active(false)` or cpal's `pause()`;
   Play calls `set_active(true)` or cpal's `play()` again.
  A resting stream keeps its place,
   name and mixer volume and is not taken for a lost output.
   On an ALSA
  device whose PCM cannot pause,
   the paused stream keeps running and the refusal is logged once
  (`src/output_pipewire_rest.rs`,
   `src/output_cpal_rest.rs`).
  Everything outside this boundary is platform-agnostic and only ever touches the ring's producer,
   so adding the cpal backend changed no engine,
   controller,
   or decode code.
- `src/playback.rs`:
   device-free playback helpers,
   kept apart so they are unit-testable:
   recursive folder expansion
   and the audio-file test.
   The per-sample gain-and-clamp stage,
   frame-to-seconds conversion
   and the audible playback clock live in `package/sound-engine/core-rust`
   (`monochromatic_sound_engine`).
  Folder scans enqueue only files whose extension is in the audio allowlist (flac,
   wav/wave,
   mp3,
   ogg/oga,
  opus,
   m4a/m4b/mp4,
   webm/mkv/mka,
   aac,
   aiff/aif/aifc),
   so cover art,
   playlists,
   and system files (`.DS_Store`,
   `.nomedia`,
  `.database_uuid`,
   and other dotfiles) never enter the queue.
- `src/truepeak.rs`:
   the desktop adapter over the shared `truepeak-core` crate,
   which owns the true-peak meter,
   the measurement policy,
   the attenuate-only normalization gain and the encrypted peak-cache store.
   This file hands the desktop decoder to its two resolvers:
   `resolve_current` for the track about to play and `resolve_full` for the background sweep's exact full scan.
- `src/peakcache.rs`,
   `src/peakcache_service.rs`,
   `src/peakcache_service/`,
   `src/peakcache_keystore.rs` and `src/peakcache_handle.rs`:
   the encrypted peak cache.
   `peakcache.rs` holds the `config_dir/peak-cache` folder,
   the build-time decoder-stack cache identity from `Cargo.lock`,
   the in-memory file-version token used by reload and sweep checks.
   The actor in `peakcache_service.rs` and its modules owns `truepeak_core::PrivacyCacheLibrary`,
   the page catalog,
   read-ahead,
   keystore retries and listing-time folder-lock attempts.
   `peakcache_keystore.rs` adapts Linux Secret Service,
   macOS Keychain and Windows DPAPI.
   On macOS the legacy file-based Keychain ignores `kSecUseAuthenticationUIFail` for an item made by another ad-hoc signature,
   so every quiet call holds `SecKeychainSetUserInteractionAllowed(false)` around the call and restores it afterwards.
   The one automatic system ask the keystore notices design allows,
   and the notice's Unlock button,
   still read with UI allowed.
   A refused quiet read is treated as an unreadable item (`Lost`),
   not `NeedsYou`,
   so a signature change measures again silently
   and reseals without a dialog (see [`doc/troubleshooting/macos-legacy-keychain-quiet-read-prompts.md`](../../../doc/troubleshooting/macos-legacy-keychain-quiet-read-prompts.md)).
   The synchronous `CacheHandle` in `peakcache_handle.rs` is what the controller,
   sweep and restore workers call.
- `src/keystore_notices.rs` and `src/keystore_notices_model.rs`:
   the window side of the shared keystore notice decision,
   which feeds the shared decider from actor and engine events,
   starts the system unlock prompt on a worker,
   draws the Settings wording,
  and hands what holds to `src/ui_system_notices.rs`,
   which words the system notifications.
- `src/measure.rs`:
   background measurement orchestration.
   `spawn_queue_measurement` runs the detached background sweep over a queue's non-current tracks:
   it first peeks cached decisions and header lengths page by page in display order,
   then lets workers,
   at most one reading per logical core,
   skip exact cached results,
   rebuilds the folder locks for the swept tracks after measuring through the actor's sliced renewal
   (`src/peakcache_service/actor_relock.rs`),
   and is taken over,
   not cancelled,
   by a newer queue load (see the section "Background measuring and what is heard").
   Every sweep thread first drops itself to the platform's
  lowest scheduling tier so its CPU-bound decoding never competes with the audio thread or the UI:
   Linux `SCHED_IDLE`,
   macOS background QoS (`pthread_set_qos_class_self_np`),
   and Windows `THREAD_PRIORITY_IDLE`,
   with a no-op on any other target.
   That one request is written once per platform in `src/measure/thread_idle_priority.rs`.
- `src/ui_menu_size.rs`:
   the file size in a track menu's File details row.
   The drive is asked on a thread of its own:
  the menu waits two frames for it,
   so an ordinary drive's size is there from the first picture,
  then opens without it and fills the row when the answer comes;
  an answer for a closed menu is dropped.
- `src/sweep_gate.rs`:
   the pause gate of the background sweep (D107).
   Every sweep worker asks the gate for admission before it claims the next track,
   so Pause stops new claims,
  a track already being decoded finishes,
  Resume wakes the parked workers,
   and closing the gate at shutdown releases them.
- `src/analysis_notification_logic.rs`,
  `src/analysis_notification.rs`:
   the true-peak analysis indicator (D107),
  which replaced the in-app banner.
   On KDE it is a Plasma job (`org.kde.kuiserver`) with a native Pause button;
   on other Linux desktops it is one freedesktop notification replaced in place,
  on macOS one notification and on Windows one toast with a progress bar;
  where none can be shown,
  analysis runs without an indicator
  until the notification permission changes.
   An indicator that can no longer be updated is taken away,
  as far as the system still answers.
   The logic file holds the pure rules (rate limit of two updates a second,
  skipping repeats,
  pause and dismissal),
   the state machine itself is in `src/analysis_notification_logic/machine.rs`,
   [the desktop notification crate](../../desktop-notification/core-rust/README.md) holds the D-Bus messages and calls (Linux only),
   and the handle runs them on its own thread so the window and the sweep workers never wait on the bus.
   Protocol facts and pitfalls:
  `doc/troubleshooting/plasma-job-view-progress-protocol.md`.
- `src/notification_permission.rs`:
  whether the person lets the player notify them,
  watched on a thread of its own for the Permissions page (D152).
  It reads at startup,
  when the window comes to the front and when the page opens,
  and after a change the analysis indicator is tried again.
  On macOS a press asks a person not asked yet,
  the only place the player asks (D151);
  every other press opens the system's notification settings.
- `src/unplayable_notification_logic.rs`,
  `src/unplayable_notification_history.rs`,
  `src/unplayable_notification.rs`:
   the "cannot be played" report as one freedesktop notification (D122),
  which replaced the in-window message.
   The logic file holds the wording and checks which versions have already been reported,
   the history file saves successful deliveries across launches,
   the handle posts the one notification through [the desktop notification crate](../../desktop-notification/core-rust/README.md) (normal urgency,
  the server's default expiry,
  no action buttons,
   a `desktop-entry` hint),
  and the handle runs it on its own thread and connection,
  separate from the analysis indicator's,
  so a failure of one never disables the other.
   Its tests run against a private `dbus-daemon` (the crate's `recording_server`),
  never the session bus.
- `src/folder_write_notification_logic.rs`,
  `src/folder_write_notification_history.rs`,
  `src/folder_write_notification.rs`:
   the folder write failure message as a system notification (D147),
  which replaced the two in-window placements.
   The logic file holds the title from the bold line,
  the paragraph as the body,
  the release-pinned help address,
  the urgency (normal for the three change situations,
  low otherwise),
  and the once-per-folder-and-situation rule;
   the history file stores keyed folder hashes and situation codes and no readable path;
   the worker posts through the crate,
  which asks for the `actions` capability,
  posts one `org.freedesktop.Notifications.Notify` call,
  and hears the Learn more action until the notification closes;
   and the handle runs it all on its own thread so the window,
  playing and measuring never wait.
   `FolderWriteNotifier::notify(folder, notice)` is the one posting function.
   Its tests run against the shared private `dbus-daemon` with a recording server,
  never the session bus.
   On macOS and Windows the same handle posts through the same crate.
- `src/peak_swap.rs`:
   current-track peak swap orchestration.
   Cache hits return the measured gain immediately;
   cache misses set the temporary unknown-level start gain,
   spawn a current-track worker,
   and expose a pending result that the controller polls before decoding.
- `src/controller.rs`:
   the playback state machine (state struct,
   the playing flag,
   and the background-measurement kickoff).
   It owns the queue,
   the active decoder,
   the output,
   and the shared peak cache.
- `src/controller/command_dispatch.rs`:
   the `impl Controller` block that answers every UI command in one exhaustive match,
   split out to keep `controller.rs` within the line budget.
- `src/controller_audio.rs`:
   the second `impl Controller` block (loading,
   gain resolution,
   audio pumping,
  position reporting),
   split out to keep each file within the line budget.
- `src/controller_restore.rs`,
  `src/controller_restore_finish.rs`,
  `src/restore_walk.rs`,
  `src/restore_folder_walk.rs` and `src/restore_page_plan.rs`:
   restore of the saved session before the whole folder is walked.
   `controller_restore.rs` starts the folder walk and the keystore and lock waiters together.
   `restore_page_plan.rs` lists the saved track's page first,
   `restore_folder_walk.rs` reports each folder's listing and time locks as its subtree finishes,
   and `controller_restore_finish.rs` swaps the saved track's page into the queue
   and fills the rest in walk order while the walk continues.
- `src/engine.rs`:
   the worker-thread front door.
   `Engine::spawn` starts the background thread;
   `run` builds a `Controller` and drives it from the command channel.
   The first loop pass drains the commands already queued
   before it starts rtkit priority and the audio output,
   so a launch reports its first queue without waiting for audio setup;
   an output that arrives afterwards,
   or again after a loss,
   takes the loaded track's samples from where they are.
- `src/pagination.rs`:
   pure queue pagination.
   `paginate` groups each track's relative display path:
  a track in a subfolder gets a page per top-level folder under the opened folder (one level only;
   the label is
  that folder,
   with deeper nesting shown in the row path),
   and a track directly in the opened folder sits on a letter page named by its first letter
  (the 26 English letters A-Z,
   case-insensitive,
   plus a `#` catch-all for digits,
   symbols,
   CJK,
   and non-English letters).
   Search names the folder of such a track the same way (`root_level_folder_label`).
   Pages sort folder-pages-first (case-insensitively by label,
   so lowercase-led folder
  names like `daniwellP` and `r-906` interleave with the capitalized names instead of trailing after `Zedd`),
  then A-Z,
   then `#`.
   `page_of_index` finds the page holding a given track.
   No GUI or audio,
   so it is unit-tested directly.
- `src/relpath.rs`:
   pure relative-path display.
   `relative_display_paths` strips the longest common directory
  prefix shared by all queued tracks (always leaving at least the filename),
   so the UI shows `Artist/Album/01.flac` rather than the full absolute path,
   or just `01.flac` when the whole queue is one folder.
   No I/O,
   so it is unit-tested directly.
- `src/music_folder_cache.rs`:
   where a library's cache folder is and which writer number a running copy holds;
   nothing calls it yet.
   `cache_folder_for(opened_folder, home_folder)` canonicalizes both folders,
   asks each allowed ancestor for `.monochromatic-music-player` by name without listing any folder,
   and returns the topmost one;
   it stops before the home folder and at a drive's device change,
   checks only the opened folder when that folder is home or lies above it,
   ignores files and broken links,
   and names the hidden folder inside the opened folder when none exists without creating it.
   `hold_writer_number(app_folder)` keeps the installation's random number in the app folder as
   `writer-number-<16 lowercase hex>.lock`;
   it tries the recorded exact-form files in order and reuses a free one with `File::try_lock`,
   or creates and locks a new random number when all are held;
   the lock covers one small file per number because two processes appending to one numbered file
   would mix their records,
   compact or delete the other's file,
   and no lock-free rule can keep one writer when a process is killed mid-append;
   the operating system releases the lock when the process ends however it ends,
   and `HeldWriterNumber` also unlocks on drop.
   `writer_lock_path` names one number's lock file.
   `own_write_state_path(app_folder, library_root, own_file_name)` gives the app-folder file
   `own-write-<library hash>-<file hash>.bin` that keeps one library's recorded last-write length
   and last record;
   `load_own_write_position` and `store_own_write_position` read and atomically replace it,
   and `own_file_verdict(recorded, file_length, last_record)` answers `StillMine` or `TakeNewNumber`
   from the length and last record,
   treating an absent record with an empty file as `StillMine`.
- `src/music_folder_library_service.rs`:
   the desktop worker over the shared music-folder cache in `truepeak_core::music_folder_library`;
   the controller opens it for each folder and drives its look,
   measurement,
   change and flush requests.
   `MusicFolderLibrary::open(OpenRequest)` owns a thread that finds the cache folder with `cache_folder_for`,
   holds a writer number with `hold_writer_number`,
   implements the shared `CacheFolder` and `AppFolder` traits on real paths,
   and answers with the launch list,
   levels,
   the device's own last listening state,
   the cache folder and whether an own file had a damaged start or a newer format.
   Afterwards `apply_look`,
   `record_measurement`,
   `take_over` and `carry_over_private_levels` feed changes,
   `flush_facts` writes held fact changes in one go when measuring pauses or ends,
   the worker itself writes them after a recorded batch when a write is due,
   and `write_listening_state` writes the last track and position only when playback pauses or stops,
   the track changes,
   the window loses the front,
   another library opens,
   or the app quits,
   after a short debounce for that track and never when the place equals the last one written.
   `src/controller_listening_state.rs` turns those events into the record,
   keeps one write per row of skips,
   compares the session position against the music folder's newer one for the same track,
   and restores the session's saved place from `position_written_at_nanos`,
   which the session file stores with its library and track;
   a position past the end starts the track at its beginning.
   A failed write returns the design's `FolderWriteFailureNotice` from `folder_write_failure` and keeps the records;
   `FlushResult.kept` is the call that gives them back for the private cache,
   and `carry_over_private_levels` is the call that takes private-cache levels to be written once
   the folder can be written again.
   Every disk operation runs on the worker thread,
   never on the caller's.
   The numbered files appear only with the first real write,
   and so does the hidden folder of an empty folder;
   any other opened folder gets the hidden folder with its `library-mark` at the open.
   What this computer last wrote into a library is recorded under the mark,
   so the writer number stays when the drive's path changes;
   rewriting uses the next number under a temporary name and deletes the older file only after the
   new one was read back;
   the worker tests cover two devices copying files back and forth,
   a killed process between note
   and write,
   an injected full disk,
   an unchanged library over two launches,
   and open counting
   that proves a launch opens only the own facts and listening files.
- `src/identity.rs`:
   the single source of truth for the platform identity strings (the Wayland app id,
   the macOS `CFBundleIdentifier`,
   and the config-dir reverse-DNS triple),
   so the three platforms' names cannot drift.
   The three reverse-DNS roots differ on purpose;
   a unit test asserts the macOS `Info.plist` still carries the centralized value.
- `src/launcher.rs`:
   Linux desktop-shell integration.
   `Launcher` emits the
  `com.canonical.Unity.LauncherEntry` `Update` signal on the session bus to drive the taskbar progress;
   what the bar shows is decided by the state machine in `src/launcher/taskbar_state.rs`,
   described in "Taskbar progress".
   Both are best-effort:
   no session bus or an unsupporting shell silently disables progress.
   KDE Plasma renders it natively;
   GNOME needs Dash-to-Dock.
  The Wayland app id (`monochromatic.music-player`,
   which winit also uses as the X11 `WM_CLASS`) is stamped with
  `slint::set_xdg_app_id` in `src/main_startup_backend.rs`.
   The taskbar signal is Linux-only
  and compiles to a no-op on macOS and Windows,
   where the D-Bus signal has no analogue.
  Windows still gets a taskbar progress bar,
   driven natively through the `ITaskbarList3` COM interface in
  `src/ui_progress.rs` (the Windows counterpart to the Linux LauncherEntry signal);
   macOS has no dock progress API,
   so there the taskbar progress is genuinely a no-op.
- `src/main.rs` and `src/main_running_the_window.rs`:
   `main.rs` is the entry point and the list of window modules,
   and `main_running_the_window.rs` builds the Slint window,
   spawns the engine,
   and wires callbacks to commands and updates to properties.
   It installs Slint's winit backend,
   starts Slint's font collection on its font thread before building the backend
   (`src/main_startup_backend.rs`),
   stamps the Wayland app id through Slint's API and fits the first window to the screen before creating it,
   creates the `Launcher`,
   and hands every engine message to `src/ui_progress.rs`,
   which feeds the taskbar state machine and the seek bar.
   The callbacks are wired in `src/ui_wire.rs` and the other `src/ui_*.rs` files.
   The pages (the folders of the picker and the rows of the selected one) come from a page index
  (`src/page_index.rs`) that `ScreenState` builds once per queue;
   the queue builds the same index to scope In order and Shuffle the folder to a page.
- `ui/app.slint` and `ui/app_window.slint`:
   `app.slint` is the entry point that `build.rs` compiles;
   `slint-project.json` names it,
   the Slint edition 1.20 and the bundled Roboto Flex file,
   which the program,
   the preview windows (rendered from this package's folder with the package's own `preview` example:
   `cargo run --example preview -- --project-root . --component <name> <file>`)
   and the window tests' fixtures all take from that one file;
   a Slint warning fails the build (`.cargo/config.toml` sets `SLINT_COMPILER_DENY_WARNINGS`).
   The window markup is in `app_window.slint` (see the `ui/*.slint` files it imports).
   The folder picker lists the folders and the letter pages of loose files,
   with a rail that jumps by letter or writing system (D28).
   The rail's sections,
   cells,
   accented-letter folding and letter-follow rule live in the shared
   [`folder-rail`](../folder-rail/README.md) crate.
   Wide windows show the picker and the transport deck in the left pane and the selected folder's
  rows in the right pane,
   each its own scroll container;
   narrow windows show one pane at a time.
   The switch is an explicit width breakpoint.
   The wide form is one flexbox that fills the left pane from top to bottom and then the right one,
   split at an upright fold or at half the window (D210).
   Its parts stand in the file in the order Tab follows,
   and `layout-order` puts the player panel at the foot of the left pane.
   Going from one form to the other keeps the keyboard in the song list and on its row.
   Texts,
   icons and buttons are placed by flexboxes and layouts (D214),
   so a larger text makes its row taller by itself.
   The player panel ([`ui/deck.slint`](ui/deck.slint)) is a stack of parts with a file each:
   the [heading](ui/deck_heading.slint) with the [line of what is wrong](ui/state_line.slint),
   the [seek row](ui/seek_row.slint),
   the [play buttons](ui/transport_button.slint) and the [mode buttons](ui/mode_segment.slint),
   which move to a line of their own when the panel is too narrow for both.
   A [song row](ui/song_row.slint) and a [heading row](ui/heading_row.slint) of the song list
   get everything they show from outside and know nothing of the list,
   so another list can draw them too.
   Each scroll region except the folder picker is driven by a prominent custom scrollbar in a right-hand gutter,
   since the default std-widgets scrollbar is a near-invisible hairline.
   The folder picker has no scrollbar on either input (D125):
   the selected folder,
  the highlighted letter of the rail and the order of the list already say where the user is,
   and the wheel,
  a touch drag and the keys still scroll it.
   Scrolling is animated by the Flickable itself:
   touchpad and touchscreen gestures fling with momentum,
   and mouse-wheel notches ease in over a short duration rather than snapping.
   The wheel animation needs Slint 1.17 or newer (it is absent from the 1.16 releases);
   see `../../../doc/troubleshooting/slint-flickable-smooth-scroll.md`.
   The player takes Slint from this project's fork,
   on its `music-player` branch (D218),
   and its AccessKit crates from the project's `accesskit` fork (D218).
   The track list shows one folder's rows:
   a track row has a cleaned title and a supporting line,
   and a subfolder header labels the tracks under it (D86),
   so deeper nesting stays visible.
   A title,
   the line under it and a subfolder heading take a second line when they do not fit the pane,
   and one that needs more ends in an ellipsis on its second line (D207).
   A name that fits stays on one line,
   and its row keeps the height it had.
   A row measures its height from the lines it draws and keeps 12 px above and below its text,
   as Android's track rows do,
   so wrapped names grow the row instead of overlapping.
   The full name is the tooltip while the name is cut and always the row's accessible label for a screen reader,
   and the row's expand action opens its track menu for a screen reader.
   The highlighted row is the currently selected track,
  playing or paused,
   and the transport deck names it (folder and title).
   A single click on a row other than the highlighted one selects it and loads it paused (D124),
   stopping whatever was playing,
  or also starts it when the Auto-play on select setting is on (D129);
   a click on the already-highlighted row toggles play and pause in both modes.
   Clicking a row after scrolling keeps the list in place and gives that row keyboard focus.
   Switching away from the player and back preserves the scroll position.
   A Search result for a track follows the same rule (D127):
  a result that is not the current track selects it (and starts it with the setting on),
  and the result of the current track toggles.
   The Play item of the track menu starts a row at once with the setting on or off.
   `src/row_activation.rs` holds the one pure rule,
  `row_activation_for`,
  used by `ui_wire::play_row` (click,
  Enter and Search result) and by `play_row_now` (the menu Play,
  which always plays).
   A row whose file cannot be opened stays selected and paused,
  is reported once,
  and the next click on it tries to load it again (D128);
  Next,
  Previous and the end of a track still walk past unreadable files.
   No double-click handling exists or is needed.
   The window title shows the playing track's title (the one the deck shows,
  without folder,
  extension or the prefix its folder's files share,
  D86) while audio plays,
   and reverts to "Music Player" when paused.
  While a list of opened songs is shown,
  the window's folder title,
  the deck's folder line and the media controls name it "Opened songs".
  The custom controls take their colours from the `Theme` roles in `ui/theme.slint` rather than hardcoded values,
   so they follow the OS accent colour
  and the light/dark theme (see "Theme colours").
  Seek-bar movement is debounced through the Rust helper in `src/progress.rs` (a tick at most every 250 ms,
   while a seek,
   a new track and play or pause state still update immediately),
   which keeps sub-second or zero-duration tracks from flickering the on-screen progress bar.
   The taskbar progress does not use that helper;
   see "Taskbar progress".

## Windows

Windows has two builds of the same program,
selected by the Rust target.
Both use WASAPI through cpal,
the same winit window,
and the shared Rust Opus decoder.
The linker is never lld:
`.cargo/config.toml` sets no linker for the MSVC targets,
and pins GNU ld for the GNU target.
Why,
and what was measured:
`doc/decision/music-player-windows-linkers.md`.

### The sound output thread's priority

On Windows the thread cpal creates for WASAPI asks Windows' Multimedia Class Scheduler Service
(MMCSS) for the "Pro Audio" task once,
from inside its first callback (`src/sound_output_thread_priority.rs`).
The request is our own call through the `windows` crate the app already uses (`Win32_System_Threading`),
not cpal's `realtime` feature (**Written by Claude**):

- `realtime` adds the `audio_thread_priority` crate,
  whose MPL-2.0 license is accepted by `about.toml`,
  and on Windows it asks MMCSS for the "Audio" task through `avrt.dll`.
  On refusal cpal falls back to `SetThreadPriority(THREAD_PRIORITY_TIME_CRITICAL)`,
  not to the normal priority the player has today,
  and cpal receives the task handle and drops it without calling `AvRevertMmThreadCharacteristics` when the thread ends.
  cpal has no realtime gate for macOS,
  because CoreAudio supplies its own real-time render thread,
  and the feature would also enable `alsa-sys` for cpal's Linux/BSD builds.
  Enabling it only on the Windows target would avoid new crates on Linux and macOS,
  but would still keep the refusal fallback,
  the lost revert and the "Audio" task.
- Our call costs three lines in `output_cpal.rs` and one small module,
  uses no new crate on any target,
  asks for the "Pro Audio" task (High scheduling category,
  23-26),
  and reverts the task on the same callback thread when cpal drops the callback closure at the end of the stream.
  A refusal logs one line and leaves the thread at the ordinary priority it has today;
  playback never fails because of the request.

The measuring threads and the decoder keep the priority they already have.
Linux's PipeWire output is unchanged,
and macOS keeps CoreAudio's real-time render thread.
Every newly opened stream builds a fresh callback closure on a new thread,
so a pulled-out output and a changed default output ask for the priority again when their new output opens.

### Installing with the setup file

[The package README](../README.md#windows) gives the install steps and what the setup adds and removes.
The setup file is built from `windows/music-player.iss` with Inno Setup;
its name,
version,
audio file types and the mutex the running player holds are checked against the program by tests.
The build uses the Inno Setup 6 that GitHub's Windows images carry (6.7.1 on `windows-2025` and `windows-11-arm`
on 2026-12-25) and pins no Inno Setup version.
Inno Setup's latest releases on 2026-12-25 were 6.7.4 and 7.1.1;
its license permits use including commercial projects and requests a commercial license from commercial users.
Its x64 compiler runs on arm64 Windows 11 through emulation and its scripts can build arm64 installers,
but one setup file carries one architecture's program:
the x64,
x64 GNU and arm64 jobs each build their own setup from the same script.

Its registry entries are under `HKCU\Software\Classes\Monochromatic.MusicPlayer.Song`,
`HKCU\Software\Classes\.<audio type>\OpenWithProgids`,
`HKCU\Software\Monochromatic\MusicPlayer` and `HKCU\Software\RegisteredApplications`.
Windows' own records of the person's chosen default are not removed by the uninstaller.
The plain program in the release stays available and writes none of this.

Removing Music Player under Windows' **Installed apps** removes the program,
the shortcut and those registry entries.
The person's settings and cache stay:
`%APPDATA%\monochromatic\musicplayer\config` and `%LOCALAPPDATA%\monochromatic\musicplayer\cache`.
The uninstaller says so when it finishes,
and its confirmation names what stays.

While the player runs,
the setup and the uninstaller ask to close it first instead of leaving files behind;
the running player holds the named mutex `Monochromatic.MusicPlayer.Running` and the script checks it with `AppMutex`.
A newer setup installed over an older one keeps the settings and the person's chosen defaults.
An older setup installed over a newer one replaces the program with the older version and also keeps the settings
and chosen defaults.
The setup is not signed with a developer identity,
so SmartScreen warns about it as it does about the plain program;
the signing decision is in [`doc/decision/desktop-app-code-signing.md`](../../../doc/decision/desktop-app-code-signing.md).

### MSVC build (`x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc`)

This is the default build.
Visual Studio's own `link.exe` links it;
rustc finds the Visual Studio installation through vswhere.

- Install Visual Studio 2022 or newer,
  or the Build Tools,
  with the "Desktop development with C++" workload
  (the MSVC compiler,
  `link.exe` and a Windows SDK).
  On Windows on Arm also install "MSVC ARM64 build tools" and build natively on that machine.
- Install `rustup` with the MSVC host
  and the nightly pinned in the repository `chromapm.lock.json`.
- No LLVM and no PATH change are needed;
  [the linker decision](../../../doc/decision/music-player-windows-linkers.md)
  records the earlier `lld-link.exe` pin and what was measured.
- Run `pants --no-pantsd export-codegen //package/music-player/desktop-app:build` (release) or `:test` (needs `cargo-nextest`).
  The output is `target\release\music-player.exe`.

### GNU build (`x86_64-pc-windows-gnu`)

This build needs no Microsoft toolchain.
The `gcc` driver runs GNU ld from MinGW-w64,
and the program imports only system DLLs;
it needs no MinGW runtime DLL next to it.

- Install MSYS2,
  open its UCRT64 shell,
  and run `pacman -S mingw-w64-ucrt-x86_64-gcc`.
  That package brings GNU ld,
  `windres` and `dlltool`.
  Put `C:\msys64\ucrt64\bin` first on the Windows PATH,
  before Git for Windows and Strawberry Perl,
  which also ship a `gcc`.
- Install `rustup` with the GNU host,
  so that build scripts are not linked by Visual Studio either:
  `rustup toolchain install nightly-YYYY-MM-DD-x86_64-pc-windows-gnu` with the date from `chromapm.lock.json`,
  and make it the default or set `RUSTUP_TOOLCHAIN` to it.
- Run `pants --no-pantsd export-codegen //package/music-player/desktop-app:build.windows-gnu` or `:test:windows-gnu`.
  The output is `target\x86_64-pc-windows-gnu\release\music-player.exe`.

UCRT64 is the MSYS2 environment its documentation recommends,
and the build links the Universal C Runtime that Windows 10 and later include.
The MINGW64 environment (the msvcrt runtime that the Rust platform-support page names as the target default)
also builds and passes the tests,
but MSYS2 deprecated it on 2026-03-15.
Both were run on GitHub Windows runners;
see the decision record.

### Building the GNU target on Linux

`pants --no-pantsd export-codegen //package/music-player/desktop-app:image.windows-gnu` builds a CachyOS image with mingw-w64 and Wine
(`Containerfile.windows-gnu`,
unpinned like every container base image of the repository).
`:build:windows-gnu` then cross-compiles the program,
and `:test:windows-gnu` cross-compiles the tests and runs them under Wine.
Both run in a container capped at 6 GiB of memory and 4 CPUs.
This proves the GNU toolchain and most of the code;
it is not a Windows run.
The cross build has no icon (the icon is embedded by a build script that runs only on a Windows host).
The image sets `LANG=C.UTF-8`,
because Wine converts Windows' 16-bit file names to Unix bytes through the locale,
and without a UTF-8 locale a folder or track name with Japanese or Cyrillic characters fails with file not found.
Six tests return early only under Wine,
asked by whether ntdll exports `wine_get_version`:
five because Wine keeps a deleted file's name visible while a handle to it is open (the named-path removal,
the self-pointing junction,
the late answer about a removed playing track,
and the million-track add and delete),
and the hidden window of the Windows motion setting because Wine creates no window without an X11 display.
The image installs `noto-fonts` and `noto-fonts-cjk` and runs `fc-cache --force`,
because Slint's software renderer finds no fallback font without them under Wine.
`doc/troubleshooting/music-player-windows-build-and-test.md` records the Wine answers and the probes behind them.
`nextest.windows-gnu.toml` ends a hung test after five minutes.
To start the program under Wine,
use a virtual desktop (`wine explorer /desktop=mp,1280x800 music-player.exe`):
on a bare Xvfb screen Slint's frame throttle divides by a refresh rate of 0 and the program exits.

### Tests of shortcuts

Window tests press,
and expect to read,
the chords of `src/keymap_bindings_table.rs` for the map in use
(`press`,
`shown` and `modifier_keys` in `src/ui_test_shortcuts.rs`).
The key window tests run once for each map through `on_each_keyboard`,
so Linux presses the Mac's keys and a Mac presses the others.
The notices script test needs `node` on `PATH`.

### Tests with refused folders and links

`src/folder_rights_and_links_for_tests.rs` takes rights away and makes links by the means of each system:
permission bits and symbolic links on Unix,
`icacls` entries that deny and `mklink /J` junctions on Windows.
A junction needs no administrator right and leads to a folder only,
so a test that pulls a drive while a track plays makes the library a junction there and removes it,
because Windows renames no folder a file is open in.

A test that needs a refusal ends at once and says so where the account is not refused:
root on Unix,
and on Windows a process whose backup right is enabled,
as in an administrator's `ssh` session.
To run them on Windows,
use a task with limited rights.

Left out on Windows,
because Windows has no such thing:

- a folder that lists but cannot be searched;
- a file whose opening never returns (`mkfifo`);
- file names that are not Unicode,
  executable bits and symbolic links to files,
  in tests that were Unix only before.

A test that names a file to compare with a walk joins it part by part (`join("A").join("2.wav")`),
because a track's version is made of its path's text.
`cache_folder_for` answers with resolved paths,
which on Windows begin with `\\?\`;
the tests resolve what they expect.

### Continuous integration

On the release's Mac,
a Namespace machine (`nscloud-macos-sequoia-arm64-6x14`,
macOS 15 Sequoia;
[D186](../design/decisions.md)),
the `music-player-desktop` action runs the whole test suite before the release build,
and a failure blocks the release.
While the repository variable `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`,
the release's Mac leg takes GitHub's arm64 `macos-15` instead,
free for this public repository and waited for because a person watches the release.

The `music-player-windows-tests` action in `.github/workflows/music-player-release.yml` builds,
tests and starts the program
on `windows-2025` (x64) and `windows-11-arm` for the MSVC targets and on `windows-2025` for the GNU target.
It runs on a release or a manual run of that workflow,
and a failure blocks the release.
It prints the linker rustc ran,
so a `lld` link would fail the job,
and the PE import table of the program.
It reads the console screen buffer and log files back to check that no ANSI escape sequence lands as text,
and reads the startup failure message box back through Win32 calls
(`doc/decision/music-player-windows-gui-subsystem.md`).
Each job caches the cargo registry,
the git database and the target directory.

`.github/workflows/music-player-tests-on-windows-and-mac.yml` runs only these Windows x64 (MSVC) tests and the macOS
suite for a branch on Namespace machines,
or on GitHub's `windows-2025` and arm64 `macos-15` while `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`,
with no release build or package.
It has a job for each system,
callable by another workflow (`workflow_call`) or started by hand:

```bash
gh workflow run music-player-tests-on-windows-and-mac.yml --ref <branch>
```

Both jobs call the same `music-player-desktop` action with `tests_only`,
so the Windows tests still go through `music-player-windows-tests` and the macOS tests keep their one set of steps.
A new run for the same branch cancels the older one.
By hand while `PUSH_CHECKS_ON_GITHUB_MACHINES` is false,
the Windows job uses `nscloud-windows-2022-amd64-8x16`:
it took 7.87 job minutes where the machine with 16 processors took 7.23 for twice the units,
in one measurement each
(**Written by Claude**,
workflow comment and `doc/planning/music-player-tests-on-windows-and-mac-for-a-branch.md`),
and the macOS job uses the release's Namespace Mac.
While the variable is `true`,
both take GitHub's `windows-2025` and arm64 `macos-15`.
Each cache key names the machine kind,
as the release's Mac cache does,
so an entry built on one kind of machine never reaches another.
A second run with the cache hit saved about 29 s of the Windows tests step and 32 s of the macOS tests step.
Branch runs restore and save none;
main saves,
as `doc/decision/ci-caching.md` requires.
The workflow reads `contents` only and uses no secret.

No push starts these tests.
Each night they run on `main` when something they read changed since their last green night,
as the check `music-player-desktop-tests` of `.github/workflows/push-checks.yml`.
At night the Windows job takes GitHub's `windows-2025` and the Mac job stays on Namespace.
While `PUSH_CHECKS_ON_GITHUB_MACHINES` is `true`,
the night's Mac job does not start,
because a job waiting for GitHub's Mac is not ended by `timeout-minutes`,
and the check records no pass for it,
so the first night after the variable is cleared runs both systems.
Started by hand while the variable is `true`,
the Mac takes GitHub's arm64 `macos-15` and waits for it.
What the check reads is listed in
[the planning record](../../../doc/planning/music-player-tests-on-windows-and-mac-for-a-branch.md).

## Taskbar progress

The taskbar bar (KDE `LauncherEntry` on Linux,
`ITaskbarList3` on Windows,
nothing on macOS) means one thing:
where the current track is,
as a whole percent.
`src/launcher/taskbar_state.rs` (`TaskbarProgress`) is a state machine that `src/ui_progress.rs` feeds with every engine
message,
never with the window's own position and duration,
so a new track resets the position and sets its length in one step.
It answers with the next value to send,
or with nothing when the bar already shows the right thing.
The measuring of the songs is never shown there:
on Plasma its job names no desktop entry,
because Plasma would send its progress to the same button
([why](../../../doc/troubleshooting/plasma-shows-a-jobs-progress-on-the-apps-taskbar-button.md)).

- The bar is shown from the moment a track's bar has been used (playback started or the position moved),
  and it stays shown while paused,
  so pausing,
  or choosing another row,
  does not hide and show it.
- The bar is hidden when no track is loaded,
  when the track has no usable length (a zero or missing duration),
  when a track is loaded but has not been played or moved since the app started,
  and when playback has stopped within half a second of the end of the track.
- The value is a whole percent sent as exactly `percent / 100`,
  because Plasma shows `qRound(progress * 100)`.
- While playing,
  a change of the percent is sent at most once every 250 ms,
  so a short track or a dragged seek bar cannot flood the bus,
  and a held change goes out with the next playback tick.
  Pausing,
  resuming,
  the first seek after ordinary playback,
  a new track,
  going idle and every change while paused are sent at once.
- Within a track the percent never moves backward except through a seek.
  A changed position while paused is shown immediately,
  including a short restore after launch.
  There is no playback tick to correct a delayed display.

## Media keys and the system's media controls

On Linux and Windows the player shows what its deck shows in the system's media controls
and answers the media keys and buttons as its own buttons do (D160),
through [`package/media-controls/core-rust`](../../media-controls/core-rust/README.md)
and `src/media_controls_feed.rs`.
The folder line of the controls is the folder around the song;
for a song directly in the opened folder it is the opened folder's name,
where the deck shows the letter of the page;
for a song of a list of opened songs it is "Opened songs".
On Windows the controls start at the first publication that finds the window's handle
(`src/media_controls_start.rs`),
and Windows calls the player "Unknown app":
a name and icon take a Start menu shortcut,
which the player does not write (D160;
[tried in a guest](../../../doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25.md)).
On macOS the same code publishes to Now Playing and answers its commands,
tried from inside the player's process (step 6)
and by key events for play or pause and for next
([the record](../../../doc/audit/music-player-notifications-and-media-keys-on-a-mac-signed-ad-hoc-2026-12-28.md));
no panel was looked at.

### A trial never takes the person's media keys

A test or tool that starts the real player gives it a session bus of its own or none,
or the next press of a media key reaches the trial's player.
Each starter:

- `desktop-e2e`,
  `readme-gallery` and the imitated storage bench:
  the nested compositor gets `--color-scheme`,
  which starts a private bus and hands the player that one.
  Without a bus option
  (`--color-scheme`,
  `--accent-color`,
  `--launcher-log`,
  `--notifications`,
  `--a11y`) the compositor passes the person's bus on,
  so a session started by hand names one of them.
- The `mcp` task:
  runs the player under `dbus-run-session`.
- A program or Flatpak started by hand for a trial,
  from the worktree root:

  ```sh
  # any shell; the player sees only the bus that dbus-run-session makes
  dbus-run-session -- flatpak run dev.monochromatic.musicplayer
  dbus-run-session -- package/music-player/desktop-app/target/release/music-player
  ```

- The window tests install a list in place of the controls;
  the Alpine test runs in a container without the host's bus.
- The `run`,
  `run-quick` and `run-debug` tasks start the person's own player and use the person's bus.

macOS has no private bus:
a player that plays there takes Now Playing from whoever uses the computer,
so try one only while nothing else plays.

### Call the Mac's commands without pressing a key

[`test-of-media-controls-on-mac/press_the_commands_inside_the_player.m`](test-of-media-controls-on-mac/press_the_commands_inside_the_player.m)
is loaded into the player's own process.
It calls the handlers registered with `MPRemoteCommandCenter`,
prints what `MPNowPlayingInfoCenter` holds after each,
and keeps the window invisible and the app inactive.
`MP_PRESS` picks the script:
`commands`,
`identity`,
`restored` (start with no path,
after another run),
`killed`,
or a position that is none (`negative`,
`nan`,
`huge`,
`infinite`).

```sh
# on a Mac, from this package's folder, after cargo build; music.flac is a silent file
clang -fobjc-arc -dynamiclib -framework AppKit -framework MediaPlayer -o target/press.dylib test-of-media-controls-on-mac/press_the_commands_inside_the_player.m
mkdir target/home-of-the-trial
env HOME="$PWD/target/home-of-the-trial" CFFIXED_USER_HOME="$PWD/target/home-of-the-trial" MP_PRESS=commands DYLD_INSERT_LIBRARIES="$PWD/target/press.dylib" target/debug/music-player "$PWD/music.flac"
```

A binary signed with the hardened runtime (as `sign:macos` signs) ignores `DYLD_INSERT_LIBRARIES`,
so it runs as usual,
with its window on the screen.
Check that the first line,
`the main queue runs`,
appears,
and end the player when it does not.

## Isolated visual verification

Never change the host desktop environment's global theme to test this app.
Run theme-dependent and other isolated GUI checks inside the repo-owned compositor at
`package/nested-wayland-session/cli`.
If that compositor cannot provide a required test feature,
add the feature to `nested-wayland-session` rather than mutating host-wide desktop settings.
Restore any app-local fixture state after capture.

## Theme colours

The operating system's accent colour is the theme root (A3,
D108),
and it is the only thing taken from the platform.
Slint reports it through `SlintInternal.accent-color`:
the XDG portal `org.freedesktop.appearance` `accent-color` on Linux (live,
through the portal's `SettingChanged` signal),
DWM colorization on Windows and `NSColor` accent on macOS.
A transparent accent (alpha 0) means none is available,
and the root is then the Fold capture baseline `#4E5E8B`.
`SlintInternal` needs Slint's experimental-features list (`SLINT_ENABLE_EXPERIMENTAL_FEATURES`)
to name `internal-types`,
which the package `BUILD` and the repo `.cargo/config.toml` already do.

Every other colour is derived from the root in OKLCH by the shared [`theme-roles`](../theme-roles/README.md) crate
(the crate's `src/lib.rs` holds the roles,
its `src/oklch.rs` the color math):
each role has a lightness target,
a chroma share and a hue offset,
converted to sRGB with chroma reduction at constant lightness and hue (a binary search,
never per-channel clipping,
which would shift the hue).
Text roles are then moved in lightness until WCAG AA holds on every surface they are drawn on and under the hover layer,
so contrast holds for any accent.
The canvas stays pure black in dark and pure white in light (D41,
D34),
and the error roles are constants that follow no accent.
Every gray (deck,
rows,
surfaces,
outlines,
text variants) carries the root hue at its own tint
unless the root is completely neutral,
meaning its three 8-bit channels are equal (D118);
an accent role is never less chromatic than the strongest gray of its scheme,
except under a completely neutral root,
where every accent is gray.
Hover and pressed fills of the selected segment and the search match fill (D59) are OKLCH roles too;
state layers over a surface stay alpha-only.

The Rust side (`src/ui_theme.rs`) writes both schemes into `Theme.dark-roles` and `Theme.light-roles` at startup and
again whenever the accent changes;
the light or dark choice stays inside Slint.
The literals in `ui/theme.slint` are the baseline roles,
so a Slint viewer without Rust still renders the baseline;
a test fails when they differ from the derivation and says what to paste.
No `.slint` file may call `mix`,
`brighter`,
`darker` or `transparentize` (a test scans for them).

## Settings page

Settings (`ui/settings.slint`,
D87,
D99,
D109,
D110,
D129,
D132) lists the two templates,
Track rows and Playing track,
under a Templates heading,
the Auto-play on select switch row under a Playback heading,
Invert theme and Text size under Appearance,
Memory for track levels under Memory,
and Permissions and Licenses under About (D132,
D152).
Invert theme starts off and flips the light or dark scheme whenever the system changes.
It takes effect immediately and the session stores it as `invert_theme`.
Licenses shows the Slint attribution and notices on the right in a wide window.
In a narrow window the notices fill the window and Back returns to the list.
The notice text is cut by the shared [`license-notice-blocks`](../license-notice-blocks/README.md) crate into bounded blocks,
and only the blocks in view are built:
section and subsection titles are `HeadingText` in title-medium on-surface and label-large primary,
wrapped prose is one body-medium paragraph,
and preformatted lines keep body-small on-surface-variant and their breaks.
The whole page is drawn on the one canvas colour (pure white in light,
pure black in dark):
no page tint,
card fill,
header band,
border or divider line,
so the header,
the heading and the rows are separated by spacing alone.
Only state carries a fill:
the hover and pressed layers,
the 40 px icon circle and the selected row's pill.
The circle and symbol use fixed colors by category,
shared with Android.
Every kind of row is a part with a file of its own,
placed by layouts (D214):
[one that opens a page](ui/settings_list_row.slint),
[one with a switch](ui/settings_switch_row.slint)
and [the volume](ui/settings_volume_row.slint) with [its slider](ui/settings_volume_slider.slint).
With a lying fold every row,
heading and notice whose words would lie on the hinge moves below it by itself (E3).
In the wide form the list and the open page stand side by side in one layout.
`src/settings_layout.rs` holds the 100 percent layout numbers as pure functions,
and the window tests compare the real layout with them.
Rows,
the header and the pages use layouts and line heights that grow with the system text size (D205),
so a larger scale makes room instead of cutting or overlapping a line.

The template parser,
evaluator,
typing help,
plain mistake sentences,
parsed-template cache and measure text live in the shared [`row-templates`](../row-templates/README.md) crate;
the desktop app keeps its editor state,
preview and window glue,
and Android calls the same crate through JNI.

The Preview rows and the Fields list are real tracks of the open library (D90,
D95):
the first two tracks that sit in a folder,
so every field has a value even when the library root holds loose files,
and the first two tracks when fewer than two sit in a folder (D138).
A field the example track has no value for reads "None for this track" (D137);
"No value yet" read as a value still loading.
A preview row's title and applied line follow the song list's two-line rule and grow their row when they wrap.

The window decides the form with the same 600 px switch as the player.
Below 600 px Settings is one full-width page with no maximum column width and no centering:
a 16 px side margin,
rows at least 72 px tall (growing with their text) with a 40 px circular icon at x = 32 px from the window edge and the title at x = 84 px,
2 px between rows and 16 px above the group heading,
and the header with Back.
A tap on a row opens that template's editor page,
and Back on the editor page returns to the list.
From 600 px Settings is two panes.
The list pane takes the default split ratio 0.3636 of the window width,
rounded to a pixel,
and the editor pane takes the rest;
the page title and the page's own rows share one text start (24 px,
or the template editor's 16 px inset) when no upright fold crosses the window.
When an upright fold crosses the window,
the split goes to the fold's centre,
and each pane's text and buttons keep the clearance Android keeps from the fold (E2,
D210),
as does the template field's outline.
The Settings list's scrollbar stands at the pane's end edge,
or half a hiding hinge's width left of it so no part of the bar lies under the hinge,
and the list rows keep clear of the bar as well as the fold clearance.
No desktop system tells the player where the fold is yet;
Windows,
macOS and Wayland each have one adapter file that will ask when one does,
and today each answers that no fold is known (D210).
The left pane is the list above,
and the right pane shows the selected row's editor in place,
so selecting never navigates and nothing moves:
the selected row is a filled pill in the secondary container role with a bold title (two channels),
and the new content fades in over 150 ms.
It is a small animation,
so it stays when the system asks for less motion (see "Less motion").
While Settings is open the player layouts are hidden,
so nothing of the player shows through the fade.
The first row is selected when Settings opens.
Up,
Down,
Home and End move through the rows (selection follows in the wide form,
and the single form shows the focused row with the focus ring),
and Enter or Space activates the focused row.
Back (the header arrow) and Escape close Settings in both forms.
Escape closes Settings only while Settings is the visible page and no template line is being edited.
Closing Settings,
or selecting another row,
applies and saves the valid drafts.
Widening the window on an editor page continues that editor in the right pane.
Narrowing the window while the template field holds the keyboard continues that editor on its own page.
In both directions the field keeps the keyboard,
its text,
its caret and its selection.
The Text size row opens the Text size page instead of unfolding in place (D146):
in the wide form the page fills the right pane while the list stays mounted and the row is marked selected,
and in the narrow form the page fills the window with a Back control that returns to the list with the row focused.
Escape leaves the page the same way as Back in a narrow window and closes Settings in a wide one,
except while a number is being typed,
when Escape restores the old number first.
Changing the window width while the page is open switches between the two forms without closing the page,
and a number being typed keeps the keyboard,
its text,
its caret and its selection across the switch.
Selecting another Settings row from the wide list leaves the Text size page for that row's editor.
The summary line under the row says `Default sizes` while all four are at their defaults and `Custom sizes` otherwise,
and follows every change at once.

The Playback group has two rows with the usual 2 px gap and the group rounding over both:
Auto-play on select on top,
72 px high,
and Volume below it (D194),
114 px high for its slider.
[D129](../design/decisions.md#d129-auto-play-on-select-a-setting-that-brings-back-play-on-select-default-off-2026-10-14)
records the switch row's icon circle,
supporting line and switch measures.
Click,
Space and Enter toggle it in place and save `auto_play_on_select` at once;
it opens no editor,
is never a selected row,
and in the wide form the detail pane keeps the selected template's editor.
The keyboard position reaches the row after the template rows,
with the focus ring of the group corners.
Under 300 px of row width,
which is the list pane of a window between 600 and about 910 px,
the switch sits under the supporting line and the text wraps;
one flexbox in `ui/settings_switch_row.slint` holds the text and the switch for both places.

The Volume row has the same 40 px playback icon circle with a speaker,
the title `Volume`,
the whole percentage as the second line (`100%`),
and below it the slider over the width of the text column.
At 0% the text says `0%, silent` and the icon is the speaker crossed out.
The slider takes whole percentages.
At 100% every sample stays bit for bit as the engine made it;
between the ends every sample is multiplied by the third power of the percentage as a fraction,
so the low end can be set finely.
A change is heard while it moves with a ramp of a hundredth of a second.
A drag is written to `app_volume_percent` in the session file when it ends,
not at every step,
and an unreadable kept value counts as 100%.
The first 12 px of the slider,
a quarter of a touch target,
are 0%,
and from there to the right end the percentages are even,
so 0% is easy to hit and every percentage can be reached.
The slider is 48 px high.
A screen reader hears a slider named `Volume` with its percentage.
With the row's ring,
Left and Right move by 5,
Page Up and Page Down by 10,
Home is 0 and End is 100,
while Up and Down continue through the rows as before.
The mouse wheel over the slider scrolls the page and changes nothing.
The output applies the volume to the block it is about to play,
after the ring that holds a second of finished sound,
so a change is heard with the next block (`package/sound-engine/core-rust/src/app_volume_stage.rs`).
A song's level,
the crossing to the next song and a measurement are the same at every percentage;
at 0% only zeros leave while the place goes on,
and the first sample after a start already has the kept volume.
The app's volume stays on this device and never goes into the music folder,
so the phone does not make the computer quiet.

The row icons are Material Symbols Outlined `queue_music` and `play_circle`,
listed with their source in [the package's third-party icons list](../README.md#third-party-icons).
They are embedded as Slint `Path` commands in `ui/settings.slint`,
with no icon font and no network access at run time.
The SVG files use a `viewBox` of `0 -960 960 960`;
the embedded data is the same outline moved onto a 24 by 24 grid
(x / 40 and (y + 960) / 40) in explicit absolute `M`,
`L`,
`Q` and `Z` commands,
with a matching `viewbox` of 24.
Each contour drops the line back to its start before `Z` for the Slint femtovg defect in
[the femtovg note](../../../doc/troubleshooting/slint-femtovg-path-closing-line-before-z.md),
and a test pins the form of the data.
Their license text is `LICENSES/Apache-2.0.txt` in this package,
and the same file sits at the repository root.

## Text size

Open **Text size** under Appearance with a click,
Enter or Space (D146).
The row no longer unfolds in place:
in a wide window the Text size page fills the right pane beside the mounted Settings list and the row is marked selected,
while in a narrow window the page fills the window with a Back control.
Back and Escape leave the page as they do the Licenses page,
except that Escape while a number is being typed restores that number first.
Resizing the window while the page is open switches between the two forms with the same page state.
The list row's supporting line says `Default sizes` while all four are at their defaults and `Custom sizes` otherwise,
and updates with every change in the page,
and its spoken description still names each text and its size.

The page has one row for each of the four texts:

- the pane titles,
  the title of the left pane and of the right pane (default 20 sp);
- the group heading letter,
  which heads a group of folder names in the picker (default 20 sp);
- the folder names,
  in the picker (default 14 sp);
- the track titles,
  in the track list (default 14 sp).

Each row is the shared `NumberStepper` component in `ui/number_stepper.slint`,
which knows nothing about text sizes and takes its label,
unit,
spoken unit,
value,
limits,
fixed cell width,
step and button descriptions from its caller,
so the memory setting (D144) can reuse it.
Its buttons and number cell keep a 48 px minimum height and grow when a line of the number is taller than 48 px at a larger system text scale.
It has a 48 by 48 px minus button,
a 60 by 48 px number cell showing the value and its `sp` unit centred together with even space on both sides,
and a 48 by 48 px plus button,
in a fixed 156 px row width at 100 percent so no digits or value changes move anything and the four rows line up;
at a larger system text scale the cell grows only when the scaled number and unit outgrow it.
The caller gives the cell width for what it shows:
six digits with `MB` needs a wider cell,
and the number and unit centre in that width in the same way.
The number cell has a 1 px outline in the `outline` role at rest,
the role the player uses for unselected controls,
and while a number is being typed it changes to a 2 px `primary` outline over a `surface-high` fill,
so the field reads as an input before focus and typing differs from rest by color,
weight and fill;
keyboard focus still draws the player's focus ring and changes nothing else (D117).
In a page under 404 px wide,
or where the name and the stepper do not fit side by side at the system's text size,
the stepper sits under the name and the row grows to hold both.
The Reset text sizes row sits under the four sizes and puts them all back to their defaults with one save;
at the defaults it is faded,
says so in its line,
and does nothing.
At 10 sp the minus button and at 32 sp the plus button are outlined with a 1 px glyph in a faded color and do nothing,
so the range end shows by fill,
weight and color together.

A click on the number,
Tab onto it,
or Enter or Space while it has focus starts typing (D145).
The old number is selected so the first digit replaces it.
Only digits are accepted;
letters and a pasted text containing anything but digits are refused,
and an empty field keeps the old number.
Enter or leaving the field applies the typed number,
an out-of-range number becomes the nearest allowed size (10 to 32 sp),
and Escape restores the old number.
The buttons step the applied value by 1 sp,
and clicking one while a draft is being typed applies the draft first and then steps it.
Both buttons and typed numbers apply through the same path:
the size changes at once in the page,
in the list row beside it and in the live window,
and is saved to the session file.
Left and Right on a focused number step it by 1 sp without starting to type.
While the number field is being typed it sits in the text-field focus zone (7),
so the player's bare-key shortcuts do not fire and Escape reaches the field first.

The keyboard opens the page with the first number focused after its layout frame,
Tab moves through the buttons,
numbers,
Reset and Back,
and focus draws the player's focus ring and changes nothing else (D117).
A screen reader hears "Smaller Track titles" and "Larger Track titles" on the buttons,
and on the number,
whose role is a spinbox,
a name and value such as "Track titles,
14 sp" with the value "14 sp" and the 10 to 32 limits.
The stepper's step for assistive technology and each button's spoken description are properties its caller sets,
so the memory setting can pass a step and wording such as "Larger,
to 128 megabytes".
The four sizes are four flat keys of the session file (`text_size_pane_title_px`,
`text_size_group_heading_px`,
`text_size_folder_name_px` and `text_size_track_title_px`).
A missing key,
which is what a session file written before the setting has,
is the default of that text and logs nothing.
A key that is not a whole number from 10 to 32 falls back to the default of that text alone,
with a warning that names the key and the value,
and never costs the other three sizes or the rest of the file.
Saving a size reads the file,
changes the four sizes and writes it whole,
so the playback fields,
the templates and the Auto-play on select flag stay as they were,
and the shutdown save keeps the sizes.
`src/text_size.rs` holds the limits,
the defaults,
the step rule and the summary text.
`ui/text_size.slint` holds the base `TextSize` values that the four texts read through the system text scale table `Sp`
(`ui/sp.slint`):
`ui/bars.slint` for the two pane titles,
`ui/folders.slint` for the heading letter and the folder names,
and `ui/tracks.slint` for the track titles.
The Rust side writes the table from one factor in `src/text_scale.rs` and `src/ui_text_scale.rs`,
and measures the folder names at the same scaled size (`src/ui_picker.rs`).
`src/ui_text_size.rs` writes the global from the session and applies button and reset changes,
and `src/ui_text_size_page.rs` opens and closes the page and applies typed numbers.
`ui/text_size_page.slint` holds the four rows and Reset,
placed by layouts (D214),
and `ui/number_stepper.slint` holds the reusable stepper.
The drawn folder name and the Rust width measurement use the same scaled size,
so selecting a name,
which draws it heavier,
never re-wraps the names.

A larger size makes room instead of overlapping:
a track title line grows from 24 px with the size (1.3 times the size from 19 px up),
the row grows with its title line,
its 12 px padding above and below the text,
its 2 px gap and caption line,
keeping 48 px as the least target without a second line and 72 px as the least with one,
the group heading row grows from 38 px with the letter,
and the folder name row grows from its 48 px touch target with the name line at `TextSize.line-height` (24 px at the default folder name size).
A song title,
its caption,
a subfolder heading,
a folder name and the names in Search take up to two lines at the pane's width,
and their row grows by the line that was added (D207);
what fits stays on one line and keeps its row.
A name that needs more ends in an ellipsis on the second line,
its tooltip shows the full name only while it is cut,
and a screen reader always hears the full name.
Android has the same setting on the page generated from this file (D215),
with its own defaults,
and the four sizes are in sp in both apps.
`ui_text_size_window_tests.rs` checks the page in both forms,
the typing and stepping rules,
the saves,
the target sizes,
the row geometry,
the room a fold needs,
and the layout at 10 and at 32 px in both forms.
`ui_number_stepper_window_tests.rs` checks the centring of the number and unit for a text size and for six-digit megabytes in the caller's width,
and the step and button descriptions the caller sets.
The `text-size` session of the `desktop-e2e` package drives the Text size page in the nested compositor,
steps sizes with Left and Right,
types a number,
clamps one and restores one with Escape,
resets with the Reset row,
and checks the saved sizes after a restart.

## Memory for track levels

The Memory group holds one row,
**Memory for track levels**,
which opens its own page in the wide and narrow forms (D144,
D146).
It works like the Text size page:
in a wide window the page fills the right pane beside the mounted Settings list and the row is marked selected,
and in a narrow window the page fills the window with a Back control.
Back and Escape leave the page as they do the Text size page,
except that Escape while a number is being typed restores that number first.
The supporting line under the row reads `Automatic, up to N MB on this device` while Automatic holds,
and `Up to N MB` once a size is chosen.
In the wide form the line uses the small body size so the whole Automatic line fits the list pane.

The page has one row,
**Memory for track levels**,
with the shared `NumberStepper` component:
minus,
a number with the `MB` unit in a 96 px cell at 100 percent that grows when the scaled text outgrows it,
and plus.
It limits the memory that keeps saved track levels,
the peak cache's records and the table of gains.
The room for the files held in memory is taken from the same number,
see [What plays is read ahead into memory](#what-plays-is-read-ahead-into-memory).
Search and the rest of the app are not counted.
The number shows the automatic size while Automatic holds,
and the chosen size after that.
Minus and plus step between whole-MB powers of two,
typing accepts whole MB from 1 to the device's memory,
an out-of-range number becomes the nearest allowed size,
and an empty field keeps the old value.
The limits come from `cache_budget::automatic_cap`,
`cache_budget::chosen_cap` and `cache_budget::largest_chosen_cap` in `truepeak-core`.
`src/memory_limit.rs` holds the rules,
the wording and the conversion between whole MB and byte caps.

**Reset to Automatic** sits under the row and puts the automatic size back with one save;
at Automatic it is faded,
says so in its line,
and does nothing.
Both buttons,
the number and the reset have spoken names and values of their own.
The buttons say the size they lead to,
such as `Larger, to 256 megabytes`.
`ui/memory_page.slint` holds the page,
`src/ui_memory.rs` projects the setting and applies its changes,
and `src/ui_memory_page.rs` opens and closes the page and applies typed numbers.
`ui/number_stepper_window.slint` wraps the shared stepper in a window for its layout tests,
as `DeckGeometryWindow` does for the deck.

The setting is stored in `session.json` as `memory_limit_mb`.
A missing key or an unreadable value means Automatic;
an old session file without the key loads unchanged with Automatic.
A failed save leaves the chosen limit in force and logs the error.
A change applies at once through `PrivacyCacheLibrary::set_cap` and the gain table's `set_budget`:
a higher limit preloads at idle and fills again what fits,
startable tracks first,
without looking up held tracks again,
a lower limit evicts at once and starts no preload that would exceed it,
a limit changed while locked keeps its pending preload and walk for the unlock,
and the chosen limit holds from the first opening.
The actor receives the change as a fire-and-forget message.
`session_tests` and `memory_limit_tests` cover the stored value and the rules.
`ui_memory_window_tests` covers the row,
the page,
the steps,
the typing,
the reset,
the spoken names,
the saves and a failed save,
and the layout with six digits at the narrowest window and at both text size ends.
The `memory` session of `desktop-e2e` drives the page in light and dark,
wide and narrow,
and checks typing and stepping through the state line.

## Permissions

The Permissions row stands under About in Settings,
above Licenses,
on Linux,
macOS and Windows alike (D152),
and opens a page as Text size does:
beside the list in a wide window,
filling the window with Back in a narrow one.
On Linux the page holds its title alone.
On macOS and Windows it holds one row,
**Notifications**,
whose bell and library group colours and centred icon match Android's page.
The shared page also holds Android's music row,
**Music on this device**,
which no desktop system asks for and which no desktop shows.
A row that is not shown takes no room,
so a single row stands where the first of two would and is round at all its corners.
The notification row says what notifications are for,
what goes without them and whether they are allowed now,
**Allowed** or **Not allowed**,
or **Not known yet** on Windows before a first toast.
A press on macOS asks the person while the system still shows its question,
and otherwise opens the system's notification settings;
on Windows it opens Windows' notification settings.
The row is read again at startup,
when the window comes to the front and when the page opens,
and while the system's question waits the window says what notifications are for (D170).
In a narrow window Back takes the keyboard when the page opens,
and Back or Escape return to the list with the row focused;
in a wide window the keyboard stays on the list,
and Back or Escape close Settings.
Nothing else in the app points to the page.
`ui/permissions_page.slint` draws it with layouts (D214),
so its notification row grows with the text and its Back target stays at least 48 by 48.
The parts another page also needs are components of their own:
[`ui/settings_page_header.slint`](ui/settings_page_header.slint)
is the header with Back,
[`ui/page_body_padding.slint`](ui/page_body_padding.slint)
is the page's side margin and upright-fold clearance (E2),
and [`ui/row_clear_of_lying_fold.slint`](ui/row_clear_of_lying_fold.slint)
moves a row below a lying fold's band
and carries the rows after it,
as Android's tabletop rule does (E3).
The template editor,
Text size,
the memory page and Licenses are built from the same three,
and Search takes the last one,
because its header holds the query field.
`src/ui_permissions.rs` opens and closes it,
and `ui_permissions_window_tests` covers both rows,
alone and together,
both ways of opening,
the ways back,
the empty body,
the fold clearances and a change between the narrow and the wide form.

## Search and scale

A library of 1,000 artists and 1,000,000 tracks is normal operation,
so Search,
the scan and the window projection are built to cost the size of what is shown or typed,
not the size of the library.
This section describes the pieces;
the decisions behind them are D47 to D74 (Search behavior),
D103,
D111 (Search while the scan runs) and D112 (the in-memory index).

### The Search page

`ui/search.slint` draws the page (D126 restyled it to match the Android Search page;
the specification is in `design/decisions.md`).
The header is the canvas color,
72 px high at least and taller when the query line plus 24 px is taller,
with a 1 px `outline-variant` divider under it.
A result row is 72 px high at least and measures its own lines:
24 px of padding and the title and parent lines at 1.5 times their scaled sizes (D205,
D207).
The name and the parent folder take two lines at most,
broken in Rust with the window's measuring (`ui_search_layout/`),
with the matched part never cut;
a line that needs more ends in an ellipsis on the second,
and the tooltip shows the full name only while a name is cut.
The result list's rows measure themselves in Slint,
and the scroll anchor uses each row's height (`ui_search_anchor.rs`).
A result that is not the playing track is flat on the canvas.
The playing track carries the song list's mark (D36,
D115):
its rounded shape takes the `current-row` fill,
clips a 4 px bar in the `primary` role to its left edge,
and its title is bold.
While Search stays open,
that mark follows each song change,
pause or resume,
queue reconciliation and walk row change,
updating only the row that stops and the row that starts or one row's playing flag;
the query,
scroll position,
ring and keyboard stay untouched,
and no row is marked while the current song is not among the results.
Its rounded shape (radius 21.3 px) starts 8 px before the content and ends 8 px after the end inset,
and bounds and clips the fill,
the bar,
the hover and pressed layer,
the keyboard ring pair and the pointer target.
The glyph sits in a 40 px `secondary-container` circle in the 48 px slot,
so the circle,
the Back arrow and the title keep their D58 columns.
The match highlight keeps square corners (D59).
The five empty and no-result states (empty query,
no match,
still scanning,
unavailable,
empty inventory) share one block that starts 72 px below the divider:
a 72 px `secondary-container` circle with a 32 px magnifier,
the title in `title-medium` at weight 500,
and the support line.
The cover centers the block and the inner panel aligns it to the content start;
a window shorter than the block scrolls it with the wheel.
`src/ui_search_restyle_tests.rs` pins these numbers on the real window in both schemes.
The empty field draws the `Search music` placeholder only while it has no committed text
and no unfinished letters from an input method,
so the invitation is not drawn behind a composition;
the query's spoken value is its committed text.
The header,
the text of an empty state and the result rows keep clear of a lying fold (E3).
The result list has a scrollbar only while the results do not fit,
and its track starts where the rounded shape ends.

### The Search index

The matcher,
ranking,
results and indexes live in the shared [`search-core`](../search-core) crate,
which the desktop app depends on by path;
[the package README](../README.md#shared-search-core) describes the crate's shared parts.
The shared crate holds the whole-index `search_index.rs` and the immutable-parts `search_index_parts.rs`.
The desktop service uses `SearchIndexParts`.
Each part stores display paths and normalized titles in one shared text buffer with end offsets
(`search_index_text.rs`),
the normalized title length in UTF-16 units,
and buckets by the first character and first two characters of every word.
A snapshot holds the ordered parts,
the merged folder table and one map of one-character answers.
An append builds one part from a prepared batch,
merges the trailing parts smaller than `MERGE_SET_SIZE` (10,000 names) once they and the batch reach that size,
and publishes the new snapshot with `arc-swap`.
Readers load one snapshot and never wait for a writer,
and the index has no concurrency lock.

A query takes the smallest bucket among its terms,
tiers each member with an allocation-free byte search at word starts,
and keeps the best five hundred (tier,
length,
collation key,
path,
folder before track,
position).
`search_index_rank.rs` computes collation keys only for candidates the integer tier and length keys cannot separate.
The collation key is ICU4X's root-order primary key from the Search core's `folder_rail::collation_key`,
shared with the folder rail and folder index,
with case and accents ignored.
A query of two characters or more scans on four threads when its candidate work reaches 32,768 members,
splitting a large part and joining slices in library order.
A one-character query reads the snapshot's answer map and ranks no track.
Normalization is NFKD,
combining marks removed,
lowercase,
trimmed by the Kotlin whitespace rule.

`search_service.rs` owns the shared `SearchIndexParts`.
`SearchService::start` spawns a query thread and a stream thread.
The query thread answers the newest query,
drops older queued queries and stale answers,
and never runs on the window thread.
The stream thread prepares and appends scan batches in order.
A complete library feed (`search_feed.rs`) prepares batches in parallel,
fills an empty index in place and builds a replacement beside the live index before installing it in one swap.
Every append signals a refresh,
throttled to one answer every 120 ms,
so an open Search page updates in place.

The replaced matcher lives in `search-core` as `search_results::oracle` under its `testing` feature.
Tests compare tier,
kind,
name,
library index,
count,
truncated flag and highlight ranges on hostile queries,
on seeded random libraries,
on libraries that grow between batches,
and on generated libraries.

### Searching while the scan runs

`scan_stream.rs` walks the root like `expand_paths` and reports every 5,000 tracks (the first after 150 ms) as
`Update::ScanBatch`,
which `main_running_the_window.rs` hands to the stream thread.
Search therefore answers from the first batch,
and results arrive in place while the scan continues.
`apply_answer` in `ui_search_apply.rs` keeps the query,
the caret and the scroll position,
edits one rows model in place,
and anchors the list (`ui_search_anchor.rs`) so the first visible row keeps its place when a better match is
inserted above it,
using each row's own height.
A tap resolves its row in the list last shown,
not in a new search.
A query that matches nothing says the library is still being scanned until the scan completes (D69).
On an ordinary open,
browse rows appear as the walk reports them,
first as soon as it reports any and again each time the number found has doubled,
or when the walk waits for a folder;
a restore lists the saved track's page first.

The walk uses the file type of each directory entry and calls `is_file` only for symlinks.
For each audio file it also reads size and times (`folder_listing.rs`),
which the peak cache's locks and lookups need.
That is one `stat` per file:
it once made the walk of 1,000,000 files take 10.6 seconds instead of 1.4 on a warm cache,
and 55 seconds on the one cold run measured.
Once the cache lies in the music folder,
[the list comes from its file](../../../doc/planning/music-player-cache-in-the-music-folder.md)
and nothing waits for the walk.
The file watcher registers its recursive watch on its own thread (28 to 45 seconds at 1,000,000 files,
where it used to run before the walk on the engine thread) and ignores open and close events,
which the walk itself raises.
When a registration ends it asks for one full rescan,
which catches a change made while it ran.
The queue itself takes its names and page index from one pass each:
`Queue::set_tracks` went from 2.2 seconds to 0.5 at 1,000,000 tracks.

### The window projection

`ScreenState` keeps the names as one shared list and a page index (`page_index.rs`) built once per queue generation.
A projection reads only the selected page and the playing track's own folder,
looks up measures only for that page and for the playing track,
and shares names instead of cloning them.
The paths and the names of a new list are the ones the engine and `QueueNames` made,
shared and not copied,
and the template editor,
which is built when Settings opens,
changes its row or closes,
builds the two tracks it previews and no others.

Two things on the window's thread still grow with the list:
a new queue makes one name per track and builds the page index,
and a new list frees the one it replaces.
A song change in the shown folder rewrites only the row that stops and the row that starts,
and the deck's title,
folder and place line,
so its cost does not grow with the list.
Measured on a rented machine on 2026-12-31 and 2027-01-01 at 1200 by 800,
one folder of invented names with a second line:
at 1,000,
10,000 and 100,000 songs one song change asked
53,570,
494,588 and 4,904,609 allocations before,
and 3,641,
3,645 and 3,654 after.
In a release build the same changes took 3.6,
17.6 and 201.3 ms before,
and 1.7,
1.4 and 1.6 ms after.
Opening the same 100,000-song folder still builds its page and asked 5,006,157 allocations.
The folder picker builds only the names in view.
A screen reader is given the names in view,
each with its place among all folders,
and not all names at once (D156).
A list of 256 folders or fewer is made ready when the picker opens;
a larger list is laid out on a thread of its own,
half a second after a new list arrives,
also while the picker is closed.
Whoever opens the picker sooner sees its pane empty until that is done;
with two panes the old names stay until the new ones are ready.
The sweep reports measures in chunks that are written in place;
a projection is requested only when a chunk touches the selected page,
and at most four times a second.

### Tests at scale

The scale tests run in the normal `pants --no-pantsd run //package/music-player/desktop-app:test` suite,
including 1,000,000 tracks.
`scale_library_tests.rs` generates the library,
and debug builds repeat a 100,000-track base so the suite stays short.
`search_scale_tests.rs` times the parts-backed index at 1,000,
10,000,
100,000 and 1,000,000 tracks.
`ui_window_thread_cost_tests.rs` counts what the window's thread asks of the allocator for a new list and for Settings,
which must not grow with the library.
`search_service_scale_tests.rs` times queries and a library replacement during a large feed.
`scale_tests.rs` times the window stages at the same four sizes.
The timing tests print the median with the minimum and maximum of five runs in release builds.
Run them with `--release` and `--no-capture` to read the numbers.

The release workflow's `speed` job calls `.github/workflows/music-player-speed.yml` (D184).
Its `limits` job builds this package's tests in a release build without fat LTO on `ubuntu-24.04`
and runs only the tests that call `hold_to_the_limit`,
one at a time with `--no-capture`;
a passed limit fails the job.
The nextest profile `limits` in `.config/nextest.toml` selects those tests,
and `hold_to_the_limit` checks every test's `NEXTEST_TEST_NAME` against that filter in every build,
so a caller missing from it fails the ordinary suite.
Run the limits by hand from this folder:

```bash
# package/music-player/desktop-app
env CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 SLINT_EMIT_DEBUG_INFO=1 SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types cargo nextest run --profile limits --release --locked --no-capture
```

## Speed

`tests/how_fast_the_desktop_player_is.rs` times what a person waits for with the build under test and with the last
release taking turns on one machine,
and fails when the new build takes more than both one frame of a 60 Hz screen (1000 / 60 ms) and a quarter more than
the last release.
A difference of at most one frame is fine whatever the ratio says,
and the control's two arms may differ by at most one frame before a run says nothing;
the printed line says which bound decided.
It is ignored in an ordinary run because consistent times need a machine that does nothing else;
`music-player-release.yml`'s `speed` job calls `.github/workflows/music-player-speed.yml`,
whose `turns` job runs it on GitHub's runners.
The test makes a few thousand short WAV songs in its own throwaway folder,
starts every turn in a fresh `HOME` under one headless nested compositor with the software renderer,
and reads only what both versions have:
the compositor's control protocol and window list,
and the log lines both versions print when the first songs are put into the window and when the player says it
plays (D184).
The songs folder is a folder the player knows,
so the newer build may use its kept list beside the songs after the
warm-up turns while the older release walks it each time.
No sound device is needed:
a player without one still shows its songs,
says it plays,
and ends when its window closes.

The three times are:

- from starting the player on the folder until its list is in the window and the window has drawn a frame;
- from a click on the first song until the player's `ui_state` line says it plays;
- from closing the window until the process is gone.

Run it by hand in a release build with the other player's path in `MUSIC_PLAYER_SPEED_BASELINE`:

```sh
# package/music-player/desktop-app
env MUSIC_PLAYER_SPEED_BASELINE=/path/to/older/music-player cargo nextest run --release --locked --run-ignored only --no-fail-fast --no-capture --test how_fast_the_desktop_player_is
```

The test needs the nested compositor built at `package/nested-wayland-session/cli/target/release/`,
Mesa's software renderer,
and `dbus-daemon`.
Tried on a rented machine with eight processors on 2026-12-26,
with one shader cache folder for all turns and a 250 ms pause before the click and before the close:

- a build against itself:
  first songs 1.063 times the control (151.53 ms against 142.49 ms,
  control arms 1.97 ms apart),
  click 0.999 times the control (5.60 ms against 5.61 ms,
  control arms 0.05 ms apart),
  closing 0.999 times the control (39.38 ms against 39.43 ms,
  control arms 1.09 ms apart),
  all within by the one-frame allowance;
- a build whose list waits two seconds on purpose is refused on the first songs,
  14.586 times the control (2134.11 ms against 146.31 ms,
  control arms 4.15 ms apart),
  over both bounds;
- against 0.1.21 the first songs are within by the one-frame allowance,
  0.647 times the control (151.57 ms against 234.24 ms,
  control arms 3.09 ms apart),
  and the click is within by the one-frame allowance,
  0.472 times the control (8.84 ms against 18.75 ms,
  control arms 0.23 ms apart);
  closing is refused over both bounds,
  2.040 times the control (39.47 ms against 19.35 ms,
  control arms about 1.0 ms apart),
  which is known while 0.1.21 is the older baseline.

## Keyboard

The keyboard map and the focus model are decision D106 (extending D102) in `package/music-player/design/decisions.md`.
`src/keymap_bindings.rs` holds the whole table (`BINDINGS`) and the pure classifier in `src/keymap.rs` reads it,
so the key hint badges,
the tooltips and the menu rows draw their texts from the same rows.
Control is Ctrl on Windows and Linux;
on macOS the primary modifier is Command (`held_modifiers` in `src/ui_keys.rs`
swaps the two because Slint reports them swapped there).

### Bindings

Playback,
anywhere on the player page (Space also works with the track list,
the folder list or a button focused;
on a focused button Space and Enter press that button instead):

- Space toggles play and pause.
- Ctrl+Left and Ctrl+Right go to the previous and the next track (macOS:
  Command+Shift+[ and Command+Shift+]).
- Alt+Left and Alt+Right seek 10 s back and forward;
  with Shift,
  60 s.
  A held key repeats.
- Ctrl+M cycles the playback mode;
  Ctrl+Shift+1 to 4 pick Repeat,
  In order,
  Shuffle folder and Shuffle all.
- Ctrl+Home restarts the track.

Browsing:

- Ctrl+F opens Search;
  double Shift opens it too (two Shift taps,
  the second released within 400 ms of the first press,
  on the player page only).
- Ctrl+Alt+S opens Settings (macOS:
  Command+,).
- Ctrl+O opens the folder picker (on the folded layout the picker overlay;
  on the two-pane layout it focuses the folder list);
  Ctrl+Shift+O asks for the system folder dialog.
- Alt+1 and Alt+2 focus the folder list and the track list.
- Alt+Up and Alt+Down show the previous and the next folder;
  Ctrl+G reveals the playing track (macOS:
  Command+L) and Ctrl+Shift+G shows the playing track's folder.
- Ctrl+Z (macOS:
  Command+Z) does what the `Undo` button of the message does,
  while that message is on the screen and no text field holds the keyboard (D163);
  otherwise the key is left alone.
  The button's tooltip and its key hint badge show it.
- Ctrl+Q quits.
  There is no key for refreshing the library or for measuring a track again:
  both happen by themselves
  (D113).

In a focused list:

- Up,
  Down,
  Home,
  End,
  PageUp and PageDown move the ring;
  Enter selects the row,
  and on the selected row it plays or pauses it (D124),
  or shows the folder.
- In the folder list a letter jumps to the first folder starting with it,
  and Left and Right move like Up and Down.
- On a track row:
  Menu or Alt+Enter opens the row menu (Shift+F10 is not used,
  it is Run in JetBrains),
  Delete moves the file to the trash
  (on macOS through the system's own call,
  with no question about the Finder,
  and Undo puts it back;
  `package/trash-and-put-back/core-rust` does both),
  Ctrl+Shift+C copies the file name,
  Ctrl+Shift+E shows the file selected in the file manager.
  File details has no key of its own;
  it is a menu row.
  While the menu is open Up,
  Down and Enter choose a row,
  Escape closes it,
  and the access letter of a row runs it and closes the menu (D114).
  Every row draws its letter underlined:
  P Play,
  S Start shuffle from here,
  D File details,
  F Show in file manager,
  C Copy filename,
  M Move to trash.
  The letters are one table in `src/track_menu.rs`.
- The window never waits for the trash:
  a move and its Undo wait for the system on one thread of their own,
  in the order they were asked for (`src/ui_trash.rs`).
  The message with Undo,
  or why the file stays,
  comes when the system has answered,
  and the row stays until then.
  A second Delete on a file that is still on its way does nothing.
  A quit waits at most half a second for what was asked;
  the file is whole in one of the two places wherever the process ends.

Pages:

- Escape closes the innermost thing:
  the track menu,
  the folder picker overlay,
  then the page (Search,
  Settings).
- In Settings the template line's first Escape returns to its list row and the second leaves Settings;
  on the single-form editor page Escape returns to the Settings list.
  Ctrl+Enter applies the template and Ctrl+Shift+Backspace resets it.
  Ctrl+F and double Shift do nothing in Settings.
- In the Search field bare keys are text;
  Up and Down still move through the results and Enter opens one.

### Focus model

Tab and Shift+Tab walk the folder picker (the Open pill;
on the folded layout the folder trigger first),
the folder and track lists,
the deck controls (seek bar,
Previous,
Play,
Next,
mode group),
then Search and Settings,
and wrap;
no element traps the keyboard.
On the folded layout,
Return or Space on the folder trigger opens the folder names with the keyboard in them and the ring on the shown folder's name;
Return or Space on that button while the names are open closes them and keeps the keyboard on the button.
Escape and choosing a folder move the keyboard to the track list as before,
a pointer press shows no ring and gives the keyboard to the window as before,
and an empty library opens nothing and leaves the keyboard on the button.

The Search field,
the template field and a number stepper keep the keyboard,
their text,
their caret and their selection when the window changes width,
becomes short,
or a fold appears or leaves.
Unfinished letters of an input method are not guaranteed across such a change,
because Slint offers no way to read or restore its composition.
An element that goes away while it has the keyboard leaves the window with no focused element,
and then keys do nothing until Tab or a click.
So the field rows of the template editor stay while their values change,
Reset to default gives the keyboard to the template line as it goes away,
and Unlock in Settings gives it to the list.
Every focusable element draws the focus ring and nothing else (D117),
only while the keyboard is in use:
a key press turns the ring on and a pointer press turns it off.
The template text field shows it
for any focus,
as a browser does for a text input;
the Search query field has no ring of its own,
because its caret already shows where the typing goes.

The ring is two solid rings hugging the element instead of its bounding box
([D117](../design/decisions.md#d117-a-focus-ring-is-only-a-ring-drawn-the-way-firefox-draws-it-but-hugging-the-element-2026-10-12)):
a 2 px ring in the `primary` role flush against the element's edge
and a 1 px ring in the `on-primary` role around it.
Both follow the element's own shape:
each corner's radius grows by the widths inside the ring,
so a pill stays a pill,
a circle a circle,
and a rounded rectangle keeps its curve;
a square corner becomes a 2 px one.
One component draws it (`FocusRing` in `ui/focus.slint`;
its widths,
gap,
colors and square-corner radius are named parameters in `FocusRingStyle`),
placed where the element is and given its radius.
It reaches 3 px outside the element,
never moves content,
and sits above any sibling that could paint over it.
Focus adds no fill,
tint,
state layer,
bold or size change:
hover and pressed keep their own state layers (`ui/state_layer.slint` has no focus state).

One exception:
a row as wide as its pane (a track row,
a template field row) has no room outside it,
because its pane ends at the window's edge,
so its two rings are drawn on the row's own edge,
inside it (`inside` on the component).
A Search result's ring is the same pair drawn inside the row's rounded shape,
following its 21.3 px corners (D126).
The track menu's rows are as wide as the card,
so their ring reaches 3 px past the card's edge;
the card is not clipped.
A card pulled back against the window's edge has its ring cut by the window itself there.

The track menu card is the canvas color itself,
pure white in the light scheme and pure black in the dark scheme with no tint (D119),
and is told apart from the page by a 1 px `outline-variant` outline.

### What a screen reader hears

Every control the keyboard lands on is the element a screen reader hears,
with its role,
its name and its state.
Drawn text inside a row or control adds no accessible name of its own:
a track row's title and second line,
a Settings row's title and line,
the Open folder label,
the folder pane's names,
the menu labels,
shortcuts and inline values,
and the deck's clocks add none,
so a screen reader walking the window piece by piece meets them once,
in the element that says them.
A rail cell's letter is the radio button itself,
centered in the cell's 48 px target,
so a screen reader hears the letter once with whether it is the shown cell,
chooses it with the default action,
and a pointer still presses the whole cell.
The titles of the two panes,
the name and the number of songs of a subfolder,
the line under the song's title and the lines of the license notices keep their own words,
because nothing else says them there.
In the track list and the folder names the keyboard sits on the list,
and the list hands the focus to the drawn row that has the ring (D197).
A row of the track list,
of the folder names and of the search results is a list item of its list,
not a button or a toggle button:
nothing is ever said of pressed or not pressed.
A track row says its title,
its second line,
and its place and count in the list;
the current track adds a description saying `Current track`,
and no other row says anything of it.
A folder name says the name,
its place among all folders and how many there are,
and the shown folder adds a description saying `Current folder`;
only the names in view exist,
so a screen reader gets those and not all names at once (D156).
The list itself is named `Tracks` or `Folders` for a screen reader's own navigation,
with the count of the whole list;
when the ringed row is scrolled out of view the list keeps the focus until the row is drawn again.
Moving the ring with Up,
Down,
Home,
End,
PageUp,
PageDown or a typed letter makes the new row the focused element.
A search result row says its name,
kind and parent folder,
and its place and count;
its current track adds a description saying `Current track, playing` or `Current track, paused`,
as on Android,
and no other result says anything of it.
The query field keeps the keyboard for typing,
and the focused element is the ringed result row while there is one and the query field otherwise.
A search that finds nothing says so when the message comes,
and the invitation of an empty field says nothing.
Every row keeps its own name and default action for a screen reader's own keys.
A message at the bottom of the page,
such as `Moved to trash` with Undo,
is said when it comes,
wherever the keyboard is.

In the song menu the card is a group named by the song at its top,
and a screen reader says that name as the keyboard comes into it.
Slint offers no menu or menu-item role,
so a group of buttons is the closest fit for a menu of commands:
the group gives what the menu belongs to and each entry is a button that runs one action.
The entry the ring is on is the focused element:
the first entry when the menu opens (a pointer opening gives it to a screen reader too while the ring waits for a key),
and each Up or Down move makes the new entry the focused element,
said once with its name,
inline value and shortcut.
Closing the menu returns the keyboard and the spoken element to where they were.

In the Settings list the keyboard sits on the list,
and the list hands the focus to the row that has the ring (D197).
Moving the ring with Up,
Down,
Home or End makes the new row the focused element,
said once,
with its name and its place in the list.
A template row says its heading and applied line,
and a row that opens a page is a button with its default action,
never a toggle button;
in the two-pane form the row whose page is open says `Current page` first in its description,
or alone on a template row,
and in one pane no row says it and no other row says anything of it.
A switch says its title,
whether it is on,
and its supporting line,
and says its new state when Return or Space toggles it.
The Volume row is a slider named `Volume` that says its percentage,
and says the new percentage after each arrow key.
On the Licenses page the keyboard is on the notices,
a group named `License notices`.
A template opened on a page of its own starts on Back,
and a mistake in it is said when it comes,
once for as long as it stays the same.

When File details opens over the player,
the focused element is its Close button,
inside a group named `File details` whose description is the song's file name,
so a screen reader says what the window is and which song the facts are about.
Each fact is one text saying its label and its value together,
such as `Bit rate, 1,536 kbps`,
rather than two loose texts,
and a long text split into paragraphs gives each paragraph as its own text,
so a screen reader's own keys go through the facts one at a time.
While the window is open Tab and every other key stay with the dialog,
so no element behind it is the focused element.
Closing it with Close,
Escape,
Return,
Space or a click outside returns the keyboard and the spoken element to the element that had them before.

### Key hint badges

Holding modifiers for 300 ms shows a small badge (the key letter) on each control that the held set triggers;
holding more modifiers narrows the badges to the chords of exactly that set;
releasing hides them.
The badges take no pointer input and move no content;
they are drawn from `Theme` roles,
and a badge grows with its key line at a larger system text size.

### Known limits

- The end-to-end run presses the Menu key through the nested compositor (0.4.0 or newer,
  0.6.0 for the headless default);
  the window tests press it too.
- Ctrl+Shift+3 and 4 may be taken by the screenshot shortcuts of macOS,
  and the digit chords assume a layout where Shift+digit gives the usual symbol;
  neither is verified here,
  and the macOS and Windows key mapping is untested.

### End-to-end run

`pants --no-pantsd export-codegen //package/music-player/desktop-app:test.e2e` builds the release binary,
then hosts it in the nested compositor,
headless unless a person asks for a window (0.6.0 or newer for the headless default,
0.4.0 or newer for a visible window;
an older one is refused before the run starts),
with scratch XDG directories and a generated library (the 1k scale library plus tone tracks),
and presses every shortcut as a real key event.
It plays into its own PipeWire null sink (checked by node id against every output stream of the app,
and stops at once if one links elsewhere),
never touches another player process,
and prints one pass,
fail or not-injectable line per shortcut.
State is read from the app's `ui_state` log lines,
from screenshots and from files;
`E2E_ONLY` (a check id or group prefix),
`E2E_OUT` (default `target/e2e`,
with screenshots,
`e2e-summary.json` and,
for each failing check,
a `failures` folder with its text and last states),
`E2E_TMP` and `E2E_LIBRARY_GENERATOR` tune it.
Nothing appears on the desktop unless the command gets `--visible` (or `E2E_VISIBLE=1`).
Run it alone.
The runner itself is the `package/music-player/desktop-e2e` package (see its `README.md`);
the task only builds the release binary and calls that package's command from this directory.

### Hidden-KWin window tests

`pants --no-pantsd export-codegen //package/music-player/desktop-app:test.wayland` builds the debug binary
and runs the ignored tests in a hidden KWin session.
`a_new_window_fits_the_screen` checks that the window's visible size fits the compositor's free area at 150 %
and stays its preferred 480 by 600 on the roomy screen;
its screen runs once at 100 % and once at 150 %,
with `SLINT_SCALE_FACTOR` unset.
`a_song_menu_takes_the_keyboard_in_a_hidden_kwin` opens the song menu with the Menu key and with a right click,
checks that the popup asks KWin for the keyboard with `xdg_popup.grab` and a valid input serial,
takes Down,
Up,
Enter,
Escape and the access letter D,
dismisses with a click outside,
chooses Copy filename with the pointer after copying another song's name by keyboard and reads that song's name from the clipboard,
leaves Shift+F10 unbound (D114),
and checks that the main window gets the keyboard back after each menu closes.
The tests need `kwin_wayland`,
`dbus-daemon`,
`fc-cache`
and,
for the song-menu test,
`gdbus`,
and are left out of an ordinary `nextest` run.
The song-menu test reads the clipboard through the hidden-session helper's `ext_data_control_manager_v1` client.

## Environment overrides

`MUSIC_PLAYER_COLOR_SCHEME` forces the window's color scheme.
Set it to `light` or `dark`.
Leave it unset,
or empty,
to follow the operating system's scheme.
Any other value is logged and ignored,
so the window follows the system.
Verification runs use it to capture both schemes without changing the host's theme.

`MUSIC_PLAYER_ACCENT` replaces the system accent as the theme root.
Set it to six hex digits such as `6060C0` or `#6060C0`.
Leave it unset,
or empty,
to follow the system accent.
Any other value is logged and ignored.
It sets `Theme.accent-override`,
which previews and tests can also set (transparent follows the system).
Verification runs use it to capture several accents without changing the host's theme.

`MUSIC_PLAYER_SCAN_PAUSE_MS` makes the folder scan pause that many milliseconds after each reported batch.
Leave it unset for normal speed;
any value that is not a whole number is ignored.
Verification runs use it to type into Search while the scan is still running.

`MUSIC_PLAYER_FORCE_STARTUP_FAILURE` makes a Windows debug build fail one startup step on purpose:
`window-system`,
`window`,
`event-loop` or `panic`.
Release builds and non-Windows builds do not contain the code that reads it,
and any other value fails nothing.
The `music-player-windows-tests` action uses it to drive the startup failure report (`src/startup_failure.rs`):
with no console and no stderr handle (a double-click start) the program shows a message box,
otherwise it prints the same text on stderr (the `panic` step prints the standard panic message).

## Typeface

The window draws its text in Roboto Flex,
bundled from `package/font/roboto-flex/android-res/font/roboto_flex.ttf`
and registered by the `import` at the top of `ui/app_window.slint`,
so Latin text looks the same on every machine.
Every text sets its optical size (`opsz`) to the size it is drawn at and keeps letter spacing 0 and kerning on;
with the same settings both players draw the same text equally wide.
A text that turns bold while it stands on screen (the playing song,
a match in Search,
the current argument in the template editor's typing help,
the chosen folder or the chosen Settings row) keeps weight 400 and sets `GRAD` 150,
which changes no glyph's width,
so a name's line break and row height stay put (D218).
Roboto Flex has no CJK glyphs,
so Japanese and other scripts still fall back to a system font;
that fallback has no grade axis and keeps its plain weight,
as Android's fallback does.
After the first picture the player writes down which installed fonts draw the visible names in other scripts
(`font-families-that-draw-names.txt` in its cache folder),
and the next start asks those first
(`src/fallback_families_for_missing_characters.rs`).
Without that,
every start opens some three hundred font files to find them.
From the first picture on the system's own order applies again,
so a name looks the same whenever it comes into view.
On Windows,
the player adds the installed Chinese families Microsoft YaHei UI,
Microsoft YaHei,
Microsoft JhengHei UI and SimSun after Slint's own fallback families for Han characters,
so simplified Chinese names render with them while Japanese,
Korean and traditional Chinese names keep the fallback they already had (Written by Claude;
seen on a Windows Server 2025 guest on 2026-12-28,
where simplified Chinese names drew every character under both renderers,
the Japanese,
Korean and traditional rows stayed pixel-identical to version 0.2.1-alpha.6,
and the startup log named the added families;
see [the audit record](../../../doc/audit/music-player-chinese-song-names-seen-on-windows-with-the-mend-2026-12-28.md)).
Roboto Flex is licensed under the SIL Open Font License 1.1 (`package/font/roboto-flex/roboto-flex-license.txt`).
Text sizes are the logical pixel sizes at 100 percent in `ui/theme.slint`,
and main text is 16px.
The four sizes a person can change are in `ui/text_size.slint`.
Every one of them is drawn through the system text scale table `Sp.of` in `ui/sp.slint`,
which follows Android's non-linear font scale from one factor (`src/text_scale.rs`).
At 100 percent the table is the identity,
so no pixel changes.
No other file types a font size in (D161).
The header bars,
the Open folder pill,
the message cards,
the key hint badges,
the round button that stands for the deck and the rows of the playback controls grow with their text,
so no line is cut and none overlaps another at 100,
130 or 200 percent.
The template editor's template field,
help signature and field insert column take the window's own font,
Roboto Flex,
with no family of their own (D143);
the package bundles no monospace face.

## Folder navigation UX choices

Wide windows show the folder picker beside the selected folder's rows as two independent scroll containers,
so the picker and the track list scroll separately;
narrow windows show one pane at a time with a folder button in the header.
In a header that is too narrow for the folder title,
the `Open folder` button first shortens to `Open` while the title fits beside that,
and shows its glyph alone whenever the title is cut beside `Open` and then gets more room,
also when the title stays cut (D166,
D226).
A title that still does not fit is cut in the middle,
and the trigger still speaks the whole name.
The glyph-only button keeps its 48 px target,
its tooltip and its spoken name `Open folder`.
The picker lists every folder,
so late-alphabet artists stay discoverable.

Rejected alternatives:

- Auto-collapse after each folder click:
   rejected because collapsing content above the track list changes the scroll geometry immediately after selection,
   which risks surprising jumps.
- Height-capped navigation plus `More folders`:
   rejected because hidden overflow makes late-alphabet artists such as Y and Z less discoverable.
- Text-link index:
   rejected because it weakens the button affordance.

## The controls in a short window

A window is short when the transport deck,
at its own measured height,
would leave less than two track rows (144 px at 100 percent) in view under the top row or header,
which is 56 px at 100 percent and grows with its text at a larger system text size.
The rule is the same in the narrow and the wide form,
where the deck stands under the folders.
A short window that grows comes back to the deck only with 8 px to spare,
so resizing to and fro at the limit does not change its form each time.

In a short window a round button of 56 px at 100 percent stands where the deck was,
growing with the letters it shows at a larger system text size,
16 px from the foot and the right edge of its list:
the track list in the narrow form,
the folder list in the wide one.
Its quarters show the first character of the folder and of the title,
whether it plays,
and the mode.
Pressing it opens the deck where it stands in a tall window,
as wide and as high and with the same shape:
across the bottom of the narrow window,
or across the bottom of the left column in the wide form,
over the list and taking no room from it.
The button stands in the lower right corner of that area.
The deck travels and grows from the button's centre to its own middle;
resizing across the limit takes the deck over by the same motion.

A press,
a touch or a turn of the wheel anywhere outside the open deck closes it and does there what it always does.
Slint markup cannot see a press and let it pass,
so the window's one winit event filter (`src/ui_window_focus.rs`) tells the deck about each.
Escape closes it too.
Opened,
the keyboard is on Play and Tab goes round the deck;
closed,
nothing in the deck can be reached,
and every shortcut works without opening it.
A screen reader hears the button as what plays,
whether it plays,
the mode,
and that it opens the controls.

The list under the button gets scroll room so its last row comes clear of it,
and messages stand above the button.
The open deck is at most as high as the window less the top row or header,
56 px at 100 percent and taller when its text is,
which stay in view,
so a press there closes it too;
a deck taller than that scrolls inside,
following the keyboard down to the selected mode.
When the system asks for less motion the deck appears and goes at once (see "Less motion").
The motion's parts and times are in `ui/deck_as_a_button.slint`.

## Less motion

When the system asks for less motion,
the round button and its deck change places at once,
and the small animations stay:
changes of color,
check marks,
short fades,
a switch that slides over (D172).
The player follows the setting at the start and at every change while it runs:

- Linux:
  `reduced-motion` of the desktop's settings portal
  ([`src/system_motion_from_the_linux_portal.rs`](src/system_motion_from_the_linux_portal.rs)).
  Without the portal or the key the deck travels.
- macOS:
  "Reduce motion",
  read from `NSWorkspace` and read again at its notification of changed display options
  ([`src/system_motion_from_the_mac_workspace.rs`](src/system_motion_from_the_mac_workspace.rs)).
- Windows:
  "Animation effects" switched off,
  read with `SystemParametersInfoW` and read again at `WM_SETTINGCHANGE`
  ([`src/system_motion_from_the_windows_setting.rs`](src/system_motion_from_the_windows_setting.rs)).

Slint would on its own drop every animation on Windows while "Animation effects" is off,
the small ones too.
The player keeps Slint's preference at "no preference" ([`src/system_motion.rs`](src/system_motion.rs)),
so lists also glide after a flick on Windows as they do on Linux and macOS.

## System text size

[`src/system_text_scale.rs`](src/system_text_scale.rs) answers the system's text size as one factor
and tells the caller of its next change.
On Linux [`src/system_text_scale_from_the_linux_portal.rs`](src/system_text_scale_from_the_linux_portal.rs)
reads the desktop settings portal and always multiplies both settings:

- GNOME's `org.gnome.desktop.interface` `text-scaling-factor`.
- KDE's General font size (`org.kde.kdeglobals.General` `font`),
  divided by its default of 10 pt.
  The owner chose this on 2026-12-31:
  "Count KDE's font size" and
  "Font 10 = 100%,
  12 = 120%,
  15 = 150%.
  The player grows like the other KDE apps."

Both are read because KDE answers GNOME's key with 1,
and the two factors multiply.
A missing setting,
no portal,
or a KDE font size that is missing,
zero or nonsense counts as 100%.
Every factor stays inside the 0.25 to 5 font scale Android's SettingsProvider accepts,
so a decimal,
zero or huge KDE font size never reaches Google's table out of bounds.
Windows and macOS stay at 100% for now.
Each answer logs its `factor` and the setting it came from.

## How the heading fits

The folder and title share the width between the clock edges.
When the complete pair needs more space,
either name can wrap once before the player shortens its middle.
A second line grows the deck upward by one line of text.
The playback controls stay in place.
Selecting a name still reveals its folder or track in the library.

The [paired text library](../paired-text/README.md) supplies the breaks and positions.
[`src/ui_deck_heading.rs`](src/ui_deck_heading.rs) measures the visible strokes with Slint's font context.
[`ui/deck_heading.slint`](ui/deck_heading.slint) keeps each full name on its own action,
independent of the visible lines.

## Library states and messages

Titles follow D86:
a title is the file name without its extension and without the text that every file of its folder starts with,
cut back to a space or punctuation mark (`かめりあ(Camellia) - Aegis` shows as `Aegis`).
Nothing is removed for a single file,
from `01 Song` and `02 Song` (they share only `0`),
or when a title would be left empty.
The deck heading and the window title use the same cleaned title,
so the deck reads `folder / title` without the folder twice.
Files and folders of a folder are listed in natural order (`Track 2` before `Track 10`,
case ignored).
A library with one top-level folder shows that folder's own name;
files directly in the opened folder sit on letter pages named by their first letter.

While a folder is being read the window shows "Reading your library" (not "No folder is open"),
the deck is dimmed and takes no input,
and the folder button opens nothing.
"No folder is open" appears only when neither a saved folder nor a music folder exists.
Play with nothing selected starts the first track of the folder on screen;
with nothing to play it stays paused.

### Without tracks

The header and the playback controls stand where they stand with tracks,
and the controls are switched off.
The headline and the sentence under it start at the left edge and at the height of the first track title,
so the list takes their place without a jump (D150).
There is at most one button,
"Open a folder",
and none while a folder is being read or waited for.
A headline that needs more than one line is broken so that its lines are about equally long,
with no line ending in a word of one or two letters;
the player measures it with the font it draws (`../paired-text/src/even_line_break.rs`,
`src/ui_first_run_headline.rs`).
A screen reader hears the whole message once when it appears.

### Without a sound output

While the player has no sound output,
the line under the track title ends with a struck-out loudspeaker and "No sound output",
and the Previous,
Play and Next buttons carry the same words as their description.
Nothing moves.

### A pulled-out output

When the output that was playing is pulled out,
the player pauses,
the window and the system's media panel show it as paused,
and nothing is said.
Play goes on at the same place on the output that is there then.
A paused player stays paused.
[D164](../design/decisions.md) holds the owner's choice.

- Linux with PipeWire:
  the player listens to sinks,
  links,
  routes and the session manager on its own connection,
  and is silent from the moment the sink that played goes or its route empties.
  Half a second later `OutputWatch` of `package/music-player/sound-output-recovery` says what it was.
  Pulled out is a sink that went with its sound card or headset (or never had one),
  and a route that lists nothing plugged in (a jack,
  an HDMI screen).
  Not pulled out,
  so the music goes on:
  another output chosen,
  a new device plugged in,
  the session manager or the whole sound server restarted,
  and a changed card profile.
  A changed card profile is silent for that half second.
- Linux through ALSA (no PipeWire to talk to):
  the device reporting that it is not available pauses.
  A PulseAudio server behind ALSA moves the sound itself and tells ALSA nothing,
  so there the music goes on.
- Windows and macOS:
  after a stream ends or is moved,
  the device it was opened on is looked for;
  when the system no longer lists it,
  the player pauses.
  Tried on macOS with devices that were made and taken away on a runner
  ([the record](../../../doc/audit/music-player-desktop-a-sound-output-that-vanishes-on-a-mac-runner-2026-12-25.md)):
  it pauses,
  stays paused,
  goes on when the default moves or `coreaudiod` restarts,
  and Play goes on at the same place.
  On Windows the audio service Audiosrv is identified by its process id when the output opens
  and once more when a loss is judged:
  a missing device while that process changed or the service is not running was not pulled out,
  so the music goes on when the output is back.
  An unreadable device list is unknown and pauses nothing on every system.
  Windows opens the concrete default endpoint by its own id and follows a later default change
  through Windows' own notification;
  when that notification cannot be registered,
  the player logs one warning and goes on without it.
  After an output is lost,
  the player waits a second before it opens another,
  and just before opening asks once more whether the old device is still listed;
  a headset pulled in that second pauses instead of playing on another output.
  Tried on Windows in a guest
  ([the record](../../../doc/audit/music-player-desktop-a-sound-output-and-a-stick-that-vanish-in-a-windows-guest-2026-12-25.md)):
  a service restart while playing and while paused and a default change while playing and while paused
  kept the music going with no message;
  quitting while the audio service is stopped ends the program within a fraction of a second.

A program that plays into a filter of its own,
such as EasyEffects,
stays linked to the filter when headphones behind it are pulled out,
so the player is not told.

#### Still to try on Windows and macOS

On each,
with a track playing and again while paused:

- Pull wired headphones from the jack.
  It pauses,
  the media panel shows it paused,
  and Play goes on over the speakers at the same place.
  Listen for sound from the speakers before the pause:
  on macOS the system moves the stream before it tells the player.
- Switch off Bluetooth headphones,
  and unplug a USB headset.
- Disconnect an HDMI screen that plays.
- Plug headphones in,
  and choose another output in the system's settings while the old one stays:
  the music goes on.
- Restart the sound system
  (Windows:
  the "Windows Audio" service;
  macOS:
  `sudo killall coreaudiod`):
  it goes on or recovers as before,
  and does not count as pulled out.
- macOS with wired headphones:
  whether they show as a device of their own,
  as the player assumes.

### A lost output

The player notices an output that goes away while it runs and opens one again by itself.

A pulled-out output pauses first ("A pulled-out output");
opening again works as here.

- Linux with PipeWire:
  the server stopping or restarting ends the connection,
  which the player notices.
  A sink that goes away is handled by the session manager,
  which moves the stream to another sink,
  or leaves it waiting until there is one.
  A waiting stream pauses with no error:
  while the track is to play,
  that counts as no output,
  nothing is opened for it,
  and it ends when the stream takes samples again.
  A stream made while there is no sink is refused ("no target node available"),
  which counts as a lost output.
- Windows:
  a change of the default device,
  or the device going,
  ends the stream.
- macOS:
  the stream follows the default device by itself,
  and ends when no device is left.
  It is silent for a moment while the player looks whether the old device is still there.
- ALSA:
  the stream ends when the device is disconnected.

The line under the track title says "No sound output" at once.
The samples decoded and not yet heard are kept,
so the next one goes on where the sound stopped
and the position stays true;
only what the system had already taken into its own buffer is lost.
The waits are the Android player's (`package/music-player/sound-output-recovery`):
the first attempt after one second,
then after waits that double to five seconds,
at once on a play,
a seek or a load.
A paused player keeps trying too,
so a player started without an output finds one without a press;
its waits grow on to one minute.
An output that is opened and lost before it takes a sample does not start the five seconds over.
No attempt is made while the lost output is still closing,
because the samples come back only then;
a close that takes long therefore lengthens no wait.
A load or a seek that finds the output lost before the player's loop did gives it up in the same way.

The sentence a person reads,
in the notification and in the window
(all three proposed,
not yet accepted by the owner):

- Linux:
  "No sound output.
  Start PipeWire or set up an ALSA sound card;
  the player goes on by itself."
- macOS:
  "No sound output.
  Connect or turn on speakers or headphones;
  the player goes on by itself."
- Windows:
  "No sound output.
  Plug in or turn on speakers or headphones;
  the player goes on by itself."

While the track is to play,
an output still away after five seconds is told once:
by a notification when nothing was pressed,
in the window when something was.
The notification is withdrawn when an output is open.
Each attempt runs on a thread of its own,
so one that hangs holds nothing;
no second attempt starts while it hangs.

`src/engine_real_sound_tests.rs` (ignored by default) plays through a private PipeWire server that it starts and
stops itself while the track plays;
it never uses the sound server of a person's session.
The ignored tests of `src/output_pipewire_private_server_tests.rs` and of `src/output_pipewire_tests.rs`
(`an_output_that_was_lost_opens_no_further_stream`) each start such a server too,
in a folder under `TMPDIR` short enough for a socket's name.
Run them with
`pants --no-pantsd export-codegen //package/music-player/desktop-app:test:sound`
on a machine with PipeWire's programs installed;
the `music-player-desktop-sound` push check runs the same task once a night when something it reads changed since its
last green night.

### When the folder goes away

The opened folder can be renamed,
or its drive detached or unmounted,
while the player runs.

Where the system announces an eject,
the player closes its files there,
reads no further folder of that drive,
and answers once nothing is open;
a folder being read counts as open,
and so does a look at a file's metadata,
which is waited for and refused while the drive is leaving.
A called-off eject goes on where it stood.

Once the drive or folder is gone:

- the list stays,
   with the lengths and peaks it had,
   and music held in memory (the playing track and the one read ahead) goes on;
- the line under the track title ends with a struck-out folder and "Folder not there",
   and nothing else moves,
   also after the person ejected the drive,
   when no notification is posted;
- choosing a track that is not in memory,
   or Next or Previous onto one,
   keeps the selection where it was and says "The folder “name” is not there right now.";
   no row is marked as unplayable;
- at the end of a track whose successor is not in memory,
   playback stops on that track;
- one notification "Folder not there" is posted and taken back when the folder is back:
   the player cannot tell a pulled drive from a lost share,
   so this counts as what came about by itself (D148);
- where playback stands is kept in `session.json` on this computer
   and written to the music folder when the folder is back.
   A player closed before that resumes from `session.json` at its next start,
   because that record is the newer one;
   the music folder's record stays as it was until the player next writes a place.

The folder is waited for as at a start with a missing folder.
When its drive is mounted under another path,
the folder is found there
([how the drive is found](#the-saved-folder-is-found-by-its-drive-not-by-its-path-alone)),
with its list,
its selected track and the place in the song.
Once it answers,
the list is compared with it,
and a file whose size and modified time are unchanged is not measured again.

The folder's own entry is looked at (`folder_presence.rs`,
on a thread of its own) when something hints at a loss:
the watcher reports an error or an event about the folder,
a file below it does not open,
read or write,
or a walk finds nothing.
A file that does not open is told as unplayable,
or as away,
only after that look.
Without a hint a playing player looks once a minute,
and a paused one never,
so a sleeping disk or a network share is not asked for nothing.

What the watcher reports on Linux,
measured with real mounts:
a rename,
removal or unmount of the opened folder is reported,
a rename of a folder above it is not.
From the sources of the `notify` crate,
not measured:
on Windows a rename of the watched folder is not reported,
while a removal or a failed read of the watch is;
on macOS a rename,
removal or unmount of the watched folder is.
No system reports a share whose far side stops answering.
A folder counts as gone when it does not answer as a folder,
or when it is empty and lies on another drive than before,
which is what an unmounted drive leaves at its mount point.
Every walk and every plan of changes checks this before it is applied too.
A folder emptied on its own drive is not gone.

A saved track that the list kept in the music folder does not hold,
because the list was not written yet or the file is newer,
is chosen once the walk has listed it.

The library and the true peaks follow the disk by themselves (D113);
no key,
button or menu row refreshes or re-analyzes.
The file watcher (the crate `monochromatic-debounced-folder-watch`,
[`package/debounced-folder-watch/core-rust`](../../debounced-folder-watch/core-rust/README.md),
told what to ignore by `src/folders_the_watcher_ignores.rs`)
reports what changed under the opened folder after a short quiet time:
the union of the paths its events named,
or "everything" when it lost events (an overflow of the kernel queue,
an error),
after each registration,
and when a folder is opened.
A watch the system refused is logged by the watcher and reports nothing.
Once a walk ends the player asks the watcher whether it was refused (`was_refused()`),
and one lasting notification says so when it was;
a later walk that finds the watch standing takes it back (`src/controller_watch_refused.rs`).
When the window gets the focus while the watch is refused,
the player registers the watch again and walks the folder again,
at most once a minute,
and not before ten times as long as the last walk took:
a walk of 1,000,000 files costs 10.6 s warm and 55 s cold,
as measured under "The window projection" here,
and the system refuses a watch above all for folders of that size.
Reads of a watched folder are not changes.
A refresh costs what changed,
not the size of the library:
the named paths are looked at with one `lstat` each and searched by binary search in the queue (`walk_order.rs`,
`change_plan.rs`);
a named folder has its direct entries compared with the queue's,
and a folder that is new or was recreated is read once.
Only an added or a removed file edits the list (in place,
without a new load);
a replaced file leaves the list alone and is measured again when its size or modified time differs from the cache.
Only "everything" walks and refreshes the whole library,
and so does a set of more than 100,000 distinct paths.
No rescan,
refresh or plain open asks the drive on the controller's thread,
which fills the audio ring:
a network drive or a sleeping disk can take minutes to answer.
One question at a time runs on a thread of its own (`folder_question.rs`),
and its answer comes back as a message (`controller_folder_questions.rs`),
applied to the queue as it stands then.
Changes reported meanwhile merge into one waiting change,
so a drive that hangs holds one thread however often the watcher reports.
A list that another step replaced meanwhile has the same paths asked again.
A finished walk of the whole folder is not made again for that:
it is compared with the newer list on a thread of its own (`walk_over_a_newer_list.rs`),
which keeps what was added or removed since the walk began.
Opening another folder drops the question with its folder,
and a thread still waiting then tells nothing more to the player or the cache.
The queue keeps the old folder's list,
which goes on playing,
until a plain open answers;
a row chosen among the new folder's scan batches is chosen once its list is installed.
The listings a refresh sweep reads,
the versions of files it could not decode
and the check that a measured file did not change are read on the sweep's or the measurement's thread,
and the music-folder worker compares the saved folder with the opened one.
Opening the track that is to play still happens on the controller's thread.
The rescan walk already reads each audio file's size and time for its folder listing,
so it sends those listings to the cache actor as each folder completes;
the actor compares them with its catalog,
updates only changed or new rows,
drops rows the walk no longer found,
and marks those paths for lock renewal and a new measurement.
No cached track is statted through the actor for an unchanged rescan,
and a file changed in place while the app was not running is noticed by the walk's listing differing from the cache's recorded listing,
it is measured again,
and the same comparison catches it when a rescan follows lost watcher events.
At most one refresh sweep runs;
requests that arrive meanwhile merge into one follow-up that covers their union
(`refresh_coalescer.rs`).
The refresh sweep shows no progress and decodes no file twice,
because the sweep of the load
and the refresh sweeps share the fingerprints they have taken.
A file that failed to decode has no stored result,
so it is tried again at the next library change,
whichever file changed (every refresh sweep also takes the small set of files recorded as failed),
and in every full refresh.
The engine marks each failed file even when the desktop already reported it.
A successful measurement or a successful open with a known peak clears the mark.
A peak left in the cache by a decoder that is no longer available cannot clear it.

The selected track follows its file (`controller_reload.rs`):
when the file that is playing is replaced,
the new file is opened first and swapped in at the same position (clamped to the new length),
the player keeps playing,
the peak and the gain are worked out again,
the seek bar takes the new length,
and no message is shown;
a replacement
that does not open yet changes nothing until the next event.
A paused selected track keeps its position when the new file has it
and starts again from zero when it does not.

A file that cannot be decoded is skipped by Next,
Previous and the end of a track,
and its row shows "Can't be played".
A click,
`Enter`,
a Search result or the menu Play on such a row does not skip it:
the row stays the selected row,
paused with nothing loaded,
and the next click on it tries to load it again (D128);
if the file decodes by then it loads and plays,
and the mark goes when a peak is measured for it.
For a file the player walked past by itself the window draws no message.
On Linux that report is one desktop notification titled "Cannot play a file",
whose text is "`name` can't be played."
(several files collapse to a count that names the first) (D122).
After the service accepts the warning,
restarting or reopening the folder keeps the same failure quiet.
A change in path,
file size or modification time,
or a successful recovery,
allows a new warning.
The player stores keyed hashes in `unplayable-notices.json` next to `session.json`,
keyed with the OS-keystore peak-cache secret when one is available.
Without that secret deduplication stays in memory.
The entries contain no names or tags.
If the file's metadata is unavailable or the record cannot be written,
the memory lasts only until exit.
Replacing content without changing any of those attributes can go unnoticed until a successful decode.
If no notification service answers,
one warning goes to the log and nothing else is shown;
the row mark is the only sign.
A file the person chose themselves
(a click,
`Enter`,
a Search result,
the menu Play or Play on a selected row) is answered in the window with "`name` can't be played."
each time,
and posts no notification (D148).
macOS and Windows post the same notification through the same crate;
where the system shows none
(macOS outside an app bundle or without the person's permission,
Windows with notifications turned off),
the row mark is the only sign.
When the selected file leaves the folder,
the row disappears,
playback stops,
the elapsed time resets,
a desktop notification "Track removed" names the file,
and the view moves to the neighboring folder if the folder on screen is gone.
When Undo puts back the song that was playing or chosen when it moved to the trash,
the song is chosen again at the second where it stopped and waits paused:
the line under the title,
the seek bar and the marked row show it,
and Play goes on from that second.
When Undo brings the file back under another name,
the row under the new name is chosen.
Undo of any other song leaves the chosen song and the music as they are,
and when the file cannot be put back nothing about the chosen song changes.
The menu,
the messages and Undo call the trash what the system calls it:
"trash" on Linux,
"Trash" on macOS,
"Recycle Bin" on Windows (`src/system_trash_name.rs`);
this README says "trash" for all of them.
Undo never replaces a file that has taken the old name.
On Linux and Windows,
Undo of Move to trash finds the file even when the library was opened through a symbolic link
(the folder is resolved before the comparison),
and says plainly when the file is no longer in the trash.
`Open folder` on Linux needs the desktop portal or `zenity`;
with neither,
a message says to install `zenity` or to start the player with a folder on the command line.

### What is told by the system

What came about by itself is a system notification and not a message in the window (D148).
What the person just did is answered in the window.

A state that lasts is posted once,
when it begins,
and taken back when it ends and when the player quits.
A quit waits half a second at most for the server,
so one that is slower then keeps the notification.
On Windows the player clears every standing toast of its own id while it quits.
On Windows a click on a notification body while another window covers the player asks the taskbar button for attention instead of bringing the player forward.
A dismissed one does not come back until the state has ended and begun anew.
It is posted without expiry,
as `resident` when the server offers buttons,
and with normal urgency,
so it does not break through Do Not Disturb.

- "No sound output":
  lasts until an output is open again.
- "True peaks are waiting for your keyring",
  with Unlock:
  lasts until the cache opens.
  While it waits,
  the keyring's line in Settings has Unlock too,
  which is the button on a server without `actions`.
- "Measuring again":
  lasts until the rows on screen are measured.
- "Folder not there":
  lasts until the folder is back or another one is opened.
- "New songs may not appear right away":
  lasts until a later walk finds the watch standing or another folder is opened.

A single event is posted with the server's expiry and left for the person to clear:
"Track removed" and "The last track couldn't be reopened".
The second is posted only at a launch whose last track has a sealed name that the keyring did not open
and that neither the folder's own record nor the saved hash of the track brings back.
Opening a folder never posts it.

The window keeps `sound-output-missing` and `keyring-waiting` in its model;
nothing draws them yet.
An unlock the person asked for that fails is answered in the window
("Your keyring is still locked" or "Your keyring isn't answering").

With no notification server,
or one that does not answer,
one warning goes to the log and nothing else is shown.
Nothing waits for the server on the controller's or the window's thread.
macOS and Windows post them too,
through the same crate;
[its page](../../desktop-notification/core-rust/README.md) says what each system needs before it shows one.

[The window side](src/ui_system_notices.rs) words the messages;
[the notifier](src/state_and_event_notification.rs) alone decides what is posted and taken back,
on the thread and server line of [the desktop notification crate](../../desktop-notification/core-rust/README.md).

### File details

Choose **File details** in a track menu to inspect that file while playback continues.
The [dialog](ui/file_details.slint) is one card for windows with and without a fold,
at most 840 px wide with 16 px margins,
keeps its filename and full folder path,
then one scrolling list of group headings and fact cells (D188).
Each cell shows its label and its value right below it,
both aligned to the start.
Cells stand in equal-width columns with a 16 px gap,
filled left to right then downwards,
with one to five columns chosen from the drawn width of `Encoder settings` at the system text scale.
Every group starts a new row,
a value too wide for its cell takes a full-width row,
long comments and lyrics span the full width,
and chapters show a narrow time column beside each title.
Duration,
Bit rate,
True peak and Playback level always keep their cell.
Use **Close**,
`Escape` or a click outside the dialog to dismiss it;
Up and Down,
PageUp and PageDown,
Home and End,
the wheel,
touch and the scrollbar move the list.
The list builds only the rows in view and cuts long texts into bounded paragraphs,
so a song with many tags opens without a long pause.
Long names and folders wrap and Close stays in view.

[The shared facts package](../../audio-file-facts/core-rust/README.md) reads the header,
tags,
picture descriptions and chapters once in the order of D188;
[the dialog's window binding](src/ui_file_details.rs) adds the file name,
folder,
size,
dates,
true peak and playback level.
The dates use the person's own time zone in the form `17 Mar 2024, 14:05`.
The playback level is how much the player turns the song down,
from the same true-peak decision playback uses,
and is `Not measured yet` before that decision exists.

The click starts the read on its own thread and the window keeps running.
The dialog opens when the facts arrive or after 120 ms,
whichever is first
([D188](../design/decisions.md#d188-file-details-shows-everything-there-is-about-a-song-2026-12-26t194800-0500)
records the measurement behind 120 ms).
When the facts arrive first the dialog opens with every row already there.
When the wait ends first it opens as tall as the window allows and says the file is being read,
then fills the rows without moving the card.
A second click on another song wins;
closing,
a new folder or a quit before it opens leaves no dialog opening later.
A late read belongs only to the dialog that requested it.
Marks from the background analysis and the playback level change only their own rows
and keep the scroll place.
[duration_probe.rs](src/duration_probe.rs) still supplies the library rows' lengths.

### Where a feedback message sits

The transient messages (`ui/overlays.slint`) are the Copy filename confirmation,
the Move to trash Undo,
and the errors.
A notice is its own kind (`FeedbackKind::Notice`),
so a plain confirmation or warning sits beside an Undo message rather than replacing it;
the pill order is Undo,
then notice,
then error.
They float over the list,
not in a bar of its own (D29 and D83):
content width,
left aligned,
and their bottom edge `Theme.feedback-owner-separation` (16 px) above the bottom edge of the list area they float over.
That edge is read from the layout rather than fixed,
because the two layouts own it differently.
On the folded layout the transport deck owns the window's bottom edge and takes its own content height,
so a message clears the deck's measured top edge and never covers the mode control;
the deck grows when the mode control takes more rows or the text size grows,
and a fixed offset would cover it exactly in those cases.
On the unfolded layout the message stays over the track pane,
whose bottom edge is the window's and whose track list owns it,
so the 16 px sits below the last row.
The overlay takes no part in either layout,
so a message appearing,
expiring or being dismissed moves neither the folder browser,
the track viewport nor the deck,
and `src/ui_overlay_placement_tests.rs` measures both gaps and those boxes around a message.

#### A message is never cut off

A message's card grows with its text.
At 100 percent one or two lines take the same 48 px card,
and every further line makes the card higher by one line,
upwards from where it sits.
At a larger system text size the message's least height is two and a half lines of its font,
so the card and the Undo button grow with it instead of cutting a line.
The text,
the warning glyph and the controls stand at the middle of the card's height.
Controls that do not fit beside the text go below it together,
at the end of their line.
In a short window the round button stands for the deck and a message stands above it.
A message too high for that room stops 8 px under the window's top edge.
A file name of more than 48 clusters and a line of more than 60 that another program or the system wrote
are cut in the middle with `…` (`src/shortened_in_the_middle.rs`),
so the end of the sentence stays;
the log keeps the whole text.
Several messages stacked in that smallest window can reach over the button.
`src/ui_message_fit_window_tests.rs` draws the longest messages with the software renderer at 900 by 600,
480 by 600 and 360 by 360,
and compares each drawn text box with the height its words take.

#### How long the pill stays

The Undo and notice pill stays for its own visible time,
which `visible_time_ms` in `src/ui_overlays_model.rs` sets:
the larger of 4 s and 2 s plus 60 ms for each character,
raised to 8 s for a message with an action or a long detail,
and never more than 15 s.
The error message keeps its own timing (D83).
While the user is on the pill that time stops (D8 as amended on 2026-12-04):
keyboard focus inside its `Undo` control or its dismiss control,
and the pointer anywhere over the card,
both hold the message,
and the whole visible time starts over once focus and the pointer have both left,
so a keyboard user who tabs to `Undo` near the end still has the whole time to read the pill.
Until that record the pill was hidden after its time whatever the user was doing.

`ui/overlays.slint` reports the two signals from the card itself:
its touch-area shield answers the pointer over the message text and the empty space,
the `Undo` and dismiss controls answer the part of the card each one covers,
and the two `FocusStop`s report focus through their own gained and lost handlers;
an error card reports focus and not the pointer,
so a message of either kind that holds the keyboard does not go by itself,
also while another window is in front.

When the control that holds the keyboard is destroyed (its message is dismissed,
acted on or replaced by one without it),
`src/ui_overlays_rows.rs` gives the keyboard back to the element it was on before the message,
or to the page's first stop;
Slint keeps no focused element by itself,
and then no key reaches the window.
Rows are matched by their message's id,
so a message that goes does not move the keyboard to another one.
The report reaches `wire_pill_hold` in `src/ui_overlays.rs`,
which holds the message with `FeedbackQueue::hold` and times it again with `FeedbackQueue::release`.
The stop lives on the queue's entry,
so a message that is dismissed,
expired or replaced takes its stop with it,
and a held message asks the expiry timer for no wake-up at all.

That stop has to survive the redraw the rest of the window does.
The overlay's list property holds one model for the window's lifetime,
and a projection rewrites only the rows whose message changed,
`reconcile_rows` in `src/ui_overlays_rows.rs` doing the writing,
because Slint's repeater drops every row of a list whose model is replaced:
`Repeater::model` in `i-slint-core` `src/model/repeater.rs` compares models by identity,
so a card built again starts with no hover and no focus.
Until that was fixed,
the analysis sweep's own projection left a held pill with nothing that could release it,
so it never expired at all,
and the sweep runs `src/ui_screen_throttle.rs` up to four times a second.
A card that starts drawing a different message reports its state again (`shown-id`),
so a message that replaces the pill the user is on is held too,
since the queue's entry for the new message starts unheld.

`src/feedback_tests.rs` pins the pause,
the restart and the untouched error message on exact clock values,
and `src/ui_interaction_window_tests.rs` moves a real pointer over the drawn card,
presses real `Tab` keys onto the pill's controls,
and reads the expiry the window scheduled.
Four of its cases run a projection between the signal and the leave:
a pill under the pointer and a pill holding focus must both expire,
one whole visible time after the pointer and the focus left;
the stop must survive three projections with the pointer still on the pill,
and a notice that replaces the pill under the pointer must be held too.

#### What colour the pill takes

The Undo and notice pill takes the theme's inverse roles
[D8 as amended on 2026-12-04](../design/decisions.md#d8-move-to-trash--delete-immediately-offer-undo-revised-2026-09-03)
chose:
`Theme.inverse-surface` as its fill,
`Theme.inverse-on-surface` for its text,
its glyph,
its dismiss icon and the dismiss control's hover and pressed layer,
and `Theme.inverse-primary` for the `Undo` label and the `Undo` control's hover and pressed layer.
`ui/theme.slint` builds the three out of roles the shared
[`theme-roles`](../theme-roles/README.md) crate already derives
(the scheme's on-surface,
the scheme's canvas and the other scheme's primary,
which is how the Android theme maps them),
so no colour is derived for the pill alone and the baseline literals stay the ones
`the_literals_in_theme_slint_equal_the_baseline_derivation` keeps equal.

The error message keeps `Theme.error-container` and `Theme.on-error-container` (D83).
Its text and its `Undo` label hold the AA floor the shared crate's
`src/theme_roles_tests.rs` already holds every other text pair to,
at rest and under the hover and pressed layers,
for every accent it sweeps.
The pressed layer is why the `Undo` control's layer takes the label's colour:
tinted with `Theme.inverse-on-surface` instead,
the pressed label fell below the 4.5 floor for some dark-scheme accents,
to 4.387 to 1 at worst (accent `#008758`).

The D117 focus ring around the `Undo` and dismiss controls takes `Theme.inverse-primary` near
and `Theme.inverse-surface` around it
([D117 as amended on 2026-12-04](../design/decisions.md#d117-a-focus-ring-is-only-a-ring-drawn-the-way-firefox-draws-it-but-hugging-the-element-2026-10-12)),
so it keeps the accent the ring carries everywhere else;
D117 records why `primary` fails the 3 to 1 ring test on the pill and `Theme.inverse-primary` passes.
The error card keeps the theme's `primary` and `on-primary` pair.
`src/ui_overlay_colours_tests.rs` reads the fill,
the text,
the action colour and the layer under the pointer on the `Undo` control from the drawn pixels in both schemes,
and `src/ui_focus_ring_tests.rs` reads the two ring bands on the Undo card and the error card.
Sampled in the running release build on 2026-12-04
(nested compositor,
1000 by 800,
accent `4E5E8B`,
keyboard focus moved onto each control with Tab):
the near band around the focused `Undo` and dismiss controls is `#BAC5EE` on the `#30323B` pill in light mode,
7.48 to 1,
and `#455481` on the `#E4E5F0` pill in dark mode,
5.91 to 1.

Unapproved and non-final:
agent rounds wrote this section,
and it stands open until the owner has checked it against the running app.

## Session

The session file also keeps `last_place`:
the newest track and place the player knows,
with the track by a hash of its path below the folder and no readable name.
It is written at exit and whenever a place is written or cannot be.
At a start and when the saved folder is opened again,
it wins over the music folder's record when it is newer,
which happens when the player was closed before that record reached a slow stick or share,
since closing does not wait for the drive.
The track is then chosen from the list the folder keeps,
or once the walk lists it.
Somebody who has the session file and guesses a file name can check the guess against the hash,
as with the record of folders that refused writes.

On exit the engine saves the Source Root path,
the selected track as a sealed relative path in `selected_sealed` when a cache secret is open,
the playback position and `position_written_at_nanos`,
which pairs that position with the library and track it belongs to and lets a start take whichever of the session and the music folder's listening state is newer for the same track,
with a clock set back still ordering the later write after the earlier one;
the playback mode,
and the two saved template texts to a JSON file under the platform config directory (`$XDG_CONFIG_HOME/musicplayer`
on Linux,
`~/Library/Application Support/dev.monochromatic.musicplayer` on macOS,
the roaming AppData config directory on Windows,
all resolved by the `directories` crate).
It deliberately does not save the queue or a current index:
the queue is re-derived from the Source Root,
so only the root and the chosen track need persisting.
The file also carries the four text sizes of the Text size setting,
the memory limit of the Memory for track levels setting as `memory_limit_mb`,
and the app's own volume as `app_volume_percent` (see those sections).
Because `run` executes on the host,
this is the real `~/.config/musicplayer`,
persisting naturally across runs.
On launch,
when no path argument is given,
a saved list in the music folder is shown at once and then checked by one walk.
A folder without one is walked while its rows are shown in batches.
Without a library in the folder,
the saved Source Root is walked while the keystore and the finished folders' time locks are tried.
When the music folder holds this device's listening state,
its track and its newer position are used and the start does not wait for the keystore;
without it the session file counts as before,
sealed or by its hash,
and a folder that cannot be written keeps the place there until a write succeeds.
The cache opens from the keystore or a lock,
the sealed saved track is resolved,
and it loads paused at its saved position while the rest of the folder fills in.
Without an opened cache the walk still rebuilds the queue,
and the saved place by hash is restored after it.
The walk rebuilds the queue from what is on disk now,
so files added,
removed,
or renamed since the last run self-correct without a stale entry surviving.
A command-line path takes precedence over a saved session.
A session file that names the saved track only in plain text,
as versions before 0.1.21 wrote it,
loads its folder,
position and other settings with no selected track.

Every change of `session.json` reads the file,
sets its own part and replaces the file with no other writer of the same player in between,
so a setting and the last track saved at the same moment are both kept.
The window hands its changes to a thread of its own,
which saves them in the order they were made,
so the window does not wait for the disk;
a quit waits for the last of them within the time it already gives,
and a change the disk has not taken by then is lost with the process.
This holds inside one running player.
Two players running at once use the same file and the same temporary file beside it,
so one can undo what the other saved.
A `session.json` that the system does not let the player read is not written over,
so nothing is saved until it can be read.
A file that holds text the player cannot parse is copied to `session.json.unreadable`
before the first change replaces it.

When the saved Source Root is missing or is no longer a directory,
the user's music directory is restored instead (carrying the saved settings but no selection),
so the queue is populated without playing.
The directory is resolved from `XDG_MUSIC_DIR`,
then the XDG user-dirs file,
then the `xdg-user-dir MUSIC` command,
then the `Music` folder inside the home folder (D95:
a library is always open),
taking the first of these that is an existing folder;
only when none exists does the window say that no folder is open;
running on the host,
these resolve directly,
so no bind-mount or `XDG_MUSIC_DIR` injection is needed.
On macOS the `directories` crate resolves `~/Music` directly,
and the `xdg-user-dir` step simply falls through (that command does not exist there).
On Windows the `directories` crate resolves the Music known-folder (`%USERPROFILE%\Music`) directly,
and the `xdg-user-dir` fallback is compiled out entirely (it is gated `#[cfg(unix)]`).

## Owner answers of 2026-11-10

- Asked how the music player's design pages should carry React (issue 1441),
  the owner answered at 2026-11-10T08:16:10-05:00:
  "Bundle everything".
  So React,
  ReactDOM and Babel come along,
  and the fonts switch to the shipped ones.
- Asked which of the two FLAC profilers to keep (issue 1464),
  the owner answered at 2026-11-10T08:16:10-05:00:
  "Keep only the Rust one (Recommended)".
  So `analysis/flac-bones.mjs` was removed,
  and the bench's `--bones` mode writes the profile side file through `truepeak_core::flac_bones_profile`.

## Why a folder cannot be written

`src/folder_write_failure.rs` gives the situation and the design's text after a real write to a folder failed.
The folder's library calls it after a write fails;
`FolderWriteNotifier` posts the notice as a system notification (D147)
and Settings shows the same line while the folder cannot be written.
It writes nothing itself and never calls `access`,
because the design says only a real write decides whether a folder can be written.

The module has a pure decision and a fact gatherer that reads the most on Linux:

- `gather_folder_write_failure_facts(folder, error, earlier_write_worked)` classes the write error on each system
by the standard library's `ErrorKind` (full drive or quota,
  read-only,
  refused) and `EIO` or `ERROR_IO_DEVICE`.
On Linux it also reads the file system and connection flags from `/proc/self/mountinfo`,
the device flags from `/sys/dev/block`,
the btrfs subvolume read-only flag,
the folder's owner,
the system's own error message and the class of the write error.
The package `mounted-volumes` reads that table and chooses the mount:
the one on top where mounts stack,
also where one mounted over a parent folder hides those below it.
A folder that vanished leaves its signs unknown.
- `decide_folder_write_failure(facts)` is the pure decision.
Every row of the Linux measurement is a test of this function in `src/folder_write_failure_tests.rs`.
It says only what the signs settle and falls back to `FolderWriteFailureSituation::AnythingElse` with the system's own reason when they do not.
The caller supplies `earlier_write_worked`,
which the three change situations need.
- `folder_write_failure_notice(folder, error, earlier_write_worked)` gathers the facts and decides the notice in one call.
- `FolderWriteFailureSituation::text(system_reason)` returns the design's words for a situation,
with the system's reason filled into the anything-else text.

`src/folder_write_notice.rs` turns a decided notice into the view the notification and the Settings line share.
`split_notice_text` separates the bold first line from the paragraph,
`is_prominent_situation` marks the three change situations (a drive that turned read-only,
a folder that could be written before,
a full drive),
`help_page_url` builds the address of the help page tagged with the app's release (`music-player-v<version>`),
and `notice_view` gathers the title,
body,
prominence,
help address and the title as the Settings line.

`src/folder_write_notification_logic.rs`,
`src/folder_write_notification_history.rs`,
`src/folder_write_notification.rs` post the message as a system notification (D147).
The title is the bold line and the text is the paragraph shown whole.
One action,
**Learn more**,
opens the release help page when the notification server lists the `actions` capability;
without that capability the text stands alone.
A folder and a situation are posted once,
and again only when the situation of that folder changes;
the remembered history holds keyed folder hashes and situation codes,
with no readable path,
and survives a restart.
The three change messages have normal urgency and the others low.
The notification action is heard for as long as the notification can be pressed,
and the listener thread ends when the notification closes.
When posting fails,
one log line without folder names is written and nothing appears in the window.
Posting happens on its own thread and never holds up the window,
the playing or the measuring.
On Linux the notification goes through `org.freedesktop.Notifications`.
On macOS and Windows the same crate posts it;
where the system shows none,
the Settings line is the only sign of a folder that cannot be written.
`FolderWriteNotifier::notify(folder, notice)` is the one posting function.
Its tests run against a private `dbus-daemon` and a recording server,
never the session bus.

`ui/folder_write_failure_notice.slint` holds only `FolderWriteNoticeSettingsLine`:
the one Settings line with the same title and link and no warning sign,
with its Learn more action at least 48 by 48 and growing with its label at a larger system text scale.
The in-window notice card and its two placements are gone.
`src/ui_folder_write_notice.rs` wires the Settings line's Learn more action to the opener
the notification's action uses:
`xdg-open` on Linux (the desktop's portal inside a Flatpak),
`open` on macOS
and the address handler of `rundll32` on Windows (not tried there),
each on a thread of its own.
The preview entry is gone too.

Unapproved and non-final:
the notification and the removed in-window notice were changed by an agent round,
and stand open until the owner or a later round has read them.

The Linux texts that were produced on a real system are present:
snapshot,
disk image,
shared folder,
drive connected read-only,
another account's folder,
anything else,
drive that turned read-only while in use,
folder that could be written before and a full drive.
The texts for a disc and for a card with its lock on stay out because a real disc and a real card were not produced;
those situations and the Android ones can be added to `FolderWriteFailureSituation` and `decide_folder_write_failure`.
On macOS and Windows the gatherer reads no mount,
device or owner sign,
so only the error and the earlier write decide:
a full drive (or used-up quota),
a drive that turned read-only,
a folder that could be written before,
and otherwise the anything-else text with the system's reason.
A snapshot,
a disk image,
a shared folder,
a drive connected read-only and another account's folder stay untold there,
and can be added in the same shape.

Unapproved and non-final:
an agent round wrote this section,
and it stands open until the owner has checked it.
bash-output-filter:
output passed the filter's 120000-byte bound,
forwarding 18094 bytes after it unfiltered
