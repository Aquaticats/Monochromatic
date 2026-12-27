# Every user-visible state, and the gallery image that shows it

Unapproved and non-final:
this list was written by an agent from the two apps' source,
the owner has not read it,
and every exclusion it records is open until the round's report says otherwise.

D141 in [`design/decisions.md`](../../design/decisions.md),
the owner's answer of 2026-12-02T21:13:15-05:00,
asks the gallery for every user-visible state once,
on that state's main device,
in both colour schemes.
This document is the inventory that decision rests on:
one entry per state the two apps can put on screen,
with the image that shows it or the recorded reason it is not shown.

The list was read from the source,
not from memory of the app:
`desktop-app/ui/*.slint` and `desktop-app/src/` for the desktop,
`android-app/app/src/main/kotlin/` for Android.
Each entry names the file that decides the state.

The images are named `<platform>-<view>-<shape or setup>-<scheme>`,
and each view below is the `<view>` part of that name;
the full list of files,
their pixels and their crops is in [`captures.md`](captures.md).

## The desktop app

### The player page

The player is the route the app starts on (`ui/app_window.slint`,
`route` 0).
It draws one of two layouts:
the folded cover layout below 600 px and the unfolded two-pane layout at 600 px and wider (`unfold-width`).

- The two-pane library with the folder list,
  the folder rail and the deck:
  views `library`,
  `hints`,
  `mode-repeat`,
  `mode-shuffle-folder`,
  `mode-shuffle-all`,
  `paused`.
- The `wrapped` view shows a long folder and title sharing two lines with a middle cut in each name.
- The narrow window's player:
  view `player`.
- The player on the owner's ultrawide monitor,
  portrait monitor and at the smallest window:
  views `player` and `search` on each shape.
- The playing deck,
  which differs from the paused one in its Play/Pause control and in the elapsed clock:
  views `library` (playing),
  `paused`.
- The four selected modes of the mode control (`ui/deck.slint`;
  D106's `Ctrl+Shift+1` to `Ctrl+Shift+4`):
  view `library` shows In order,
  and `mode-repeat`,
  `mode-shuffle-folder` and `mode-shuffle-all` show the other three.
  The Shuffle segment carries the folder's name,
  so it also shows the middle ellipsis (D1).
- The folder picker,
  which on the narrow window replaces the track list:
  view `folders`.
- The empty library,
  which is the first-run pane over a folder that was read and holds no audio (`ui_overlays_model.rs`,
  `first_run_kind` → `FolderNoAudio`):
  view `empty`.

### The first-run pane's other states

`src/first_run.rs` declares five first-run screens.
The desktop shows three of them,
and `first_run_kind` in `src/ui_overlays_model.rs` decides which:

- The folder with no audio:
  view `empty`.
- No folder open:
  shown when no root is stored and the operating system's music folder is missing.
- Reading,
  while the open folder is still being read.

No folder open and Reading are excluded,
for one reason each:

- **No folder open**:
  the capture always opens a library,
  and a session with no root would have to hide the folder the task wrote.
  The state's copy is the same pane `empty` shows,
  with the "Choose a folder" action instead of the folder's name,
  so a reader sees its shape in `empty`.
- **Reading**:
  it lasts as long as the app takes to read the folder,
  which depends on the scan and the peak cache.
  The owner's exclusion of 2026-12-02 already keeps loading indicators out of the gallery for that reason.

The desktop never shows `Declined` or `SystemNoAudio`,
the two states that need a permission the desktop does not have;
they are shared with Android,
which shows both.

### The Search page

`ui/search.slint`,
`src/search_page_model.rs` and `src/ui_search_model.rs` draw one page with six states:

- Results over a query several titles and folders hold:
  view `search`.
- No results for a query the library cannot match (`SEARCH_NO_MATCH_PREFIX`,
  "No results for “"):
  view `search-none`.
- The prompt before a query is typed (`Search your music`).
- The scanning verdict,
  while a scan is running and nothing has matched yet (`SEARCH_SCANNING_TITLE`,
  `src/ui_search_model.rs`).
- The empty inventory verdict,
  when the library holds no tracks (`SEARCH_EMPTY_INVENTORY_TITLE`).
- The unavailable verdict,
  "Search is unavailable" (`SEARCH_UNAVAILABLE_TITLE`,
  D71).

The prompt is excluded:
it is the page before a reader has done anything,
and every Search image's own header already shows the field,
the Back control and the Clear control.
The scanning and empty-inventory verdicts are excluded for the reason the loading states are:
the first needs a scan in flight,
and the second is the empty library that `empty` already shows as a first-run pane.
The unavailable verdict is excluded because the desktop window never selects it:
`SearchState::Unavailable` comes only from `search_library` in `src/search_results.rs`
when its caller passes `available = false`,
and the one caller outside the tests (`src/ui_search_model.rs`) passes `true`.

### Settings, the template editor and the Licenses page

`ui/settings.slint`,
`ui/template_editor.slint`,
`ui/text_size_page.slint`,
`ui/memory_page.slint` and `ui/licenses.slint` hold the pages the Settings rows open.

- The `settings` view shows Templates,
  Playback,
  Appearance,
  Memory and About beside the track template editor.
- The `text-size` view shows the Text size page beside the settings list,
  with the four size steppers and Reset text sizes (D146).
- The `memory` view shows the Memory for track levels page beside the settings list,
  with a chosen whole-MB limit and Reset to Automatic active (D144).
- The narrow window's template editor page,
  which a Settings row opens when the window is too narrow for two panes (`route` 3,
  `src/ui_settings_pages.rs`,
  `open_template`):
  view `editor`.
- The two-pane Settings' right pane,
  which is the same editor,
  and it is in view `settings`.
- The editor over a library whose files all lie loose,
  where the Folder field reads "None for this track" (D137):
  view `template-none`.
- The editor with a mistake in the typed template,
  which the editor lists under the field,
  not captured,
  see below.
- The Licenses page,
  the third-party notices the app carries (`route` 4,
  `src/ui_licenses.rs`,
  `open_licenses`):
  view `licenses` beside the settings list.
- The Settings list with the Auto-play switch off,
  which is the app's other switch state,
  not captured:
  one switch position is the state a reader meets on a fresh install (D133 makes on the default),
  and the switch's two positions differ only inside a 52 by 32 px control.

The editor's mistake state is excluded because it needs a template the capture types character by character
into a field whose caret position decides the message;
the mistake text is documented in the Settings section of the README and every field,
its value and the preview are in view `settings`.
A capture would rest the image on where the caret happened to stop.

### The dialog and messages a track row opens

View `details` captures the scrollable File details dialog in `ui/file_details.slint`.
The session waits for the dialog's log line `file details shown` or `file details reading`,
then presses PageDown for view `details-scrolled`,
and closes it with `Escape` before the next shortcut.

`src/ui_overlays.rs` shows feedback near the bottom of the track pane (D83).
`src/ui_menu.rs` supplies the message text.

- The Copy filename notice,
  "Copied <file> to the clipboard":
  view `copy`.
- The Undo message after Move to trash,
  "Moved <file> to the trash",
  with its Undo action:
  view `trash`.
- An error message,
  which the same card draws with the warning glyph and the error role,
  not captured,
  see below.
- Two messages stacked,
  which the queue allows when a second message arrives before the first expires (`src/feedback.rs`,
  `display_rank` puts Undo above Error),
  not captured:
  it is a moment of two actions inside one message's visible time,
  and each message is shown on its own.

An error message is excluded because every error the desktop can show names a failure of the machine it runs on:
a trash the file system refused,
a clipboard the session does not have,
a file manager that is not installed.
None of those can be produced from the disposable library the gallery opens without planting a fault in it,
and a planted fault would make the image a picture of the fault rather than of the app.

### The track menu and the keyboard

- The track menu with its six rows,
  their access letters and the shortcuts that have one:
  view `menu`.
- The key hint badges,
  which a held modifier shows after 300 ms:
  view `hints`.
- The keyboard focus ring,
  which every list,
  button and field draws (D117),
  is in the images whose state holds the keyboard:
  `menu`,
  `copy` and `details` put it on the playing row through `Ctrl+G` and `Alt+2`,
  and `menu` also on the menu's own ring.
- The full-name tooltip a shortened row or folder shows on hover (`ui/name_tip.slint`,
  OV1),
  not captured:
  it needs a pointer held over one row,
  and it repeats text the rows already show,
  shortened.

### What the desktop draws outside its own window

- The window title,
  which follows the playing track,
  not captured:
  the nested compositor draws no title bar,
  the owner's recorded exclusion of 2026-12-02.
- The taskbar progress of the true-peak sweep on KDE,
  not captured for the same reason.
- The freedesktop progress notification the sweep falls back to,
  not captured:
  it is the platform's notification,
  not the app's window,
  and it is the same information the Linux job carries.

## The Android app

Android has one activity and five routes (`PlayerHost.kt`,
`PlayerRoute`):
the player,
Search,
Settings,
the template editor and the Licenses page.
The player route draws the deck on every setup,
so the gallery's `player` view is the playing library on a setup other than the main device
and `library` is the same screen on the main device.

### The player page

- The cover layout's library with a track playing:
  views `library` (main device) and `player` (the 360 dp phone,
  the Pixel 8 phone in landscape,
  the Fold's inner display and the Fold in tabletop posture).
  On the phone in landscape,
  the gallery's short window,
  the deck is a round button over the list (D162) until it is pressed;
  view `player` shows that round button with the track playing and view `deck-opened` shows the deck opened from it.
- The `wrapped` view on the cover display shows the long folder and title sharing two lines.
- The paused deck,
  whose centre control reads "Play" instead of "Pause" (`TransportDeck.kt`,
  `contentDescription = if (playing) "Pause" else "Play"`):
  view `paused`.
- The four mode segments (`TransportDeck.kt`,
  `modeLabelFor` and `modeAccessibleLabelFor`):
  view `library` shows In order;
  `mode-shuffle-folder` shows the Shuffle segment that carries the folder's name.
- The row menu of the playing track,
  opened by holding its row:
  view `menu`.
- The folder picker over the track list:
  view `folders`.
- The first-run states (`core/FirstRunState.kt`):
  the device library with the music permission refused,
  the device library with no audio,
  and a chosen folder with no audio.
  The first-run pane (`FirstRunPane.kt`) no longer exists:
  the app opens into the player and shows the message where the tracks would be (`TrackListPlaceholder.kt`),
  so the `empty` view is removed and none of the three states has a view.

### The pages and the Settings list

- Search with results:
  view `search`.
- Search with no results (`SEARCH_NO_MATCH_PREFIX`):
  view `search-none`.
- The Search prompt,
  its scanning verdict and its empty-inventory verdict (`core/SearchPageModel.kt`),
  excluded:
  the prompt is the page before a query,
  and the two verdicts are the loading and empty-library states the desktop list excludes for the same reasons.
- The unavailable verdict,
  "Search is unavailable" (`SEARCH_UNAVAILABLE_TITLE`),
  excluded:
  `searchStateFor` in `core/SearchPageModel.kt` picks it while the page has no search service
  (`PlayerHost.kt` passes `hasService = searchHost != null`,
  and the controller has no search host until the playback service has started),
  and `core/SearchService.kt` delivers it when ranking a query throws.
  The first is a moment of start-up,
  which the owner's exclusion of loading indicators covers,
  and the second is a fault,
  which the gallery does not plant for the reason the error messages give.
- The `settings` view shows the notice that the player reads Android's media library,
  templates,
  playback,
  Invert theme under Appearance,
  Memory for track levels under Memory,
  and Permissions above Licenses under About.
  Android follows the device's text size.
- The `permissions` view shows the Permissions page on the cover display,
  with an entry for each permission a person can give or take and its Allowed or Not allowed state (D152).
- The template editor page,
  which a Settings row opens:
  view `template-none` shows it over loose files.
- The `licenses` view shows notices on the cover and beside the settings list on the inner display.

### The dialog and messages Android shows

View `details` captures `FileDetailsDialog.kt` after the Close button appears and logcat holds `file details shown` or
`file details reading`.
The session swipes up for view `details-scrolled`,
then taps Close before continuing to the next view.

`FeedbackOverlay.kt` and `core/TrackFileMessages.kt` handle the transient messages.

- A successful Copy filename on Android shows no message at all (`PlayerHost.kt`,
  `attempt`,
  reports only a failure),
  so the desktop's copy notice has no Android counterpart and no Android view shows one.
- The Undo message after Move to trash:
  view `trash`.
- An error message (`TrackActionFailure`,
  `LoadFailure`),
  not captured,
  see below.
- The analysis progress notification (`AnalysisNotification.kt`),
  not captured:
  it is the platform's notification and it is replaced in place while the sweep runs,
  so it is the loading indicator the owner excluded.

An Android error message is excluded for the desktop's reason:
every one names a failure of the device or of the chosen provider (a route the grant does not cover,
a provider that refused a delete,
a missing file manager),
and a planted fault would make the image a picture of the fault.
View `trash` shows the overlay with its Undo action.

### The system's own surfaces

- The media notification,
  the media card the platform draws from the app's media session (`PlaybackService.kt`,
  `MediaSessionService`):
  view `notification`.
- The lock screen's media card,
  which is the same session drawn on the keyguard:
  view `lock-screen`.

Both card views are cropped to the card's own rectangle,
which the platform reports as one accessibility node whose description reads `<track> is playing from <app>`;
everything else on the shade or the lock screen is the platform's and is not kept.
The platform chooses the card background,
so the gallery takes one capture per surface,
in the light scheme,
which can already show a dark card;
the two dark-scheme captures were unlinked and are no longer taken.

- The notification shade,
  the lock screen and the status and navigation bars as whole surfaces,
  not captured:
  they belong to the platform,
  and they can carry a carrier name or another app's notification,
  which the capture rules forbid.
- The trash confirmation sheet the platform shows before a media-library delete,
  and the permission dialog the app asks with,
  not captured:
  they are the platform's dialogs,
  not the app's,
  and the capture confirms or refuses them so they never stand in a frame.
- The on-screen keyboard,
  not captured:
  it is a system surface,
  it covers half the page and it can carry a vendor's name;
  the capture closes it before every shot.
- The Android first-run states other than the refused one,
  not captured:
  "no audio in the device library" needs an empty library,
  and the folder-with-no-audio state needs a chosen empty folder,
  and both need the guest's library swapped after the pushed one,
  which is the same cost as the `empty` session and one more reshuffle of the device.
