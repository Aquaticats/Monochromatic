# What the playback controls, header bars, menu, messages, first start and frame do differently, 2026-12-31

Unapproved and non-final.
This is **written by Claude**.
The record checks the code of branch
`docs/music-player-what-the-two-apps-controls-and-frame-do-differently`
at commit `bc53160ff75`
(2026-12-31).
All entries are **read**:
no app was launched and no test was run.
No code was changed and no judgement of better or worse is made.
The lists record
`doc/audit/music-player-what-the-lists-of-the-two-apps-do-differently-2026-12-31.md`
owns the track list,
folder picker and Search pages;
entries here name its numbers instead of repeating it.

## What the toolkits supply without a line in the app

- Desktop ships Slint 1.19.1
  (`package/music-player/desktop-app/Cargo.toml:43-101` and `:274-301`).
  Its compiler gives every `Text` the accessible role `text` and the text as its label
  (`i-slint-compiler-1.19.1/passes/lower_accessibility.rs`,
  `apply_builtin`).
  `Image` gets `image` and `TextInput` gets `text-input`.
  A `Rectangle`,
  `TouchArea`,
  `Flickable`,
  `FocusScope` or `PopupWindow` gets no role by itself.
  A `Text` is therefore readable without an app line,
  but only a component that sets `accessible-role` and `accessible-action-default` gives a button
  a role and a default action.
- Android ships Compose BOM 2026.12.00,
  Material3 1.5.0,
  Compose UI 1.13.1 and Foundation 1.13.1
  (`package/music-player/android-app/app/build.gradle.kts:503-510`).
  Material3 `Button`,
  `FilledTonalButton`,
  `FilledTonalIconButton`,
  `OutlinedIconButton`,
  `IconButton`,
  `TextButton` and `DropdownMenuItem` set role `Button` and a click action themselves
  (`material3-android-1.5.0` classes `ButtonKt`,
  `IconButtonKt`,
  `MenuKt`).
  Material3 `Slider` supplies `progressBarRangeInfo` and `setProgress`,
  and its `slideOnKeyEvents`
  moves the value by one percent with an arrow,
  ten percent with `PageUp` and `PageDown`,
  and to the ends with `Home` and `End`
  (`material3-android-1.5.0` `SliderKt` and `SliderKt$slideOnKeyEvents$2`);
  Compose UI maps `progressBarRangeInfo` to the Android seek-bar role.
  `LazyColumn` supplies `collectionInfo` with the item count,
  the scroll axis range,
  `scrollToIndex`,
  `indexForKey` and a traversal group
  (`foundation-android-1.13.1` `LazyLayoutSemanticsModifierNode` and `LazyListSemanticStateKt`).
  Compose `Dialog` marks its window `dialog` and its `Popup` marks its window `popup`
  (`androidx.compose.ui.window.AndroidDialog_androidKt`,
  `AndroidPopup_androidKt`);
  `Dialog` and `Popup` also own Back and Escape dismissal and outside-tap dismissal when their properties allow it.
  `clickable` supplies a click action,
  Enter and Space activation and a focus stop.
- The phone's Material theme uses the default Material 3 typography,
  Roboto;
  the desktop sets Inter Variable in `package/music-player/desktop-app/ui/app_window.slint:5-7`.
  Base type sizes that differ are in the lists record entry 3;
  the header pane titles use the same two tokens as that entry.

## Being mended by others, named in one line and left alone

- D205 text scaling and box growth are changing all sizes in this record from their present 100 percent values
  (`package/music-player/design/decisions.md:7484-7515`),
  so no entry here treats a fixed `px` or `sp` figure as permanent.
- D206 letter rail,
  D207 two-line names,
  the playing-row marks and their bar,
  the unplayable-row wording and the playing result in Search are covered in the lists record.
- D209 changes what Undo does after moving the playing song to trash,
  to choose it again paused
  (`package/music-player/design/decisions.md:7565-7582`);
  the present difference is left out.
- D210 records that a foldable PC is planned once a window system can report a fold
  (`package/music-player/design/decisions.md:7584-7599`);
  entries here state only the present gap.
- D208 "Open folder" has 16 on both sides in both apps today,
  so it is no entry.
- D211 and D213 make the desktop Slint screens the one source eventually
  (`package/music-player/design/decisions.md:7601-7699`);
  that is why these differences are worth listing now.
- The marks of the playing song,
  the tips and their colours named in the lists record's
  being-mended section get no entry here.

## Playback controls

1.  **Seek bar keyboard step** (read)
    - Desktop:
      Left and Right move the focused seek bar by five seconds;
      Home and End jump to the ends.
      See `package/music-player/desktop-app/ui/deck.slint:843-864`.
    - Android:
      Material3 1.5.0's slider moves an arrow by one percent of the duration and PageUp or PageDown by ten percent;
      Home and End jump to the ends.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:1143-1223`
      and the Material3 1.5.0 `SliderKt.slideOnKeyEvents` source.
    - Why:
      **no reason in the device**,
      both ways side by side.
2.  **Seek bar range and accessible action** (read)
    - Desktop:
      the focus stop is a slider whose value is the written time such as "0:03 of 3:20",
      with minimum 0 and maximum the length in seconds.
      It declares no increment,
      decrement or set-value accessibility action.
      See `package/music-player/desktop-app/ui/deck.slint:823-867`.
    - Android:
      the slider exposes a progress range from 0 to 1 with the time in its state description,
      and a set-progress action;
      one TalkBack scroll step moves by one twentieth of the song.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:1163-1212`
      and `:251-256`.
    - Why:
      **no reason in the device**.
3.  **Elapsed and total clocks in the screen reader** (read)
    - Desktop:
      both drawn clocks have `accessible-role: none`,
      because the seek bar already speaks the time.
      See `package/music-player/desktop-app/ui/deck.slint:704-726`.
    - Android:
      both drawn clock `Text`s stay in the accessibility tree,
      beside the slider that also states the time.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:1023-1031`
      and `:1224-1232`.
    - Why:
      **no reason in the device**.
4.  **Keyboard model of the playback mode control** (read)
    - Desktop:
      the four orders are one Tab stop,
      a radio group whose Left and Up or Right and Down keys select the neighbouring order and stop at the ends.
      See `package/music-player/desktop-app/ui/deck.slint:1275-1305`.
    - Android:
      each order is its own Tab stop and focusable `OutlinedButton`;
      Enter or Space selects the focused one,
      and no arrow changes the selection.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:1559-1635`.
    - Why:
      **no reason in the device**.
5.  **Screen-reader shape of the playback mode control** (read)
    - Desktop:
      one `radio-group` whose delegated focus reports the chosen order,
      with the four orders inside it as radio buttons.
      See `package/music-player/desktop-app/ui/deck.slint:258-272`
      and `:1280-1289`.
    - Android:
      the container reports a four-row,
      one-column collection,
      and each order is a radio button with its place and selected state;
      there is no radio-group role.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:788-807`
      and `:1585-1605`.
    - Why:
      **no reason in the device**;
      Compose supplies the collection and radio-button roles without an app line for the role itself.
6.  **Reaching the playing title and folder from the keyboard or a screen reader** (read)
    - Desktop:
      the two heading targets are pointer-only `TouchArea`s.
      They carry the button role,
      label and description,
      but no Tab stop and no `accessible-action-default`,
      so Slint offers no Click action on them.
      See `package/music-player/desktop-app/ui/deck.slint:598-642`.
    - Android:
      the two heading targets are clickable boxes in the Tab order,
      each with the full name as its text,
      a button role,
      a click action and an action label.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PairedHeading.kt:71-96`
      and `:150-182`.
    - Why:
      **no reason in the device**;
      D106 gives shortcuts to both actions on both platforms.
7.  **Words on the transport buttons when sound output is missing** (read)
    - Desktop:
      Previous,
      Play or Pause and Next each carry "No sound output" in their accessible description.
      See `package/music-player/desktop-app/ui/deck.slint:397`
      and `:937-940`,
      `:1022-1025`,
      `:1093-1096`.
    - Android:
      the line under the title says "No sound output";
      the three transport buttons have no such description.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:2070-2110`
      and `:1289-1310`.
    - Why:
      **decision D150** names the words on the desktop buttons and the line under the title;
      Android has the line alone.
8.  **The deck while switched off** (read)
    - Desktop:
      a translucent deck-coloured layer covers the whole deck with a not-allowed cursor,
      and every control refuses focus and pointer input.
      See `package/music-player/desktop-app/ui/deck.slint:1453-1462`
      and `:824`,
      `:937`,
      `:1022`,
      `:1093`,
      `:1280`.
    - Android:
      there is no cover layer;
      Material buttons and the slider take their disabled colours and states,
      while the heading and subtitle keep their usual colours.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:1627-1635`,
      `:1585-1590`,
      `:2125-2128` and `:2239-2246`.
    - Why:
      **no reason in the device**;
      D150 asks the controls to be switched off without naming either treatment.
9.  **When the round button's open deck takes or returns the keyboard** (read)
    - Desktop:
      opening the card moves the keyboard to Play once it arrives;
      Tab stays inside the card and wraps from the mode control to the seek bar;
      Escape closes it and returns the keyboard to the round button.
      See `package/music-player/desktop-app/ui/app_window.slint:893-896`
      and `package/music-player/desktop-app/ui/deck.slint:352-359`,
      `:843-847`,
      `:1290-1296`.
    - Android:
      opening the deck moves no keyboard focus,
      Tab can leave the open deck for the page behind it,
      and Escape or Back closes it without asking the round button to take focus back.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/DeckButtonStage.kt:293-318`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/DeckButtonState.kt:272-303`.
    - Why:
      **no reason in the device**.
10. **The back gesture on the open round-button deck** (read)
    - Desktop:
      no back gesture exists;
      Escape,
      a pointer press beside the card or a wheel turn closes the card.
      See `package/music-player/desktop-app/ui/app_window.slint:594-596`
      and `package/music-player/desktop-app/ui/deck_as_a_button.slint:258-264`.
    - Android:
      the system back gesture moves the deck toward the button as the finger travels,
      up to 30 percent of the way,
      and taking the gesture back returns it.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/DeckButtonStage.kt:234-249`.
    - Why:
      **device capability:
      a back gesture that follows the finger**,
      with D162 naming Escape and outside presses as the closing actions on both.
11. **What the round button says** (read)
    - Desktop:
      the accessible label begins "Playback controls.",
      then the status,
      album,
      track,
      mode,
      and the description is "Opens the playback controls".
      See `package/music-player/desktop-app/ui/deck_as_a_button.slint:260-283`.
    - Android:
      the content description begins with the track,
      or "No track",
      then the status,
      "Mode:",
      the mode,
      and "Opens the playback controls";
      its click action label is "Open the playback controls".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/DeckButtonModel.kt:200-210`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/DeckButtonStage.kt:294-315`.
    - Why:
      **no reason in the device**.
12. **Resizing or turning the phone with the short deck open** (read)
    - Desktop:
      a change of the short-window state closes the open deck and focuses the window's key scope.
      See `package/music-player/desktop-app/ui/app_window.slint:158-166`.
    - Android:
      the activity stores whether the window was short and whether the deck was open across a rebuilt activity.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/DeckButtonState.kt:230-255`.
    - Why:
      **no reason in the device**;
      the lists record entry 20 covers the lists and query,
      not this holder.
13. **Deck space next to the system bars** (read)
    - Desktop:
      the deck reaches the window edges,
      with no inset for a system bar or gesture area.
      See `package/music-player/desktop-app/ui/deck.slint:335-397`.
    - Android:
      the deck pads the navigation bar and horizontal system gestures.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:2174-2180`.
    - Why:
      **device capability:
      system bars and gesture areas**,
      with the lists record entry 27 covering the Search page.
14. **Scrollability of the deck** (read)
    - Desktop:
      the tall deck takes its full content height and does not scroll;
      only the short-window card scrolls when it is lower than the deck.
      See `package/music-player/desktop-app/ui/deck.slint:1465-1469`
      and `package/music-player/desktop-app/ui/deck_as_a_button.slint:181-194`.
    - Android:
      the whole deck is always inside a vertical scroll container.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:2174-2184`.
    - Why:
      **no reason in the device**.

## Header bars

Shortcut badges and tooltips on the header buttons are the same D106 difference as the lists record entries 11 and 12.
The 20 px against 22 sp pane-title size is the same base-size difference as the lists record entry 3.

15. **The word on the Open action** (read)
    - Desktop:
      the visible label and spoken name are "Open folder".
      See `package/music-player/desktop-app/ui/bars.slint:125-200`.
    - Android:
      the visible label and spoken name are "Open".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:315-323`.
    - Why:
      **decision D139** records the Android word "Open" and keeps it.
16. **The drawn shape of the Open action** (read)
    - Desktop:
      the labelled pill and the icon-only circle are 40 px tall or wide inside a 48 px target.
      See `package/music-player/desktop-app/ui/bars.slint:120-185`.
    - Android:
      the labelled tonal button and the icon-only tonal icon button fill their 48 dp minimum height or size.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:285-312`.
    - Why:
      **no reason in the device**;
      D208 settles the side padding on both,
      not the drawn height.
17. **Where the cover folder title is cut** (read)
    - Desktop:
      the title ends with an ellipsis at the end.
      See `package/music-player/desktop-app/ui/bars.slint:270-288`.
    - Android:
      the title keeps both ends with a middle ellipsis.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:240-262`.
    - Why:
      **no reason in the device**.
18. **Pane titles as headings** (read)
    - Desktop:
      the two unfolded pane titles are plain `Text`,
      which Slint exposes as `text`,
      not as a heading.
      See `package/music-player/desktop-app/ui/bars.slint:381-456`.
    - Android:
      both unfolded pane titles call `heading()`;
      a right pane title that is empty is omitted instead of leaving an empty heading.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:573-643`
      and `:662-703`.
    - Why:
      **no reason in the device**.
19. **The folder trigger when no folder can be picked** (read)
    - Desktop:
      the trigger stays enabled and focusable;
      activating it simply opens no picker when the library has no names.
      See `package/music-player/desktop-app/ui/bars.slint:257-320`
      and `package/music-player/desktop-app/src/ui_keys_player_page_actions.rs:138-161`.
    - Android:
      with no folder name the trigger is not drawn at all;
      when a name is shown without folders to pick,
      the trigger is disabled and its caret fades.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:522-560`
      and `:198-224`.
    - Why:
      **no reason in the device**;
      D104 makes the title the trigger and names neither empty-trigger treatment.

## Song menu and File details

Where the menu opens and how long a press takes are the lists record entries 6 and 5.

20. **Shortcut hints in menu rows** (read)
    - Desktop:
      each row carries its chord right-aligned and gives that chord as its accessible description;
      Play shows Enter,
      Start shuffle from here and File details show none,
      Show in file manager and Copy filename show Ctrl+Shift chords,
      and Move to trash shows Delete.
      See `package/music-player/desktop-app/ui/menu.slint:243-263`
      and `package/music-player/desktop-app/src/ui_menu_model.rs:102-118`.
    - Android:
      the rows show the access letter underlined only;
      no chord is drawn or described.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:580-610`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:151-226`.
    - Why:
      **decision D106** asks for the shortcut in every menu row;
      Android implements the access letters of D114 but not the D106 chord column.
21. **The menu's screen-reader grouping** (read)
    - Desktop:
      Slint has no menu role,
      so the card is one `groupbox` named with the song title
      and delegates focus to the ringed or first row;
      its rows are buttons with label,
      inline value,
      shortcut description and item index.
      See `package/music-player/desktop-app/ui/menu.slint:60-75`
      and `:251-263`.
    - Android:
      Compose's `Popup` marks the window `popup`;
      the heading is a plain `Text`,
      and each `DropdownMenuItem` gets the button role from Material3,
      without a named group,
      delegated focus or item index.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:452-458`
      and `:518-608`.
    - Why:
      **no reason in the device**;
      each toolkit supplies only its own popup and row roles.
22. **Where Up and Down stop in the menu** (read)
    - Desktop:
      the highlight stops at the first and last row.
      See `package/music-player/desktop-app/src/ui_keys_row_actions.rs:167-189`.
    - Android:
      the highlight wraps from the last row to the first and back.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/MenuRowFocus.kt:14-35`.
    - Why:
      **no reason in the device**.
23. **The ring when the menu opens from the keyboard** (read)
    - Desktop:
      a menu opened with the Menu key or Alt+Enter starts with its first row ringed;
      a pointer-opened menu starts with no ring,
      while accessibility focus still names the first row.
      See `package/music-player/desktop-app/src/ui_menu.rs:178-185`
      and `package/music-player/desktop-app/ui/menu.slint:72-73`.
    - Android:
      the popup starts with no active row whether opened by pointer or keyboard;
      only the popup surface takes focus.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:438-450`.
    - Why:
      **no reason in the device**.
24. **Menu width range** (read)
    - Desktop:
      the card is at least 280 px and grows with its rows,
      up to 360 px.
      See `package/music-player/desktop-app/ui/menu.slint:50-58`.
    - Android:
      the card is capped at 280 dp and has no lower width of its own.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:142-150`
      and `:457-461`.
    - Why:
      **no reason in the device**.
25. **Menu entrance animation and shadow** (read)
    - Desktop:
      the menu fades in over 120 ms and has a 1 px outline with no drop shadow.
      See `package/music-player/desktop-app/ui/menu.slint:55-63`
      and `:112-116`.
    - Android:
      the popup appears without an entrance animation and its Surface has a 3 dp shadow beside the 1 dp outline.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:452-508`.
    - Why:
      **no reason in the device**.
26. **How the File details dialog opens slowly** (read)
    - Desktop:
      the wait before the tall reading dialog is 120 ms.
      See `package/music-player/desktop-app/src/ui_file_details.rs:77-80`.
    - Android:
      the wait before the tall reading dialog is 150 ms.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:86-88`
      and `:156-162`.
    - Why:
      **decision D188** names 120 ms for the dialog (`package/music-player/design/decisions.md:6828-6867`);
      Android's 150 ms does not match that number.
27. **The dialog of a file that cannot be read** (read)
    - Desktop:
      it still shows the app-known File and Sound rows with their values as "Unknown" or "Not measured yet".
      See `package/music-player/desktop-app/src/ui_file_details_tests.rs:915-944`
      and `package/music-player/desktop-app/src/ui_file_details_cells.rs:160-215`.
    - Android:
      when no facts,
      size or modification time came back,
      it shows the name,
      folder and the sentence "Could not read the file."
      instead of the rows.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:462-493`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:424-461`.
    - Why:
      **no reason in the device**.
28. **The dialog's screen-reader frame and Close name** (read)
    - Desktop:
      the in-window card is a `groupbox` named "File details" described by the song name;
      the drawn title is hidden and the Close target is spoken "Close file details".
      See `package/music-player/desktop-app/ui/file_details.slint:241-246`
      and `:315-355`.
    - Android:
      Compose's `Dialog` marks the window as a dialog;
      the drawn "File details" title is a separate `Text`,
      and the Close button's word is "Close".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:221-230`
      and `:408-415`,
      `:558-576`.
    - Why:
      **no reason in the device**;
      Compose supplies the dialog marker without an app line.
29. **The File details dialog at a fold** (read)
    - Desktop:
      the card is centred in the window and knows of no fold,
      as D210 records.
      See `package/music-player/desktop-app/ui/file_details.slint:246-252`.
    - Android:
      with a vertical crease the dialog stands whole in the right half and keeps clear of the crease band;
      with a tabletop hinge its rows hop the band.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:231-280`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FileDetailsLayout.kt:191-220`.
    - Why:
      **device capability:
      a fold and its crease**,
      with D110 and D210 recording the desktop's lack of a fold.
30. **A copy filename confirmation** (read)
    - Desktop:
      a successful copy shows a notice "Copied ...".
      See `package/music-player/desktop-app/src/ui_menu.rs:376-382`
      and `package/music-player/desktop-app/src/ui_overlays.rs:252-270`.
    - Android:
      a successful copy writes only a log line and shows no message.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackActions.kt:188-209`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:1739-1741`.
    - Why:
      **no reason in the device**.

## Messages with Undo

31. **How long an Undo or error message stays** (read)
    - Desktop:
      the visible time is text dependent:
      at least 4 s,
      at least 8 s for an action or long detail,
      2 s plus 60 ms per character,
      capped at 15 s.
      See `package/music-player/desktop-app/src/ui_overlays_model.rs:142-153`.
    - Android:
      the pill and the error each use a fixed 4 s before any platform adjustment.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FeedbackQueue.kt:11-43`.
    - Why:
      **no reason in the device**;
      D8's amendment records both timings without equalising them
      (`package/music-player/design/decisions.md:490-509`).
32. **The system accessibility timeout on the pill** (read)
    - Desktop:
      no system timeout lengthens the message.
      See `package/music-player/desktop-app/src/ui_overlays_model.rs:142-153`.
    - Android:
      the pill asks `AccessibilityManager.calculateRecommendedTimeoutMillis` and follows a longer system timeout;
      the error message does not.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackHost.kt:240-315`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt:666-688`.
    - Why:
      **device capability:
      Android exposes a recommended timeout**;
      D8 as amended on 2026-12-04 asks Android to follow it.
33. **Wrapping and line cap of a message** (read)
    - Desktop:
      the message wraps to as many lines as its words need and the card grows upward;
      only a long name or line from another program is cut in the middle.
      See `package/music-player/desktop-app/ui/overlays.slint:62-79`
      and `package/music-player/desktop-app/ui/overlays.slint:160-190`.
    - Android:
      an ordinary message is capped at two lines with an ellipsis;
      keystore notices and the track-load error are exempt and show whole.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:189-198`
      and `:599-618`.
    - Why:
      **decision D83** asks for the two-line aim on Android
      (`package/music-player/design/decisions.md:2290-2304`);
      no decision caps the desktop card.
34. **An error card that holds the keyboard** (read)
    - Desktop:
      keyboard focus inside an error card stops its timer,
      as it does for a pill,
      and the keyboard returns when it goes.
      See `package/music-player/desktop-app/ui/overlays.slint:93-127`
      and `package/music-player/design/decisions.md:5696-5701`.
    - Android:
      only a pill reports in-use;
      an error card neither pauses on pointer hover nor on keyboard focus.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:500-560`.
    - Why:
      **decision D155** settles this for the desktop alone.
35. **What the dismiss control is called** (read)
    - Desktop:
      the dismiss control is spoken "Dismiss" for every kind.
      See `package/music-player/desktop-app/ui/overlays.slint:280-310`.
    - Android:
      its content description names the kind:
      "Dismiss message",
      "Dismiss Undo message" or "Dismiss notice".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:220-230`
      and `:655-680`.
    - Why:
      **no reason in the device**.
36. **The message card's insets and shadow** (read)
    - Desktop:
      a message sits 12 px from the pane or window side edges,
      and the card has no shadow.
      See `package/music-player/desktop-app/ui/app_window.slint:1150-1167`
      and `package/music-player/desktop-app/ui/overlays.slint:62-79`.
    - Android:
      a message sits 16 dp from the side edges and from the crease,
      and its container has a 3 dp shadow.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackPlacement.kt:245-268`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:424-432`.
    - Why:
      **no reason in the device**.
37. **A tap on the message text** (read)
    - Desktop:
      a pointer shield covers the whole card under its controls,
      so a tap on the message does not reach the track row it floats over.
      See `package/music-player/desktop-app/ui/overlays.slint:80-89`
      and `package/music-player/desktop-app/src/ui_interaction_window_tests.rs:330-360`.
    - Android:
      the error card has no pointer-input modifier over its text or empty space;
      only its action and dismiss controls consume taps,
      so a tap on the card body can hit a row underneath.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:562-580`.
    - Why:
      **no reason in the device**.
38. **A message near the system bars or in a short window** (read)
    - Desktop:
      the overlay keeps 16 px from the window bottom
      and stops 8 px from the window top when the room above the deck is too low.
      See `package/music-player/desktop-app/ui/app_window.slint:1150-1167`.
    - Android:
      its bottom keeps clear of the navigation bar,
      and its top stops at the status bar,
      coming down over the deck by whatever height is missing.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackPlacement.kt:178-198`
      and `:244-268`.
    - Why:
      **device capability:
      system bars that cover the edges**.
39. **Message fade-in** (read)
    - Desktop:
      a new card fades from transparent to opaque over 120 ms.
      See `package/music-player/desktop-app/ui/overlays.slint:70-81`.
    - Android:
      the surface appears at once with no entrance animation.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:562-575`.
    - Why:
      **no reason in the device**.

## First start and the page without music

40. **First-start words and sources** (read)
    - Desktop:
      with no folder open the page says "No folder is open" with "Open a folder";
      the desktop has no device-wide music library.
      See `package/music-player/desktop-app/src/first_run.rs:1-12`
      and `:201-221`.
    - Android:
      before the first permission question the page says "Choose your music"
      with "Allow access" and "Open a folder".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:200-218`.
    - Why:
      **device capability:
      Android has a device music library behind a runtime permission**;
      the lists record entry 10 already covers the delayed notice,
      spinner and extra permission states.
41. **Wording of a folder with no playable audio** (read)
    - Desktop:
      "No audio found in" puts the folder name on a new line,
      and the sentence says the player lists the audio files in it and its subfolders.
      See `package/music-player/desktop-app/src/first_run.rs:224-251`.
    - Android:
      "No audio found in {name}" is one headline,
      and the sentence says the chosen folder was checked completely and contains no supported audio files.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:281-291`.
    - Why:
      **no reason in the device**.
42. **Which folder and library failure states exist** (read)
    - Desktop:
      it separates a folder absent from its drive,
      a drive not answering,
      a system denial and two drives that fit one saved folder;
      the two waiting states draw no button because the folder opens by itself.
      See `package/music-player/desktop-app/src/first_run.rs:271-360`
      and `package/music-player/desktop-app/ui/first_run.slint:130-170`.
    - Android:
      a folder has no-audio,
      could-not-be-read and access-taken states;
      a device library has not-asked,
      declined,
      no-audio and unavailable states;
      every state offers "Open a folder".
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FirstRunState.kt:40-112`
      and `:242-290`.
    - Why:
      **device capability:
      desktop removable drives and system folder permissions against Android provider grants and a device library**,
      with D151 recording the Android permission rules.
43. **The empty-page words in a short window** (read)
    - Desktop:
      when a narrow window leaves less room between header and deck than the message needs,
      the headline and sentence move into the deck's empty title lines,
      without a button.
      See `package/music-player/desktop-app/ui/app_window.slint:208-218`
      and `:711-717`
      and `package/music-player/desktop-app/ui/first_run.slint:185-211`.
    - Android:
      the message stays in the list area and scrolls or pins its buttons;
      the deck never shows those words.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:556-755`.
    - Why:
      **decision D150** names the move into the controls on the desktop;
      Android does not carry it.
44. **How the empty-page message is marked to a screen reader** (read)
    - Desktop:
      the announcement is one `text` role live region holding title and sentence;
      the drawn headline and sentence are hidden,
      and no heading role is set.
      See `package/music-player/desktop-app/ui/first_run.slint:30-36`
      and `:40-76`,
      `:174-178`.
    - Android:
      the same words form a polite live region that also calls `heading()`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:670-692`.
    - Why:
      **no reason in the device**.
45. **Reading a library while an old list is shown** (read)
    - Desktop:
      while a folder is being read the first-run pane shows "Reading your library"
      even if names from before were still present.
      See `package/music-player/desktop-app/src/ui_overlays_model.rs:59-73`.
    - Android:
      the placeholder is built only when the queue is empty;
      a non-empty old list stays while the next load runs.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:2250-2255`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:393-411`.
    - Why:
      **no reason in the device**.

## Panes, window frame and Back

46. **System bar and edge padding around the frame** (read)
    - Desktop:
      the window frame is the operating system's,
      and the player adds no status,
      navigation,
      cutout or IME inset.
      See `package/music-player/desktop-app/ui/app_window.slint:31-39`
      and `package/music-player/desktop-app/ui/bars.slint:381-456`.
    - Android:
      the activity draws edge to edge;
      headers pad the status bar,
      the deck pads navigation and system gestures,
      the placeholder pads the navigation bar,
      and messages and dialogs keep clear of the bars and IME.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt:1046-1055`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:535-537`.
    - Why:
      **device capability:
      system bars and cutouts**,
      with the lists record entry 27 covering the Search page.
47. **Hairline seams on the cover** (read)
    - Desktop:
      the cover top row,
      list and deck are separated by their fills only;
      no 1 px seam element is drawn.
      See `package/music-player/desktop-app/ui/app_window.slint:604-705`.
    - Android:
      light mode draws an `outlineVariant` hairline between the top row and the list,
      and between the list and the deck;
      dark mode draws the same line in the canvas black.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:380-420`
      and `:531-580`.
    - Why:
      **decision D45** asks for the two cover seams;
      Android draws them and desktop does not.
48. **The gap between the folder browser and the unfolded deck** (read)
    - Desktop:
      the left pane's folder picker ends at the deck's top edge;
      no canvas gap sits between them.
      See `package/music-player/desktop-app/ui/app_window.slint:736-746`
      and `:798-810`.
    - Android:
      a 16 dp canvas-coloured gap stands between the folder browser and the docked deck.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:472-490`.
    - Why:
      **no reason in the device**.
49. **Reading order of the unfolded panes** (read)
    - Desktop:
      the tree order is left header and folders,
      right header,
      track list,
      deck,
      then Search and Settings last.
      See `package/music-player/desktop-app/ui/app_window.slint:727-836`.
    - Android:
      the traversal order is the left header and folder browser,
      the deck,
      the right header and track list,
      then the messages.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:455-505`
      and `:297-320`.
    - Why:
      **decision D39** chooses the Android pane order;
      the desktop has no pane-order decision and follows declaration order.
50. **Crease and hinge clearance of panes,
    deck and messages** (read)
    - Desktop:
      no fold position is read,
      so panes,
      deck and messages know of no crease or hinge band.
      See `package/music-player/desktop-app/ui/app_window.slint:67-70`
      and `package/music-player/design/decisions.md:3282-3288`.
    - Android:
      the left and right panes keep the crease clearance from D110 and E2,
      the deck and each message hop clear of a tabletop hinge band,
      and the top bars stay above the band.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:285-320`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackPlacement.kt:228-260`.
    - Why:
      **device capability:
      a fold,
      its crease and tabletop hinge**,
      with D110,
      E2,
      E3 and D210 recording the desktop's lack of one and the lists record entry 8 covering rows.
51. **The window title** (read)
    - Desktop:
      the title bar shows the playing track's cleaned title while playing,
      and "Music Player" otherwise.
      See `package/music-player/desktop-app/ui/app_window.slint:33-37`
      and `package/music-player/desktop-app/README.md:1645-1652`.
    - Android:
      the activity has the fixed application label "Music Player";
      it has no per-track window title.
      See `package/music-player/android-app/app/src/main/AndroidManifest.xml:50-55`.
    - Why:
      **device capability:
      the desktop window manager draws a title bar and Android has no window title bar**.
52. **Minimum window width** (read)
    - Desktop:
      the window refuses to shrink below 360 px wide.
      See `package/music-player/desktop-app/ui/app_window.slint:34-36`.
    - Android:
      the activity sets no minimum width;
      the available window size comes from the system and multi-window mode.
      See `package/music-player/android-app/app/src/main/AndroidManifest.xml:59-65`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:214-227`.
    - Why:
      **device capability:
      the desktop window minimum size against Android's system-managed window bounds**.
53. **Leaving a page with Back** (read)
    - Desktop:
      each page has its own Back arrow,
      and Escape leaves it;
      on the player Escape does nothing,
      while Ctrl+Q quits the app.
      See `package/music-player/desktop-app/src/keymap_bindings_table.rs:73-105`
      and `:259`.
    - Android:
      every page has a Back arrow and the system Back button or gesture also leaves it;
      on the player system Back leaves the activity.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:410-431`
      and `:2182-2185`.
    - Why:
      **device capability:
      Android's system Back and back gesture**.
54. **The open picker and the open menu on Back** (read)
    - Desktop:
      Escape closes the folded picker overlay and the track menu,
      and the player key scope closes the short deck first.
      See `package/music-player/desktop-app/src/keymap_bindings_table.rs:73-78`
      and `package/music-player/desktop-app/ui/app_window.slint:590-599`.
    - Android:
      Back and Escape close the folded picker,
      the track menu and the short deck through `BackHandler`,
      the popup's dismiss-on-back and `PredictiveBackHandler`.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:376-378`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:452-455`.
    - Why:
      **device capability:
      Android's system Back and back gesture**,
      with the gesture preview counted in entry 10.

## Keyboard shortcuts

The Search result keys are the lists record entry 24;
the seek bar and mode control keys are entries 1 and 4;
the menu keys are entries 20 to 23.

55. **Quit from the keyboard** (read)
    - Desktop:
      Ctrl+Q quits from any page.
      See `package/music-player/desktop-app/src/keymap_bindings_table.rs:259`.
    - Android:
      no Quit chord exists;
      system Back leaves the activity,
      as in entry 53.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:1-6`
      and `package/music-player/android-app/README.md:2248-2256`.
    - Why:
      **decision D106** lists Quit as desktop.
56. **The macOS chord map** (read)
    - Desktop:
      the macOS map has Command+comma for Settings,
      Command+L for reveal,
      and Command+Shift+left and right brackets for previous and next track.
      See `package/music-player/desktop-app/src/keymap_bindings_table.rs:144-182`.
    - Android:
      its table is limited to the Windows and Linux map,
      and README names the macOS map as left out.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:1-6`
      and `package/music-player/android-app/README.md:2248-2256`.
    - Why:
      **device capability:
      an Android keyboard has no Command key**;
      D106 gives the macOS map.
57. **Double Shift for Search** (read)
    - Desktop:
      two Shift presses and releases within 400 ms on the player page open Search.
      See `package/music-player/desktop-app/src/ui_keys.rs:416-445`
      and `package/music-player/desktop-app/src/double_shift.rs:1-120`.
    - Android:
      no double-Shift detector or chord exists;
      README names double Shift as left out.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/HostKeyboardModel.kt:700-910`
      and `package/music-player/android-app/README.md:2250-2256`.
    - Why:
      **no reason in the device**;
      D106 asks for double Shift on the player page.
58. **Ctrl+O on the unfolded screen** (read)
    - Desktop:
      the folder picker is already shown,
      so Ctrl+O moves the keyboard to its names list.
      See `package/music-player/desktop-app/src/ui_keys_player_page_actions.rs:111-129`.
    - Android:
      the picker chord is allowed only on the folded cover and does nothing on the unfolded screen.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/HostKeyboardModel.kt:751-769`.
    - Why:
      **no reason in the device**.

59. **A message or an open menu across a turned phone** (read)
    - Desktop:
      the window resizes in place,
      so a shown message and an open song menu stay.
      See `package/music-player/desktop-app/ui/app_window.slint:1150-1212`
      and `package/music-player/desktop-app/src/ui_overlays.rs:55-125`.
    - Android:
      the activity is rebuilt for the turned window;
      the route,
      query,
      picker flag and File details are saved,
      but the feedback queue is a field of the activity and the menu target is plain remembered state,
      so a shown message and an open song menu go away.
      See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt:681-687`
      and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:592-598`,
      `:1306-1310`.
    - Why:
      **no reason in the device**;
      Android recreates the activity on rotation and desktop resizes its live window,
      as the lists record entry 20 notes.

## Checked and found the same

- Both switch layout at 600 px or 600 dp:
  desktop at `width >= 600px`
  (`package/music-player/desktop-app/ui/app_window.slint:49-53`),
  Android below 600 dp for the cover
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:214-227`).
- Both use 56 px or 56 dp top rows,
  48 px or 48 dp targets,
  and the same top and end padding
  (`package/music-player/desktop-app/ui/bars.slint:105-241`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTopBars.kt:120-160`).
- Both draw the four playback orders in the same order with the same visible labels and spoken names,
  reserve the check mark's room on every segment,
  and animate the check with a 150 ms transition
  (`package/music-player/desktop-app/ui/deck.slint:1285-1435`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:781-845`,
  `:1385-1404`).
- Both use the 56 px or 56 dp round deck button at a 16 margin,
  with the same travel,
  grow and fade timings and the same four quarters
  (`package/music-player/desktop-app/ui/deck_as_a_button.slint:36-49`,
  `:100-117`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/DeckButtonModel.kt:20-73`).
- Both draw the same six menu actions in the same groups with the same labels,
  access letters,
  dividers,
  48 row target,
  12 radius,
  canvas fill and 1 px outline,
  and both act on the row chords while the menu is open
  (`package/music-player/desktop-app/src/ui_menu_model.rs:135-200`,
  `package/music-player/desktop-app/ui/menu.slint:30-120`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:100-130`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackMenuPopup.kt:542-610`).
- Both stack messages Undo,
  notice and error,
  with a 16 gap,
  24 radius,
  48 controls,
  16 start and 8 end padding and a polite live region
  (`package/music-player/desktop-app/ui/overlays.slint:24-70`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:99-177`,
  `:376-420`),
  and both use the same words "Moved <name> to trash" with "Undo" for the undo pill
  (`package/music-player/desktop-app/src/ui_menu.rs:400-425`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:210-224`).
- Both pause the Undo or notice pill while the pointer is over it or keyboard focus is inside it,
  and restart its whole time when both leave
  (`package/music-player/desktop-app/ui/overlays.slint:93-127`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:490-560`).
- Both hold an Undo message above an error message and a notice between them,
  D29's order
  (`package/music-player/desktop-app/src/feedback.rs:655-685`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FeedbackQueue.kt:45-62`).
- Both speak the seek bar as a slider named "Track position" with a time,
  hold the spoken time while a screen reader rests on it,
  and update it once on a jump or another song
  (`package/music-player/desktop-app/ui/deck.slint:674-692`,
  `:823-834`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TransportDeck.kt:1048-1075`,
  `:1167-1170`).
- Both show a warning glyph on the error card,
  with icon and words rather than colour alone,
  and both dismiss a menu on Escape and outside press
  (`package/music-player/desktop-app/ui/overlays.slint:132-160`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FeedbackOverlay.kt:586-598`).
- Both use D117 rings,
  drawn as a ring without fill,
  tint or size change
  (`package/music-player/desktop-app/ui/focus.slint:171-321`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FocusRing.kt:1-120`).
- Both File details dialogs cap their width at 840 and use 24 surface padding,
  the same row order and the same reading text
  (`package/music-player/desktop-app/ui/file_details.slint:192-260`,
  `package/music-player/desktop-app/src/ui_file_details.rs:77-80`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:90-98`,
  `:290-415`),
  apart from the waiting time and unreadable-file difference in entries 26 and 27.
- Both deck headings solve the folder and title into at most two lines,
  with the title at weight 700 and the folder at weight 500
  (`package/music-player/desktop-app/ui/deck.slint:477-550`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PairedHeading.kt:99-179`).
- Both empty pages draw a filled primary action with a button role and a 48 target,
  one custom drawn on the desktop and one Material on Android
  (`package/music-player/desktop-app/ui/first_run.slint:130-170`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackListPlaceholder.kt:723-751`).
- Every shared chord of D106 works on both:
  Ctrl+F,
  Ctrl+O on the folded cover,
  Ctrl+Alt+S,
  Ctrl+G,
  Space,
  Ctrl+M,
  Ctrl+Left and Ctrl+Right,
  Alt+Left and Alt+Right,
  Alt+Shift+Left and Alt+Shift+Right,
  Ctrl+Shift+1 to Ctrl+Shift+4,
  Ctrl+Home,
  Alt+Up and Alt+Down,
  Ctrl+Shift+G,
  Alt+1 and Alt+2,
  Ctrl+Shift+O,
  Ctrl+Z while Undo is offered,
  Escape,
  the list arrows,
  Home,
  End,
  PageUp,
  PageDown,
  Enter and letter jump,
  Menu and Alt+Enter,
  Delete,
  Ctrl+Shift+C and Ctrl+Shift+E
  (`package/music-player/desktop-app/src/keymap_bindings_table.rs:64-322`,
  `package/music-player/desktop-app/src/keymap.rs:266-360`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:174-247`,
  `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyboardMap.kt:470-850`).

## Claims that did not hold or that this branch contradicts

- The lists record entry 1 says the Android `LazyColumn` sets no list or collection semantics.
  That part does not hold on Foundation 1.13.1:
  `LazyLayoutSemanticsModifierNode` sets `collectionInfo` with the item count,
  a scroll axis range,
  `scrollToIndex`,
  `indexForKey` and a traversal group
  (`foundation-android-1.13.1` classes `LazyLayoutSemanticsModifierNode` and `LazyLayoutSemanticStateKt`).
  Its list rows still differ in role and label;
  entry 1's row claim is unchanged and is not repeated here.
- D188 names 120 ms before the tall File details dialog opens.
  Android waits 150 ms (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:86-88`).
  The difference is recorded in entry 26 and the code is unchanged.
- D205 to D212 are present in `package/music-player/design/decisions.md` on this branch;
  the lists record said they lived only on another branch,
  so that statement was true on the lists branch and not on this one.
