//! Search result labels are projections,
//!  never filesystem identities.

/// The window model owns copied labels while native search retains the original paths.
use crate::native::{
    AppWindow,
    ui::SearchEntry,
};
/// Content line numbers and truncation state describe navigation and preview fidelity separately.
use ide_app::search::{
    SearchHit,
    SearchKind,
    SearchResults,
};
/// Bounded immutable rows become one native model replacement per accepted reply.
use slint::{
    ModelRc,
    SharedString,
    VecModel,
};
/// Scope-relative display paths keep the searched directory visible without repeating its full prefix.
use std::{
    path::Path,
    rc::Rc,
};

/// Preserve useful results from either stream and report each actual failure.
pub(super) fn results(
    results: &SearchResults,
    content_only: bool,
) -> (Vec<SearchHit>, String) {
    let mut hits = Vec::new();
    let mut messages = Vec::new();
    if !content_only {
        match &results.paths {
            Ok(paths) => hits.extend(paths.iter().cloned()),
            Err(error) => messages.push(format!("Filename search: {error:#}")),
        }
    }
    match &results.contents {
        Ok(contents) => hits.extend(contents.iter().cloned()),
        Err(error) => messages.push(format!("Content search: {error:#}")),
    }
    return (hits, messages.join("\n"));
}

/// What:
///  `selection` keeps the previously selected hit selected by identity when the new list still holds it,
///  and otherwise selects the first new row.
/// Why:
///  Progress updates add rows later without changing which row the user selected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selection(hits: SearchHit[], previous: SearchHit | undefined): number {
///   if (previous !== undefined) { const index = hits.indexOf(previous); if (index >= 0) return index; }
///   return hits.length === 0 ? -1 : 0;
/// }
/// ```
pub(super) fn selection(
    hits: &[SearchHit],
    previous: Option<&SearchHit>,
) -> i32 {
    if let Some(previous) = previous {
        for (index, hit) in hits.iter().enumerate() {
            if hit == previous {
                return index as i32;
            }
        }
    }
    if hits.is_empty() {
        return -1;
    }
    return 0;
}

/// What:
///  `&[SearchHit]` borrows a variable-length list instead of owning `Vec<SearchHit>` or requiring `[T; N]`.
/// Why:
///  Rendering labels must not consume the paths later used by the open callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// window.rows = hits.map(hit => present(hit, scope));
/// ```
pub(super) fn rows(
    window: &AppWindow,
    hits: &[SearchHit],
    scope: &Path,
    selected: i32,
) {
    let mut rows = Vec::with_capacity(hits.len());
    for hit in hits {
        let path = hit.path.strip_prefix(scope).unwrap_or(&hit.path);
        let (detail, preview) = match &hit.kind {
            SearchKind::Path => ("File".to_string(), String::new()),
            SearchKind::Content {
                line,
                preview,
                truncated,
            } => (
                format!("Line {line}"),
                if *truncated {
                    format!("{preview}…")
                } else {
                    preview.clone()
                },
            ),
        };
        rows.push(SearchEntry {
            path: SharedString::from(path.to_string_lossy().as_ref()),
            detail: SharedString::from(detail),
            preview: SharedString::from(preview),
        });
    }
    window.set_search_entries(ModelRc::from(Rc::new(VecModel::from(rows))));
    window.set_search_selected(selected);
    window.invoke_reset_search_scroll();
}

/// Selection identity survives row insertion into the full result model.
#[cfg(test)]
mod tests {
    use super::selection;
    use ide_app::search::{
        SearchHit,
        SearchKind,
    };
    use std::path::PathBuf;

    /// One content hit with a unique path and line.
    fn content(path: &str, line: usize) -> SearchHit {
        return SearchHit {
            path: PathBuf::from(path),
            kind: SearchKind::Content {
                line,
                preview: "text".to_string(),
                truncated: false,
            },
        };
    }

    /// A content row selected before path rows arrive keeps its new index.
    #[test]
    fn selected_hit_follows_its_new_index_when_earlier_rows_arrive() {
        let selected = content("/project/src/lib.rs", 3);
        assert_eq!(selection(&[selected.clone()], Some(&selected)), 0);
        let path_hit = SearchHit {
            path: PathBuf::from("/project/src/lib.rs"),
            kind: SearchKind::Path,
        };
        let later = vec![path_hit, selected.clone()];
        assert_eq!(selection(&later, Some(&selected)), 1);
        assert_eq!(selection(&[], None), -1);
        assert_eq!(selection(&later, None), 0);
    }
}
