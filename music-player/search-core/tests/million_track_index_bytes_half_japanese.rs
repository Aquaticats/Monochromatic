//! Counts the memory the search index holds for a million invented names,
//! half of them Japanese,
//! to report what letting a search start inside a run of Japanese characters costs.
//! The figures and the command are in the package README under
//! "Memory for names with Chinese,
//! Japanese or Korean characters".
//!
//! What it answers:
//! the extra memory the first-character and two-character keys inside Chinese,
//! Japanese or Korean runs cost per track.
//! When to run it:
//! before and after a change to how those runs are keyed or stored,
//! in a release build and never on every push,
//! because it builds a million names.
//! How:
//! `cargo nextest run --release --locked --offline --test million_track_index_bytes_half_japanese --run-ignored only --no-capture`.

/// Import the search index the Android app and the desktop share.
/// What:
///     `SearchIndexParts` holds a library's paths and the tables that answer a search.
/// Why:
///     Its `heap_bytes` is what is counted after `replace_library` fills it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SearchIndexParts } from 'search-core';
/// ```
use search_core::search_index_parts::SearchIndexParts;

/// What:
///     `JAPANESE_PIECES` is the fixed list of Japanese title fragments.
/// Why:
///     A deterministic rotation makes many distinct Japanese characters and pairs without random generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JAPANESE_PIECES = ["東京", "大阪", /* ... */];
/// ```
const JAPANESE_PIECES: [&str; 36] = [
    "東京",
    "大阪",
    "京都",
    "北海道",
    "横浜",
    "名古屋",
    "福岡",
    "札幌",
    "神戸",
    "仙台",
    "夜空",
    "桜並木",
    "星空",
    "雨上がり",
    "風の歌",
    "光",
    "夢",
    "心",
    "花",
    "雪",
    "ラジオ",
    "カフェ",
    "メロディ",
    "ハート",
    "ストーリー",
    "ドリーム",
    "ラブ",
    "ソング",
    "東京の夜",
    "夏の終わり",
    "春の風",
    "冬の朝",
    "秋の空",
    "港の灯",
    "海辺の道",
    "星降る夜",
];

/// What:
///     `names` makes `count` invented display paths,
///     even positions Latin and odd positions Japanese.
/// Why:
///     The measurement compares the same library before and after searches may start inside Japanese runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (count: number): string[] => Array.from({ length: count }, (_, index) => index % 2 === 0 ? `Artist ...` : `歌手...`);
/// ```
fn names(count: usize) -> Vec<String> {
    // Build one name per position from the fixed arrays and formats.
    return (0..count)
        .map(|index| {
            // Even positions keep a Latin path in the shape the crate's other memory test uses.
            if index % 2 == 0 {
                return format!(
                    "Artist {:04}/Album {:02}/{:02} - A Track Titlé {:07}.flac",
                    index / 120,
                    index / 12 % 10,
                    index % 12,
                    index
                );
            }
            // Odd positions rotate three Japanese title pieces and put them in Japanese folders.
            let first: &str = JAPANESE_PIECES[index % JAPANESE_PIECES.len()];
            let second: &str =
                JAPANESE_PIECES[(index / JAPANESE_PIECES.len()) % JAPANESE_PIECES.len()];
            let third: &str = JAPANESE_PIECES
                [(index / (JAPANESE_PIECES.len() * JAPANESE_PIECES.len())) % JAPANESE_PIECES.len()];
            return format!(
                "歌手{:04}/アルバム{:02}/{:02} - {first}{second}の{third}{:07}.flac",
                index / 120,
                index / 12 % 10,
                index % 12,
                index
            );
        })
        .collect();
}

/// What:
///     `#[test]` makes the test runner call the function and `#[ignore]` makes it skip unless asked.
/// Why:
///     The count runs only when somebody asks for it in a release build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test.skip('counts the index bytes with half Japanese names', () => {});
/// ```
#[test]
#[ignore = "builds a million invented names, half Japanese, to count memory per track; run in release before a change to how those runs are keyed"]
fn search_index_bytes_of_a_million_names_half_japanese() {
    // Count one million names so the result is reported per track at the library scale the design names.
    let count: usize = 1_000_000;
    // Build the deterministic half-Latin, half-Japanese library.
    let library: Vec<String> = names(count);
    // Start from an empty parts index of generation zero.
    let index: SearchIndexParts = SearchIndexParts::new(0);
    // Fill the index in one library replacement and require it to accept every name.
    assert!(index.replace_library(1, &library));
    // Count the loaded snapshot's memory, including its held one-character answers.
    let bytes: usize = index.heap_bytes();
    // Print the total and per-track figures a reader of the crate README needs.
    println!(
        "{count} names (half Japanese): search index {bytes} bytes total, {} bytes a track",
        bytes / count
    );
}
