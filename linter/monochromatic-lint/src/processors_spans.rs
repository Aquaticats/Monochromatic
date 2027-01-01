//! What:
//!  Original-host byte/line/column resolution through immutable map layers.
//! Why:
//!  Synthetic text has no reporting address,
//!  while nested comments preserve authored positions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Intersect an authored span at each layer, then resolve the physical host's positions.
//! ```

/// Count the one index a host file's projection builds,
///  which only a test build carries.
#[cfg(test)]
use crate::counted_work;
/// Import common source coordinates and processor models.
use crate::diagnostic::Span;
/// Use the established Markdown UTF-16 position convention.
use crate::markdown_positions::MarkdownPositions;
/// Borrow immutable layer and language records.
use crate::processors_model::{
    Mapping,
    ProcessorLanguage,
};
/// Resolve Rust host positions using its existing byte-column convention.
use crate::rust_source::RustLineIndex;

/// What:
///  The index of the first mapped line whose virtual end lies past an offset.
/// Why:
///  One binary search replaces walking every line of a long doc run for each label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstEndingAfter(lines: MappedLine[], offset: number): number;
/// ```
fn first_ending_after(
    lines: &[crate::processors_model::MappedLine],
    offset: usize,
) -> usize {
    let mut low: usize = 0;
    let mut high: usize = lines.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        #[cfg(test)]
        counted_work::note_mapping_line_step();
        let Some(line) = lines.get(middle) else {
            return low;
        };
        if line.end > offset {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    return low;
}

/// Map one range to its authored intersection in the direct parent.
pub(crate) fn direct(
    mapping: &Mapping,
    start: usize,
    end: usize,
) -> Option<(usize, usize)> {
    if mapping.text.is_empty() && mapping.lines.is_empty() && start == 0 && end == 0 {
        // An empty authored container has an anchor, not synthetic bytes to suppress.
        return Some((mapping.anchor, mapping.anchor));
    }
    // Keep synthetic-only spans absent instead of pinning them to an unrelated source byte.
    let mut first: Option<usize> = None;
    let mut last: usize = 0;
    let index: usize = first_ending_after(mapping.lines.as_slice(), start);
    if start == end {
        if let Some(line) = mapping.lines.get(index) {
            #[cfg(test)]
            counted_work::note_mapping_line_step();
            if line.start <= start && start < line.end
                || start == mapping.text.len() && line.end == start
            {
                let point: usize = line.parent_start + start - line.start;
                return Some((point, point));
            }
        }
        if let Some(line) = mapping.lines.last()
            && start == mapping.text.len()
            && line.end == start
        {
            let point: usize = line.parent_start + start - line.start;
            return Some((point, point));
        }
        return None;
    }
    for line in mapping.lines.iter().skip(index) {
        #[cfg(test)]
        counted_work::note_mapping_line_step();
        if line.start >= end {
            break;
        }
        if line.start < end && line.end > start {
            let mapped_start: usize = line.parent_start + start.max(line.start) - line.start;
            last = line.parent_start + end.min(line.end) - line.start;
            if first.is_none() {
                first = Some(mapped_start);
            }
        }
    }
    // Return a present authored intersection, otherwise preserve explicit absence for synthetic text.
    if let Some(offset) = first {
        return Some((offset, last));
    }
    return None;
}

/// Resolve a nested range to the original host;
///  malformed spans fail before slicing.
pub(crate) fn host_range(
    mapping: &Mapping,
    start: usize,
    end: usize,
) -> Option<(usize, usize)> {
    if start > end
        || end > mapping.text.len()
        || !mapping.text.is_char_boundary(start)
        || !mapping.text.is_char_boundary(end)
    {
        return None;
    }
    let mut current: &Mapping = mapping;
    let mut range: (usize, usize) = (start, end);
    while let Some(parent) = &current.parent {
        range = direct(current, range.0, range.1)?;
        current = parent;
    }
    return Some(range);
}

/// Resolve an extraction failure or empty snippet to its authored container.
pub(crate) fn anchor(mapping: &Mapping) -> usize {
    if let Some(parent) = &mapping.parent {
        // Child anchors use direct-parent coordinates, not prepared-source offsets.
        if let Some((offset, _)) = host_range(parent, mapping.anchor, mapping.anchor) {
            return offset;
        }
        return anchor(parent);
    }
    return mapping.anchor.min(mapping.text.len());
}

/// What:
///  The original host's own line and column index,
///  built once for a host file and reused for every label of every finding in it.
/// Why:
///  Answering one label's line and column walked the host's bytes,
///  and answered a Rust host by parsing it,
///  so a projection that did that for each label cost a file's findings times its size
///  (`AGENTS.md` rule RG2 asks for one linear pass over unbounded input).
///  A Rust doc comment now holds a finding for every line,
///  which is what made that square matter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostPositions = { of: { rust: RustLineIndex } | { markdown: MarkdownPositions } };
/// ```
pub(crate) enum HostPositions {
    /// A Rust host's lines,
    ///  whose column unit is a byte.
    Rust(
        /// The host's own LF line index.
        RustLineIndex,
    ),
    /// A Markdown host's lines,
    ///  whose column unit is a UTF-16 unit.
    Markdown(
        /// The host's own byte and UTF-16 index.
        MarkdownPositions,
    ),
}

/// Render only the kind of index,
///  because the bytes it holds are already in the snapshot beside it.
impl std::fmt::Debug for HostPositions {
    /// Name the host language the index was built for.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            HostPositions::Rust(_) => write!(formatter, "HostPositions::Rust"),
            HostPositions::Markdown(_) => write!(formatter, "HostPositions::Markdown"),
        };
    }
}

/// What:
///  The index a host file's language needs,
///  built on the first question about the file.
/// Why:
///  Every finding of one host file resolves against the same index,
///  so one build answers them all.
impl HostPositions {
    /// What:
    ///  Build the one index the host file's language asks for.
    /// Why:
    ///  Every layer of a projection resolves against the same original bytes,
    ///  so the index is the root's and never a layer's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function build(root: Mapping): HostPositions;
    /// ```
    pub(crate) fn new(root: &Mapping) -> HostPositions {
        #[cfg(test)]
        counted_work::note_host_index(root.text.len());
        if root.language == ProcessorLanguage::Rust {
            return HostPositions::Rust(RustLineIndex::new(root.text.as_str()));
        }
        return HostPositions::Markdown(MarkdownPositions::new(root.text.as_str()));
    }

    /// Resolve one original-host byte range into its own line and column units.
    pub(crate) fn span(
        &self,
        source: &str,
        start: usize,
        length: usize,
    ) -> Span {
        #[cfg(test)]
        counted_work::note_span_query();
        return match self {
            HostPositions::Rust(index) => {
                let mut span: Span = index.span(source, start, length);
                // A mapped range remains exact even when it crosses multiple original physical lines.
                span.length = length;
                span
            }
            HostPositions::Markdown(positions) => positions.span(start, length),
        };
    }
}

/// Resolve line and column units from the original host's language.
pub(crate) fn host_span(
    root: &Mapping,
    start: usize,
    length: usize,
) -> Span {
    return root.positions().span(root.text.as_str(), start, length);
}
