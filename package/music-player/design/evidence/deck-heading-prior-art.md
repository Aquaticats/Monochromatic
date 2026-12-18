# Where music players break long names

**For the [deck heading study](../questions/deck-heading-edges.html),
preserve words before evening up lines.**
A name like `RadioTransmissionArchive` has useful breaks at the starts of `Transmission` and `Archive`.
A cut halfway through `Transmission` costs the reader a recognizable word.
If even the best break leaves too little room,
a middle cut can preserve the start and the version at the end.

## Long names in released music players (2026-12-18T15:48:30-05:00)

The owner asked,
“Also check prior arts.
We can't be the only ones having this issue.”
The Codex research agent checked tagged source and opened each selected line range in `agent-browser`.
These observations describe the code.
We did not run the other players.

- VLC for Android 3.7.2 puts the [audio player][vlc-player] title and subtitle on [separate lines][vlc-lines].
  The [title and joined artist and album][vlc-fields] use the same [overflow preference][vlc-choices].
  It offers a middle cut alongside cuts at either end and scrolling.
  Middle is an option.
- KDE Elisa 26.12.0 requests [word wrapping for track metadata][elisa-metadata].
  Its [mobile playback title][elisa-title] sets a single line and an ellipsis on the right.
  Reading the wrap setting alone would miss the line limit.
- Strawberry 1.2.31 [separates title, artist and album][strawberry-details].
  Its large display centers the text,
  sets a width and recalculates height when fields wrap.
- Gramophone 1.1.2 [stacks title and artist][gramophone-player].
  Each [scrolls on a single line][gramophone-marquee].
  The authors warn that restarting the scroll during work on the main thread can cause visible jitter.

## How to choose where to break (2026-12-18T15:51:48-05:00)

Codex checked the following primary references and verified the target sections in `agent-browser`.
They cover different parts of the problem.

- **Find words and phrases.**
  [Unicode line breaking][alphabetic] normally keeps alphabetic runs together.
  For names without spaces,
  [Apache Commons Lang][camel] shows a useful refinement.
  It splits `fooBar` into `foo` and `Bar`,
  and `ASFRules` into `ASF` and `Rules`.
  These are places to consider a break.
  Preserve the original spelling and punctuation.
  For Japanese,
  [Compose phrase breaks][phrase] can keep words in the same phrase together.
  This is a language-sensitive choice.
  A change of script alone does not establish a word boundary.
- **Choose a layout.**
  [Compose balanced breaking][balanced] and the [CSS Text draft][balance]
  provide examples of selecting breaks across a paragraph.
  Try changing both column widths and the line breaks together before [adjusting letter spacing][tracking].
  The [CSS emergency wrapping rule][anywhere] protects grapheme clusters even if a word cannot fit.
  It gives a useful lower bound for handling combined accents or emoji sequences.
- **Keep useful endings.**
  [Pango][middle] and VLC both offer middle ellipsis.
  Neither reference promises a cut between words.
  [Compose on Android][overflow] falls back to clipping for multiline middle ellipsis.
  A two-line column therefore needs an explicit choice of the visible beginning and end.
  Retain the full names for accessibility.
- **Check the ink.**
  Android's [drawing bounds][bounds] describe actual glyphs in a layout from API 35.
  A box around the whole layout cannot verify each individual line.
  On the test images,
  compare the outside of each curve and the last dot to the mode control.
  A short second line can end naturally.
  A pair that fits comfortably can stay centered.

The reviewed players do not establish how much title to trade for folder text,
how to balance columns around a slash,
or which words to omit when both names overflow.
The [design record](../HANDOFF.md) distinguishes fixture choices from owner decisions.
The owner has not accepted a production algorithm.

## Middle cuts and word boundaries in practice (2026-12-18T15:57:26-05:00)

Codex checked the implementations and opened the linked ranges in `agent-browser`.
We did not run these libraries or add dependencies.

- Coggle's [friendly-truncate][coggle] prefers word boundaries on both sides of a middle cut.
  Its default separators include a hyphen and an underscore.
  It works in string lengths.
- [Pretrunc][pretrunc] uses measured width and can retreat to a nearby word boundary.
  Its [multiline search][multiline] attempts word starts before trying individual graphemes.
  Its [test for protected spans][protected] requires the cut to keep or drop a marked range in full.
  This gives us a way to think about suffixes such as `(Live)` and `_v12`.
  Its [single-line separator rule][punctuation] treats individual CJK characters as possible boundaries.
  That alone cannot keep Japanese phrases intact.

Codex tried `new Intl.Segmenter("ja", { granularity: "word" })` on the review strings
in headless Chromium 158,
using the [browser's segmenter][segmenter].
It found the boundaries in `超 | 銀河 | 鉄道` and split `first-light-sessions` at the hyphens.
It treated `RadioTransmissionArchive`,
`summerNightRecordings`,
`FMRadioAnthology` and `09_midnightRadioSignal_liveMix_v3` as one word each.
The implementation would need a separate pass for case and filename separators.
Use only boundaries that preserve whole grapheme clusters.

For the Linux desktop build,
Codex ran `cargo tree --locked --offline --edges features --invert parley_engine`
in `package/music-player/desktop-app`.
Slint 1.19.1 enabled Parley 0.12.0's `complex-scripts` feature.
In `parley_engine-0.12.0/src/analysis.rs`,
lines 109 to 117 and 153 to 163,
that feature selects dictionary segmentation for words and lines.
[ICU4X 2.4.0][dictionary] includes Japanese in its word dictionary.
The [historical Parley 0.9 diagnosis](../../../../doc/troubleshooting/slint-parley-icu-cjk-segmentation.md)
and the comment at `package/music-player/desktop-app/Cargo.toml:62` describe a different build.
The dependency graph does not show that the deck uses those boundaries for its own cuts.
The browser experiment does not predict the native engines' exact results.

[coggle]: https://github.com/Coggle/friendly-truncate/blob/7490e102f20d8ecd545ec53335e01ac795599d34/index.js#L5-L24
[pretrunc]: https://github.com/LewisAlderman/pretrunc/blob/e9c44911f2e2f9b9df4cf6d7c3c058d90b8acee9/src/cut.ts#L89-L101
[punctuation]: https://github.com/LewisAlderman/pretrunc/blob/e9c44911f2e2f9b9df4cf6d7c3c058d90b8acee9/src/cut.ts#L131-L134
[multiline]: https://github.com/LewisAlderman/pretrunc/blob/e9c44911f2e2f9b9df4cf6d7c3c058d90b8acee9/src/lines.ts#L520-L530
[protected]: https://github.com/LewisAlderman/pretrunc/blob/e9c44911f2e2f9b9df4cf6d7c3c058d90b8acee9/src/cut.test.ts#L280-L294
[segmenter]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/Segmenter#examples
[dictionary]: https://docs.rs/icu_segmenter/2.4.0/icu_segmenter/struct.WordSegmenter.html#method.new_dictionary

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
