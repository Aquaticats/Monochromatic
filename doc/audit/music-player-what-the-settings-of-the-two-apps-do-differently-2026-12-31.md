# What Settings, the template editor, File details, Licenses and Permissions do differently in the two apps, 2026-12-31

Unapproved and non-final.
This is **written by Claude**.
Owner acceptance,
rejection or edits:
none recorded yet.

In one sentence for a listener:
the desktop lets you set the sizes of four kinds of text and keeps the track-level memory setting on its own page,
while Android follows the phone's text size and keeps memory controls in the Settings row,
and both apps show the same file details,
notices and permissions with different spoken labels,
keyboard steps and spacing.
The record checks the code of branch
`docs/music-player-what-the-two-apps-settings-do-differently`
at commit `bc53160ff75716d23ac30f4dcc7d9269ef5c6fbd`
(2026-12-31T13:14:04-05:00).
All entries are **read**:
no app was launched,
no test was run,
and nothing was measured on a device.
The sources read are named beside each claim.
The toolkit defaults were read from the versions the apps resolve:
Slint 1.19.1 crates under
`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f`,
and Compose foundation 1.13.1,
material3 1.5.0 and ui 1.13.1 AARs from the Gradle cache,
with `javap -p -c` over their classes where no source jar was present.
No code was changed and no judgement of better or worse is made.

## Disagreements with the brief

- No disagreements with the brief.
- The brief asked that review claims be checked against the code,
  but carried no list of findings for these screens:
  the only review claim touching these screens was the lists record's item 1 claim about `LazyColumn`,
  which is the one recorded as not holding in the next section.

## What could not be done

- No app was launched and no test or device run happened,
  so every entry is read,
  not seen run.
- The Compose `foundation`,
  `material3` and `ui` source jars were not present in the Gradle cache;
  their behavior was read from bytecode with `javap -p -c`,
  not from Kotlin source.
- TalkBack and the platform screen reader were not observed live,
  and no reading or keyboard timing was measured.
- The mended items were read from this branch's decisions and the review-fix branch diff,
  not built.

## Being mended by others, named in one line and left alone

- System text scale (D205):
  the `Sp` table branch
  makes desktop text follow the system factor,
  so the fixed `px` sizes named here are read at 100%.
  See `package/music-player/desktop-app/ui/text_size.slint:1-24` on this branch.
- Names in every list take two lines at most (D207):
  the line branches mend the list rows;
  the Settings rows named here are not list rows.
- Tips and their colours:
  the `Tip` branch replaces `Tooltip` markup on Back and Reset and recolours tips,
  and gives the desktop template field its selected-text colours.
  See `package/music-player/desktop-app/ui/template_editor.slint:436-445`
  and the `fix/music-player-what-the-review-of-2026-12-31-found` branch.
- The marks of the playing song are on the lists and Search,
  not on these screens.
- The other review mends touch outside these screens:
  D206 changes the letter rail,
  D208 the Open folder button and D209 Undo,
  none of which these screens draw;
  D210 is named in entry 12;
  D211 changes how the screens are written,
  not what they show;
  D212 concerns Android's backup,
  not a screen.

## Claims that did not hold or were already mended

- The lists record,
  item 1,
  says Android's `LazyColumn` sets no list or collection semantics.
  That claim does not hold for Compose foundation 1.13.1 on this branch's Android app:
  `LazyColumn` carries `LazyLayoutSemanticsModifierNode`,
  whose `applySemantics` calls `SemanticsPropertiesKt.setCollectionInfo`
  with a `CollectionInfo` of one column and the total item count.
  See `androidx.compose.foundation.lazy.layout.LazyLayoutSemanticsModifierNode`
  and `androidx.compose.foundation.lazy.LazyLayoutSemanticStateKt$LazyLayoutSemanticState$1`
  in `foundation-android-1.13.1`.
  Its direct children still carry no `CollectionItemInfo`,
  and its rows are plain clickable nodes with no list role,
  so the item-side difference in the lists record stands.
  On these screens the `LazyColumn` is used only by File details and Licenses.
- The desktop README says `D132` keeps the platform wording of the Licenses supporting line,
  which matches the code:
  "Third-party notices" on desktop and
  "Open-source libraries used by this app" on Android.
  That difference is therefore a recorded decision,
  not an accident.
  See `package/music-player/design/decisions.md:4631-4634`.
- The brief carried no separate list of review findings for these screens to re-check,
  so nothing from the review is marked wrong here except the lists-record claim above.

## Already in the lists record, seen on these screens

These are the same differences,
named by their number in
`doc/audit/music-player-what-the-lists-of-the-two-apps-do-differently-2026-12-31.md`,
and are not repeated as new numbered entries.

- Heading roles (item 2):
  on Settings,
  the template editor,
  Licenses and Permissions,
  Android marks titles and section headings with `heading()`,
  while Slint 1.19.1 has no heading role and every desktop heading is a plain `Text`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1328`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1361`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:617`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:656`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:554`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:561`.
  See `package/music-player/desktop-app/ui/settings.slint:941`
  and `package/music-player/desktop-app/ui/template_editor.slint:558`.
- Scrollbars (item 7):
  desktop draws its D22 `Scrollbar` on Settings,
  Text size,
  Memory,
  the editor,
  Licenses and File details,
  and Android's scrolling columns and lazy lists draw none.
  See `package/music-player/desktop-app/ui/settings.slint:1674`
  and `package/music-player/desktop-app/ui/file_details.slint:304`.
- Key hint badges and hover tooltips (items 11 and 12):
  desktop puts a key badge and a tooltip on the editor's Reset to default,
  and tooltips on every Back target;
  Android's attached-keyboard table leaves key hint badges and tooltips out.
  See `package/music-player/desktop-app/ui/template_editor.slint:259-277`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:1-6`.
- Font family (item 3):
  desktop draws through Inter Variable,
  Android through Material's Roboto,
  at the same Material roles.
  See `package/music-player/desktop-app/ui/app_window.slint:72`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerTheme.kt:239`,
  which supplies only a color scheme and leaves Material 3's default typography.
- System bars and the on-screen keyboard (item 27):
  Android's Settings list,
  editor,
  Licenses,
  Permissions and File details pad for the status bar,
  navigation bar,
  IME and safe drawing;
  desktop has none of those bars.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:653-665`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:224-228`.
- What survives a turned screen (item 20),
  for these screens:
  desktop resizes a live window and keeps the open page,
  its selection,
  editor text and caret and scroll places;
  Android saves the route,
  the wide selection,
  the Settings scroll state and File details' scroll index and offset,
  and recreates the activity.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:592`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:672`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:168-171`.

## Settings and the pages under it

1. **Text size setting only on desktop** (read)
   - Desktop:
     Appearance has Invert theme and Text size;
     the Text size row opens a page with four steppers,
     10 to 32 px,
     and Reset text sizes.
     See `package/music-player/desktop-app/ui/settings.slint:1193-1330`.
     See `package/music-player/desktop-app/ui/text_size_page.slint:88-417`.
   - Android:
     Appearance has Invert theme alone,
     and text stays at the system size with no setting for four texts.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:904-924`.
   - Why:
     **decision D145** says Android has no Text size setting because it follows the device's font size,
     and D146 asks for the desktop page.
     See `package/music-player/design/decisions.md:5217-5253`.

2. **Memory for track levels:
   a page on desktop,
   controls in the row on Android** (read)
   - Desktop:
     the Memory row opens a Memory page beside the list or as a Back page;
     the page holds one stepper row and a Reset to Automatic row below it.
     See `package/music-player/desktop-app/ui/memory_page.slint:102-407`.
   - Android:
     the Settings row itself holds the title,
     supporting line,
     minus,
     number,
     plus and Reset to Automatic.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackLevelMemorySetting.kt:925-1060`.
   - Why:
     **decision D144** puts the desktop controls on a page and Android's controls in the row itself.
     See `package/music-player/design/decisions.md:5165-5215`.

3. **Memory number for a screen reader** (read)
   - Desktop:
     the number is a Slint `spinbox` named "Memory for track levels,
     N megabytes",
     with minimum 1,
     the device maximum,
     step,
     and default,
     increment and decrement actions.
     See `package/music-player/desktop-app/ui/number_stepper.slint:309-332`.
   - Android:
     the number at rest is a clickable node whose `contentDescription` is
     "Memory for track levels,
     N MB";
     it has no role,
     no range and no increment or decrement action.
     Compose's `clickable` adds the click action and merges children,
     but no role when none is passed.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackLevelMemorySetting.kt:1824-1885`.
   - Why:
     **no reason in the device**,
     both ways side by side.

4. **Tabbing onto the memory number** (read)
   - Desktop:
     Tab onto the number starts typing with the old number selected;
     the field shows a 2 px primary outline over the surface fill.
     See `package/music-player/desktop-app/ui/number_stepper.slint:313-340`.
   - Android:
     the number at rest takes focus,
     and stays at rest until Enter,
     Space,
     a tap or a digit starts editing;
     Tab alone does not open the field.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackLevelMemorySetting.kt:1815-1905`.
   - Why:
     **no reason in the device**,
     both platforms have a keyboard.

5. **Volume slider keyboard steps** (read)
   - Desktop:
     Left and Right move by 5 whole percent,
     Home is 0,
     End is 100,
     and Page Up and Page Down are not mapped to the slider.
     See `package/music-player/desktop-app/ui/settings.slint:787-800`.
     See `package/music-player/desktop-app/ui/settings.slint:379-388`.
   - Android:
     Left and Right move by 1,
     Page Up and Page Down by 10,
     and Material 3's own key handler gives Home and End the range ends.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AppVolumeSettingRow.kt:352-380`.
     See `androidx.compose.material3.SliderKt$slideOnKeyEvents$2` in `material3-android-1.5.0`.
   - Why:
     **no reason in the device**.
     D194 asks arrow keys to count percentages rather than places on the bar,
     and names no step size.
     See `package/music-player/design/decisions.md:7100-7124`.

6. **Where the volume slider reads 0% and 100%** (read)
   - Desktop:
     the first 12 px counts as 0% and the percentages run evenly from there to 100% at the right end;
     the right end has no end zone.
     See `package/music-player/desktop-app/ui/settings.slint:266-309`.
   - Android:
     12 dp plus the device's touch slop counts as 0% at the left end,
     and the same width at the right end counts as 100%.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AppVolumeSettingRow.kt:455-462`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/AppVolume.kt:52-62`.
   - Why:
     **device capability:
     a finger and the platform's touch slop**,
     recorded in D194 as the handle staying behind the finger.
     See `package/music-player/design/decisions.md:7104-7107`.

7. **Settings list role and position count** (read)
   - Desktop:
     the Settings list is one `list` named "Settings",
     with delegated focus and each row carrying its item index and the whole row count.
     See `package/music-player/desktop-app/ui/settings.slint:772-778`.
     See `package/music-player/desktop-app/ui/settings.slint:1040-1045`.
   - Android:
     Settings is a `Column` with `verticalScroll`;
     the scroll modifier supplies scroll semantics but no list or collection role and no item count,
     and its rows carry no item index.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:662-665`.
   - Why:
     **no reason in the device**.
     This is the same shape as item 1 of the lists record,
     on Settings.

8. **Keyboard focus in the Settings list** (read)
   - Desktop:
     the whole list is one focus stop;
     Up and Down move its ring,
     Home and End jump to the first and last row,
     and in the wide form moving the ring onto a template row selects it and swaps the editor at once.
     See `package/music-player/desktop-app/ui/settings.slint:800-820`.
   - Android:
     each row and control is a focusable node reached one by one with Tab or arrow keys;
     moving focus onto a template row does not change the wide selection or the right pane,
     and Enter,
     Space or a tap activates the row.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1098-1142`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:2471-2480`.
   - Why:
     **no reason in the device**,
     both platforms have a keyboard.

9. **Wide Settings pane names and reading order** (read)
   - Desktop:
     the left list and the right page are separate controls in one window,
     with no named pane landmark;
     Slint has no pane role and the page order is the child order.
     See `package/music-player/desktop-app/ui/app_window.slint:935-1100`.
   - Android:
     the wide page names its two panes "Settings list" and "Settings editor",
     makes each a traversal group,
     and gives them traversal indexes so TalkBack reads the whole left half before the right.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:570-600`.
   - Why:
     **no reason in the device**.

10. **Selected row state in the wide list** (read)
   - Desktop:
     the selected template or link row has "Current page" as its accessible description;
     other rows say no selected state.
     See `package/music-player/desktop-app/ui/settings.slint:1042`.
     See `package/music-player/desktop-app/ui/settings.slint:1560-1654`.
   - Android:
     rows in the wide form carry Compose's `selected` semantics true or false,
     which TalkBack speaks as the row's selected state;
     the label does not say "Current page".
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1098`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1432`.
   - Why:
     **no reason in the device**.

11. **What makes Settings two panes** (read)
   - Desktop:
     the window's own width decides at 600 logical pixels.
     See `package/music-player/desktop-app/src/settings_layout.rs:20-64`.
   - Android:
     `settingsIsWide` comes from `keyLayout`,
     which tests `LocalConfiguration.current.screenWidthDp` rather than the window width;
     `twoHalves`,
     used elsewhere,
     tests `LocalWindowInfo.current.containerDpSize`.
     In split screen the screen width can therefore ask for two panes in a narrow window.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:1837-1853`.
   - Why:
     **no reason in the device**.
     D110 says wide has the same condition as the player's two panes,
     and the player elsewhere reads the window's own width.
     See `package/music-player/design/decisions.md:3273-3305`.

12. **Settings panes and text at a crease** (read)
   - Desktop:
     the list takes 0.3636 of the width rounded,
     and the right pane takes the rest with its ordinary inset;
     the desktop reads no crease.
     See `package/music-player/desktop-app/src/settings_layout.rs:20-30`
     and `package/music-player/desktop-app/ui/app_window.slint:65-68`.
   - Android:
     with a vertical crease the panes are half the window each,
     and each pane's text keeps half of `max(7.5 mm, crease width)` clear of the centre;
     row text ends in an ellipsis before the band and the editor starts after it.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SettingsPaneSplit.kt:144-194`.
   - Why:
     **device capability:
     a fold or hinge the platform reports**,
     with D110 and E2 asking for the clearance and D210 recording that desktop knows of no crease.
     See `package/music-player/design/decisions.md:3273-3320`
     and `package/music-player/design/decisions.md:7584-7599`.

13. **Settings row text wrapping and cutting** (read)
   - Desktop:
     template and link rows cut title and supporting line to one line with an ellipsis;
     switch row title and supporting line wrap without a line cap and grow the row.
     See `package/music-player/desktop-app/ui/settings.slint:190-202`.
     See `package/music-player/desktop-app/ui/settings.slint:992-1032`.
   - Android:
     switch and link rows allow at most two lines for title and supporting line and end in an ellipsis;
     template rows keep a one-line supporting line and one-line title;
     rows grow from the 72 dp minimum with the text until those caps.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1109-1142`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1445-1452`.
   - Why:
     **no reason in the device**.
     D129 asks the switch row's title and line to wrap instead of being cut.
     See `package/music-player/design/decisions.md:4428-4432`.

14. **Permissions row supporting line** (read)
   - Desktop:
     "What the player may access".
     See `package/music-player/desktop-app/ui/settings.slint:1546`.
   - Android:
     "Music and notifications".
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:17`.
   - Why:
     **no reason in the device**.
     D152 does not settle this line.
     See `package/music-player/design/decisions.md:5561-5588`.

15. **Licenses row supporting line** (read)
   - Desktop:
     "Third-party notices".
     See `package/music-player/desktop-app/ui/settings.slint:1640`.
   - Android:
     "Open-source libraries used by this app".
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:112-117`.
   - Why:
     **decision D132** deliberately keeps each platform's own wording.
     See `package/music-player/design/decisions.md:4631-4634`.

16. **Header geometry and title start** (read)
   - Desktop:
     the Settings header is 64 px tall and starts its title 98 px from the edge;
     the embedded pages are 64 px tall with no Back target and no divider,
     and their title starts 24 px from the edge on Text size,
     Memory,
     Licenses and Permissions.
     See `package/music-player/desktop-app/ui/settings.slint:746-750`.
     See `package/music-player/desktop-app/ui/text_size_page.slint:217-221`.
     The same `root.embedded ? 24px : 98px` expression sets the title start on Memory,
     Licenses and Permissions.
   - Android:
     the unembedded headers start their title at 96 dp:
     a 56 dp Back target at 16 dp,
     then a 24 dp gap;
     the embedded pages have no Back target and start their title at 16 dp,
     through the shared `destinationHeader` padding.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:225-246`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:593-617`.
   - Why:
     **no reason in the device**.

17. **Template editor header height and divider** (read)
   - Desktop:
     the editor page header is 64 px tall in both forms and draws no divider.
     See `package/music-player/desktop-app/ui/template_editor.slint:140-156`.
   - Android:
     the narrow editor page uses a 72 dp header with a 1 dp `outline` divider under it;
     the embedded editor matches the well's 64 dp header with no divider.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:398-407`.
   - Why:
     **no reason in the device**.

18. **Read-only folder line in Settings** (read)
   - Desktop:
     draws the notice title on the canvas with no fill and a 48 px Learn more target;
     it stands above the Templates heading.
     See `package/music-player/desktop-app/ui/folder_write_failure_notice.slint:10-82`.
     See `package/music-player/desktop-app/ui/settings.slint:824-831`.
   - Android:
     draws the same title and link inside a filled `surfaceContainerHigh` rounded row,
     above the Templates heading,
     with a 48 dp link.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNoticeView.kt:239-310`.
   - Why:
     **no reason in the device**.
     D147 asks for the line and the link,
     not its fill.
     See `package/music-player/design/decisions.md:5255-5290`.

19. **Keyring waiting line and Unlock button in Settings** (read)
   - Desktop:
     shows a warning card above the list for a broken keystore,
     and for a locked keyring it shows the waiting line and an Unlock button that asks the system.
     Settings gives the keyboard back to its list when the button goes away.
     See `package/music-player/desktop-app/ui/settings.slint:842-925`.
   - Android:
     shows only the settings-only no-keystore line;
     Android's wrapping key needs no user authentication and has no waiting-for-keyring notice or Unlock button.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:748-770`.
     See `package/music-player/android-app/README.md:1886-1896`.
   - Why:
     **device capability:
     the desktop keyring can be locked and need the person,
     while Android's keystore key needs no user authentication**.

20. **Wide Settings and the desktop's editing focus keys** (read)
   - Desktop:
     on a wide window the template field is edited in the right pane:
     Ctrl+Enter applies and leaves,
     Escape leaves a field to the list or closes Settings,
     Ctrl+Shift+Backspace resets the template,
     and Escape in the template field returns to the list without closing Settings.
     See `package/music-player/desktop-app/src/keymap_bindings_table.rs:73-124`.
     See `package/music-player/desktop-app/README.md:2188-2214`.
   - Android:
     the wide editor field is a text field on the Settings page;
     system Back leads through the route rule,
     Escape is handled only for Search,
     the picker and the menu in the Android keyboard model,
     and the attached-keyboard table has no template editor chords.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/KeyBindings.kt:180-260`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:2182-2185`.
   - Why:
     **decision D106** gives desktop the template editor chords,
     and the Android table deliberately carries the phone-relevant subset.
     See `package/music-player/design/decisions.md:3000-3026`.

## Template editor

21. **Where Reset to default sits** (read)
   - Desktop:
     the button sits at the right end of the header in both forms,
     its room is reserved so the title never moves,
     and it is offered only while the text differs from the default;
     it has a key badge and a tooltip.
     See `package/music-player/desktop-app/ui/template_editor.slint:227-282`.
   - Android:
     the `TextButton` sits at the bottom of the scrolling page after the field rows,
     and appears only while the text differs.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:561-574`.
   - Why:
     **no reason in the device**.

22. **What the editor says while the typed text does not apply** (read)
   - Desktop:
     the Preview heading changes to "Preview of the last valid template";
     the kept note has a reserved 24 px line below the notes,
     so it appears without moving the field,
     and it says that the kept template shows no second line when that is so.
     See `package/music-player/desktop-app/ui/template_editor.slint:315-363`.
     See `package/music-player/desktop-app/src/template_editor_state/shown_values.rs:183-207`.
   - Android:
     the heading always reads "Preview";
     the kept note is added as a second note under the preview,
     appears and disappears with the mistake,
     and moves what is under it;
     it always reads "Rows keep the last valid template."
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:466-489`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:47-55`.
   - Why:
     **no reason in the device**.

23. **Preview rows while library measurements are not read** (read)
   - Desktop:
     the preview uses the open library's example tracks as soon as the library is not empty,
     with a measure where one is known;
     the source note is "From your library."
     or the empty-library note.
     See `package/music-player/desktop-app/src/ui_templates.rs:87-113`.
     See `package/music-player/desktop-app/src/template_editor_state/shown_values.rs:174-181`.
   - Android:
     while none of the example tracks has a measure,
     the preview shows sample tracks and the note
     "Track durations and peaks are not read yet.
     These are sample values.";
     once any example has a measure it switches to the library tracks.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PlayerHostModel.kt:296-324`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt:31-35`.
   - Why:
     **no reason in the device**.

24. **Mistake announcements** (read)
   - Desktop:
     each mistake line is an accessible polite live region,
     so a screen reader says it when it comes.
     See `package/music-player/desktop-app/ui/template_editor.slint:500-517`.
     See `package/music-player/desktop-app/README.md:3115-3121`.
   - Android:
     each mistake is an error icon and a `Text` row with no live region or announcement.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:788-806`.
   - Why:
     **no reason in the device**.

25. **Typing help signature** (read)
   - Desktop:
     the signature is drawn as one plain string in the body-small role.
     See `package/music-player/desktop-app/ui/template_editor.slint:519-548`.
   - Android:
     the argument under the caret is set bold inside the signature,
     as a second channel beside the description sentence.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:818-855`.
   - Why:
     **no reason in the device**.

26. **Field rows as one control for a screen reader** (read)
   - Desktop:
     each field row's texts are separate `Text` nodes,
     the inserted call's text is hidden from accessibility,
     and a sibling `FocusStop` is a button named "Insert " plus the call.
     See `package/music-player/desktop-app/ui/template_editor.slint:572-628`.
     See `package/music-player/desktop-app/ui/focus.slint:75-91`.
   - Android:
     the `ListItem` is clickable with the Button role,
     which sets `mergeDescendantSemantics`,
     so the row is one button carrying label,
     value and call together.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:859-901`.
     See `androidx.compose.foundation.AbstractClickableNode` in `foundation-android-1.13.1`,
     whose `getShouldMergeDescendantSemantics` returns true.
   - Why:
     **no reason in the device**.

## File details

27. **Waiting before the dialog appears** (read)
   - Desktop:
     waits 120 ms for facts,
     then opens tall with "Reading the file…" and fills the card later.
     See `package/music-player/desktop-app/src/ui_file_details.rs:77-80`
     and `package/music-player/desktop-app/src/ui_file_details_cells.rs:187-190`.
   - Android:
     waits 150 ms before opening tall with the same "Reading the file…" line.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:86-89`
     and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:155-161`.
   - Why:
     **decision D188** asks 120 ms,
     measured on the owner's library;
     Android's 150 ms differs from it.
     See `package/music-player/design/decisions.md:6870-6878`.

28. **An unreadable file** (read)
   - Desktop:
     the shared facts package is asked with no facts,
     and Sound and File still show their rows with "Unknown" where a value is absent.
     See `package/music-player/desktop-app/src/ui_file_details.rs:176-203`.
     See `package/audio-file-facts/core-rust/src/ordering.rs:91-124`.
   - Android:
     a missing facts object yields no groups,
     and the list shows "Could not read the file."
     after the folder line.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:471-482`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:424-431`.
   - Why:
     **decision D188** says Sound and File keep their rows and say "Unknown".
     See `package/music-player/design/decisions.md:6757-6764`.

29. **Creation date and modified date format** (read)
   - Desktop:
     shows Created when the filesystem gives it,
     and formats both dates with a zero-padded day such as `04 Mar 2024, 14:05` in the person's zone.
     See `package/music-player/desktop-app/src/ui_file_details.rs:213-222`.
     See `package/music-player/desktop-app/src/ui_file_details_text.rs:26-45`.
   - Android:
     leaves Created out because the provider does not give it,
     and formats the modified date without the leading zero such as `4 Mar 2024, 14:05`,
     always in English month names.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:405-441`.
     See `package/music-player/android-app/README.md:2010-2014`.
   - Why:
     **device capability** for leaving Created out,
     which D188 records as Android's case;
     the day padding has **no reason in the device**.
     See `package/music-player/design/decisions.md:6826-6828`.

30. **The folder line** (read)
   - Desktop:
     shows the full folder path of the file.
     See `package/music-player/desktop-app/src/ui_file_details.rs:314-315`.
     See `package/music-player/desktop-app/README.md:3905-3908`.
   - Android:
     shows the parent part of the library display path,
     or "Library root" for a top-level track;
     a provider URI is not a filesystem path.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:583-586`.
   - Why:
     **device capability:
     Android storage providers give display paths and opaque URIs,
     not a filesystem path**.

31. **Moving the facts list and closing the dialog by keyboard** (read)
   - Desktop:
     Up and Down,
     Page Up and Page Down,
     Home and End,
     the wheel,
     touch and the scrollbar move the list;
     Escape,
     Return and Space close the dialog,
     and Tab and other keys stay in it while it is open.
     See `package/music-player/desktop-app/ui/file_details.slint:222-236`.
     See `package/music-player/desktop-app/README.md:3912-3926`.
   - Android:
     the `LazyColumn` has no scroll key handler and the page has no key handler;
     Close or system Back dismisses the dialog.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:418-572`.
     See `package/music-player/android-app/README.md:2016-2024`.
   - Why:
     **device capability** for system Back as the dismissal,
     and **no reason in the device** for the missing list scroll keys.

32. **Dialog role and spoken title** (read)
   - Desktop:
     the card is a `groupbox` named "File details" whose description is the song's file name;
     the drawn title and file name add no second accessible text,
     and the Close button is named "Close file details".
     See `package/music-player/desktop-app/ui/file_details.slint:240-268`.
     See `package/music-player/desktop-app/ui/file_details.slint:342-360`.
   - Android:
     Compose's `Dialog` marks its layout with `dialog()` semantics by itself;
     the title "File details" and the file name are ordinary texts in the list,
     and the `TextButton` says "Close" with no song name in a dialog description.
     See `androidx.compose.ui.window.AndroidDialog_androidKt` in `ui-android-1.13.1`,
     where `Dialog$lambda$2$0$0$0$0` calls `SemanticsPropertiesKt.dialog`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:410-570`.
   - Why:
     **no reason in the device**.

33. **Dialog surface colour,
    radius and border** (read)
   - Desktop:
     the card is the canvas colour,
     with 24 px corners and a 1 px `outline-variant` border.
     See `package/music-player/desktop-app/ui/file_details.slint:249-258`.
   - Android:
     the surface uses Material 3's `AlertDialogDefaults.shape` and `containerColor`
     with zero tonal elevation.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:396-407`.
   - Why:
     **no reason in the device**.

34. **Fact value and file name weights** (read)
   - Desktop:
     fact values are drawn at weight 600 and the file name at weight 700.
     See `package/music-player/desktop-app/ui/file_details.slint:104-137`.
   - Android:
     fact values are `bodyMedium` at `FontWeight.Medium` (500),
     and the file name uses `titleMedium`'s own weight.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:580-608`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:430-442`.
   - Why:
     **no reason in the device**.

35. **Dialog at a fold or hinge** (read)
   - Desktop:
     the dialog is centred in the window,
     at most 840 px wide with 16 px margins,
     and reads no fold.
     See `package/music-player/desktop-app/ui/file_details.slint:233-255`.
   - Android:
     with a vertical crease it stands whole in the right half clear of the crease band;
     with a horizontal hinge it covers both halves while title,
     rows and Close hop past the band;
     a fold change moves the dialog and restores the scroll place.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/FileDetailsDialog.kt:224-287`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FileDetailsLayout.kt:165-210`.
   - Why:
     **device capability:
     a fold or hinge**,
     with D188 asking for that placement and D210 recording desktop knows of no crease.
     See `package/music-player/design/decisions.md:6796-6804`.

## Licenses

36. **About Slint attribution** (read)
   - Desktop:
     draws Slint's `AboutSlint` widget in a 112 px band under the header in both forms;
     the widget shows the Slint logo and version and opens slint.dev when clicked,
     and Slint's compiler gives the logo an accessible label.
     See `package/music-player/desktop-app/ui/licenses.slint:175-181`.
     See `i-slint-compiler-1.19.1/widgets/common/about-slint.slint:6-33`.
   - Android:
     the page has no Slint attribution band.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:348-372`.
   - Why:
     **decision D132**:
     the desktop page carries the widget Slint's license asks for;
     Android uses Compose and has no Slint widget to attribute.
     See `package/music-player/design/decisions.md:4640-4660`.

37. **Notices heading** (read)
   - Desktop:
     draws a "Notices" heading between the attribution band and the notice list.
     See `package/music-player/desktop-app/ui/licenses.slint:183-194`.
   - Android:
     the notice list starts directly under the header with 8 dp top padding and no heading.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:474-486`.
   - Why:
     **no reason in the device**.

38. **Loading and failure states** (read)
   - Desktop:
     the notices are compiled into the binary and the line model is built synchronously when the page opens;
     there is no spinner,
     no loading words and no failure message.
     See `package/music-player/desktop-app/src/ui_licenses.rs:142-185`.
   - Android:
     reads the APK asset on an IO thread and shows a spinner with "Loading licenses";
     on failure it shows "The license notices could not be read from this app.
     Every release also lists them in a file next to the app."
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:375-425`.
   - Why:
     **decision D132** records Android's spinner and failure message;
     desktop's embedded notices need neither.
     See `package/music-player/design/decisions.md:4670-4677`.

39. **How the notice text is laid out** (read)
   - Desktop:
     every line of the notice text is one wrapping `Text` in the body-small role,
     in the window's Inter Variable font,
     with blank lines kept as paragraph gaps;
     there is no monospace face and no heading styling.
     See `package/music-player/desktop-app/ui/licenses.slint:157-174`.
     See `package/music-player/desktop-app/README.md:3230-3234`.
   - Android:
     the text is cut into blocks:
     section and subsection titles are heading-styled with the heading role,
     hard-wrapped prose is joined into paragraphs,
     and preformatted line groups use a monospace face.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/LicenseNoticeBlocks.kt:72-195`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:549-579`.
   - Why:
     **decision D143** says the Licenses page keeps a monospace face because a license's tables need it,
     which Android does and desktop does not;
     the structured headings and joined prose follow D132 on Android only.
     See `package/music-player/design/decisions.md:5143-5154`.

40. **Licenses page in a narrow window and the keyboard** (read)
   - Desktop:
     the narrow page has its own Back target in the header,
     and Escape returns to Settings with the Licenses row focused;
     the notice list is one keyboard stop,
     a group named "License notices",
     with arrows,
     Page keys,
     Home and End scrolling it;
     Page Up and Page Down move the viewport height minus one 48 px line step.
     See `package/music-player/desktop-app/ui/licenses.slint:56-154`.
   - Android:
     the narrow page uses the Settings header with a Back button spoken "Back to Settings";
     the lazy list is one keyboard stop whose Up,
     Down,
     Page Up,
     Page Down,
     Home and End scroll it,
     its `LazyColumn` reports a list with the block count and vertical scroll range,
     and Page Up and Page Down move 0.9 of the viewport.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:99-181`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:474-517`.
   - Why:
     **device capability** for Android's system Back,
     and D132 records both keyboard models together.

## Permissions

41. **Which permissions appear** (read)
   - Desktop:
     on Linux the page holds its title alone;
     on macOS and Windows it holds one Notifications row.
     See `package/music-player/desktop-app/ui/permissions_page.slint:10-13`.
     See `package/music-player/desktop-app/src/ui_permissions.rs:70-119`.
   - Android:
     the page holds two rows:
     "Music on this device" and "Notifications".
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:47-64`.
   - Why:
     **device capability:
     Android's runtime media and notification permissions,
     macOS and Windows' notification permission,
     and Linux listing no permission the player is granted**,
     with D152 asking the page to stay on every system and be empty where nothing is listed.
     See `package/music-player/design/decisions.md:5561-5588`.

42. **Status words** (read)
   - Desktop:
     "Allowed" or "Not allowed",
     and "Not known yet" on Windows before the first toast.
     See `package/music-player/desktop-app/src/ui_permissions.rs:52-62`.
   - Android:
     "Allowed" or "Not allowed" only.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:22-27`.
   - Why:
     **device capability:
     Windows does not report its notification state until a toast has been tried**,
     which the desktop comment names;
     D152 does not name the words.

43. **Notifications explanation wording** (read)
   - Desktop:
     under 480 px the row says "For measuring and problems.
     Optional.";
     at 480 px or more it says
     "Tell you about measuring and about problems,
     such as a missing folder or a file that can't be played.
     The player works without them."
     See `package/music-player/desktop-app/ui/permissions_page.slint:29-37`.
   - Android:
     the row always says
     "Tell you about measuring and about problems,
     such as a file that can't be played.
     The player works without them."
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:53-62`.
   - Why:
     **no reason in the device**.

44. **What pressing a permission row does** (read)
   - Desktop:
     on macOS asks the person while the system still shows its question,
     otherwise opens the system's notification settings;
     on Windows opens Windows' notification settings.
     The page reads the permission again at startup,
     when the window comes to the front and when the page opens,
     and while the system's question waits the window says what notifications are for.
     See `package/music-player/desktop-app/src/ui_permissions.rs:92-126`.
     See `package/music-player/desktop-app/README.md:2519-2535`.
   - Android:
     a press opens Android's prompt while the permission is not held and Android still shows it;
     otherwise it opens the app's music or notification page in Android's settings,
     also when allowed,
     so access can be taken back;
     both entries are read anew whenever the screen comes back to the front.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/PermissionsModel.kt:99-126`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PermissionsAccess.kt`.
   - Why:
     **device capability:
     each system's own permission prompt and settings page**.

45. **How the Permissions page names its row and reads to a screen reader** (read)
   - Desktop:
     the Notifications row is a button whose accessible description is its explanation followed by its status;
     the drawn title,
     explanation and status add no separate text.
     See `package/music-player/desktop-app/ui/permissions_page.slint:184-197`.
   - Android:
     each entry is a Settings link row with the Button role and merged children,
     carrying title,
     explanation and a separate status line;
     the status text is drawn in `onSurface` whatever its words.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PermissionsPage.kt:379-408`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:1076-1142`.
   - Why:
     **no reason in the device**.

46. **Permissions page Back and focus** (read)
   - Desktop:
     in a narrow window Back takes the keyboard when the page opens,
     and Back or Escape return to the list with the Permissions row focused;
     in a wide window the keyboard stays on the list and Back or Escape close Settings.
     See `package/music-player/desktop-app/ui/permissions_page.slint:81-100`.
     See `package/music-player/desktop-app/README.md:2537-2541`.
   - Android:
     the narrow page's Back is the header arrow and system Back;
     the wide page's Back is the Settings header arrow and system Back to the player;
     the page does not request keyboard focus on opening.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PermissionsPage.kt:345-357`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:429-431`.
   - Why:
     **device capability** for system Back,
     and **no reason in the device** for the focus request.

47. **Back control's spoken name on every page of Settings** (read)
   - Desktop:
     every Back stop is named "Back",
     on Settings,
     the template editor,
     Text size,
     Memory,
     Licenses and Permissions.
     See `package/music-player/desktop-app/ui/settings.slint:730`.
     See `package/music-player/desktop-app/ui/licenses.slint:93`.
     The same literal is the spoken name on Text size,
     Memory,
     the editor and Permissions.
   - Android:
     Settings' Back icon says "Back to player",
     and every subpage's Back icon says "Back to Settings",
     on the text size,
     memory,
     editor,
     Licenses and Permissions pages.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:654`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TemplateEditor.kt:398-401`.
     Licenses and Permissions hold the same "Back to Settings" in their own constants.
   - Why:
     **no reason in the device**.
     This is the same shape as item 22 of the lists record,
     on every page of Settings.

48. **Licenses text colour role** (read)
   - Desktop:
     notice text uses `on-surface-variant`.
     See `package/music-player/desktop-app/ui/licenses.slint:157-174`.
   - Android:
     prose,
     preformatted lines and section titles use `onSurface`,
     while subsection titles use `primary`.
     See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:549-579`.
   - Why:
     **no reason in the device**.

## Checked and found the same in both apps

- The same group names and row titles on Settings:
  Templates,
  Playback,
  Appearance,
  Memory,
  About,
  Auto-play on select,
  Invert theme,
  Text size,
  Memory for track levels,
  Permissions,
  Licenses.
  See `package/music-player/desktop-app/ui/settings.slint:936-1650`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SettingsPage.kt:770-990`.
- The Auto-play on select supporting lines are the same on both:
  "Select and play at once" and "Select first,
  then Play".
  See `package/music-player/desktop-app/src/row_activation.rs:72-78`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/RowActivation.kt:59-82`.
- The 72 px or dp row height,
  40 px or dp icon circle,
  16 px or dp side margin and 2 px or dp row gap match on both.
  See `package/music-player/desktop-app/src/settings_layout.rs:36-66`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/SettingsLayout.kt:28-95`.
- The template editor's default templates,
  field list,
  "None for this track" text (D137),
  preview example selection (D138),
  auto-apply of valid text and kept last valid template have the same rules on both.
  See `package/music-player/desktop-app/src/template_editor_state.rs`
  and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TemplateEditorState.kt`.
- File details has the same D188 order,
  equal-column cells filled left to right then down,
  one to five columns from the drawn width of "Encoder settings",
  "Unknown" for absent Sound and File facts,
  and "Not measured yet" before a measure.
  See `package/audio-file-facts/core-rust/src/ordering.rs:91-125`.
  See `package/music-player/desktop-app/src/ui_file_details_cells.rs`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackFileMessages.kt:383-441`.
- Both Licenses pages draw the notices in a lazily built list with the same source,
  both are reached from the same row,
  and both mark their row selected in the wide form:
  desktop fills Settings' right pane beside the mounted list,
  and Android does the same as `licensesPage` with no Back target.
  See `package/music-player/desktop-app/ui/app_window.slint:1016-1029`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt:2465-2507`.
  See `package/music-player/desktop-app/ui/licenses.slint:14-210`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LicensesPage.kt:324-580`.
- Both Settings pages read the read-only folder notice and the shared keystore texts from the same sources,
  and both keep the read-only line and its Learn more link while the folder cannot be written.
  See `package/music-player/desktop-app/ui/folder_write_failure_notice.slint:10-82`.
  See `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/ReadOnlyFolderNoticeView.kt:212-310`.
- Both apps save every Settings value outside the music folder and keep a failed write from changing what is shown,
  as their READMEs record.
