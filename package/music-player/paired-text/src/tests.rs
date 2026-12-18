use super::breaks::Breaks;

fn cells(text: &str) -> Vec<f32> {
    return vec![1.0; text.encode_utf16().count()];
}

#[test]
fn separators_case_changes_and_acronyms_are_breaks_without_changing_the_spelling() {
    for (left, right) in [
        ("summerNight", "Recordings"),
        ("RadioTransmission", "Archive"),
        ("XML", "Parser"),
        ("FM", "Radio"),
        ("mix_", "live"),
        ("first-", "light"),
        ("l’été", "Remix"),
    ] {
        let text = format!("{left}{right}");
        let candidates = Breaks::new(&text, &cells(&text));
        let starts = text[..left.len()].encode_utf16().count() as f32;
        assert_eq!(candidates.edge(true, starts, true), left);
        assert_eq!(
            candidates.edge(false, text.encode_utf16().count() as f32 - starts, true),
            right
        );
    }
}

#[test]
fn even_lines_never_justify_dividing_a_known_word() {
    let title = "Winter Garden Sessions in Osaka";
    let parts = Breaks::new(title, &cells(title));
    assert_eq!(parts.split(), Some(("Winter Garden", "Sessions in Osaka")));
    let joined = "RadioTransmissionArchive";
    let joined_parts = Breaks::new(joined, &cells(joined));
    assert_eq!(joined_parts.split(), Some(("RadioTransmission", "Archive")));
}

#[test]
fn indivisible_words_never_split_an_accent_a_flag_or_an_emoji_sequence() {
    for text in ["e\u{301}", "👩‍🎤", "🇯🇵", "か\u{3099}"] {
        let parts = Breaks::new(text, &cells(text));
        assert!(parts.split().is_none());
        assert_eq!(parts.first_grapheme(), text);
        assert_eq!(parts.last_grapheme(), text);
    }
    let packed = "👩‍🎤🇯🇵";
    assert_eq!(
        Breaks::new(packed, &cells(packed)).split(),
        Some(("👩‍🎤", "🇯🇵"))
    );
}
use super::{
    Face,
    Ink,
    Line,
    Metrics,
    Pair,
    Space,
    layout,
};

/// Fixed advances, asymmetric side bearings and a hanging full-width close.
/// A test based on advance boxes alone must fail on this fixture.
struct Example {
    fail: bool,
    spacing: bool,
}

const CELL: i32 = 10;
const GAP: i32 = 4;

impl Metrics for Example {
    type Error = &'static str;

    fn ink(
        &mut self,
        face: Face,
        text: &str,
        tracking: f32,
    ) -> Result<Ink, Self::Error> {
        if self.fail {
            return Err("shape");
        }
        let left = match face {
            Face::First => 3,
            Face::Separator => 1,
            Face::Second => -2,
        };
        let count = text.chars().count() as i32;
        let extra = if self.spacing {
            (tracking * (count - 1) as f32).round() as i32
        } else {
            0
        };
        return Ok(Ink {
            left,
            right: left + count * CELL + extra,
        });
    }

    fn advances(
        &mut self,
        _: Face,
        text: &str,
    ) -> Result<Vec<f32>, Self::Error> {
        return Ok(vec![CELL as f32; text.encode_utf16().count()]);
    }
}

fn plan(
    a: &str,
    b: &str,
    cells: i32,
    spacing: bool,
) -> Pair {
    let mut example = Example {
        fail: false,
        spacing,
    };
    let width = cells * CELL
        + if a.is_empty() || b.is_empty() {
            0
        } else {
            CELL + 2 * GAP
        };
    let area = Space {
        width,
        em: CELL as f32,
        gap: GAP,
    };
    let result = layout(&mut example, area, a, b).expect("the deterministic fixture always shapes");
    let mut l = width;
    let mut r = 0;
    for field in [&result.first, &result.second] {
        assert!(field.len() <= 2);
        let mut start = None;
        for line in field {
            let first = line.x + line.ink.left;
            let end = line.x + line.ink.right;
            assert!(first >= 0 && end <= width, "{a:?} {b:?} {width} {line:?}");
            assert_eq!(first, *start.get_or_insert(first));
            l = l.min(first);
            r = r.max(end);
        }
    }
    if let Some(divider) = &result.separator {
        let edge = result
            .first
            .iter()
            .map(end_of)
            .max()
            .expect("separator after a name");
        let start = result.second.first().expect("separator before a name");
        assert_eq!(divider.x + divider.ink.left - edge, GAP);
        assert_eq!(start.x + start.ink.left - end_of(divider), GAP);
    }
    if r > 0 {
        assert!((l - (width - r)).abs() <= 1);
    }
    return result;
}

fn end_of(line: &Line) -> i32 {
    return line.x + line.ink.right;
}

fn joined(lines: &[Line]) -> String {
    let mut value = String::new();
    for line in lines {
        value.push_str(&line.text);
    }
    return value;
}

#[test]
fn a_complete_pair_uses_one_line_and_the_short_name_yields_room() {
    let repeated = "ExtraordinarilyLongDirectory".repeat("Camellia".len());
    let unbroken = plan("Camellia", &repeated, 30, true);
    assert_eq!(unbroken.first.len(), 1);
    assert_eq!(joined(&unbroken.first), "Camellia");
    let short = plan("Sun", "Love", 35, false);
    assert_eq!(short.first.len(), 1);
    assert_eq!(short.second.len(), 1);
    let long = plan("RadioTransmissionArchive", "05", 26, false);
    assert_eq!(joined(&long.first), "RadioTransmissionArchive");
    assert_eq!(long.first.len(), 1);
    assert_eq!(joined(&long.second), "05");
}

#[test]
fn wrapping_either_side_or_both_precedes_truncation() {
    for (a, b, width) in [
        ("Sun", "BlueMoon", 7),
        ("BlueMoon", "Sun", 7),
        ("BlueMoon", "GoldRing", 8),
    ] {
        let p = plan(a, b, width, false);
        assert_eq!(joined(&p.first), a);
        assert_eq!(joined(&p.second), b);
    }
    let cut = plan("GreenGlassMountain", "RainbowOrchestraLive", 13, false);
    for lines in [&cut.first, &cut.second] {
        assert_eq!(lines.len(), 2);
        assert!(joined(lines).contains('…'));
    }
    assert!(joined(&cut.first).starts_with("Green"));
    assert!(joined(&cut.second).ends_with("Live"));
}

#[test]
fn even_at_the_narrowest_widths_the_ink_stays_inside_the_pair() {
    for cells in 0..62 {
        for adjust in [false, true] {
            plan(
                "SuperLightRadioArchive",
                "05_InstrumentalMix_v12",
                cells,
                adjust,
            );
            plan("Sun", "08 Signal at Dawn (Live)", cells, adjust);
            plan("", "星の降る街", cells, adjust);
            plan("A", "B", cells, adjust);
        }
    }
}

#[test]
fn empty_names_have_no_slash_and_failed_shaping_is_observable() {
    assert!(plan("", "", 30, true).separator.is_none());
    assert!(plan("", "Title", 30, true).first.is_empty());
    assert!(plan("Folder", "", 30, true).second.is_empty());
    let mut m = Example {
        fail: true,
        spacing: false,
    };
    let area = Space {
        width: 100,
        em: 10.0,
        gap: GAP,
    };
    assert_eq!(
        layout(&mut m, area, "A", "B").expect_err("host failure"),
        "shape"
    );
}

/// Rebalancing could leave the two retained ends touching with only a space between them.
#[test]
fn meeting_or_overlapping_ranges_keep_the_whole_name_without_an_ellipsis() {
    let name = "Winter Garden Sessions in Osaka";
    let words = Breaks::new(name, &cells(name));
    assert_eq!(
        words.reunited("Winter Garden", "Sessions in Osaka"),
        Some(("Winter Garden", "Sessions in Osaka"))
    );
    assert_eq!(
        words.reunited("Winter Garden Sessions", "Sessions in Osaka"),
        Some(("Winter Garden", "Sessions in Osaka"))
    );
    assert_eq!(words.reunited("Winter Garden", "Osaka"), None);
    let title = "月夜の旅人「花見列車」";
    let phrases = Breaks::new(title, &cells(title));
    assert_eq!(phrases.opener_after("月夜の旅人"), Some('「'));
}

/// The approved large-type example trades an internal folder word for the
/// equally long version word. With one more cell, the folder stays intact.
#[test]
fn recover_a_whole_title_ending_without_losing_more_text_in_the_folder() {
    let folder = "RadioTransmissionArchive";
    let title = "05_NorthernLightsAfterMidnight_InstrumentalMix_v12";
    let tight = "RadioTransmission".len() + "InstrumentalMix_v12".len() - 1;
    let pair = plan(folder, title, tight as i32, false);
    assert_eq!(
        joined(&pair.second),
        "05_NorthernLights…InstrumentalMix_v12"
    );
    assert_eq!(joined(&pair.first), "Radio…Archive");
    assert_eq!(pair.first.len(), 1);
    let wider = plan(folder, title, tight as i32 + 1, false);
    assert_eq!(joined(&wider.first), folder);
    assert!(joined(&wider.second).ends_with("InstrumentalMix_v12"));

    let longer = "RadioTransmissionsArchive";
    let original = plan(longer, title, tight as i32 + 1, false);
    assert_eq!(joined(&original.first), longer);
    assert!(joined(&original.second).ends_with("Mix_v12"));
}
