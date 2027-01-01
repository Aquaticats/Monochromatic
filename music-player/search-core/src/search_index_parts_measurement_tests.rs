// What: The ignored scale measurements of one-character answers held on a parts snapshot.
// Why:  The owner reads arm-by-arm costs against the type as main has it and the whole index's cold and warm cache,
//       at one million generated names in equal parts and at the owner's library size; it runs in release alone.
// What they answer:
//   the one-character answers' cost against no answers and the whole index (`one_character_answers_measurement_against_no_answers_and_whole_index`),
//   installing a side-built library with and without carried answers (`library_install_measurement_with_and_without_answers`),
//   and whole loads, appends and the searches after them at the apps' batch sizes (`app_batch_sizes_measurement_with_and_without_answers`).
// When to run them:
//   before and after a change to the answer map, the side-built install or the append path, in a release build and alone;
//   never on every push because they build million-name generated libraries.
// How (run from package/music-player/search-core, alone in a release build):
//   `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(one_character_answers_measurement_against_no_answers_and_whole_index)'`;
//   `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(library_install_measurement_with_and_without_answers)'`;
//   `cargo nextest run --release --all-features --run-ignored only --no-capture -E 'test(app_batch_sizes_measurement_with_and_without_answers)'`.
// Why they hold these costs as debts: the owner's answer of 2026-12-20 makes the writer costs limits whose lowering goes on.
use std::collections::HashMap;
use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

use crate::scale_library_tests;
use crate::search_index::SearchIndex;
use crate::search_index_batch::prepare_batch;
use crate::search_index_parts::{
    IndexSnapshot,
    SearchIndexParts,
};
use crate::search_results::SearchState;

// What: The generated million-track library size.
// Why:  The scale layouts split exactly one million names into equal parts.
const RUN_TRACKS: usize = 1_000_000;
// What: The generated owner-size library of 4,100 names.
// Why:  The owner's library is one part at about this size.
const OWNER_TRACKS: usize = 4_100;
// What: The number of extra generated names in one appended batch.
// Why:  The written cost question asks for one more 10,000-name batch.
const EXTRA_TRACKS: usize = 10_000;
// What: The whole-index build batch size.
// Why:  The control whole index uses the same Android-sized batches as the earlier crate measurements.
const WHOLE_INDEX_BATCH: usize = 65_536;
// What: The batch size of the whole million-name load measurement.
// Why:  The load question asks for batches of 10,000 names.
const LOAD_BATCH: usize = 10_000;
// What: How many loads feed each cold-search comparison in one run.
// Why:  Two cold loads per run beside repeated controls give a spread to compare the cold difference against.
const COLD_SAMPLES: usize = 2;
// What: How many paired samples each repeated-search comparison takes in one run.
// Why:  Five pairs give a control spread inside one run for the repeated search cost.
const REPEATS_SEARCH: usize = 5;
// What: How many paired samples each write and after-append comparison takes in one run.
// Why:  Three pairs show the write and control spread without making the scale run too long.
const REPEATS_WRITE: usize = 3;
// What: How many paired loads each load comparison takes in one run.
// Why:  Three pairs show the load control spread inside one run.
const REPEATS_LOAD: usize = 3;
// What: The one character whose first search and repeated search are timed.
// Why:  It matches the earlier measurement's one-character query so figures compare.
const TIMED_CHARACTER: &str = "k";

// What: Prints one tab-separated figure line.
// Why:  Raw logs keep every paired sample so a reader can recompute medians and control spreads.
fn emit(
    tag: &str,
    fields: &[(&str, String)],
) {
    let mut text: String = tag.to_string();
    for (key, value) in fields {
        text.push('\t');
        text.push_str(key);
        text.push('=');
        text.push_str(value);
    }
    println!("{text}");
}

// What: Formats a millisecond value with six decimal places.
// Why:  One precision lets paired differences and spreads compare directly and keeps a clear's sub-millisecond cost visible.
fn fmt_ms(value: f64) -> String {
    return format!("{value:.6}");
}

// What: Returns the milliseconds elapsed since `started`.
// Why:  Every timed call reports its own duration in milliseconds.
fn elapsed_ms(started: Instant) -> f64 {
    return started.elapsed().as_secs_f64() * 1000.0;
}

// What: Builds the whole index of `names`, optionally followed by `extra`.
// Why:  Both the expected-answer control and the whole-index cache arms use the same prepared whole index.
fn whole_index_with_extra(
    names: &[String],
    extra: &[String],
) -> SearchIndex {
    let mut index: SearchIndex = SearchIndex::new(1);
    let path_bytes: usize = names.iter().chain(extra.iter()).map(String::len).sum();
    index.reserve(names.len() + extra.len(), path_bytes, path_bytes / 2);
    for chunk in names.chunks(WHOLE_INDEX_BATCH) {
        index.append(prepare_batch(chunk));
    }
    for chunk in extra.chunks(WHOLE_INDEX_BATCH) {
        index.append(prepare_batch(chunk));
    }
    return index;
}

// What: Splits `names` into equal contiguous parts and builds the parts snapshot with or without answers.
// Why:  Both arms must hold the same generated names in the same part layout for a fair comparison.
fn build_parts(
    names: &[String],
    parts_count: usize,
    with_answers: bool,
) -> SearchIndexParts {
    assert!(parts_count > 0, "part count is positive");
    assert_eq!(
        names.len() % parts_count,
        0,
        "the names split into equal parts"
    );
    let chunk_size: usize = names.len() / parts_count;
    let index: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, None);
    let mut position: usize = 0;
    for chunk in names.chunks(chunk_size) {
        let batch = prepare_batch(chunk);
        let accepted: bool = if with_answers {
            index.append(1, position, batch)
        } else {
            index.append_without_answers(1, position, batch)
        };
        assert!(accepted, "the layout append at {position} is accepted");
        position += chunk.len();
    }
    assert_eq!(position, names.len(), "every name is in a part");
    assert_eq!(
        index.track_count(),
        names.len(),
        "the parts snapshot holds every name"
    );
    return index;
}

// What: Swaps the first character of every top-level folder while keeping its byte length.
// Why:  Equal-length path swaps keep the copy cost the same both ways and keep every track title unchanged.
fn equal_length_swapped_names(names: &[String]) -> Vec<String> {
    return names
        .iter()
        .map(|name| {
            let Some((folder, rest)) = name.split_once('/') else {
                return name.clone();
            };
            let Some(first) = folder.chars().next() else {
                return name.clone();
            };
            let replacement: &str = match first.len_utf8() {
                1 if first == 'X' => "Y",
                1 => "X",
                2 if first == 'é' => "è",
                2 => "é",
                3 if first == 'あ' => "い",
                3 => "あ",
                _ => "X",
            };
            return format!("{replacement}{}/{}", &folder[first.len_utf8()..], rest);
        })
        .collect();
}

// What: Builds the query list every equality check uses.
// Why:  Equality must cover one-character, longer, miss and folder queries on the generated library.
fn equality_queries(names: &[String]) -> Vec<String> {
    let mut queries: Vec<String> = vec![
        "k".to_string(),
        "a".to_string(),
        "c".to_string(),
        "m".to_string(),
        "z".to_string(),
        "ka".to_string(),
        "kal".to_string(),
        "qzxjvk".to_string(),
    ];
    for name in names {
        if let Some((folder, _rest)) = name.split_once('/') {
            let trimmed: &str = folder.trim_start_matches("./");
            if !trimmed.is_empty() && trimmed != "." && trimmed != ".." {
                let folder_query: String = trimmed.to_string();
                if !queries.contains(&folder_query) {
                    queries.push(folder_query);
                }
                break;
            }
        }
    }
    return queries;
}

// What: Lists one query for every first character the whole index has a bucket for.
// Why:  Equality checks after load, append and replacement must cover every generated first character.
fn first_character_queries(whole: &SearchIndex) -> Vec<String> {
    let mut queries: Vec<String> = Vec::new();
    for character in whole.first_characters() {
        queries.push(character.to_string());
    }
    return queries;
}

// What: Computes the whole index's answer for every query.
// Why:  Every timed and equality check compares against these expected states.
fn expected_states(
    whole: &SearchIndex,
    queries: &[String],
) -> HashMap<String, SearchState> {
    let mut states: HashMap<String, SearchState> = HashMap::new();
    for query in queries {
        states.insert(query.clone(), whole.search(query));
    }
    return states;
}

// What: Times one whole-index search after clearing its one-character cache when `cold` is true.
// Why:  The whole-index cold and warm arms change only whether its cache already holds the query.
fn timed_whole(
    whole: &mut SearchIndex,
    query: &str,
    cold: bool,
) -> (f64, SearchState) {
    if cold {
        whole.clear_single_character_cache();
    }
    let started: Instant = Instant::now();
    let state: SearchState = black_box(whole.search(query));
    return (elapsed_ms(started), state);
}

// What: Times one search on a parts index with or without its held answers.
// Why:  The parts arms differ only in reading snapshot answers or scanning every part.
fn timed_parts(
    parts: &SearchIndexParts,
    query: &str,
    without_answers: bool,
) -> (f64, SearchState) {
    let started: Instant = Instant::now();
    let state: SearchState = if without_answers {
        black_box(parts.search_without_answers(query))
    } else {
        black_box(parts.search(query))
    };
    return (elapsed_ms(started), state);
}

// What: Times one warm whole-index search without changing its cache.
// Why:  The after-append control searches the already warm whole index with the extra batch.
fn timed_whole_warm(
    whole: &SearchIndex,
    query: &str,
) -> (f64, SearchState) {
    let started: Instant = Instant::now();
    let state: SearchState = black_box(whole.search(query));
    return (elapsed_ms(started), state);
}

// What: Times one after-append search on the two parts arms.
// Why:  Both post-append snapshots have the extra batch and differ only in held answers.
fn timed_post_append_arm(
    arm: &str,
    post_with: &SearchIndexParts,
    post_without: &SearchIndexParts,
    query: &str,
) -> (f64, SearchState) {
    return match arm {
        "post_append_without_answers" => timed_parts(post_without, query, true),
        "post_append_with_answers" => timed_parts(post_with, query, false),
        other => panic!("unknown after-append arm {other}"),
    };
}

// What: Times one named search arm.
// Why:  Paired loops pick a control or an arm by name while alternating their order.
fn timed_search_arm(
    arm: &str,
    with_parts: &SearchIndexParts,
    without_parts: &SearchIndexParts,
    post_with: &SearchIndexParts,
    post_without: &SearchIndexParts,
    whole: &mut SearchIndex,
    query: &str,
) -> (f64, SearchState) {
    return match arm {
        "parts_without_answers" => timed_parts(without_parts, query, true),
        "parts_with_answers" => timed_parts(with_parts, query, false),
        "post_append_without_answers" => timed_parts(post_without, query, true),
        "post_append_with_answers" => timed_parts(post_with, query, false),
        "whole_cold" => timed_whole(whole, query, true),
        "whole_warm" => timed_whole(whole, query, false),
        other => panic!("unknown search arm {other}"),
    };
}

// What: Times appending one prepared extra batch to a fresh wrapper around `snapshot`.
// Why:  Both append arms run against the same baseline snapshot, and only the append call is timed.
fn timed_append_from_snapshot(
    snapshot: &Arc<IndexSnapshot>,
    base_tracks: usize,
    extra: &[String],
    with_answers: bool,
) -> f64 {
    let batch = prepare_batch(extra);
    let index: SearchIndexParts = SearchIndexParts::from_snapshot_for_test(Arc::clone(snapshot));
    let started: Instant = Instant::now();
    let accepted: bool = if with_answers {
        index.append(1, base_tracks, batch)
    } else {
        index.append_without_answers(1, base_tracks, batch)
    };
    let elapsed: f64 = elapsed_ms(started);
    assert!(accepted, "the measured append is accepted");
    drop(black_box(index));
    return elapsed;
}

// What: Times replacing the library from a fresh wrapper around `snapshot`.
// Why:  The replacement arms differ only in whether they build the snapshot's answer map.
fn timed_replace_library_from_snapshot(
    snapshot: &Arc<IndexSnapshot>,
    paths: &[String],
    with_answers: bool,
) -> f64 {
    let index: SearchIndexParts = SearchIndexParts::from_snapshot_for_test(Arc::clone(snapshot));
    let started: Instant = Instant::now();
    let accepted: bool = if with_answers {
        index.replace_library(2, paths)
    } else {
        index.replace_library_without_answers(2, paths)
    };
    let elapsed: f64 = elapsed_ms(started);
    assert!(accepted, "the measured library replacement is accepted");
    drop(black_box(index));
    return elapsed;
}

// What: Times swapping paths from a fresh wrapper around `snapshot`.
// Why:  The path-swap arms differ only in whether they rebuild the snapshot's answer map.
fn timed_replace_paths_from_snapshot(
    snapshot: &Arc<IndexSnapshot>,
    paths: &[String],
    with_answers: bool,
) -> f64 {
    let index: SearchIndexParts = SearchIndexParts::from_snapshot_for_test(Arc::clone(snapshot));
    let started: Instant = Instant::now();
    let accepted: bool = if with_answers {
        index.replace_paths(1, paths)
    } else {
        index.replace_paths_without_answers(1, paths)
    };
    let elapsed: f64 = elapsed_ms(started);
    assert!(accepted, "the measured path swap is accepted");
    drop(black_box(index));
    return elapsed;
}

// What: Times clearing a fresh wrapper around `snapshot`.
// Why:  Both clear arms publish an empty snapshot; only their baseline snapshot differs.
fn timed_clear_from_snapshot(snapshot: &Arc<IndexSnapshot>) -> f64 {
    let index: SearchIndexParts = SearchIndexParts::from_snapshot_for_test(Arc::clone(snapshot));
    let started: Instant = Instant::now();
    let accepted: bool = index.clear(2);
    let elapsed: f64 = elapsed_ms(started);
    assert!(accepted, "the measured clear is accepted");
    drop(black_box(index));
    return elapsed;
}

// What: Times one whole load of `names` in 10,000-name batches with or without answers.
// Why:  The load comparison asks what holding answers costs during a whole load.
fn timed_load(
    names: &[String],
    with_answers: bool,
) -> f64 {
    let started: Instant = Instant::now();
    let index: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, None);
    let mut position: usize = 0;
    for chunk in names.chunks(LOAD_BATCH) {
        let batch = prepare_batch(chunk);
        let accepted: bool = if with_answers {
            index.append(1, position, batch)
        } else {
            index.append_without_answers(1, position, batch)
        };
        assert!(accepted, "the load append at {position} is accepted");
        position += chunk.len();
    }
    let elapsed: f64 = elapsed_ms(started);
    assert_eq!(
        index.track_count(),
        names.len(),
        "the loaded index holds every name"
    );
    drop(black_box(index));
    return elapsed;
}

// What: Measures paired whole loads with and without answers.
// Why:  The load question asks the cost over a million names in 10,000-name batches.
fn measure_load(names: &[String]) {
    for repeat in 0..REPEATS_LOAD {
        let control_first: bool = (repeat % 2) == 0;
        let order: &str = if control_first {
            "control-first"
        } else {
            "arm-first"
        };
        let (ctrl_ms, arm_ms) = if control_first {
            let ctrl_ms: f64 = timed_load(names, false);
            let arm_ms: f64 = timed_load(names, true);
            (ctrl_ms, arm_ms)
        } else {
            let arm_ms: f64 = timed_load(names, true);
            let ctrl_ms: f64 = timed_load(names, false);
            (ctrl_ms, arm_ms)
        };
        emit(
            "PAIR",
            &[
                ("scale", "million".to_string()),
                ("parts", "load".to_string()),
                ("kind", "load".to_string()),
                ("arm", "with_answers".to_string()),
                ("ctrl_arm", "without_answers".to_string()),
                ("order", order.to_string()),
                ("repeat", repeat.to_string()),
                ("ctrl_ms", fmt_ms(ctrl_ms)),
                ("arm_ms", fmt_ms(arm_ms)),
            ],
        );
    }
}

// What: Measures every timed figure for one scale and part layout.
// Why:  Each layout builds its own snapshots and pairs each arm with a control sample from the same binary.
fn measure_layout(
    run: usize,
    layout_index: usize,
    scale_label: &str,
    names: &[String],
    parts_count: usize,
    extra: &[String],
    swapped_names: &[String],
    whole: &mut SearchIndex,
    whole_with_extra: &SearchIndex,
    swapped_whole: &SearchIndex,
    queries: &[String],
    expected: &HashMap<String, SearchState>,
) {
    let parts_text: String = parts_count.to_string();
    let with_parts: SearchIndexParts = build_parts(names, parts_count, true);
    let without_parts: SearchIndexParts = build_parts(names, parts_count, false);
    let with_snapshot: Arc<IndexSnapshot> = Arc::clone(&*with_parts.snapshot.load());
    let without_snapshot: Arc<IndexSnapshot> = Arc::clone(&*without_parts.snapshot.load());
    let with_heap: usize = with_parts.heap_bytes();
    let without_heap: usize = without_parts.heap_bytes();
    emit(
        "HEAP",
        &[
            ("scale", scale_label.to_string()),
            ("parts", parts_text.clone()),
            ("with_answers", with_heap.to_string()),
            ("without_answers", without_heap.to_string()),
            ("answers_added", (with_heap - without_heap).to_string()),
            ("whole_index", whole.heap_bytes().to_string()),
        ],
    );
    let expected_k: SearchState = expected[TIMED_CHARACTER].clone();

    // First one-character search after a load, paired with a cold whole-index control.
    for sample in 0..COLD_SAMPLES {
        for (arm_index, arm) in ["parts_without_answers", "parts_with_answers", "whole_cold"]
            .iter()
            .enumerate()
        {
            let control_first: bool = (sample + arm_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if control_first {
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, true);
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, true);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(
                ctrl_state, expected_k,
                "the cold whole control answer for {arm} matches"
            );
            assert_eq!(
                arm_state, expected_k,
                "the cold {arm} answer matches the whole index"
            );
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("parts", parts_text.clone()),
                    ("kind", "cold".to_string()),
                    ("arm", arm.to_string()),
                    ("ctrl_arm", "whole_index_cold".to_string()),
                    ("order", order.to_string()),
                    ("sample", sample.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }

    // Repeated one-character search, paired with the warm whole-index control.
    let (_warm_ms, warm_state) = timed_whole(whole, TIMED_CHARACTER, false);
    assert_eq!(
        warm_state, expected_k,
        "the warm whole index answers {TIMED_CHARACTER:?} as expected"
    );
    for (arm_index, arm) in ["parts_without_answers", "parts_with_answers", "whole_warm"]
        .iter()
        .enumerate()
    {
        for repeat in 0..REPEATS_SEARCH {
            let control_first: bool = (repeat + arm_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if control_first {
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, false);
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, false);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(
                ctrl_state, expected_k,
                "the repeated whole control answer for {arm} matches"
            );
            assert_eq!(
                arm_state, expected_k,
                "the repeated {arm} answer matches the whole index"
            );
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("parts", parts_text.clone()),
                    ("kind", "repeated".to_string()),
                    ("arm", arm.to_string()),
                    ("ctrl_arm", "whole_index_warm".to_string()),
                    ("order", order.to_string()),
                    ("repeat", repeat.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }

    // Every equality query matches the whole index with and without held answers.
    for (arm, without_answers) in [
        ("parts_with_answers", false),
        ("parts_without_answers", true),
    ] {
        for query in queries {
            let state: SearchState = if without_answers {
                without_parts.search_without_answers(query)
            } else {
                with_parts.search(query)
            };
            assert_eq!(
                &state, &expected[query],
                "{scale_label} parts {parts_count} {arm} differs from the whole index for {query:?}"
            );
        }
        emit(
            "EQUALITY",
            &[
                ("scale", scale_label.to_string()),
                ("parts", parts_text.clone()),
                ("arm", arm.to_string()),
                ("queries", queries.join(",")),
                ("ok", "true".to_string()),
            ],
        );
    }

    // Snapshots after one more 10,000-name batch appended to each baseline arm.
    let post_with: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&with_snapshot));
    assert!(
        post_with.append(1, names.len(), prepare_batch(extra)),
        "the with-answers append after the baseline publishes"
    );
    let post_without: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&without_snapshot));
    assert!(
        post_without.append_without_answers(1, names.len(), prepare_batch(extra)),
        "the without-answers append after the baseline publishes"
    );
    let expected_extra_k: SearchState = whole_with_extra.search(TIMED_CHARACTER);
    let after_append_queries: Vec<String> = first_character_queries(whole_with_extra);
    for query in &after_append_queries {
        let expected_state: SearchState = whole_with_extra.search(query);
        assert_eq!(
            post_with.search(query),
            expected_state,
            "the appended with-answers arm matches for {query:?}"
        );
        assert_eq!(
            post_without.search_without_answers(query),
            expected_state,
            "the appended without-answers arm matches for {query:?}"
        );
    }
    emit(
        "EQUALITY",
        &[
            ("scale", scale_label.to_string()),
            ("parts", parts_text.clone()),
            ("arm", "after_append".to_string()),
            ("queries", after_append_queries.join(",")),
            ("ok", "true".to_string()),
        ],
    );
    let post_with_heap: usize = post_with.heap_bytes();
    let post_without_heap: usize = post_without.heap_bytes();
    emit(
        "HEAP",
        &[
            ("scale", scale_label.to_string()),
            ("parts", format!("{parts_count}_appended")),
            ("with_answers", post_with_heap.to_string()),
            ("without_answers", post_without_heap.to_string()),
            (
                "answers_added",
                (post_with_heap - post_without_heap).to_string(),
            ),
            ("whole_index", whole_with_extra.heap_bytes().to_string()),
        ],
    );

    // What one appended batch costs with and without answers.
    for repeat in 0..REPEATS_WRITE {
        let control_first: bool = (repeat + run + layout_index) % 2 == 0;
        let order: &str = if control_first {
            "control-first"
        } else {
            "arm-first"
        };
        let (ctrl_ms, arm_ms) = if control_first {
            let ctrl_ms: f64 =
                timed_append_from_snapshot(&without_snapshot, names.len(), extra, false);
            let arm_ms: f64 = timed_append_from_snapshot(&with_snapshot, names.len(), extra, true);
            (ctrl_ms, arm_ms)
        } else {
            let arm_ms: f64 = timed_append_from_snapshot(&with_snapshot, names.len(), extra, true);
            let ctrl_ms: f64 =
                timed_append_from_snapshot(&without_snapshot, names.len(), extra, false);
            (ctrl_ms, arm_ms)
        };
        emit(
            "PAIR",
            &[
                ("scale", scale_label.to_string()),
                ("parts", parts_text.clone()),
                ("kind", "append".to_string()),
                ("arm", "with_answers".to_string()),
                ("ctrl_arm", "without_answers".to_string()),
                ("order", order.to_string()),
                ("sample", repeat.to_string()),
                ("ctrl_ms", fmt_ms(ctrl_ms)),
                ("arm_ms", fmt_ms(arm_ms)),
            ],
        );
    }

    // The first one-character search after that append, for both parts arms.
    for (arm_index, arm) in ["post_append_without_answers", "post_append_with_answers"]
        .iter()
        .enumerate()
    {
        for repeat in 0..REPEATS_WRITE {
            let control_first: bool = (repeat + arm_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if control_first {
                let (ctrl_ms, ctrl_state) = timed_whole_warm(whole_with_extra, TIMED_CHARACTER);
                let (arm_ms, arm_state) =
                    timed_post_append_arm(arm, &post_with, &post_without, TIMED_CHARACTER);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) =
                    timed_post_append_arm(arm, &post_with, &post_without, TIMED_CHARACTER);
                let (ctrl_ms, ctrl_state) = timed_whole_warm(whole_with_extra, TIMED_CHARACTER);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(
                ctrl_state, expected_extra_k,
                "the warm whole control answer for {arm} matches"
            );
            assert_eq!(
                arm_state, expected_extra_k,
                "the {arm} answer after append matches the whole index"
            );
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("parts", parts_text.clone()),
                    ("kind", "after_append_search".to_string()),
                    ("arm", arm.to_string()),
                    ("ctrl_arm", "whole_index_with_extra_warm".to_string()),
                    ("order", order.to_string()),
                    ("sample", repeat.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }

    // The three other writers, each paired with the no-answers arm as control.
    for (kind_index, kind) in ["replace_library", "replace_paths", "clear"]
        .iter()
        .enumerate()
    {
        for repeat in 0..REPEATS_WRITE {
            let control_first: bool = (repeat + kind_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, arm_ms) = match *kind {
                "replace_library" => {
                    if control_first {
                        let ctrl_ms: f64 = timed_replace_library_from_snapshot(
                            &without_snapshot,
                            swapped_names,
                            false,
                        );
                        let arm_ms: f64 = timed_replace_library_from_snapshot(
                            &with_snapshot,
                            swapped_names,
                            true,
                        );
                        (ctrl_ms, arm_ms)
                    } else {
                        let arm_ms: f64 = timed_replace_library_from_snapshot(
                            &with_snapshot,
                            swapped_names,
                            true,
                        );
                        let ctrl_ms: f64 = timed_replace_library_from_snapshot(
                            &without_snapshot,
                            swapped_names,
                            false,
                        );
                        (ctrl_ms, arm_ms)
                    }
                }
                "replace_paths" => {
                    if control_first {
                        let ctrl_ms: f64 = timed_replace_paths_from_snapshot(
                            &without_snapshot,
                            swapped_names,
                            false,
                        );
                        let arm_ms: f64 =
                            timed_replace_paths_from_snapshot(&with_snapshot, swapped_names, true);
                        (ctrl_ms, arm_ms)
                    } else {
                        let arm_ms: f64 =
                            timed_replace_paths_from_snapshot(&with_snapshot, swapped_names, true);
                        let ctrl_ms: f64 = timed_replace_paths_from_snapshot(
                            &without_snapshot,
                            swapped_names,
                            false,
                        );
                        (ctrl_ms, arm_ms)
                    }
                }
                "clear" => {
                    if control_first {
                        let ctrl_ms: f64 = timed_clear_from_snapshot(&without_snapshot);
                        let arm_ms: f64 = timed_clear_from_snapshot(&with_snapshot);
                        (ctrl_ms, arm_ms)
                    } else {
                        let arm_ms: f64 = timed_clear_from_snapshot(&with_snapshot);
                        let ctrl_ms: f64 = timed_clear_from_snapshot(&without_snapshot);
                        (ctrl_ms, arm_ms)
                    }
                }
                other => panic!("unknown writer {other}"),
            };
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("parts", parts_text.clone()),
                    ("kind", kind.to_string()),
                    ("arm", "with_answers".to_string()),
                    ("ctrl_arm", "without_answers".to_string()),
                    ("order", order.to_string()),
                    ("sample", repeat.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }

    // One check that each writer's published snapshot searches as a fresh whole index and a cleared one is empty.
    let swapped_queries: Vec<String> = first_character_queries(swapped_whole);
    let swap_check: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&with_snapshot));
    assert!(
        swap_check.replace_paths(1, swapped_names),
        "the equality path swap publishes"
    );
    for query in &swapped_queries {
        assert_eq!(
            swap_check.search(query),
            swapped_whole.search(query),
            "the path-swapped search matches for {query:?}"
        );
    }
    emit(
        "EQUALITY",
        &[
            ("scale", scale_label.to_string()),
            ("parts", parts_text.clone()),
            ("arm", "after_replace_paths".to_string()),
            ("queries", swapped_queries.join(",")),
            ("ok", "true".to_string()),
        ],
    );
    let replace_check: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&with_snapshot));
    assert!(
        replace_check.replace_library(2, swapped_names),
        "the equality library replacement publishes"
    );
    for query in &swapped_queries {
        assert_eq!(
            replace_check.search(query),
            swapped_whole.search(query),
            "the replaced library search matches for {query:?}"
        );
    }
    emit(
        "EQUALITY",
        &[
            ("scale", scale_label.to_string()),
            ("parts", parts_text.clone()),
            ("arm", "after_replace_library".to_string()),
            ("queries", swapped_queries.join(",")),
            ("ok", "true".to_string()),
        ],
    );
    let clear_check: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&with_snapshot));
    assert!(clear_check.clear(2), "the equality clear publishes");
    assert_eq!(
        clear_check.search(TIMED_CHARACTER),
        SearchState::EmptyInventory,
        "the cleared library is empty"
    );
    emit(
        "EQUALITY",
        &[
            ("scale", scale_label.to_string()),
            ("parts", parts_text.clone()),
            ("arm", "after_clear".to_string()),
            ("queries", TIMED_CHARACTER.to_string()),
            ("ok", "true".to_string()),
        ],
    );
}

// What: Measures the one-character answers of the parts type against the no-answers type and the whole index.
// Why:  The round's figures must come through the real type, in release, under the round's CPU quota;
//       it is ignored by default because it builds million-name generated libraries and several snapshots.
#[test]
#[ignore = "builds million generated names to compare one-character answers with no answers and the whole index; run alone in release before a change to the answers map"]
fn one_character_answers_measurement_against_no_answers_and_whole_index() {
    let million_names: Vec<String> = scale_library_tests::build_library(1000, 1000).names;
    assert_eq!(
        million_names.len(),
        RUN_TRACKS,
        "one million generated names"
    );
    let owner_names: Vec<String> = scale_library_tests::build_library(41, 100).names;
    assert_eq!(owner_names.len(), OWNER_TRACKS, "4,100 generated names");
    let extra_names: Vec<String> = scale_library_tests::build_library(100, 100).names;
    assert_eq!(
        extra_names.len(),
        EXTRA_TRACKS,
        "10,000 extra generated names"
    );

    // A whole load of a million names in 10,000-name batches, with and without answers.
    measure_load(&million_names);

    // Whole indexes for the scale and owner libraries, their extra-batch successors and their swapped paths.
    let swapped_million: Vec<String> = equal_length_swapped_names(&million_names);
    let swapped_owner: Vec<String> = equal_length_swapped_names(&owner_names);
    let mut whole_million: SearchIndex = whole_index_with_extra(&million_names, &[]);
    let whole_million_with_extra: SearchIndex =
        whole_index_with_extra(&million_names, &extra_names);
    let whole_million_swapped: SearchIndex = whole_index_with_extra(&swapped_million, &[]);
    let mut whole_owner: SearchIndex = whole_index_with_extra(&owner_names, &[]);
    let whole_owner_with_extra: SearchIndex = whole_index_with_extra(&owner_names, &extra_names);
    let whole_owner_swapped: SearchIndex = whole_index_with_extra(&swapped_owner, &[]);
    let mut million_queries: Vec<String> = equality_queries(&million_names);
    for query in first_character_queries(&whole_million) {
        if !million_queries.contains(&query) {
            million_queries.push(query);
        }
    }
    let mut owner_queries: Vec<String> = equality_queries(&owner_names);
    for query in first_character_queries(&whole_owner) {
        if !owner_queries.contains(&query) {
            owner_queries.push(query);
        }
    }
    let million_expected: HashMap<String, SearchState> =
        expected_states(&whole_million, &million_queries);
    let owner_expected: HashMap<String, SearchState> =
        expected_states(&whole_owner, &owner_queries);
    // Warm the extra-batch whole indexes so their after-append searches are warm controls.
    let _warm_million_extra: SearchState = whole_million_with_extra.search(TIMED_CHARACTER);
    let _warm_owner_extra: SearchState = whole_owner_with_extra.search(TIMED_CHARACTER);

    let mut layout_index: usize = 0;
    for parts_count in [1_usize, 16, 100, 400] {
        measure_layout(
            1,
            layout_index,
            "million",
            &million_names,
            parts_count,
            &extra_names,
            &swapped_million,
            &mut whole_million,
            &whole_million_with_extra,
            &whole_million_swapped,
            &million_queries,
            &million_expected,
        );
        layout_index += 1;
    }
    measure_layout(
        1,
        layout_index,
        "owner",
        &owner_names,
        1,
        &extra_names,
        &swapped_owner,
        &mut whole_owner,
        &whole_owner_with_extra,
        &whole_owner_swapped,
        &owner_queries,
        &owner_expected,
    );
}

// What: The three generated library sizes the app batch-size measurement uses.
// Why:  The note names 4,100, 100,000 and 1,000,000 names.
const APP_BATCH_SCALES: [(&str, usize); 3] =
    [("4100", 4_100), ("100000", 100_000), ("1000000", 1_000_000)];
// What: The three app append batch sizes the measurement uses.
// Why:  Android appends 128 tracks, the desktop scan stream appends 5,000, and the earlier load used 10,000.
const APP_BATCH_SIZES: [usize; 3] = [128, 5_000, 10_000];

// What: Generates the library of `scale` names.
// Why:  Every measured name comes from the scale library generator, never a real library.
fn app_batch_names(scale: usize) -> Vec<String> {
    return match scale {
        4_100 => scale_library_tests::build_library(41, 100).names,
        100_000 => scale_library_tests::build_library(100, 1000).names,
        1_000_000 => scale_library_tests::build_library(1000, 1000).names,
        other => panic!("unknown generated scale {other}"),
    };
}

// What: Generates one extra append batch of `batch` names, distinct from the library names.
// Why:  One append cost and the next search need a generated batch of the app's own batch size.
fn app_batch_extra(batch: usize) -> Vec<String> {
    let base: Vec<String> = scale_library_tests::build_library(1, batch).names;
    assert_eq!(
        base.len(),
        batch,
        "the generated extra batch has {batch} names"
    );
    let mut extra: Vec<String> = Vec::with_capacity(batch);
    for (index, name) in base.iter().enumerate() {
        extra.push(format!("ExtraBatch{batch}/{index:05}/{name}"));
    }
    return extra;
}

// What: Times one whole load of `names` in appends of `batch` names and keeps the loaded index.
// Why:  The batch-size measurement uses the load arm's snapshot as its baseline for append and search.
fn timed_load_batched(
    names: &[String],
    batch: usize,
    with_answers: bool,
) -> (f64, SearchIndexParts) {
    let started: Instant = Instant::now();
    let index: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, None);
    let mut position: usize = 0;
    for chunk in names.chunks(batch) {
        let prepared = prepare_batch(chunk);
        let accepted: bool = if with_answers {
            index.append(1, position, prepared)
        } else {
            index.append_without_answers(1, position, prepared)
        };
        assert!(
            accepted,
            "the batched load append at {position} is accepted"
        );
        position += chunk.len();
    }
    let elapsed: f64 = elapsed_ms(started);
    assert_eq!(
        index.track_count(),
        names.len(),
        "the batched load holds every name"
    );
    return (elapsed, index);
}

// What: Measures one scale and one append batch size with and without held answers.
// Why:  Each scale and batch shape gets its load, append, one-character searches and heap by the round's paired method.
fn measure_app_batch_layout(
    run: usize,
    layout_index: usize,
    scale_label: &str,
    names: &[String],
    batch: usize,
    extra: &[String],
    whole: &mut SearchIndex,
    queries: &[String],
    expected: &HashMap<String, SearchState>,
) {
    let batch_text: String = batch.to_string();
    let mut with_baseline: Option<SearchIndexParts> = None;
    let mut without_baseline: Option<SearchIndexParts> = None;
    for repeat in 0..REPEATS_LOAD {
        let control_first: bool = (repeat + run + layout_index) % 2 == 0;
        let order: &str = if control_first {
            "control-first"
        } else {
            "arm-first"
        };
        let (ctrl_ms, ctrl_index, arm_ms, arm_index) = if control_first {
            let (ctrl_ms, ctrl_index) = timed_load_batched(names, batch, false);
            let (arm_ms, arm_index) = timed_load_batched(names, batch, true);
            (ctrl_ms, ctrl_index, arm_ms, arm_index)
        } else {
            let (arm_ms, arm_index) = timed_load_batched(names, batch, true);
            let (ctrl_ms, ctrl_index) = timed_load_batched(names, batch, false);
            (ctrl_ms, ctrl_index, arm_ms, arm_index)
        };
        emit(
            "PAIR",
            &[
                ("scale", scale_label.to_string()),
                ("batch", batch_text.clone()),
                ("kind", "load".to_string()),
                ("arm", "with_answers".to_string()),
                ("ctrl_arm", "without_answers".to_string()),
                ("order", order.to_string()),
                ("sample", repeat.to_string()),
                ("ctrl_ms", fmt_ms(ctrl_ms)),
                ("arm_ms", fmt_ms(arm_ms)),
            ],
        );
        with_baseline = Some(arm_index);
        without_baseline = Some(ctrl_index);
    }
    let with_parts: SearchIndexParts = with_baseline.expect("the with-answers baseline load ran");
    let without_parts: SearchIndexParts =
        without_baseline.expect("the without-answers baseline load ran");
    let with_snapshot: Arc<IndexSnapshot> = Arc::clone(&*with_parts.snapshot.load());
    let without_snapshot: Arc<IndexSnapshot> = Arc::clone(&*without_parts.snapshot.load());
    let with_heap: usize = with_parts.heap_bytes();
    let without_heap: usize = without_parts.heap_bytes();
    emit(
        "HEAP",
        &[
            ("scale", scale_label.to_string()),
            ("batch", batch_text.clone()),
            ("label", "baseline".to_string()),
            ("with_answers", with_heap.to_string()),
            ("without_answers", without_heap.to_string()),
            ("answers_added", (with_heap - without_heap).to_string()),
            ("whole_index", whole.heap_bytes().to_string()),
        ],
    );
    let expected_k: SearchState = expected[TIMED_CHARACTER].clone();

    // The first one-character search after the batched load, paired with the cold whole index.
    for sample in 0..COLD_SAMPLES {
        for (arm_index, arm) in ["parts_without_answers", "parts_with_answers", "whole_cold"]
            .iter()
            .enumerate()
        {
            let control_first: bool = (sample + arm_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if control_first {
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, true);
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, true);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(
                ctrl_state, expected_k,
                "the batched cold whole control matches"
            );
            assert_eq!(
                arm_state, expected_k,
                "the batched cold {arm} answer matches the whole index"
            );
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("batch", batch_text.clone()),
                    ("kind", "cold".to_string()),
                    ("arm", arm.to_string()),
                    ("ctrl_arm", "whole_index_cold".to_string()),
                    ("order", order.to_string()),
                    ("sample", sample.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }

    // A repeated one-character search after the batched load, paired with the warm whole index.
    let (_warm_ms, warm_state) = timed_whole(whole, TIMED_CHARACTER, false);
    assert_eq!(
        warm_state, expected_k,
        "the batched warm whole index matches"
    );
    for (arm_index, arm) in ["parts_without_answers", "parts_with_answers", "whole_warm"]
        .iter()
        .enumerate()
    {
        for repeat in 0..REPEATS_SEARCH {
            let control_first: bool = (repeat + arm_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if control_first {
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, false);
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) = timed_search_arm(
                    arm,
                    &with_parts,
                    &without_parts,
                    &with_parts,
                    &without_parts,
                    whole,
                    TIMED_CHARACTER,
                );
                let (ctrl_ms, ctrl_state) = timed_whole(whole, TIMED_CHARACTER, false);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(
                ctrl_state, expected_k,
                "the batched repeated whole control matches"
            );
            assert_eq!(
                arm_state, expected_k,
                "the batched repeated {arm} answer matches"
            );
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("batch", batch_text.clone()),
                    ("kind", "repeated".to_string()),
                    ("arm", arm.to_string()),
                    ("ctrl_arm", "whole_index_warm".to_string()),
                    ("order", order.to_string()),
                    ("sample", repeat.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }

    // Every equality query matches the whole index with and without held answers.
    for (arm, without_answers) in [
        ("parts_with_answers", false),
        ("parts_without_answers", true),
    ] {
        for query in queries {
            let state: SearchState = if without_answers {
                without_parts.search_without_answers(query)
            } else {
                with_parts.search(query)
            };
            assert_eq!(
                &state, &expected[query],
                "the batched {arm} answer differs from the whole index for {query:?}"
            );
        }
        emit(
            "EQUALITY",
            &[
                ("scale", scale_label.to_string()),
                ("batch", batch_text.clone()),
                ("arm", arm.to_string()),
                ("queries", queries.join(",")),
                ("ok", "true".to_string()),
            ],
        );
    }

    // Appending one more batch of the app's own size, paired against the no-answers append control.
    for repeat in 0..REPEATS_WRITE {
        let control_first: bool = (repeat + run + layout_index) % 2 == 0;
        let order: &str = if control_first {
            "control-first"
        } else {
            "arm-first"
        };
        let (ctrl_ms, arm_ms) = if control_first {
            let ctrl_ms: f64 =
                timed_append_from_snapshot(&without_snapshot, names.len(), extra, false);
            let arm_ms: f64 = timed_append_from_snapshot(&with_snapshot, names.len(), extra, true);
            (ctrl_ms, arm_ms)
        } else {
            let arm_ms: f64 = timed_append_from_snapshot(&with_snapshot, names.len(), extra, true);
            let ctrl_ms: f64 =
                timed_append_from_snapshot(&without_snapshot, names.len(), extra, false);
            (ctrl_ms, arm_ms)
        };
        emit(
            "PAIR",
            &[
                ("scale", scale_label.to_string()),
                ("batch", batch_text.clone()),
                ("kind", "append".to_string()),
                ("arm", "with_answers".to_string()),
                ("ctrl_arm", "without_answers".to_string()),
                ("order", order.to_string()),
                ("sample", repeat.to_string()),
                ("ctrl_ms", fmt_ms(ctrl_ms)),
                ("arm_ms", fmt_ms(arm_ms)),
            ],
        );
    }

    // Snapshots after that one extra batch, then the first one-character search afterwards.
    let whole_with_extra: SearchIndex = whole_index_with_extra(names, extra);
    let expected_extra_k: SearchState = whole_with_extra.search(TIMED_CHARACTER);
    let post_with: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&with_snapshot));
    assert!(
        post_with.append(1, names.len(), prepare_batch(extra)),
        "the batched with-answers extra append publishes"
    );
    let post_without: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(&without_snapshot));
    assert!(
        post_without.append_without_answers(1, names.len(), prepare_batch(extra)),
        "the batched without-answers extra append publishes"
    );
    let after_append_queries: Vec<String> = first_character_queries(&whole_with_extra);
    for query in &after_append_queries {
        let expected_state: SearchState = whole_with_extra.search(query);
        assert_eq!(
            post_with.search(query),
            expected_state,
            "the batched appended with-answers arm matches for {query:?}"
        );
        assert_eq!(
            post_without.search_without_answers(query),
            expected_state,
            "the batched appended without-answers arm matches for {query:?}"
        );
    }
    emit(
        "EQUALITY",
        &[
            ("scale", scale_label.to_string()),
            ("batch", batch_text.clone()),
            ("arm", "after_append".to_string()),
            ("queries", after_append_queries.join(",")),
            ("ok", "true".to_string()),
        ],
    );
    let post_with_heap: usize = post_with.heap_bytes();
    let post_without_heap: usize = post_without.heap_bytes();
    emit(
        "HEAP",
        &[
            ("scale", scale_label.to_string()),
            ("batch", batch_text.clone()),
            ("label", "appended".to_string()),
            ("with_answers", post_with_heap.to_string()),
            ("without_answers", post_without_heap.to_string()),
            (
                "answers_added",
                (post_with_heap - post_without_heap).to_string(),
            ),
            ("whole_index", whole_with_extra.heap_bytes().to_string()),
        ],
    );
    for (arm_index, arm) in ["post_append_without_answers", "post_append_with_answers"]
        .iter()
        .enumerate()
    {
        for repeat in 0..REPEATS_WRITE {
            let control_first: bool = (repeat + arm_index + run + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if control_first {
                let (ctrl_ms, ctrl_state) = timed_whole_warm(&whole_with_extra, TIMED_CHARACTER);
                let (arm_ms, arm_state) =
                    timed_post_append_arm(arm, &post_with, &post_without, TIMED_CHARACTER);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) =
                    timed_post_append_arm(arm, &post_with, &post_without, TIMED_CHARACTER);
                let (ctrl_ms, ctrl_state) = timed_whole_warm(&whole_with_extra, TIMED_CHARACTER);
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(
                ctrl_state, expected_extra_k,
                "the batched after-append whole control matches"
            );
            assert_eq!(
                arm_state, expected_extra_k,
                "the batched after-append {arm} answer matches"
            );
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("batch", batch_text.clone()),
                    ("kind", "after_append_search".to_string()),
                    ("arm", arm.to_string()),
                    ("ctrl_arm", "whole_index_with_extra_warm".to_string()),
                    ("order", order.to_string()),
                    ("sample", repeat.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
    }
}

// What: Times replacing a library with one built on the side, with and without carried answers.
// Why:
// the desktop's rescan path calls this writer, and it must carry the built answers over rather than recompute them.
fn timed_install_from_live_snapshot(
    live_snapshot: &Arc<IndexSnapshot>,
    generation: u64,
    built: &SearchIndexParts,
    with_answers: bool,
) -> f64 {
    // Wrap the same live baseline snapshot in a fresh index for this timing sample.
    let live: SearchIndexParts =
        SearchIndexParts::from_snapshot_for_test(Arc::clone(live_snapshot));
    let started: Instant = Instant::now();
    let accepted: bool = if with_answers {
        live.replace_library_from_parts(generation, built)
    } else {
        live.replace_library_from_parts_without_answers(generation, built)
    };
    let elapsed: f64 = elapsed_ms(started);
    assert!(accepted, "the measured install is accepted");
    drop(black_box(live));
    return elapsed;
}

// What: Measures installing a side-built library with and without carried answers.
// Why:
// the desktop's every-rescan path installs a side-built library, and the review asks its cost at a million names in
// 10,000-name parts and at 4,100 names.
#[test]
#[ignore = "builds million generated names to measure installing a side-built library with and without answers; run alone in release before a change to install"]
fn library_install_measurement_with_and_without_answers() {
    let live_baseline: SearchIndexParts = SearchIndexParts::new(0);
    let live_snapshot: Arc<IndexSnapshot> = Arc::clone(&*live_baseline.snapshot.load());
    let mut layout_index: usize = 0;
    for (scale_label, scale, parts_count) in
        [("4100", 4_100_usize, 1_usize), ("1000000", 1_000_000, 100)]
    {
        let names: Vec<String> = app_batch_names(scale);
        assert_eq!(
            names.len(),
            scale,
            "the generated library has {scale} names"
        );
        let built_with: SearchIndexParts = build_parts(&names, parts_count, true);
        let built_without: SearchIndexParts = build_parts(&names, parts_count, false);
        let whole: SearchIndex = whole_index_with_extra(&names, &[]);
        let install_queries: Vec<String> = first_character_queries(&whole);
        // One installed snapshot must match the whole index for every generated first character.
        let check_live: SearchIndexParts =
            SearchIndexParts::from_snapshot_for_test(Arc::clone(&live_snapshot));
        assert!(
            check_live.replace_library_from_parts(2, &built_with),
            "the equality install publishes"
        );
        for query in &install_queries {
            assert_eq!(
                check_live.search(query),
                whole.search(query),
                "the installed library matches the whole index for {query:?}"
            );
        }
        emit(
            "EQUALITY",
            &[
                ("scale", scale_label.to_string()),
                ("parts", parts_count.to_string()),
                ("arm", "after_install".to_string()),
                ("queries", install_queries.join(",")),
                ("ok", "true".to_string()),
            ],
        );
        for repeat in 0..REPEATS_WRITE {
            let control_first: bool = (repeat + layout_index) % 2 == 0;
            let order: &str = if control_first {
                "control-first"
            } else {
                "arm-first"
            };
            let (ctrl_ms, arm_ms) = if control_first {
                let ctrl_ms: f64 =
                    timed_install_from_live_snapshot(&live_snapshot, 2, &built_without, false);
                let arm_ms: f64 =
                    timed_install_from_live_snapshot(&live_snapshot, 2, &built_with, true);
                (ctrl_ms, arm_ms)
            } else {
                let arm_ms: f64 =
                    timed_install_from_live_snapshot(&live_snapshot, 2, &built_with, true);
                let ctrl_ms: f64 =
                    timed_install_from_live_snapshot(&live_snapshot, 2, &built_without, false);
                (ctrl_ms, arm_ms)
            };
            emit(
                "PAIR",
                &[
                    ("scale", scale_label.to_string()),
                    ("parts", parts_count.to_string()),
                    ("kind", "install".to_string()),
                    ("arm", "with_answers".to_string()),
                    ("ctrl_arm", "without_answers".to_string()),
                    ("order", order.to_string()),
                    ("sample", repeat.to_string()),
                    ("ctrl_ms", fmt_ms(ctrl_ms)),
                    ("arm_ms", fmt_ms(arm_ms)),
                ],
            );
        }
        layout_index += 1;
    }
}

// What: Measures small app batches with and without held one-character answers.
// Why:
// the desktop scan stream appends 5,000 names, Android appends 128 names and the earlier load used 10,000;
// this ignored measurement reports whole loads, one append, the searches after and the heap at all three batch sizes.
#[test]
#[ignore = "builds up to a million generated names to measure loads and appends at the apps' batch sizes; run alone in release before a change to the append path"]
fn app_batch_sizes_measurement_with_and_without_answers() {
    let mut layout_index: usize = 0;
    for (scale_label, scale) in APP_BATCH_SCALES {
        let names: Vec<String> = app_batch_names(scale);
        assert_eq!(
            names.len(),
            scale,
            "the generated library has {scale} names"
        );
        let mut whole: SearchIndex = whole_index_with_extra(&names, &[]);
        let mut queries: Vec<String> = equality_queries(&names);
        for query in first_character_queries(&whole) {
            if !queries.contains(&query) {
                queries.push(query);
            }
        }
        let expected: HashMap<String, SearchState> = expected_states(&whole, &queries);
        for batch in APP_BATCH_SIZES {
            let extra: Vec<String> = app_batch_extra(batch);
            measure_app_batch_layout(
                1,
                layout_index,
                scale_label,
                &names,
                batch,
                &extra,
                &mut whole,
                &queries,
                &expected,
            );
            layout_index += 1;
        }
    }
}
