# What the song list, folder picker and Search page do differently in the two apps, 2026-12-31

Unapproved and non-final.
This is **written by Claude**.
The record checks findings of the review of 2026-12-31 against the code of branch
`docs/music-player-what-the-two-apps-lists-do-differently` at commit `9b382d3c3a0`
(2026-12-31T12:33:53-05:00).
All entries are **read**:
no app was launched and no test was run.
`main` advanced after this branch forked,
so mends merged there are named and left out.
No code was changed and no judgement of better or worse is made.

## Being mended by others, named in one line and left alone

- The bar of the playing row:
  desktop draws a 4 px primary bar.
  See `package/music-player/desktop-app/ui/tracks.slint:389-399`.
  Android's bar is on `fix/music-player-android-app-the-playing-row-has-a-bar` and `main`.
- How many lines a name takes:
  desktop elides at one line.
  See `package/music-player/desktop-app/ui/tracks.slint:419-436`.
  Android's `Text` wraps,
  and D207 plus the line branches are mending both.
- The letters that follow the names:
  desktop's rail is an independent `Flickable`.
  See `package/music-player/desktop-app/ui/folders.slint:256-317`.
  D206 plus the two letters-follow branches are mending both.
- The playing song in Search:
  desktop reports it only to assistive technology.
  See `package/music-player/desktop-app/ui/search.slint:29-31`.
  The playing-result branches are adding one mark on both.
- The unplayable song's row:
  desktop writes `"Can't be played"` in the second line.
  See `package/music-player/desktop-app/src/ui_screen_rows.rs:157-197`.
  The Android branch `fix/music-player-android-app-a-row-says-it-cannot-be-played` and D122 mend it.
- Text that follows the system's size:
  desktop's track and folder sizes come from `TextSize` in fixed pixels.
  See `package/music-player/desktop-app/ui/text_size.slint:7-24`.
  D205 plus the `Sp` branch are mending the scaling.

## Claims that did not hold or were already mended, changed nowhere

- An old D126 sentence says desktop Search result rows expose no accessible role or label.
  That does not hold here.
  See `package/music-player/desktop-app/ui/search.slint:293-308`.
  The rows now carry list-item,
  label,
  description and a default action.
  Commits `d0d0604f9d5` and `5c1b2b1ea77` put them there.
- The old D17 wording says the picker filters to one letter.
  That does not hold here either.
  Both pickers show one scrolling list of all folders under letter headings.
  A rail tap scrolls to a heading.
  See `package/music-player/desktop-app/ui/folders.slint:148-158`.
  D125 already amended the decision.
- D205 to D211 are not in this branch's `package/music-player/design/decisions.md`.
  They live on `fix/music-player-what-the-review-of-2026-12-31-found`.
  Entries here cite only a decision in this branch or the device capability itself.

## Song list

1. **List and row roles in a screen reader** (read)
   - Desktop:
     the stop is a `list` named "Tracks",
     with the row count and delegated focus.
     Each track row is a `list-item` whose label is title plus second line.
     Its description says "Current track",
     and the default action plays it.
     See `package/music-player/desktop-app/ui/tracks.slint:261-270`.
     See `package/music-player/desktop-app/ui/tracks.slint:323-338`.
   - Android:
     the `LazyColumn` sets no list or collection semantics.
     Each row is a `Button` with state description "Current track".
     A subfolder header calls `heading()`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:520`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:846-871`
     and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:942`.
   - Why:
     **no reason in the device**,
     both ways side by side.
2. **Heading navigation in the lists** (read)
   - Desktop:
     neither a subfolder header nor a folder-picker letter heading sets a heading role.
     Both are plain `Text`.
     See `package/music-player/desktop-app/ui/tracks.slint:450-480`.
     See `package/music-player/desktop-app/ui/folders.slint:414-422`.
   - Android:
     a subfolder header and a letter heading each call `heading()`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:942`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:527`.
   - Why:
     **no reason in the device**.
3. **Font family and base list text sizes** (read)
   - Desktop:
     the window's default family is Inter Variable.
     Track title and folder name default to 14 px,
     and the folder heading to 20 px.
     The subfolder header uses the 14 px label size.
     See `package/music-player/desktop-app/ui/app_window.slint:5-7`.
     See `package/music-player/desktop-app/ui/app_window.slint:71-72`.
     See `package/music-player/desktop-app/ui/text_size.slint:9-15`.
     See `package/music-player/desktop-app/ui/tracks.slint:425-426`.
     See `package/music-player/desktop-app/ui/tracks.slint:459`.
   - Android:
     the Material theme supplies Roboto.
     Track title and folder name are 16 sp `bodyLarge`,
     and the heading is 22 sp `titleLarge`.
     The subfolder header is 14 sp `titleSmall`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTheme.kt:239`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:887-899`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:951`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:956`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:522-535`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:602-606`.
   - Why:
     **no reason in the device**.
     D143 records Inter Variable as the desktop app font and Android's normal text font as its own.
     See `package/music-player/design/decisions.md:5132-5141`.
4. **Track row and header heights** (read)
   - Desktop:
     fixed heights are 48 px for one line,
     72 px with a second line,
     and 54 px for a header.
     See `package/music-player/desktop-app/ui/tracks.slint:106-111`.
     See `package/music-player/desktop-app/ui/tracks.slint:143-145`.
   - Android:
     minimum is 48 dp,
     with 12 dp above and below the text,
     so the row grows with its lines.
     At default Material type the two-line row computes to 66 dp,
     not 72 dp.
     The header uses 16 dp top padding.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:140-163`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:187-195`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:207-215`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:929-941`.
   - Why:
     **no reason in the device**.
     The Android figure is computed from code and default type,
     not measured.
5. **Long-press timing for the track menu** (read)
   - Desktop:
     a left press starts a fixed 500 ms timer on the row.
     See `package/music-player/desktop-app/ui/tracks.slint:114-115`.
     See `package/music-player/desktop-app/ui/tracks.slint:340-374`.
   - Android:
     `combinedClickable` supplies `onLongClick`,
     so the platform touch-and-hold timeout decides.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:846-850`.
   - Why:
     **device capability:
     a finger's long-press timeout belongs to the platform**.
6. **Where the track menu is placed** (read)
   - Desktop:
     a right click or long press opens at the pointer position.
     The keyboard opens it 32 px in from the pane edge and 40 px below the row top.
     See `package/music-player/desktop-app/ui/tracks.slint:166-174`.
     See `package/music-player/desktop-app/ui/tracks.slint:340-375`.
   - Android:
     long press,
     secondary button and keyboard all anchor to the whole row's window bounds.
     The menu sits under the row,
     flips above near the bottom,
     and stays in the window.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:829-832`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:840`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:846-860`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/MenuAnchor.kt:89`.
   - Why:
     **no reason in the device**.
7. **Scrollbar in the track list** (read)
   - Desktop:
     draws the D22 `Scrollbar`,
     always visible and draggable with a 12 px grab zone.
     Touch input gets a fading 4 px bar.
     See `package/music-player/desktop-app/ui/tracks.slint:486-497`.
     See `package/music-player/desktop-app/ui/scrollbar.slint:1-4`.
     See `package/music-player/desktop-app/ui/scrollbar.slint:52-78`.
   - Android:
     the `LazyColumn` draws no scrollbar or scroll indicator.
     No scrollbar code appears in the Android player.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:520-534`.
   - Why:
     **decision D22** for the desktop bar.
     See `package/music-player/design/decisions.md:940-955`.
8. **Rows at a tablet hinge** (read)
   - Desktop:
     no fold position is read,
     so no row or text moves for a crease.
     See `package/music-player/desktop-app/ui/tracks.slint:302-481`.
   - Android:
     a row whose text crosses the tabletop band hops whole past the band.
     The strip opens at the end of the list,
     and rows after the crossing row shift.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:404-445`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:520-532`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:580-594`.
   - Why:
     **device capability:
     a fold of the device**,
     with D110 stating desktop knows of no crease.
     See `package/music-player/design/decisions.md:3282-3288`.
     See `package/music-player/design/decisions.md:3300-3314`.
9. **Waiting for an opening song** (read)
   - Desktop:
     a track row carries no opening state,
     only kind,
     title,
     line two,
     current flag and index.
     See `package/music-player/desktop-app/ui/tracks.slint:302-481`.
     See `package/music-player/desktop-app/src/ui_screen_rows.rs:30-50`.
   - Android:
     after 500 ms of an opening behind the playing row,
     the row shows a 12 dp circle.
     It sets state description "Opening" and is a polite live region.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:2241-2255`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:275-296`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:835-912`.
   - Why:
     **no reason in the device**.
10. **Empty and reading place of the track list** (read)
    - Desktop:
      shows the first-run pane at once,
      with "Reading your library" and its sentence.
      There is no spinner,
      and folder-only states offer "Open a folder".
      See `package/music-player/desktop-app/src/first_run.rs:34-77`.
      See `package/music-player/desktop-app/src/first_run.rs:188-221`.
      See `package/music-player/desktop-app/ui/first_run.slint:100-181`.
    - Android:
      stays blank for 500 ms,
      then shows a 20 dp progress ring with "Loading your library…".
      Its extra permission states offer "Allow access" and a folder.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:429-440`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:580-588`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:766-770`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:200`.
    - Why:
      **device capability:
      the Android media-library permission** for the extra states.
      The delayed notice and spinner are the platform's waiting treatment there.
11. **Key hint badges on the lists** (read)
    - Desktop:
      draws the Alt+1 badge over the folder names and the Alt+2 badge over the track list.
      See `package/music-player/desktop-app/ui/folders.slint:457-461`.
      See `package/music-player/desktop-app/ui/tracks.slint:499-503`.
    - Android:
      the attached-keyboard table leaves key hint badges and tooltips out.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:1-6`.
    - Why:
      **decision D106** (key hints are desktop discoverability).
      See `package/music-player/design/decisions.md:3016-3026`.
12. **Full text of a cut name on hover** (read)
    - Desktop:
      a cut title,
      header or folder name opens a `Tooltip` with the full text.
      See `package/music-player/desktop-app/ui/tracks.slint:419-436`.
      See `package/music-player/desktop-app/ui/tracks.slint:456-469`.
      See `package/music-player/desktop-app/ui/folders.slint:406-411`.
    - Android:
      no hover tooltip exists;
      the keyboard table leaves tooltips out.
      Names are plain wrapping `Text`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:1-6`.
    - Why:
      **device capability:
      a hovering pointer** on desktop,
      none on touch.

## Folder picker and letter rail

13. **Keyboard reach of the letter rail** (read)
    - Desktop:
      rail cells are pointer `TouchArea`s with radio-button semantics and no focus stop.
      The only keyboard stop is the names list.
      See `package/music-player/desktop-app/ui/folders.slint:256-317`.
      See `package/music-player/desktop-app/ui/folders.slint:329-348`.
    - Android:
      the rail is one keyboard focus stop with its own ring.
      Arrows,
      Home,
      End and page keys move the ring;
      a letter jumps and Enter activates.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:416-468`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:226-234`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:314-327`.
    - Why:
      **no reason in the device**;
      both platforms have a keyboard on the device.
14. **Style of the selected rail letter** (read)
    - Desktop:
      the current cell gets a 32 px `secondary-container` circle and primary text in regular weight.
      Unselected text is `on-surface-variant`.
      See `package/music-player/desktop-app/ui/folders.slint:295-303`.
    - Android:
      the current cell gets the circle,
      bold text and `on-secondary-container`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:549-580`.
    - Why:
      **no reason in the device**.
15. **Accented leading letters in the rail** (read)
    - Desktop:
      uppercases the first character as is,
      so a name starting with `Ö` gets its own `Ö` cell.
      See `package/music-player/desktop-app/src/folder_rail.rs:299-331`.
      See `package/music-player/desktop-app/src/folder_rail_tests.rs:237-244`.
    - Android:
      folds a decomposed Latin initial to its base letter,
      so that name joins the `O` cell.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/LatinInitial.kt:31`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:246`.
    - Why:
      **no reason in the device**;
      both use the rail's writing-system model.
16. **Folder name and rail roles in a screen reader** (read)
    - Desktop:
      names are a `list` named "Folders",
      with name count and delegated focus.
      Each name is a `list-item` with item index,
      selection state and "Current folder".
      Rail cells are `radio-button` with a checked state.
      See `package/music-player/desktop-app/ui/folders.slint:304-309`.
      See `package/music-player/desktop-app/ui/folders.slint:334-345`.
      See `package/music-player/desktop-app/ui/folders.slint:384-394`.
    - Android:
      names form a collection with row count and item info.
      Each name is a `RadioButton` with no "Current folder" description.
      Rail cells are `RadioButton`s in a selectable group.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:492`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:612-622`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:445-450`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:540-547`.
    - Why:
      **no reason in the device**.
17. **Selected folder reveal** (read)
    - Desktop:
      a changed current folder bumps `reveal-tick`.
      A selected name out of view is centered,
      while one already in view stays put.
      See `package/music-player/desktop-app/ui/folders.slint:127-132`.
      See `package/music-player/desktop-app/ui/folders.slint:172-199`.
    - Android:
      the names list keeps its place on a changed current folder.
      `FolderNamesScroll.show` returns when the row set is unchanged,
      so no scroll follows.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:234-246`.
    - Why:
      **no reason in the device**.
18. **Scroll to a tapped rail letter** (read)
    - Desktop:
      `request-scroll` sets `content-y` in one step to the heading,
      clamped to the end.
      See `package/music-player/desktop-app/ui/folders.slint:148-158`.
    - Android:
      `jumpTo` calls `animateScrollToItem` to the heading row.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:376-379`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:248-261`.
    - Why:
      **no reason in the device**.
19. **Very many folder names while they are prepared** (read)
    - Desktop:
      lists over 256 folders are built on another thread.
      The old list or a blank pane stays until ready,
      and the pane opens later at the current cell.
      See `package/music-player/desktop-app/src/ui_picker.rs:67-73`.
      See `package/music-player/desktop-app/src/ui_picker/ahead.rs:5-106`.
      See `package/music-player/desktop-app/ui/folders.slint:145-165`.
      See `package/music-player/desktop-app/ui/folders.slint:243-253`.
    - Android:
      up to 256 names lay out during composition.
      Above that,
      the opening cell's first-view names stand in while full rows lay out.
      The kept semantic place is restored once the rows arrive.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameRowsState.kt:46-54`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameRowsState.kt:180-260`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:382-401`.
    - Why:
      **no reason in the device**.
      D156 records the 256-folder and half-second choices for desktop.
      See `package/music-player/design/decisions.md:5720-5746`.
20. **What survives a new window size or a turned screen** (read)
    - Desktop:
      the track list carries its offset across the 600 px breakpoint.
      Search scroll is bound to host state.
      The folder picker writes `FolderLayout.scroll-y` but never reads it back.
      Its inactive pane collapses content height to 16 px.
      See `package/music-player/desktop-app/ui/tracks.slint:211-236`.
      See `package/music-player/desktop-app/ui/app_window.slint:230`.
      See `package/music-player/desktop-app/ui/app_window.slint:854`.
      See `package/music-player/desktop-app/ui/folders.slint:79-83`.
      See `package/music-player/desktop-app/ui/folders.slint:355-360`.
    - Android:
      route,
      query and picker flag use `rememberSaveable`.
      Folder names save cell key,
      name and pixel offset across width and recreation.
      The Search field saves text and caret with a guard.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:592-598`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:343-351`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:263-284`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1316`.
    - Why:
      **no reason in the device**.
      Android recreates the activity on rotation;
      desktop resizes its live window.
21. **Empty folder picker** (read)
    - Desktop:
      the picker is never opened when there are no folders.
      The rail's boundary line is hidden when the rail has no cells.
      See `package/music-player/desktop-app/src/ui_keys_player_page_actions.rs:145`.
      See `package/music-player/desktop-app/ui/folders.slint:319-327`.
    - Android:
      with no sections it composes an empty non-focusable box and keeps no focus request.
      It draws no rail.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:258-299`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderPickerPane.kt:335-338`.
    - Why:
      **no reason in the device**.

## Search page

22. **Spoken names of Back and Clear** (read)
    - Desktop:
      Slint speaks "Back" and "Clear".
      Its Rust model holds "Back to player" and "Clear search" without using them.
      See `package/music-player/desktop-app/ui/search.slint:180-182`.
      See `package/music-player/desktop-app/ui/search.slint:453-455`.
      See `package/music-player/desktop-app/src/search_page_model.rs:159`.
      See `package/music-player/desktop-app/src/search_page_model.rs:172`.
    - Android:
      the icon content descriptions use "Back to player" and "Clear search".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1405-1409`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1447-1455`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:127-137`.
    - Why:
      **no reason in the device**.
23. **Search result role and spoken action** (read)
    - Desktop:
      each row is a `list-item` labelled with name,
      kind and parent.
      It carries a current playing or paused description,
      item index and count,
      and an action.
      Rows live inside the query field's element and delegate focus from the field ring.
      See `package/music-player/desktop-app/ui/search.slint:198-211`.
      See `package/music-player/desktop-app/ui/search.slint:253-259`.
      See `package/music-player/desktop-app/ui/search.slint:293-308`.
      See `package/music-player/desktop-app/src/ui_search_model.rs:166-175`.
    - Android:
      each row is a `Button` with an announcement action label such as "Select track".
      Merged children hold the icon's kind word and the two text lines.
      The lazy list has no list or collection semantics.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1702-1725`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1777-1806`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:147-188`.
    - Why:
      **no reason in the device**.
24. **Search result keyboard model** (read)
    - Desktop:
      Up and Down move a result ring while typing focus stays in the field.
      Enter opens the ringed result,
      and Tab cycles only Back,
      field and Clear.
      See `package/music-player/desktop-app/src/keymap_bindings_table.rs:131-151`.
      See `package/music-player/desktop-app/src/ui_keys_focus_tests.rs:266-292`.
      See `package/music-player/desktop-app/ui/search.slint:505-514`.
    - Android:
      the keyboard table has no Search Up,
      Down or Open rows.
      The field's IME Search action is an empty callback.
      Result rows are ordinary focusable clickable nodes reached with Tab.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:180-247`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1422-1423`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1777-1784`.
    - Why:
      **no reason in the device**.
      D106 asks for Up,
      Down and Enter in Search,
      and both platforms take a keyboard.
      See `package/music-player/design/decisions.md:3004-3007`.
25. **Search status announcement to a screen reader** (read)
    - Desktop:
      the status headline is a polite live region while the field holds text.
      It is off for the empty-field invitation.
      See `package/music-player/desktop-app/ui/search.slint:570-573`.
      See `package/music-player/desktop-app/src/ui_screen_reader_search_message_window_tests.rs:65`.
    - Android:
      neither status line sets a live region or an accessibility announcement.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1495-1502`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1522-1620`.
    - Why:
      **no reason in the device**.
      D78 asks meaningful Search changes to be announced without stealing focus.
      See `package/music-player/design/decisions.md:2164-2185`.
26. **Status title and support line wrapping** (read)
    - Desktop:
      both status lines have fixed single-line heights and `overflow: elide`.
      See `package/music-player/desktop-app/ui/search.slint:560-583`.
    - Android:
      both are plain `Text` with no line limit and wrap inside the status column.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1495`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1544`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1602`.
    - Why:
      **decision D126** keeps one elided line on desktop while Android wraps.
      See `package/music-player/design/decisions.md:4189-4193`.
27. **Status and result room above the keyboard and system bars** (read)
    - Desktop:
      the Search page has no on-screen keyboard.
      Its status block scrolls only when the window is shorter than the block.
      See `package/music-player/desktop-app/ui/search.slint:521-532`.
    - Android:
      the cover status pads by the IME and navigation bar insets.
      The results pad by the same union;
      the inner page adds IME padding.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1171-1183`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1216`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1307`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1534`.
    - Why:
      **device capability:
      an on-screen keyboard and system bars**,
      with D126 recording it.
      See `package/music-player/design/decisions.md:4073-4091`.

## Checked and found the same in both apps

- Empty and no-result Search copy comes from the same five states and strings.
  See `package/music-player/desktop-app/src/search_page_model.rs:42-134`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:45`.
- Both hide Clear for an empty or whitespace-only query,
  including non-breaking space.
  See `package/music-player/desktop-app/src/search_page_model.rs:603-617`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:480-488`.
- Both clear Clear and the query on Back,
  and keep the query on a repeated Search shortcut.
  Both make Search a new empty visit each time it opens from elsewhere.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1364-1388`.
  See `package/music-player/desktop-app/src/search_page_model.rs:570-580`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SearchPageModel.kt:490-498`.
- Both draw a 72 px or 72 dp Search row,
  header and divider.
  Both use a 48 px or 48 dp Back and Clear target and a 48 px or 48 dp list row.
  See `package/music-player/desktop-app/ui/search.slint:76-93`.
  See `package/music-player/desktop-app/ui/search.slint:180-188`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:814`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:834`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1405`.
- Both virtualize the track list,
  folder names and Search results.
  See `package/music-player/desktop-app/ui/tracks.slint:119-145`.
  See `package/music-player/desktop-app/ui/folders.slint:142`.
  See `package/music-player/desktop-app/ui/search.slint:253-263`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPane.kt:577-612`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:324`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FolderNameList.kt:464`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:1623-1726`.
- Both hide folder counts and use the same rail sections and kana-row buckets.
  See `package/music-player/desktop-app/src/folder_rail.rs:306-332`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:24` and
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FolderRail.kt:136`.
