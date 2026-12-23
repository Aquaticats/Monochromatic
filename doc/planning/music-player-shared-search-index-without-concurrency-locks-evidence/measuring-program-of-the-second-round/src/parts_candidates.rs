//! Parts-search candidate types and the global ordering helpers.

/// Import the harness shared imports and constants from the crate root.
use super::*;

//region Parts search: the same matching and ordering across immutable 65,536-track parts
/// A matching track or folder candidate together with the part it came from.
#[derive(Clone, Copy)]
struct GlobalCandidate {
    /// Index of the immutable index part that owns this candidate.
    part: usize,
    /// The part-local rank record with tier,
    /// normalized length and id.
    ranked: Ranked,
}

/// A global candidate carrying the ordering key and global library position used in ties.
struct KeyedGlobal {
    /// Index of the part this candidate was ranked in.
    part: usize,
    /// The part-local rank record the candidate keeps.
    ranked: Ranked,
    /// The lowercased or root-collated name key compared before path and kind.
    key: String,
    /// The display path or folder name used as the next ordering tie-breaker.
    sort_path: String,
    /// True for a track id and false for a folder id,
    /// ordering tracks before folders at the end.
    is_track: bool,
    /// Position of a track id across all parts,
    /// absent for a folder.
    global_position: Option<u32>,
}

/// Returns the ASCII lowercase or ICU root collation key a candidate name sorts by.
fn ordering_key(name: &str) -> String {
    if name.is_ascii() {
        return name.to_ascii_lowercase();
    }
    return collation_key(name);
}

/// Decodes a candidate id into the display name shown and the path used for ties.
fn candidate_name_path(parts: &[SearchIndex], candidate: GlobalCandidate) -> (String, String) {
    let part = &parts[candidate.part];
    let id = candidate.ranked.id;
    if id & FOLDER_BIT == 0 {
        let path = part.path(id as usize);
        return (track_title_for(path), path.to_string());
    }
    let slot = id & !FOLDER_BIT;
    let name = if slot == ROOT_FOLDER_SLOT {
        UNFILED.to_string()
    } else {
        match part.folder(slot as usize) {
            Some(record) => record.name.clone(),
            None => String::new(),
        }
    };
    return (name.clone(), name);
}

/// Adds the ordering key,
/// sort path,
/// kind and global position to one candidate.
fn keyed_global(parts: &[SearchIndex], bases: &[u32], candidate: GlobalCandidate) -> KeyedGlobal {
    let (name, sort_path) = candidate_name_path(parts, candidate);
    let is_track = candidate.ranked.id & FOLDER_BIT == 0;
    let global_position = is_track.then_some(bases[candidate.part] + candidate.ranked.id);
    return KeyedGlobal {
        part: candidate.part,
        ranked: candidate.ranked,
        key: ordering_key(&name),
        sort_path,
        is_track,
        global_position,
    };
}

/// Compares two global candidates by tier,
/// length,
/// key,
/// path,
/// kind and global position.
fn full_order_global(left: &KeyedGlobal, right: &KeyedGlobal) -> std::cmp::Ordering {
    let left_kind: bool = left.is_track;
    let right_kind: bool = right.is_track;
    let by_tier = left.ranked.tier.cmp(&right.ranked.tier);
    if by_tier != std::cmp::Ordering::Equal {
        return by_tier;
    }
    let by_length = left.ranked.nlen.cmp(&right.ranked.nlen);
    if by_length != std::cmp::Ordering::Equal {
        return by_length;
    }
    let by_key = left.key.cmp(&right.key);
    if by_key != std::cmp::Ordering::Equal {
        return by_key;
    }
    let by_path = left.sort_path.cmp(&right.sort_path);
    if by_path != std::cmp::Ordering::Equal {
        return by_path;
    }
    let by_kind = left_kind.cmp(&right_kind);
    if by_kind != std::cmp::Ordering::Equal {
        return by_kind;
    }
    return left.global_position.cmp(&right.global_position);
}

/// Keeps the SEARCH_RESULT_LIMIT best candidates in the global tie order.
fn select_best_global(
    parts: &[SearchIndex],
    bases: &[u32],
    mut matched: Vec<GlobalCandidate>,
    keep: usize,
) -> Vec<GlobalCandidate> {
    if keep == 0 {
        return Vec::new();
    }
    let mut survivors: Vec<KeyedGlobal> = if matched.len() > keep {
        matched.select_nth_unstable_by_key(keep - 1, |c| (c.ranked.tier, c.ranked.nlen));
        let cut = (matched[keep - 1].ranked.tier, matched[keep - 1].ranked.nlen);
        let mut better: Vec<KeyedGlobal> = Vec::with_capacity(keep);
        let mut tied: Vec<KeyedGlobal> = Vec::new();
        for candidate in matched {
            let pair = (candidate.ranked.tier, candidate.ranked.nlen);
            if pair < cut {
                better.push(keyed_global(parts, bases, candidate));
            } else if pair == cut {
                tied.push(keyed_global(parts, bases, candidate));
            }
        }
        let places = keep - better.len();
        tied.sort_by(full_order_global);
        tied.truncate(places);
        better.extend(tied);
        better
    } else {
        let mut converted: Vec<KeyedGlobal> = Vec::with_capacity(matched.len());
        for candidate in matched {
            converted.push(keyed_global(parts, bases, candidate));
        }
        converted
    };
    survivors.sort_by(full_order_global);
    let mut best: Vec<GlobalCandidate> = Vec::with_capacity(survivors.len());
    for entry in survivors {
        best.push(GlobalCandidate {
            part: entry.part,
            ranked: entry.ranked,
        });
    }
    return best;
}

/// Returns the parent folder text of a track display path,
/// or None at the root.
fn parent_context_for(display_path: &str) -> Option<String> {
    let parent: &str = match display_path.rsplit_once('/') {
        Some((parent_path, _file_name)) => parent_path,
        None => "",
    };
    if parent.is_empty() {
        return None;
    }
    return Some(parent.to_string());
}

/// Builds the folder or track SearchResult for one global candidate.
fn result_for_global(
    parts: &[SearchIndex],
    bases: &[u32],
    candidate: GlobalCandidate,
    terms: &[String],
) -> SearchResult {
    let tier = i32::from(candidate.ranked.tier);
    let id = candidate.ranked.id;
    if id & FOLDER_BIT != 0 {
        let slot = id & !FOLDER_BIT;
        let name: String = if slot == ROOT_FOLDER_SLOT {
            UNFILED.to_string()
        } else {
            match parts[candidate.part].folder(slot as usize) {
                Some(record) => record.name.clone(),
                None => UNFILED.to_string(),
            }
        };
        return SearchResult {
            kind: SearchResultKind::Folder,
            name_highlights: highlight_ranges_for_terms(&name, terms),
            folder_name: name.clone(),
            name,
            parent_context: None,
            index_in_library: None,
            tier,
            parent_highlights: Vec::new(),
        };
    }
    let part = &parts[candidate.part];
    let path = part.path(id as usize);
    let title = track_title_for(path);
    let parent_context = parent_context_for(path);
    let parent_highlights = match &parent_context {
        Some(parent_path) => highlight_ranges_for_terms(parent_path, terms),
        None => Vec::new(),
    };
    let (top_folder, segments) = folder_of(path);
    let folder_name = match top_folder {
        Some(name) if segments >= 2 => name.to_string(),
        _ => root_level_folder_label(path),
    };
    let position = bases[candidate.part] as usize + id as usize;
    return SearchResult {
        kind: SearchResultKind::Track,
        name_highlights: highlight_ranges_for_terms(&title, terms),
        name: title,
        parent_context,
        index_in_library: Some(position),
        folder_name,
        tier,
        parent_highlights,
    };
}

/// Returns the first one or two characters of a query term before a word separator.
fn bucket_chunk(term: &str) -> Vec<char> {
    let mut chunk: Vec<char> = Vec::new();
    for character in term.chars() {
        if WORD_SEPARATORS.contains(&character) || chunk.len() == 2 {
            break;
        }
        chunk.push(character);
    }
    return chunk;
}
//endregion

/// Answers one query across the global parts before the tie order is applied.
#[path = "parts_search.rs"]
pub(crate) mod parts_search;
