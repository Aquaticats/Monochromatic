# Where music players break long names

**For the [deck heading study](../questions/deck-heading-edges.html), preserve words before evening up lines.**
A name like `RadioTransmissionArchive` has useful breaks at the starts of `Transmission` and `Archive`.
A cut halfway through `Transmission` costs the reader a recognizable word.
If even the best break leaves too little room, a middle cut can preserve the start and the version at the end.

## Long names in released music players (2026-12-18T15:48:30-05:00)

The owner asked, “Also check prior arts. We can't be the only ones having this issue.”
The Codex research agent checked tagged source and opened each selected line range in `agent-browser`.
These observations describe the code. We did not run the other players.

- VLC for Android 3.7.2 puts the [audio player][vlc-player] title and subtitle on [separate lines][vlc-lines].
  The [title and joined artist and album][vlc-fields] use the same [overflow preference][vlc-choices].
  It offers a middle cut alongside cuts at either end and scrolling. Middle is an option.
- KDE Elisa 26.12.0 requests [word wrapping for track metadata][elisa-metadata].
  Its [mobile playback title][elisa-title] sets a single line and an ellipsis on the right.
  Reading the wrap setting alone would miss the line limit.
- Strawberry 1.2.31 [separates title, artist and album][strawberry-details].
  Its large display centers the text, sets a width and recalculates height when fields wrap.
- Gramophone 1.1.2 [stacks title and artist][gramophone-player].
  Each [scrolls on a single line][gramophone-marquee].
  The authors warn that restarting the scroll during work on the main thread can cause visible jitter.

## How to choose where to break (2026-12-18T15:51:48-05:00)

Codex checked the following primary references and verified the target sections in `agent-browser`.
They cover different parts of the problem.

- **Find words and phrases.** [Unicode line breaking][alphabetic] normally keeps alphabetic runs together.
  For names without spaces, [Apache Commons Lang][camel] shows a useful refinement.
  It splits `fooBar` into `foo` and `Bar`, and `ASFRules` into `ASF` and `Rules`.
  These are places to consider a break. Preserve the original spelling and punctuation.
  For Japanese, [Compose phrase breaks][phrase] can keep words in the same phrase together.
  This is a language-sensitive choice. A change of script alone does not establish a word boundary.
- **Choose a layout.** [Compose balanced breaking][balanced] and the [CSS Text draft][balance]
  provide examples of selecting breaks across a paragraph.
  Try changing both column widths and the line breaks together before [adjusting letter spacing][tracking].
  The [CSS emergency wrapping rule][anywhere] protects grapheme clusters even if a word cannot fit.
  It gives a useful lower bound for handling combined accents or emoji sequences.
- **Keep useful endings.** [Pango][middle] and VLC both offer middle ellipsis.
  Neither reference promises a cut between words.
  [Compose on Android][overflow] falls back to clipping for multiline middle ellipsis.
  A two-line column therefore needs an explicit choice of the visible beginning and end.
  Retain the full names for accessibility.
- **Check the ink.** Android's [drawing bounds][bounds] describe actual glyphs in a layout from API 35.
  A box around the whole layout cannot verify each individual line.
  On the test images, compare the outside of each curve and the last dot to the mode control.
  A short second line can end naturally. A pair that fits comfortably can stay centered.

The reviewed players do not establish how much title to trade for folder text,
how to balance columns around a slash, or which words to omit when both names overflow.
The [design record](../HANDOFF.md) distinguishes fixture choices from owner decisions.
The owner has not accepted a production algorithm.

[alphabetic]: https://www.unicode.org/reports/tr14/#LB28
[camel]: <https://commons.apache.org/proper/commons-lang/apidocs/org/apache/commons/lang3/StringUtils.html#splitByCharacterTypeCamelCase(java.lang.String)>
[phrase]: https://developer.android.com/reference/kotlin/androidx/compose/ui/text/style/LineBreak.WordBreak#Phrase
[balanced]: https://developer.android.com/develop/ui/compose/text/style-paragraph#customize-line
[balance]: https://www.w3.org/TR/css-text-4/#valdef-text-wrap-style-balance
[tracking]: https://www.w3.org/TR/css-text-4/#letter-spacing-property
[anywhere]: https://www.w3.org/TR/css-text-4/#valdef-overflow-wrap-anywhere
[middle]: https://docs.gtk.org/Pango/enum.EllipsizeMode.html#middle
[overflow]: https://developer.android.com/reference/kotlin/androidx/compose/ui/text/style/TextOverflow#MiddleEllipsis
[bounds]: <https://developer.android.com/reference/android/text/Layout#computeDrawingBoundingBox()>
[strawberry-details]: https://github.com/strawberrymusicplayer/strawberry/blob/19d8c0b8ce5bae37e73c41b3552d3502217b3175/src/widgets/playingwidget.cpp#L403-L424
[gramophone-player]: https://github.com/FoedusProgramme/Gramophone/blob/31bc80024e1cafa18511774ca4d230f292f57b77/app/src/main/res/layout/full_player.xml#L121-L150
[gramophone-marquee]: https://github.com/FoedusProgramme/Gramophone/blob/31bc80024e1cafa18511774ca4d230f292f57b77/app/src/main/java/org/akanework/gramophone/ui/components/MarqueeTextView.kt#L25-L60
[vlc-fields]: https://github.com/videolan/vlc-android/blob/e5740f713d995f6c8e7d92e64134abc3a3b6987d/application/vlc-android/src/org/videolan/vlc/gui/view/CoverMediaSwitcher.kt#L88-L99
[vlc-choices]: https://github.com/videolan/vlc-android/blob/e5740f713d995f6c8e7d92e64134abc3a3b6987d/application/vlc-android/src/org/videolan/vlc/gui/helpers/UiTools.kt#L1013-L1027
[vlc-player]: https://github.com/videolan/vlc-android/blob/e5740f713d995f6c8e7d92e64134abc3a3b6987d/application/vlc-android/res/layout/audio_player.xml#L462-L475
[elisa-metadata]: https://github.com/KDE/elisa/blob/3219e115d74c909d0fc9808a29f785b2c6779a61/src/qml/MediaTrackMetadataDelegate.qml#L44-L76
[elisa-title]: https://github.com/KDE/elisa/blob/3219e115d74c909d0fc9808a29f785b2c6779a61/src/qml/mobile/MobileTrackPlayer.qml#L88-L95
[vlc-lines]: https://github.com/videolan/vlc-android/blob/e5740f713d995f6c8e7d92e64134abc3a3b6987d/application/vlc-android/res/layout/cover_media_switcher_item.xml#L89-L118
