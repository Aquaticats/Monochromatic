//! Deciding where a Search name breaks into two lines and where its second line is cut (D207).
//!
//! What:
//! `wrap_in_cache` measures one name through the cache,
//! keeps every emphasized match span whole,
//! chooses the last boundary that fits on the first line,
//! and cuts the second line with an ellipsis when the name needs more than two.
//! Why:
//! `ui/search.slint` draws a result line as pieces side by side and cannot wrap them,
//! so the line break must be decided here with the same font and size.

/// One piece of a result line,
/// plain or emphasized.
use crate::ui_search_model::Segment;
/// The text layout library Slint draws with.
use i_slint_core::textlayout::sharedparley::parley;

/// The shaped clusters and cache types from the measuring file.
use super::measured_name_clusters::{
    BOLD_WEIGHT,
    CachedName,
    ClusterMetric,
    NORMAL_WEIGHT,
    SearchWrapCache,
    ellipsis_width,
    is_cjk_char,
    shape_clusters,
};
/// The cutting helpers and the laid-out name from the slicing file.
use super::split_result_pieces::{
    WrappedName,
    slice_segments,
    with_ellipsis,
};

/// Whether a character is punctuation a line may break after without a space.
fn is_preferred_break_punctuation(character: char) -> bool {
    return "-‑–—/,.;:!?".contains(character);
}

/// Whether a boundary after a cluster is a preferred break (space,
/// hyphen,
/// punctuation or CJK character).
fn is_preferred_break(
    name: &str,
    clusters: &[ClusterMetric],
    index: usize,
) -> bool {
    let cluster: &ClusterMetric = &clusters[index];
    let text: &str = &name[cluster.start..cluster.end];
    if text.chars().all(char::is_whitespace) {
        return true;
    }
    if text
        .chars()
        .last()
        .is_some_and(is_preferred_break_punctuation)
    {
        return true;
    }
    if text.chars().any(is_cjk_char) {
        return true;
    }
    if let Some(next) = clusters.get(index + 1)
        && name[next.start..next.end].chars().any(is_cjk_char)
    {
        return true;
    }
    return false;
}

/// Whether a byte boundary lies strictly inside any emphasized match span.
fn inside_match(
    boundary: usize,
    highlights: &[(usize, usize)],
) -> bool {
    for (start, end) in highlights {
        if *start < boundary && boundary < *end {
            return true;
        }
    }
    return false;
}

/// Whether a cluster's first byte lies in an emphasized match span,
/// its start included.
fn start_is_inside_a_match(
    start: usize,
    highlights: &[(usize, usize)],
) -> bool {
    for (span_start, span_end) in highlights {
        if *span_start <= start && start < *span_end {
            return true;
        }
    }
    return false;
}

/// The advance of one shaped cluster in logical pixels.
fn metric_advance(cluster: &ClusterMetric) -> f32 {
    return cluster.advance;
}

/// The advance of one cluster at the weight its match state calls for.
fn advance_of_cluster(
    ((at, cluster), (cached, byte_ranges)): (
        (usize, &ClusterMetric),
        (&CachedName, &[(usize, usize)]),
    )
) -> f32 {
    if start_is_inside_a_match(cluster.start, byte_ranges) {
        return cached
            .bold
            .get(at)
            .map(metric_advance)
            .unwrap_or(cluster.advance);
    }
    return cluster.advance;
}

/// The last cluster at or before `last` that is not all whitespace.
fn visible_end_before(
    name: &str,
    clusters: &[ClusterMetric],
    last: usize,
) -> Option<usize> {
    let mut at: usize = last;
    loop {
        let cluster: &ClusterMetric = &clusters[at];
        if !name[cluster.start..cluster.end]
            .chars()
            .all(char::is_whitespace)
        {
            return Some(at);
        }
        if at == 0 {
            return None;
        }
        at -= 1;
    }
}

/// Breaks one name into at most two lines,
/// cutting the second with an ellipsis if needed.
pub(super) fn wrap_in_cache(
    cache: &mut SearchWrapCache,
    name: &str,
    pieces: &[Segment],
    size_px: f32,
    available_width: f32,
) -> WrappedName {
    let key: (String, u32) = (name.to_owned(), size_px.to_bits());
    if !cache.names.contains_key(&key) {
        let regular: Vec<ClusterMetric> = shape_clusters(
            &mut cache.fonts,
            &mut cache.layouts,
            name,
            size_px,
            parley::style::FontWeight::new(NORMAL_WEIGHT),
        );
        let bold: Vec<ClusterMetric> = shape_clusters(
            &mut cache.fonts,
            &mut cache.layouts,
            name,
            size_px,
            parley::style::FontWeight::new(BOLD_WEIGHT),
        );
        cache.names.insert(
            key.clone(),
            CachedName {
                regular,
                bold,
            },
        );
    }
    let ellipsis: f32 = match cache.ellipsis_widths.get(&size_px.to_bits()).copied() {
        Some(width) => width,
        None => {
            let width: f32 = ellipsis_width(&mut cache.fonts, &mut cache.layouts, size_px);
            cache.ellipsis_widths.insert(size_px.to_bits(), width);
            width
        }
    };
    let mut byte_ranges: Vec<(usize, usize)> = Vec::new();
    let mut offset: usize = 0;
    for piece in pieces {
        let end: usize = offset + piece.text.len();
        if piece.emphasized {
            byte_ranges.push((offset, end));
        }
        offset = end;
    }
    let cached: &CachedName = match cache.names.get(&key) {
        Some(cached) => cached,
        None => {
            return WrappedName {
                first: pieces.to_vec(),
                second: Vec::new(),
                cut: false,
            };
        }
    };
    let clusters: &[ClusterMetric] = &cached.regular;
    if clusters.is_empty() {
        return WrappedName {
            first: pieces.to_vec(),
            second: Vec::new(),
            cut: false,
        };
    }
    let bold_advances: Vec<f32> = clusters
        .iter()
        .enumerate()
        .zip(std::iter::repeat((cached, byte_ranges.as_slice())))
        .map(advance_of_cluster)
        .collect();
    let mut prefix: Vec<f32> = Vec::with_capacity(clusters.len() + 1);
    prefix.push(0.0);
    for advance in &bold_advances {
        let last: f32 = prefix[prefix.len() - 1];
        prefix.push(last + advance);
    }
    let total: f32 = prefix[clusters.len()];
    if total <= available_width {
        return WrappedName {
            first: pieces.to_vec(),
            second: Vec::new(),
            cut: false,
        };
    }
    let mut best_any: Option<usize> = None;
    let mut best_preferred: Option<usize> = None;
    for index in 0..clusters.len().saturating_sub(1) {
        let boundary: usize = clusters[index + 1].start;
        if inside_match(boundary, &byte_ranges) {
            continue;
        }
        let Some(visible_end) = visible_end_before(name, clusters, index) else {
            continue;
        };
        let width: f32 = prefix[visible_end + 1];
        if width > available_width {
            break;
        }
        best_any = Some(index);
        if is_preferred_break(name, clusters, index) {
            best_preferred = Some(index);
        }
    }
    let line1_last: usize = best_preferred.or(best_any).unwrap_or(0);
    let Some(line1_visible_end) = visible_end_before(name, clusters, line1_last) else {
        return WrappedName {
            first: pieces.to_vec(),
            second: Vec::new(),
            cut: false,
        };
    };
    let line1_end_byte: usize = clusters[line1_visible_end].end;
    let first: Vec<Segment> = slice_segments(pieces, 0, line1_end_byte);
    let mut line2_start: usize = line1_last + 1;
    while line2_start < clusters.len()
        && name[clusters[line2_start].start..clusters[line2_start].end]
            .chars()
            .all(char::is_whitespace)
    {
        line2_start += 1;
    }
    if line2_start >= clusters.len() {
        return WrappedName {
            first,
            second: Vec::new(),
            cut: false,
        };
    }
    let line2_width: f32 = total - prefix[line2_start];
    if line2_width <= available_width {
        let second: Vec<Segment> = slice_segments(pieces, clusters[line2_start].start, name.len());
        return WrappedName {
            first,
            second,
            cut: false,
        };
    }
    let budget: f32 = (available_width - ellipsis).max(0.0);
    let mut visible_end: Option<usize> = None;
    for index in line2_start..clusters.len() {
        let width: f32 = prefix[index + 1] - prefix[line2_start];
        if width > budget {
            break;
        }
        let boundary: usize = clusters[index].end;
        if inside_match(boundary, &byte_ranges) {
            continue;
        }
        if name[clusters[index].start..clusters[index].end]
            .chars()
            .all(char::is_whitespace)
        {
            continue;
        }
        visible_end = Some(index);
    }
    let second: Vec<Segment> = match visible_end {
        Some(end_index) => {
            let line2_start_byte: usize = clusters[line2_start].start;
            let line2_end_byte: usize = clusters[end_index].end;
            with_ellipsis(slice_segments(pieces, line2_start_byte, line2_end_byte))
        }
        None => with_ellipsis(Vec::new()),
    };
    return WrappedName {
        first,
        second,
        cut: true,
    };
}
