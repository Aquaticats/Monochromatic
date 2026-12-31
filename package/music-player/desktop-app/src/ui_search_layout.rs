//! Breaking a Search result's name and folder into two lines at most (D207).
//!
//! What:
//! `wrap_name` measures a name with Slint's parley font context,
//! breaks it into at most two lines while keeping every match span whole,
//! and truncates the second line with an ellipsis when the name needs more.
//! Why:
//! `ui/search.slint` draws a result line as pieces side by side so the matched part can have its fill,
//! and pieces do not wrap,
//! so the line break must be decided here with the same font and size.
//! Widths are kept by name while Search is open,
//! because results change with every letter typed.

/// Goes through the window's own font context.
use i_slint_core::context::{
    SlintContext,
    with_existing_context,
};
/// The text layout library Slint draws with.
use i_slint_core::textlayout::sharedparley::parley;
/// The non-spacing mark helper and cluster boundaries.
use search_core::non_spacing_mark::cluster_starts;

/// The family the window draws with (`default-font-family` in `app_window.slint`).
use crate::ui_deck_labels::layout_text;
/// One piece of a result line,
/// plain or emphasized.
use crate::ui_search_model::Segment;

/// The family the window draws with.
const FONT_FAMILY: &str = "Inter Variable";
/// The weight of plain text.
const NORMAL_WEIGHT: f32 = 400.0;
/// The weight of a matched or playing piece.
const BOLD_WEIGHT: f32 = 700.0;
/// The ellipsis a cut second line ends in.
const ELLIPSIS: &str = "…";

/// One grapheme cluster of the shaped name.
#[derive(Clone, Debug)]
struct ClusterMetric {
    /// First byte of the cluster in the name.
    start: usize,
    /// Byte just past the cluster.
    end: usize,
    /// Advance of the cluster in logical pixels.
    advance: f32,
}

/// The shaped clusters of one name at both weights.
#[derive(Clone, Debug)]
struct CachedName {
    /// Clusters at weight 400.
    regular: Vec<ClusterMetric>,
    /// Clusters at weight 700.
    bold: Vec<ClusterMetric>,
}

/// The window thread's measuring context and the names it has measured.
struct SearchWrapCache {
    /// A copy of the window's fonts;
    /// `None` without a platform.
    fonts: Option<parley::FontContext>,
    /// Scratch space of the shaping.
    layouts: parley::LayoutContext<()>,
    /// Measured names,
    /// by name and scaled size.
    names: std::collections::HashMap<(String, u32), CachedName>,
    /// Width of the ellipsis at one scaled size,
    /// by size bits.
    ellipsis_widths: std::collections::HashMap<u32, f32>,
}

thread_local! {
    /// The window thread's cache while Search is open.
    static CACHE: std::cell::RefCell<Option<SearchWrapCache>> = const { std::cell::RefCell::new(None) };
}

/// One name laid out for the Search page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WrappedName {
    /// Pieces of the first line.
    pub(crate) first: Vec<Segment>,
    /// Pieces of the second line,
    /// empty when the name fits one line.
    pub(crate) second: Vec<Segment>,
    /// Whether the name needed more than two lines and was cut.
    pub(crate) cut: bool,
}

/// The context handle,
/// cloned so it outlives the callback that lends it.
fn context_clone(context: &SlintContext) -> SlintContext {
    return context.clone();
}

/// Clones the window's font context,
/// or `None` without a platform.
fn fonts_of_window() -> Option<parley::FontContext> {
    return match with_existing_context(context_clone) {
        Ok(context) => Some(context.font_context().borrow().inner.clone()),
        Err(error) => {
            tracing::warn!(%error, "no font context, so Search names are measured approximately");
            return None;
        }
    };
}

/// Forgets every measured name;
/// called when Search opens or closes.
pub(crate) fn clear_cache() {
    CACHE.with(|cache| {
        *cache.borrow_mut() = None;
    });
}

/// The clusters of one shaped line,
/// in logical byte order.
fn clusters_of(layout: &parley::Layout<()>) -> Vec<ClusterMetric> {
    let mut clusters: Vec<ClusterMetric> = Vec::new();
    if let Some(line) = layout.lines().next() {
        for run in line.runs() {
            for cluster in run.clusters() {
                let range: std::ops::Range<usize> = cluster.text_range();
                clusters.push(ClusterMetric {
                    start: range.start,
                    end: range.end,
                    advance: cluster.advance(),
                });
            }
        }
    }
    clusters.sort_by_key(|cluster| return cluster.start);
    return clusters;
}

/// Clusters for one name at one weight,
/// or approximate ones without a platform.
fn shape_clusters(
    fonts: &mut Option<parley::FontContext>,
    layouts: &mut parley::LayoutContext<()>,
    name: &str,
    size_px: f32,
    weight: parley::style::FontWeight,
) -> Vec<ClusterMetric> {
    if let Some(context) = fonts.as_mut() {
        let layout: parley::Layout<()> =
            layout_text(context, layouts, name, size_px, FONT_FAMILY, weight, 0.0);
        let clusters: Vec<ClusterMetric> = clusters_of(&layout);
        if !clusters.is_empty() {
            return clusters;
        }
    }
    let starts: Vec<usize> = cluster_starts(name);
    let mut clusters: Vec<ClusterMetric> = Vec::with_capacity(starts.len());
    for (at, start) in starts.iter().copied().enumerate() {
        let end: usize = starts.get(at + 1).copied().unwrap_or(name.len());
        let piece: &str = &name[start..end];
        let first: Option<char> = piece.chars().next();
        let advance: f32 = if first.is_some_and(char::is_whitespace) {
            size_px * 0.3
        } else if first.is_some_and(is_cjk_char) {
            size_px
        } else {
            size_px * 0.55
        };
        clusters.push(ClusterMetric {
            start,
            end,
            advance,
        });
    }
    return clusters;
}

/// Whether a character breaks lines by itself (kana,
/// Han,
/// Hangul and CJK punctuation).
fn is_cjk_char(character: char) -> bool {
    let code: u32 = u32::from(character);
    return (0x3040..=0x30FF).contains(&code)
        || (0x3400..=0x4DBF).contains(&code)
        || (0x4E00..=0x9FFF).contains(&code)
        || (0xF900..=0xFAFF).contains(&code)
        || (0xAC00..=0xD7AF).contains(&code)
        || (0x20000..=0x2FA1F).contains(&code);
}

/// Whether a boundary after a cluster is a preferred break (space,
/// hyphen or CJK character).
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
        .is_some_and(|character| return "-‑–—/,.;:!?".contains(character))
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
    return highlights
        .iter()
        .any(|(start, end)| return *start < boundary && boundary < *end);
}

/// Cuts `pieces` down to the byte range `start..end`.
fn slice_segments(
    pieces: &[Segment],
    start: usize,
    end: usize,
) -> Vec<Segment> {
    let mut sliced: Vec<Segment> = Vec::new();
    let mut offset: usize = 0;
    for piece in pieces {
        let piece_end: usize = offset + piece.text.len();
        if piece_end > start && offset < end {
            let from: usize = start.saturating_sub(offset);
            let to: usize = (end - offset).min(piece.text.len());
            if from < to {
                sliced.push(Segment {
                    text: piece.text[from..to].to_owned(),
                    emphasized: piece.emphasized,
                });
            }
        }
        offset = piece_end;
    }
    return sliced;
}

/// Appends the ellipsis to the last plain piece,
/// or as a plain piece of its own.
fn with_ellipsis(mut pieces: Vec<Segment>) -> Vec<Segment> {
    if let Some(last) = pieces.last_mut()
        && !last.emphasized
    {
        last.text.push_str(ELLIPSIS);
        return pieces;
    }
    pieces.push(Segment {
        text: ELLIPSIS.to_owned(),
        emphasized: false,
    });
    return pieces;
}

/// Width of the ellipsis at one size.
fn ellipsis_width(
    fonts: &mut Option<parley::FontContext>,
    layouts: &mut parley::LayoutContext<()>,
    size_px: f32,
) -> f32 {
    if let Some(context) = fonts.as_mut() {
        return layout_text(
            context,
            layouts,
            ELLIPSIS,
            size_px,
            FONT_FAMILY,
            parley::style::FontWeight::new(NORMAL_WEIGHT),
            0.0,
        )
        .full_width()
        .ceil();
    }
    return size_px * 0.6;
}

/// Breaks one name into at most two lines,
/// cutting the second with an ellipsis if needed.
fn wrap_in_cache(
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
        .map(|(at, cluster)| {
            let emphasized: bool = byte_ranges
                .iter()
                .any(|(start, end)| return *start <= cluster.start && cluster.start < *end);
            if emphasized {
                return cached
                    .bold
                    .get(at)
                    .map(|bold| return bold.advance)
                    .unwrap_or(cluster.advance);
            }
            return cluster.advance;
        })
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
    let visible_end_before = |last: usize| -> Option<usize> {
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
    };
    let mut best_any: Option<usize> = None;
    let mut best_preferred: Option<usize> = None;
    for index in 0..clusters.len().saturating_sub(1) {
        let boundary: usize = clusters[index + 1].start;
        if inside_match(boundary, &byte_ranges) {
            continue;
        }
        let Some(visible_end) = visible_end_before(index) else {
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
    let Some(line1_visible_end) = visible_end_before(line1_last) else {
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

/// What:
/// `wrap_name` breaks one Search name into at most two lines at the current font size and width.
/// Why:
/// the Search page draws pieces side by side and cannot wrap them;
/// this decides where each line ends and where an ellipsis cuts a name that needs more than two lines.
pub(crate) fn wrap_name(
    name: &str,
    pieces: &[Segment],
    size_px: f32,
    available_width: f32,
) -> WrappedName {
    return CACHE.with(|slot| {
        let mut borrow = slot.borrow_mut();
        let held: &mut SearchWrapCache = borrow.get_or_insert_with(|| {
            return SearchWrapCache {
                fonts: fonts_of_window(),
                layouts: parley::LayoutContext::new(),
                names: std::collections::HashMap::new(),
                ellipsis_widths: std::collections::HashMap::new(),
            };
        });
        return wrap_in_cache(held, name, pieces, size_px, available_width);
    });
}
