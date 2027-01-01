//! The letter rail's follow rule:
//! the shortest rail offset showing each line of a table of drawn cell positions.

use super::{
    RailLetterPlace,
    rail_offset_showing_letters,
};

/// One cell's drawn top and bottom in rail content pixels.
struct Span {
    /// Top edge of the cell in the rail content.
    top_px: i32,
    /// Bottom edge of the cell in the rail content.
    bottom_px: i32,
}

/// One table row of the rail follow rule.
struct RailFollowCase {
    /// Name of the case,
    /// shown if its answer differs.
    name: &'static str,
    /// Drawn vertical edges of every rail cell in rail order.
    places: Vec<Span>,
    /// First letter whose heading or names are in view.
    first_in_view: i32,
    /// Last letter whose heading or names are in view.
    last_in_view: i32,
    /// Rail offset before the names moved.
    rail_offset_px: i32,
    /// Height of the rail's visible part.
    rail_height_px: i32,
    /// Offset the rule must return.
    expected_px: i32,
}

/// Cells of 48 px each,
/// the ordinary one-column rail with no hairline.
fn cells(count: i32) -> Vec<Span> {
    return (0..count)
        .map(|at| {
            return Span {
                top_px: at * 48,
                bottom_px: (at + 1) * 48,
            };
        })
        .collect();
}

/// The cases Android's `FolderRailFollowTest.kt` holds,
/// copied with the same numbers.
fn shared_cases() -> Vec<RailFollowCase> {
    return vec![
        RailFollowCase {
            name: "letters already whole stay still",
            places: cells(4),
            first_in_view: 1,
            last_in_view: 2,
            rail_offset_px: 0,
            rail_height_px: 144,
            expected_px: 0,
        },
        RailFollowCase {
            name: "letters below scroll down by the shortest distance",
            places: cells(4),
            first_in_view: 2,
            last_in_view: 3,
            rail_offset_px: 0,
            rail_height_px: 144,
            expected_px: 48,
        },
        RailFollowCase {
            name: "letters above scroll up by the shortest distance",
            places: cells(4),
            first_in_view: 1,
            last_in_view: 2,
            rail_offset_px: 144,
            rail_height_px: 144,
            expected_px: 48,
        },
        RailFollowCase {
            name: "an already whole letter with room above and below stays still",
            places: cells(5),
            first_in_view: 2,
            last_in_view: 2,
            rail_offset_px: 50,
            rail_height_px: 144,
            expected_px: 50,
        },
        RailFollowCase {
            name: "the last letter clamps to the rail's greatest offset",
            places: cells(4),
            first_in_view: 3,
            last_in_view: 3,
            rail_offset_px: 0,
            rail_height_px: 144,
            expected_px: 48,
        },
        RailFollowCase {
            name: "a range taller than the rail shows its upper letters",
            places: cells(4),
            first_in_view: 1,
            last_in_view: 3,
            rail_offset_px: 0,
            rail_height_px: 96,
            expected_px: 48,
        },
        RailFollowCase {
            name: "a range taller than the rail moves the first visible letter to the top",
            places: cells(4),
            first_in_view: 2,
            last_in_view: 3,
            rail_offset_px: 0,
            rail_height_px: 96,
            expected_px: 96,
        },
        RailFollowCase {
            name: "a section hairline is part of the cell places",
            places: vec![
                Span {
                    top_px: 0,
                    bottom_px: 48,
                },
                Span {
                    top_px: 48,
                    bottom_px: 96,
                },
                Span {
                    top_px: 97,
                    bottom_px: 145,
                },
                Span {
                    top_px: 145,
                    bottom_px: 193,
                },
            ],
            first_in_view: 2,
            last_in_view: 3,
            rail_offset_px: 0,
            rail_height_px: 96,
            expected_px: 97,
        },
        RailFollowCase {
            name: "a tabletop strip moves the cells it shifts",
            places: vec![
                Span {
                    top_px: 0,
                    bottom_px: 48,
                },
                Span {
                    top_px: 60,
                    bottom_px: 108,
                },
                Span {
                    top_px: 108,
                    bottom_px: 156,
                },
            ],
            first_in_view: 1,
            last_in_view: 1,
            rail_offset_px: 0,
            rail_height_px: 96,
            expected_px: 12,
        },
        RailFollowCase {
            name: "no letter in view keeps the rail offset",
            places: cells(4),
            first_in_view: 2,
            last_in_view: 1,
            rail_offset_px: 50,
            rail_height_px: 144,
            expected_px: 50,
        },
        RailFollowCase {
            name: "an index past the rail keeps the rail offset",
            places: cells(4),
            first_in_view: 4,
            last_in_view: 4,
            rail_offset_px: 50,
            rail_height_px: 144,
            expected_px: 50,
        },
        RailFollowCase {
            name: "a rail taller than its cells stays at the top",
            places: vec![
                Span {
                    top_px: 0,
                    bottom_px: 48,
                },
                Span {
                    top_px: 48,
                    bottom_px: 96,
                },
            ],
            first_in_view: 0,
            last_in_view: 1,
            rail_offset_px: 0,
            rail_height_px: 200,
            expected_px: 0,
        },
        RailFollowCase {
            name: "a rail with no visible height keeps the rail offset",
            places: cells(4),
            first_in_view: 2,
            last_in_view: 3,
            rail_offset_px: 50,
            rail_height_px: 0,
            expected_px: 50,
        },
    ];
}

/// Every row of the shared table answers its expected rail offset.
#[test]
fn the_shared_table_answers_each_rail_offset() {
    for case in shared_cases() {
        let places: Vec<RailLetterPlace> = case
            .places
            .iter()
            .map(|span| {
                return RailLetterPlace {
                    top_px: span.top_px,
                    bottom_px: span.bottom_px,
                };
            })
            .collect();
        let answer: i32 = rail_offset_showing_letters(
            case.first_in_view,
            case.last_in_view,
            &places,
            case.rail_offset_px,
            case.rail_height_px,
        );
        assert_eq!(answer, case.expected_px, "{}", case.name);
    }
}
