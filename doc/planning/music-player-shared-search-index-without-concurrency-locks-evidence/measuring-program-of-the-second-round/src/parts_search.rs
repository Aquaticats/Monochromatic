//! Parts-search query evaluation over immutable 65,536-track parts.

/// Import the candidate helpers and harness imports from the parent module.
use super::*;

//region Parts-search query evaluation
/// Answers one query across immutable parts serially without taking a lock.
pub(crate) fn parts_search(parts: &[SearchIndex], bases: &[u32], query: &str) -> SearchState {
    return parts_search_with(parts, bases, query, false);
}

/// Answers one query across immutable parts,
/// using worker threads when the bucket reaches the scan threshold.
pub(crate) fn parts_search_parallel(parts: &[SearchIndex], bases: &[u32], query: &str) -> SearchState {
    return parts_search_with(parts, bases, query, true);
}

/// Runs the shared query scan with parallel bucket scanning enabled or disabled.
fn parts_search_with(
    parts: &[SearchIndex],
    bases: &[u32],
    query: &str,
    parallel: bool,
) -> SearchState {
    let terms: Vec<String> = search_terms(query);
    if terms.is_empty() {
        return SearchState::EmptyQuery;
    }
    let total_tracks: usize = parts.iter().map(SearchIndex::track_count).sum();
    if total_tracks == 0 {
        return SearchState::EmptyInventory;
    }
    let joined: String = terms.join(" ");
    let mut candidates: Vec<GlobalCandidate> = Vec::new();
    let track_total: usize;
    let single_character = match terms.as_slice() {
        [only] => {
            let mut chars = only.chars();
            match (chars.next(), chars.next()) {
                (Some(character), None) if !WORD_SEPARATORS.contains(&character) => Some(character),
                _ => None,
            }
        }
        _ => None,
    };
    if let Some(character) = single_character {
        let mut matched_total: usize = 0;
        for (part_index, part) in parts.iter().enumerate() {
            let (best, matched) = single_character_tracks(part, character);
            matched_total += matched;
            for ranked in best {
                candidates.push(GlobalCandidate { part: part_index, ranked });
            }
        }
        track_total = matched_total;
    } else {
        let mut best_bucket: Option<(Vec<char>, usize)> = None;
        for term in &terms {
            let chunk = bucket_chunk(term);
            if chunk.is_empty() {
                continue;
            }
            let length: usize = parts
                .iter()
                .map(|part| match chunk.as_slice() {
                    [only] => part.bucket_first(*only).len(),
                    [first, second, ..] => part.bucket_pair((*first, *second)).len(),
                    [] => 0,
                })
                .sum();
            let shorter = match &best_bucket {
                Some((_, current)) => length < *current,
                None => true,
            };
            if shorter {
                best_bucket = Some((chunk, length));
            }
        }
        let mut matched_total: usize = 0;
        match best_bucket {
            Some((chunk, bucket_len)) => {
                if parallel && bucket_len >= PARALLEL_SCAN_FROM {
                    let workers: usize = 4.min(parts.len().max(1));
                    let group_size: usize = parts.len().div_ceil(workers).max(1);
                    let mut partials: Vec<(Vec<GlobalCandidate>, usize)> = Vec::new();
                    thread::scope(|scope| {
                        let mut handles: Vec<std::thread::ScopedJoinHandle<'_, (Vec<GlobalCandidate>, usize)>> = Vec::new();
                        for part_start in (0..parts.len()).step_by(group_size) {
                            let part_end: usize = (part_start + group_size).min(parts.len());
                            let chunk_ref: &[char] = chunk.as_slice();
                            let terms_ref: &[String] = terms.as_slice();
                            let joined_ref: &str = joined.as_str();
                            let parts_ref: &[SearchIndex] = parts;
                            handles.push(scope.spawn(move || -> (Vec<GlobalCandidate>, usize) {
                                let mut local: Vec<GlobalCandidate> = Vec::new();
                                let mut local_matched: usize = 0;
                                for part_index in part_start..part_end {
                                    let part: &SearchIndex = &parts_ref[part_index];
                                    let members: &[u32] = match chunk_ref {
                                        [only] => part.bucket_first(*only),
                                        [first, second, ..] => part.bucket_pair((*first, *second)),
                                        [] => &[],
                                    };
                                    for member in members {
                                        let position = *member as usize;
                                        if let Some(tier) = fast_tier(part.norm(position), terms_ref, joined_ref) {
                                            local.push(GlobalCandidate {
                                                part: part_index,
                                                ranked: Ranked {
                                                    tier,
                                                    nlen: part.nlen(position),
                                                    id: *member,
                                                },
                                            });
                                            local_matched += 1;
                                        }
                                    }
                                }
                                return (local, local_matched);
                            }));
                        }
                        for handle in handles {
                            partials.push(handle.join().expect("part scan worker joins"));
                        }
                    });
                    for (mut local, local_matched) in partials {
                        candidates.append(&mut local);
                        matched_total += local_matched;
                    }
                } else {
                    for (part_index, part) in parts.iter().enumerate() {
                        let members: &[u32] = match chunk.as_slice() {
                            [only] => part.bucket_first(*only),
                            [first, second, ..] => part.bucket_pair((*first, *second)),
                            [] => &[],
                        };
                        for member in members {
                            let position = *member as usize;
                            if let Some(tier) = fast_tier(part.norm(position), &terms, &joined) {
                                candidates.push(GlobalCandidate {
                                    part: part_index,
                                    ranked: Ranked {
                                        tier,
                                        nlen: part.nlen(position),
                                        id: *member,
                                    },
                                });
                                matched_total += 1;
                            }
                        }
                    }
                }
            }
            None => {
                for (part_index, part) in parts.iter().enumerate() {
                    for position in 0..part.track_count() {
                        if let Some(tier) = fast_tier(part.norm(position), &terms, &joined) {
                            candidates.push(GlobalCandidate {
                                part: part_index,
                                ranked: Ranked {
                                    tier,
                                    nlen: part.nlen(position),
                                    id: position as u32,
                                },
                            });
                            matched_total += 1;
                        }
                    }
                }
            }
        }
        track_total = matched_total;
    }
    let mut seen_folders: HashSet<String> = HashSet::new();
    let mut folder_candidates: Vec<GlobalCandidate> = Vec::new();
    let mut root_group_added = false;
    for (part_index, part) in parts.iter().enumerate() {
        for slot in part.listed_folders() {
            let Some(record) = part.folder(slot) else { continue };
            if seen_folders.contains(&record.name) {
                continue;
            }
            seen_folders.insert(record.name.clone());
            if let Some(tier) = fast_tier(&record.norm, &terms, &joined) {
                folder_candidates.push(GlobalCandidate {
                    part: part_index,
                    ranked: Ranked {
                        tier,
                        nlen: record.nlen,
                        id: FOLDER_BIT | slot as u32,
                    },
                });
            }
        }
        if part.root_group_listed() && !root_group_added {
            root_group_added = true;
            if let Some(tier) = fast_tier("unfiled", &terms, &joined) {
                folder_candidates.push(GlobalCandidate {
                    part: part_index,
                    ranked: Ranked {
                        tier,
                        nlen: 7,
                        id: FOLDER_BIT | ROOT_FOLDER_SLOT,
                    },
                });
            }
        }
    }
    let folder_total = folder_candidates.len();
    let total = track_total + folder_total;
    if total == 0 {
        return SearchState::NoMatch(trim_kotlin_whitespace(query).to_string());
    }
    candidates.extend(folder_candidates);
    let best = select_best_global(parts, bases, candidates, SEARCH_RESULT_LIMIT);
    let mut items: Vec<SearchResult> = Vec::with_capacity(best.len());
    for candidate in best {
        items.push(result_for_global(parts, bases, candidate, &terms));
    }
    return SearchState::Results {
        items,
        truncated: total > SEARCH_RESULT_LIMIT,
    };
}
//endregion
