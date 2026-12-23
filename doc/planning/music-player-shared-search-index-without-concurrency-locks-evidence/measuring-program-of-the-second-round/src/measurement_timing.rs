//! Timed paired measurement helpers that interleave a control and an arm in one round.

/// Import the harness shared imports and types from the crate root.
use super::*;
/// Import the sample printing and repeat count the paired arms use.
use crate::measurement_support::{REPEATS, millis, print_ms, print_summary};
/// Import the parallel parts query that the paired arms measure.
use crate::parts_candidates::parts_search::parts_search_parallel;

/// Runs one closure once,
/// sends its value to black_box and returns the elapsed duration.
pub(crate) fn timed(mut run: impl FnMut() -> T) -> Duration {
    let started = Instant::now();
    let value = run();
    let elapsed = started.elapsed();
    black_box(value);
    return elapsed;
}

/// Prints both arms' samples and summaries then their per-sample ratio and millisecond difference.
fn print_pair(
    control_tag: &str,
    test_tag: &str,
    control: &[Duration],
    test: &[Duration],
) {
    print_ms(control_tag, control);
    print_summary(control_tag, control);
    print_ms(test_tag, test);
    print_summary(test_tag, test);
    let ratios: Vec<String> = control
        .iter()
        .zip(test.iter())
        .map(|(c, t)| format!("{:.4}", t.as_secs_f64() / c.as_secs_f64()))
        .collect();
    println!("RATIO\t{test_tag}_over_{control_tag}\t{}", ratios.join(","));
    let diffs: Vec<String> = control
        .iter()
        .zip(test.iter())
        .map(|(c, t)| format!("{:.3}", millis(*t) - millis(*c)))
        .collect();
    println!("DIFF\t{test_tag}_minus_{control_tag}\t{}", diffs.join(","));
}

/// Interleaves whole-index and parallel parts queries for each query and prints each paired arm.
pub(crate) fn measure_parts_pair(
    prefix: &str,
    whole: &SearchIndex,
    parts: &[SearchIndex],
    bases: &[u32],
    queries: &[(&str, &str)],
) {
    for (label, query) in queries {
        let mut control: Vec<Duration> = Vec::new();
        let mut test: Vec<Duration> = Vec::new();
        for repeat in 0..REPEATS {
            if repeat % 2 == 0 {
                control.push(timed(|| whole.search(query)));
                test.push(timed(|| parts_search_parallel(parts, bases, query)));
            } else {
                test.push(timed(|| parts_search_parallel(parts, bases, query)));
                control.push(timed(|| whole.search(query)));
            }
        }
        print_pair(
            &format!("{prefix}_CONTROL_{}_MS", label.to_uppercase()),
            &format!("{prefix}_{}_MS", label.to_uppercase()),
            &control,
            &test,
        );
    }
}

/// Interleaves whole-index and merged-index queries for each query and prints each paired arm.
pub(crate) fn measure_merged_pair(
    prefix: &str,
    whole: &SearchIndex,
    merged: &SearchIndex,
    queries: &[(&str, &str)],
) {
    for (label, query) in queries {
        let mut control: Vec<Duration> = Vec::new();
        let mut test: Vec<Duration> = Vec::new();
        for repeat in 0..REPEATS {
            if repeat % 2 == 0 {
                control.push(timed(|| whole.search(query)));
                test.push(timed(|| merged.search(query)));
            } else {
                test.push(timed(|| merged.search(query)));
                control.push(timed(|| whole.search(query)));
            }
        }
        print_pair(
            &format!("{prefix}_CONTROL_{}_MS", label.to_uppercase()),
            &format!("{prefix}_{}_MS", label.to_uppercase()),
            &control,
            &test,
        );
    }
}
