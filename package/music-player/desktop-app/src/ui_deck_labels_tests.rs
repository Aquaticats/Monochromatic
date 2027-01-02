//! Unit tests for the pure middle-cut search in `ui_deck_labels.rs`.
//!
//! What:
//! they drive `fit_shuffle_label_with` with a fixed per-character measure,
//! so every fit,
//! balance and cluster-boundary rule is checked without a window.
//! Why:
//! the window tests prove the measured result on the real font,
//! and these tests prove the search itself for both uniform and uneven glyph widths.

use super::*;

/// What:
/// `UnitMeasure` counts characters,
/// so each Latin character is one unit wide.
/// Why:
/// a uniform measure makes the expected head and tail lengths exact and easy to state.
struct UnitMeasure;

/// What:
/// `FragmentMeasure` for the uniform character count.
/// Why:
/// the search takes a measurer trait rather than a closure.
impl FragmentMeasure for UnitMeasure {
    /// What:
    /// `measure` returns the character count of `fragment` as a whole-pixel width.
    /// Why:
    /// every character contributes one unit to both the fit and the balance.
    fn measure(
        &mut self,
        fragment: &str,
    ) -> f32 {
        return fragment.chars().count() as f32;
    }
}

/// What:
/// `UnevenMeasure` gives `W` width ten,
/// `i` width two,
/// space width three,
/// the ellipsis width five and other characters width six.
/// Why:
/// an uneven measure checks balance by drawn width rather than by character count.
struct UnevenMeasure;

/// What:
/// `FragmentMeasure` for uneven per-character advances.
/// Why:
/// the search takes a measurer trait rather than a closure.
impl FragmentMeasure for UnevenMeasure {
    /// What:
    /// `measure` sums the per-character advances of `fragment`.
    /// Why:
    /// uneven glyph widths make a character-count split differ from a drawn-width split.
    fn measure(
        &mut self,
        fragment: &str,
    ) -> f32 {
        let mut width = 0.0_f32;
        for character in fragment.chars() {
            let advance = match character {
                'W' => 10.0_f32,
                'i' => 2.0_f32,
                ' ' => 3.0_f32,
                '…' => 5.0_f32,
                _ => 6.0_f32,
            };
            width += advance;
        }
        return width;
    }
}

/// What:
/// `prefix` is the fixed Shuffle prefix used by every case.
/// Why:
/// the search measures the prefix with the candidate head,
/// so the tests name it once.
const PREFIX: &str = "Shuffle ";

#[test]
fn a_label_that_fits_is_never_cut() {
    let mut measure = UnitMeasure;
    let full_width = measure.measure("Shuffle Camellia");
    assert_eq!(
        fit_shuffle_label_with("Camellia", PREFIX, full_width, &mut measure),
        ("Camellia".to_owned(), String::new(), false)
    );
    assert_eq!(
        fit_shuffle_label_with("", PREFIX, 20.0, &mut measure),
        (String::new(), String::new(), false)
    );
}

#[test]
fn a_label_one_pixel_wider_than_its_room_is_cut() {
    let mut measure = UnitMeasure;
    let full_width = measure.measure("Shuffle Camellia");
    let (head, tail, cut) =
        fit_shuffle_label_with("Camellia", PREFIX, full_width - 1.0, &mut measure);
    assert!(cut, "the label is wider than its room, so it must be cut");
    assert!(head.len() + tail.len() < "Camellia".len());
}

#[test]
fn uniform_widths_split_the_folder_name_evenly_and_fill_the_room() {
    let mut measure = UnitMeasure;
    let (head, tail, cut) = fit_shuffle_label_with("abcdefghij", PREFIX, 15.0, &mut measure);
    assert!(cut);
    assert_eq!(head, "abc");
    assert_eq!(tail, "hij");
    let drawn = measure.measure("Shuffle abc") + measure.measure("…") + measure.measure("hij");
    assert_eq!(drawn, 15.0, "the cut uses the whole label room");
}

#[test]
fn uneven_widths_balance_the_drawn_name_ends() {
    let mut measure = UnevenMeasure;
    let name = "WiWiWiWiWiWiWiWi";
    let room = 50.0_f32;
    let (head, tail, cut) = fit_shuffle_label_with(name, PREFIX, room, &mut measure);
    assert!(cut);
    let prefix_width = measure.measure(PREFIX);
    let head_width = measure.measure(&format!("{PREFIX}{head}")) - prefix_width;
    let tail_width = measure.measure(&tail);
    let difference = (head_width - tail_width).abs();
    assert!(
        difference <= 6.0,
        "the drawn head width {head_width} and tail width {tail_width} differ by {difference}"
    );
    assert!(
        measure.measure(&format!("{PREFIX}{head}")) + measure.measure("…") + tail_width <= room,
        "the cut stays inside its label room"
    );
    assert!(
        measure.measure(&format!("{PREFIX}{head}")) + measure.measure("…") + tail_width
            > room - 6.0,
        "the balanced cut leaves less than one glyph of free room"
    );
}

#[test]
fn a_combining_mark_stays_with_its_letter_and_never_starts_the_tail() {
    let mut measure = UnitMeasure;
    let name = "Bjo\u{0308}rk Gudmundsdo\u{0301}ttir";
    let (head, tail, cut) = fit_shuffle_label_with(name, PREFIX, 17.0, &mut measure);
    assert!(cut);
    assert!(
        !tail.starts_with('\u{0308}'),
        "the combining accent stays in the head or is omitted"
    );
    assert!(
        !head.ends_with('o'),
        "the head cannot end with a base letter whose accent is cut off"
    );
}

#[test]
fn a_joined_emoji_and_hangul_jamo_never_split() {
    let mut measure = UnitMeasure;
    let emoji_name = "ab\u{1F469}\u{200D}\u{1F4BB}cd";
    let (emoji_head, emoji_tail, emoji_cut) =
        fit_shuffle_label_with(emoji_name, PREFIX, 14.0, &mut measure);
    assert!(emoji_cut);
    assert_eq!(emoji_head, "ab");
    assert_eq!(emoji_tail, "cd");
    let hangul_name = "\u{1109}\u{1169}\u{1102}\u{1167}\u{11AB}\u{1103}\u{1161}\u{11AB}";
    let (hangul_head, hangul_tail, hangul_cut) =
        fit_shuffle_label_with(hangul_name, PREFIX, 15.0, &mut measure);
    assert!(hangul_cut);
    assert_eq!(hangul_head, "\u{1109}\u{1169}");
    assert_eq!(hangul_tail, "\u{1103}\u{1161}\u{11AB}");
}

/// What:
/// `a_han_character_is_measured_with_the_appended_chinese_fallback_family` shapes one Han character
/// through `layout_text` in a collection where the only Han fallback is the family the player appends.
/// Why:
/// the deck's label measurement must use the same fallback families as Slint's drawing;
/// without the appended family the character measures with no glyph run from the registered family.
#[test]
fn a_han_character_is_measured_with_the_appended_chinese_fallback_family() {
    // What:
    // `Arc` is a thread-safe shared-ownership pointer (sibling `Rc` is single-threaded);
    // fontique requires font data to be `Send + Sync`.
    // Why:
    // `Blob::new` takes an `Arc<dyn AsRef<[u8]> + Send + Sync>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS objects are shared by garbage-collected references.
    // ```
    use std::sync::Arc;
    // What:
    // `fontique` and `parley` are Slint's font collection and text layout types.
    // Why:
    // the test builds a collection and shapes through the same library `layout_text` uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import { fontique, parley } from "i_slint_core/textlayout/sharedparley";
    // ```
    use i_slint_core::textlayout::sharedparley::{
        fontique,
        parley,
    };
    // What:
    // `CHINESE_FONT_FAMILIES` is the wanted family list and `append_installed_chinese_fallbacks` applies it.
    // Why:
    // the test exercises the player's own function, not a copy of its logic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // import { CHINESE_FONT_FAMILIES, appendInstalledChineseFallbacks } from "music_player/slint_han_fallback_fonts";
    // ```
    use music_player::slint_han_fallback_fonts::{
        CHINESE_FONT_FAMILIES,
        append_installed_chinese_fallbacks,
    };
    // What:
    // `collection` is a font collection with no system fonts.
    // Why:
    // the test must not depend on fonts installed on the host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collection = fontique.Collection.new({ shared: false, systemFonts: false });
    // ```
    let mut collection = fontique::Collection::new(fontique::CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    // What:
    // `blob` carries the bundled Roboto Flex font bytes and `blob_id` identifies them.
    // Why:
    // the test later checks the shaped run selected this registered font.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blob = fontique.Blob.new(interFontBytes);
    // const blobId = blob.id();
    // ```
    let blob = fontique::Blob::new(Arc::new(
        include_bytes!("../../../font/roboto-flex/android-res/font/roboto_flex.ttf").to_vec(),
    ));
    let blob_id = blob.id();
    // What:
    // `override_info` registers the bundled font under the Windows Chinese family name.
    // Why:
    // no real Chinese font is needed to prove the fallback family is chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const override = { familyName: "Microsoft YaHei UI" };
    // ```
    let override_info = fontique::FontInfoOverride {
        family_name: Some("Microsoft YaHei UI"),
        ..Default::default()
    };
    // What:
    // `registered` is the list of families fontique created from the blob.
    // Why:
    // the test stops with a clear message if the font did not register.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registered = collection.registerFonts(blob, override);
    // ```
    let registered = collection.register_fonts(blob, Some(override_info));
    assert!(!registered.is_empty(), "the bundled font registers");
    // What:
    // `added` is the family the player's function appended to the Han fallback.
    // Why:
    // it must be the one installed wanted family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = appendInstalledChineseFallbacks(collection, CHINESE_FONT_FAMILIES);
    // ```
    let added = append_installed_chinese_fallbacks(&mut collection, &CHINESE_FONT_FAMILIES);
    assert_eq!(added, vec!["Microsoft YaHei UI".to_owned()]);
    // What:
    // `font_context` pairs the collection with a source cache for parley shaping.
    // Why:
    // `layout_text` takes parley's `FontContext` directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fontContext = { collection, sourceCache: new fontique.SourceCache() };
    // ```
    let mut font_context = parley::FontContext {
        collection,
        source_cache: fontique::SourceCache::default(),
    };
    // What:
    // `layout_context` is parley's reusable scratch space for one layout.
    // Why:
    // `layout_text` needs it for the shaping pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layoutContext = new parley.LayoutContext();
    // ```
    let mut layout_context = parley::LayoutContext::new();
    // What:
    // `layout` is the shaped line for one Han character with the label's requested family,
    // which is absent from this collection.
    // Why:
    // only the appended Han fallback family can supply the glyph run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const layout = layoutText(fontContext, layoutContext, "预", 16, "normal", 0);
    // ```
    let layout = layout_text(
        &mut font_context,
        &mut layout_context,
        "预",
        16.0,
        parley::style::FontWeight::NORMAL,
        0.0,
    );
    // What:
    // `measured_font_blob_id` collects the blob identifier of the font parley used for the line.
    // Why:
    // the assertion checks that the appended fallback family's font was chosen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let measuredFontBlobId: number | undefined;
    // for (const line of layout.lines()) {
    //   for (const item of line.items()) {
    //     if (item.kind === "glyphRun") measuredFontBlobId = item.run.font.data.id;
    //   }
    // }
    // ```
    let mut measured_font_blob_id: Option<u64> = None;
    for line in layout.lines() {
        for item in line.items() {
            if let parley::PositionedLayoutItem::GlyphRun(glyph_run) = item {
                measured_font_blob_id = Some(glyph_run.run().font().data.id());
            }
        }
    }
    // What:
    // `assert_eq!` compares the used font's blob identifier with the registered font's identifier.
    // Why:
    // without the fallback addition the run would not use the family registered for Han.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(measuredFontBlobId).toBe(blobId);
    // ```
    assert_eq!(
        measured_font_blob_id,
        Some(blob_id),
        "the Han character is measured with the fallback family added for Han"
    );
}

/// D226:
/// a title that fits its room is answered whole,
/// with no ellipsis joined.
#[test]
fn a_middle_fit_that_fits_answers_the_whole_name() {
    let mut measure = UnitMeasure;
    assert_eq!(
        fit_middle_with("Camellia", 8.0, &mut measure),
        "Camellia",
        "eight units in eight units of room stay whole"
    );
    assert_eq!(
        fit_middle_with("", 8.0, &mut measure),
        "",
        "an empty name answers empty"
    );
}

/// D226:
/// a title wider than its room ends in its own last letters,
/// balanced around the middle ellipsis.
#[test]
fn a_middle_fit_cut_in_the_middle_keeps_the_last_letters() {
    let mut measure = UnitMeasure;
    // What:
    // `drawn` is the title as drawn in seven units of room.
    // Why:
    // three units on each side of the ellipsis fill the room exactly.
    let drawn = fit_middle_with("abcdefghij", 7.0, &mut measure);
    assert_eq!(drawn, "abc…hij");
    assert!(drawn.ends_with("hij"), "the name's own end stays drawn");
}
