//! The window font context and the shaped clusters of the Search names it measured (D207).
//!
//! What:
//! `shape_clusters` shapes one name at one weight into grapheme clusters,
//! `ellipsis_width` measures the ellipsis at one size,
//! and `SearchWrapCache` keeps the window's fonts and the measured names on the window thread.
//! Why:
//! `ui/search.slint` draws a result line as pieces side by side so the matched part can have its fill,
//! and pieces do not wrap,
//! so the line break must be decided with the same font and size.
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

/// Lays out text in the window's own fonts,
/// so a measured width matches the drawn one.
use crate::ui_deck_labels::layout_text;

/// The family the window draws with.
const FONT_FAMILY: &str = "Inter Variable";
/// The weight of plain text.
pub(super) const NORMAL_WEIGHT: f32 = 400.0;
/// The weight of a matched or playing piece.
pub(super) const BOLD_WEIGHT: f32 = 700.0;
/// The ellipsis a cut second line ends in.
pub(super) const ELLIPSIS: &str = "…";

/// One grapheme cluster of the shaped name.
#[derive(Clone, Debug)]
pub(super) struct ClusterMetric {
    /// First byte of the cluster in the name.
    pub(super) start: usize,
    /// Byte just past the cluster.
    pub(super) end: usize,
    /// Advance of the cluster in logical pixels.
    pub(super) advance: f32,
}

/// The shaped clusters of one name at both weights.
#[derive(Clone, Debug)]
pub(super) struct CachedName {
    /// Clusters at weight 400.
    pub(super) regular: Vec<ClusterMetric>,
    /// Clusters at weight 700.
    pub(super) bold: Vec<ClusterMetric>,
}

/// The window thread's measuring context and the names it has measured.
pub(super) struct SearchWrapCache {
    /// A copy of the window's fonts;
    /// `None` without a platform.
    pub(super) fonts: Option<parley::FontContext>,
    /// Scratch space of the shaping.
    pub(super) layouts: parley::LayoutContext<()>,
    /// Measured names,
    /// by name and scaled size.
    pub(super) names: std::collections::HashMap<(String, u32), CachedName>,
    /// Width of the ellipsis at one scaled size,
    /// by size bits.
    pub(super) ellipsis_widths: std::collections::HashMap<u32, f32>,
}

thread_local! {
    /// The window thread's cache while Search is open.
    static CACHE: std::cell::RefCell<Option<SearchWrapCache>> = const { std::cell::RefCell::new(None) };
}

/// Takes the cache out of its place,
/// or makes an empty one when Search has measured nothing yet.
/// Whoever takes it gives it back with `keep_cache`,
/// so the next name finds the widths.
pub(super) fn take_cache() -> SearchWrapCache {
    return CACHE.take().unwrap_or_else(new_cache);
}

/// Puts the cache back for the next name.
pub(super) fn keep_cache(cache: SearchWrapCache) {
    CACHE.set(Some(cache));
}

/// Drops the cache with every width in it.
pub(super) fn forget_cache() {
    CACHE.set(None);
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

/// An empty cache with the window's fonts when there is a platform.
fn new_cache() -> SearchWrapCache {
    return SearchWrapCache {
        fonts: fonts_of_window(),
        layouts: parley::LayoutContext::new(),
        names: std::collections::HashMap::new(),
        ellipsis_widths: std::collections::HashMap::new(),
    };
}

/// The start byte of one cluster,
/// which orders the clusters along the name.
fn cluster_start(cluster: &ClusterMetric) -> usize {
    return cluster.start;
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
    clusters.sort_by_key(cluster_start);
    return clusters;
}

/// Clusters for one name at one weight,
/// or approximate ones without a platform.
pub(super) fn shape_clusters(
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
pub(super) fn is_cjk_char(character: char) -> bool {
    let code: u32 = u32::from(character);
    return (0x3040..=0x30FF).contains(&code)
        || (0x3400..=0x4DBF).contains(&code)
        || (0x4E00..=0x9FFF).contains(&code)
        || (0xF900..=0xFAFF).contains(&code)
        || (0xAC00..=0xD7AF).contains(&code)
        || (0x20000..=0x2FA1F).contains(&code);
}

/// Width of the ellipsis at one size.
pub(super) fn ellipsis_width(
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
