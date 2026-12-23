//! Timing,
//! printing and index-building helpers shared by the round-two measurements.

/// Import the harness shared imports and constants from the crate root.
use super::*;

/// A duration in milliseconds.
pub(crate) fn millis(duration: Duration) -> f64 {
    return duration.as_secs_f64() * 1000.0;
}

/// Prints one tag and its millisecond samples as a tab-separated line.
pub(crate) fn print_ms(tag: &str, samples: &[Duration]) {
    let values: Vec<String> = samples.iter().map(|d| format!("{:.3}", millis(*d))).collect();
    println!("{tag}\t{}", values.join(","));
}

/// Returns the minimum,
/// median and maximum millisecond values of the samples.
fn sorted_stats(samples: &[Duration]) -> (f64, f64, f64) {
    let mut values: Vec<f64> = samples.iter().map(|d| millis(*d)).collect();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = values[values.len() / 2];
    return (values[0], median, values[values.len() - 1]);
}

/// Prints a SUMMARY line with the sample count,
/// minimum,
/// median and maximum.
pub(crate) fn print_summary(tag: &str, samples: &[Duration]) {
    let (min, median, max) = sorted_stats(samples);
    println!("SUMMARY\t{tag}\tcount={}\tmin={min:.3}\tmedian={median:.3}\tmax={max:.3}", samples.len());
}

/// Builds the 1,000-artist library of one million generated track names.
pub(crate) fn library() -> SyntheticLibrary {
    return build_library(TRACKS / 1000, 1000);
}

/// Builds one whole index in BATCH chunks,
/// returning full and remainder push times.
pub(crate) fn build_whole(names: &[String], record_pushes: bool) -> (SearchIndex, Vec<Duration>, Vec<Duration>) {
    let mut index = SearchIndex::new(1);
    let path_bytes: usize = names.iter().map(String::len).sum();
    index.reserve(names.len(), path_bytes, path_bytes / 2);
    let mut full_pushes: Vec<Duration> = Vec::new();
    let mut remainder_pushes: Vec<Duration> = Vec::new();
    for chunk in names.chunks(BATCH) {
        let prepared: PreparedBatch = prepare_batch(chunk);
        let started = Instant::now();
        index.append(prepared);
        let elapsed = started.elapsed();
        if record_pushes {
            if chunk.len() == BATCH {
                full_pushes.push(elapsed);
            } else {
                remainder_pushes.push(elapsed);
            }
        }
    }
    return (index, full_pushes, remainder_pushes);
}

/// Eight-character query drawn from the middle of the library,
/// as the scale test does.
pub(crate) fn eight_char_query(names: &[String]) -> String {
    for name in names.iter().skip(names.len() / 2) {
        let title = track_title_for(name);
        if let Some(word) = title.split(' ').find(|word| return word.chars().count() >= 8) {
            return word.chars().take(8).collect();
        }
    }
    return "qzxjvkqz".to_string();
}

/// Returns the row count of a results state and zero for every other search state.
fn result_count(state: &SearchState) -> usize {
    return match state {
        SearchState::Results { items, .. } => items.len(),
        _ => 0,
    };
}

/// Splits names into the chosen batch size of index parts and records each part global base index.
pub(crate) fn build_parts_with_batch(names: &[String], batch: usize) -> (Vec<SearchIndex>, Vec<u32>) {
    let mut parts: Vec<SearchIndex> = Vec::new();
    let mut bases: Vec<u32> = Vec::new();
    let mut base: u32 = 0;
    for chunk in names.chunks(batch) {
        let mut part = SearchIndex::new(1);
        let path_bytes: usize = chunk.iter().map(String::len).sum();
        part.reserve(chunk.len(), path_bytes, path_bytes / 2);
        part.append(prepare_batch(chunk));
        parts.push(part);
        bases.push(base);
        base += chunk.len() as u32;
    }
    return (parts, bases);
}

/// Splits names into BATCH-sized index parts and records each part global base index.
fn build_parts(names: &[String]) -> (Vec<SearchIndex>, Vec<u32>) {
    return build_parts_with_batch(names, BATCH);
}

/// Sums the heap bytes reported by every immutable index part.
pub(crate) fn parts_heap_bytes(parts: &[SearchIndex]) -> usize {
    return parts.iter().map(SearchIndex::heap_bytes).sum();
}

/// Rebuilds one whole index from every part path and returns it with the merge duration.
pub(crate) fn merge_parts(parts: &[SearchIndex]) -> (SearchIndex, Duration) {
    let started = Instant::now();
    let total_tracks: usize = parts.iter().map(SearchIndex::track_count).sum();
    let total_path_bytes: usize = parts
        .iter()
        .map(|part| {
            let mut bytes: usize = 0;
            for position in 0..part.track_count() {
                bytes += part.path(position).len();
            }
            return bytes;
        })
        .sum();
    let mut merged = SearchIndex::new(1);
    merged.reserve(total_tracks, total_path_bytes, total_path_bytes / 2);
    let mut chunk: Vec<String> = Vec::with_capacity(BATCH);
    for part in parts {
        for position in 0..part.track_count() {
            chunk.push(part.path(position).to_string());
            if chunk.len() == BATCH {
                merged.append(prepare_batch(&chunk));
                chunk.clear();
            }
        }
    }
    if !chunk.is_empty() {
        merged.append(prepare_batch(&chunk));
    }
    return (merged, started.elapsed());
}

/// Measures cold and warm searches over one whole index for a label and query list.
fn measure_index_search(
    prefix: &str,
    index: &SearchIndex,
    queries: &[(&str, &str)],
) {
    let cold_started = Instant::now();
    let cold_state = index.search("k");
    println!(
        "COLD\t{prefix}_search_k_ms={:.3}\trows={}",
        millis(cold_started.elapsed()),
        result_count(&cold_state)
    );
    black_box(cold_state);
    let mut k_warm: Vec<Duration> = Vec::new();
    for _ in 0..REPEATS {
        let started = Instant::now();
        let state = index.search("k");
        k_warm.push(started.elapsed());
        black_box(state);
    }
    print_ms(&format!("{}_SEARCH_K_WARM_MS", prefix.to_uppercase()), &k_warm);
    print_summary(&format!("{prefix}_search_k_warm"), &k_warm);
    for (label, query) in queries {
        let mut samples: Vec<Duration> = Vec::new();
        let mut last_state: Option<SearchState> = None;
        for _ in 0..REPEATS {
            let started = Instant::now();
            let state = index.search(query);
            samples.push(started.elapsed());
            last_state = Some(black_box(state));
        }
        print_ms(
            &format!("{}_SEARCH_{}_MS", prefix.to_uppercase(), label.to_uppercase()),
            &samples,
        );
        print_summary(&format!("{prefix}_search_{label}"), &samples);
        println!(
            "INFO\t{prefix}_search_{label}_rows={}",
            last_state.as_ref().map_or(0, result_count)
        );
    }
}

/// Warms the next un-warmed first character on an index and reports whether one remained.
fn warm_one_step(index: &SearchIndex) -> bool {
    return match warm_characters(index).first() {
        Some(character) => {
            index.warm(*character);
            true
        }
        None => false,
    };
}
