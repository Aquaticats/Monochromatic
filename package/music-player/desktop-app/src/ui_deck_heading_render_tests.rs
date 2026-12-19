//! Painted heading geometry on the desktop software backend.

use super::{
    DeckGeometryWindow,
    box_one,
    near,
};
use slint::ComponentHandle;

/// Inspect the painted marks in the running widget.
/// Outline boxes omit the blank bearings on the slash,
/// and cannot catch a shifted row of digits.
#[test]
fn deck_names_wrap_before_a_cut_and_leave_equal_ink_gaps() {
    use crate::ui_render_support::{
        draw_frame,
        install_software_platform,
    };

    let window = install_software_platform();
    let deck = DeckGeometryWindow::new().expect("deck on the software renderer");
    crate::ui_deck_labels::wire_deck_labels(deck.global::<crate::DeckLabels>());
    // Approved comparison at logical size, with room for the whole control stack.
    let width = 640;
    let height = 644;
    deck.window()
        .set_size(slint::PhysicalSize::new(width, height));
    deck.global::<crate::Theme>().set_scheme_override(2);
    deck.set_font_family("Inter Variable".into());
    deck.set_shuffle_folder_label("Night studio".into());
    deck.show().expect("deck displayed");
    let mut single_height = None;
    let mut slash_offset = None;
    for (folder, title, wrap) in [
        ("Sun", "05 Tide", false),
        // Slint's software renderer skips glyph zero, while FemtoVG draws
        // its missing-glyph box. Keep the outside stroke measurable even on
        // a DejaVu-only host. The actual CJK-first pair stays in the GPU check.
        ("01 夜明けのランタン LANTERN ALBUM vol.3", "05 Tide", false),
        (
            "summerNightRecordings",
            "09_midnightRadioSignal_liveMix_v3",
            false,
        ),
        (
            "Winter Garden Sessions in Osaka vol.4",
            "06 The Last Tram Home (Acoustic edition)",
            true,
        ),
        (
            "02 超銀河鉄道 (Cosmic Polaris Express)",
            "Air-Chronicle (Star-Canvas) (月見ユメ (Yume Tsukimi) ver.)",
            true,
        ),
    ] {
        deck.set_playing_folder(folder.into());
        deck.set_playing_title(title.into());
        let frame = draw_frame(&window, width as usize, height as usize);
        let heading = box_one(&deck, "TransportDeck::title-text");
        let slash = box_one(&deck, "TransportDeck::sep-text");
        let line = *single_height.get_or_insert(heading.3);
        assert!(
            near(heading.3, if wrap { line + line } else { line }),
            "{folder}: {heading:?}"
        );
        let top = heading.1.round() as usize;
        let bottom = (heading.1 + heading.3).round() as usize;
        let mut columns = Vec::new();
        for x in 0..frame.width {
            for y in top..bottom {
                let [r, g, b] = frame.at(x, y);
                if r.min(g).min(b) > u8::MAX / 2 {
                    columns.push(x);
                    break;
                }
            }
        }
        let in_slash = |x: usize| {
            return x >= slash.0.floor() as usize && x < (slash.0 + slash.2).ceil() as usize;
        };
        let divider_start = columns
            .iter()
            .position(|x| return in_slash(*x))
            .expect("slash ink");
        let divider_end = columns
            .iter()
            .rposition(|x| return in_slash(*x))
            .expect("slash ink");
        let mut slash_rows = Vec::new();
        for y in top..bottom {
            for x in columns[divider_start]..=columns[divider_end] {
                let [r, g, b] = frame.at(x, y);
                if r.min(g).min(b) > u8::MAX / 2 {
                    slash_rows.push(y);
                    break;
                }
            }
        }
        // The slash's own descender is invariant. Its center must follow the
        // center of the pair as either column gains a line.
        let painted_top = *slash_rows.first().expect("first slash pixel");
        let painted_bottom = *slash_rows.last().expect("last slash pixel");
        let relative = (painted_top + painted_bottom) as f32 / 2.0 - (heading.1 + heading.3 / 2.0);
        let expected = *slash_offset.get_or_insert(relative);
        assert!(
            near(relative, expected),
            "{folder}: slash center offset {relative}, expected {expected}"
        );
        let before = columns[divider_start] - columns[divider_start - 1] - 1;
        let after = columns[divider_end + 1] - columns[divider_end] - 1;
        // At 1x rasterization can round either of the two outside pixels across half coverage.
        assert!(
            before > 0 && after > 0 && before.abs_diff(after) <= 1,
            "{folder}: gaps {before} and {after} beside {slash:?}"
        );
        let first = *columns.first().expect("folder ink");
        let last = *columns.last().expect("title ink");
        assert!(
            first.abs_diff(frame.width - last - 1) <= 2,
            "{folder}: {first}..{last}"
        );
        let labels = deck.global::<crate::DeckLabels>();
        let room = box_one(&deck, "TransportDeck::mode-control").2;
        let plan = labels.invoke_heading(
            folder.into(),
            title.into(),
            room,
            deck.global::<crate::Theme>().get_title_medium(),
            6.0,
            "Inter Variable".into(),
            crate::HeadingColors {
                paper: deck.global::<crate::Theme>().get_deck(),
                primary: deck.global::<crate::Theme>().get_on_surface(),
                secondary: deck.global::<crate::Theme>().get_on_surface_variant(),
            },
        );
        for (name, col) in [(folder, &plan.folder), (title, &plan.title)] {
            let visible = format!("{}{}", col.first.text, col.last.text);
            assert_eq!(visible.replace(' ', ""), name.replace(' ', ""));
        }
    }
}
