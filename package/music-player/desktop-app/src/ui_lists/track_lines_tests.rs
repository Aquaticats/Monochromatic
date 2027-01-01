//! Tests comparing the one-line width rule with Parley's own line breaking in every script.

use super::lines_for_width;
use crate::ui_lists::track_line_measurer::TrackLineMeasurer;

const TITLE_SIZE_PX: f32 = 14.0;
const TITLE_WEIGHT: i32 = 400;
const WIDTHS_PX: [f32; 7] = [24.0, 56.0, 96.0, 160.0, 240.0, 420.0, 620.0];

/// Repeats `phrase` character by character until it has `count` characters.
fn repeated(
    phrase: &str,
    count: usize,
) -> String {
    return phrase.chars().cycle().take(count).collect();
}

/// Builds a few thousand invented names in several scripts and with boundary whitespace and line breaks.
fn names() -> Vec<String> {
    let phrases: [&str; 6] = [
        "Moonlit river carries lanterns home tonight ",
        "夜の川を渡って長い名前の歌が静かに響く",
        "أغنية طويلة الاسم كثيرا في الليل",
        "שיר עם שם ארוך מאוד בלילה",
        "月光下的长河把每一盏灯带回家",
        "Лунная река несёт каждый фонарь домой",
    ];
    let mut all: Vec<String> = Vec::new();
    for phrase in phrases {
        for index in 0..350_usize {
            let count: usize = 8 + (index * 17) % 112;
            all.push(repeated(phrase, count));
        }
    }
    for tail in ["", " ", "   ", "\u{3000}"] {
        for index in 0..120_usize {
            all.push(format!(
                "{}{tail}",
                repeated("Moonlit river carries a lantern home ", 10 + index % 70)
            ));
        }
    }
    for break_text in ["\n", "\r", "\r\n"] {
        for index in 0..120_usize {
            all.push(format!(
                "{}{break_text}{}",
                repeated("short name before break ", 2 + index % 30),
                repeated("short name after break ", 2 + index % 30)
            ));
        }
    }
    for tail in ["…", ")", "—", "!"]
        .into_iter()
        .cycle()
        .take(120)
    {
        all.push(format!(
            "{}{tail}",
            repeated("A long name ending in punctuation ", 18)
        ));
    }
    return all;
}

#[test]
fn the_width_rule_agrees_with_parleys_line_breaking_in_every_script() {
    crate::ui_test_support::init_platform();
    let mut measurer: TrackLineMeasurer = TrackLineMeasurer::new();
    let all: Vec<String> = names();
    let mut mismatches: Vec<String> = Vec::new();
    for text in &all {
        let width: f32 = measurer.width_of(text.as_str(), TITLE_SIZE_PX, TITLE_WEIGHT);
        for available in WIDTHS_PX {
            let expected: u8 = lines_for_width(width, available);
            let (measured_lines, _cut): (u8, bool) =
                measurer.wrapped_lines(text.as_str(), TITLE_SIZE_PX, TITLE_WEIGHT, available);
            let actual: u8 = measured_lines.clamp(1, 2);
            if actual != expected {
                mismatches.push(format!(
                    "{text:?} at {available} px: one-line width {width} says {expected} line(s), Parley breaks {actual}"
                ));
                if mismatches.len() >= 20 {
                    break;
                }
            }
        }
        if mismatches.len() >= 20 {
            break;
        }
    }
    assert!(
        mismatches.is_empty(),
        "the width rule disagreed with Parley on {} case(s):\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}
