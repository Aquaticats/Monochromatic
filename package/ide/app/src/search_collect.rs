//! Streaming collectors apply result limits without buffering the complete ripgrep output.

/// Record decoders preserve native paths and distinguish protocol metadata from matches.
use crate::{
    search::{
        MAX_CONTENT_RESULTS,
        MAX_PATH_RESULTS,
        SearchHit,
        SearchKind,
    },
    search_io,
    search_protocol,
    search_query::{
        PathMatchRank,
        PathQuery,
    },
};
/// A malformed record stops its own stream with an actionable error.
use anyhow::{
    Context,
    Result,
};
/// The canonical project root bounds both stream types.
use std::path::Path;
/// What:
///  `BTreeMap` is an ordered map from a sort key to its value;
///  its siblings `HashMap` and `Vec` are unordered and unsorted.
/// Why:
///  Keeping only the best `MAX_PATH_RESULTS` ranked names in an ordered map ranks the
///  whole file list with bounded memory and deterministic order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SortedMap } from 'std/collections';
/// ```
use std::collections::BTreeMap;
/// What:
///  `OsStrExt` adds `as_bytes`,
///  a read-only view of a native path name as raw bytes on Unix.
/// Why:
///  Ordering tie-breaks must use the exact path bytes so non-UTF-8 names stay deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = Buffer.from(path, 'utf8');
/// ```
use std::os::unix::ffi::OsStrExt;
/// Buffered async child pipes feed one bounded record at a time.
use tokio::io::AsyncBufRead;

/// The two read-only ripgrep operations have different record delimiters and matching rules.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Stream {
    /// NUL-delimited filenames are filtered as project-relative literal substrings.
    Paths,
    /// JSON Lines carry smart-case regex matches from file contents.
    Contents,
}

/// Collection ends either at EOF or at the explicit result cap.
pub(crate) struct Collected {
    /// Owned bounded results retain the subprocess's discovery order.
    pub hits: Vec<SearchHit>,
    /// Reaching the result cap requests immediate process termination and reaping.
    pub capped: bool,
}

/// Consume bounded records until EOF or the stream's result cap,
///  without spawning or owning a child process.
pub(crate) async fn collect<R: AsyncBufRead + Unpin>(
    mut reader: R,
    root: &Path,
    query: &str,
    stream: Stream,
) -> Result<Collected> {
    let matcher = PathQuery::new(query);
    // What: `match` chooses the path collector or the content collector for this stream.
    // Why: Filename results need whole-list ranking while content results keep their streaming cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return stream === 'paths' ? collectPaths(...) : collectContents(...);
    // ```
    match stream {
        Stream::Paths => return collect_paths(&mut reader, root, &matcher).await,
        Stream::Contents => return collect_contents(&mut reader, root).await,
    }
}

/// Read every filename record and retain the best ranked names up to `MAX_PATH_RESULTS`.
async fn collect_paths<R: AsyncBufRead + Unpin>(
    reader: &mut R,
    root: &Path,
    matcher: &PathQuery,
) -> Result<Collected> {
    // What: the map key is rank then path length then raw relative path bytes;
    //       the value is the displayable search hit.
    // Why: BTreeMap iteration yields the required order without a second sort.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const best = new SortedMap<[rank, length, bytes], SearchHit>();
    // ```
    let mut best: BTreeMap<(PathMatchRank, usize, Vec<u8>), SearchHit> = BTreeMap::new();
    loop {
        // What: Some owns one complete filename record; None means clean EOF.
        // Why: Every filename must be seen so ranking covers the whole project, not its first twenty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = await nextRecord(reader); if (record === undefined) break;
        // ```
        let Some(bytes) = search_io::record(reader, 0).await? else {
            break;
        };
        let path = search_protocol::filename(root, &bytes)?;
        let relative = path
            .strip_prefix(root)
            .context("Validated search path lost its project prefix")?;
        // What: match rank returns None for a non-matching path and a category for a matching one.
        // Why: Non-matches never enter the bounded ranking map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rank = matcher.rank(relative); if (rank === undefined) continue;
        // ```
        let Some(rank) = matcher.rank(relative) else {
            continue;
        };
        let name_bytes = relative.as_os_str().as_bytes().to_vec();
        let key = (rank, name_bytes.len(), name_bytes);
        best.insert(
            key,
            SearchHit {
                path,
                kind: SearchKind::Path,
            },
        );
        // What: `if best.len() > MAX_PATH_RESULTS` removes the worst key at the map's end.
        // Why: Memory stays bounded by the displayed cap while ranking still sees every filename.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (best.size > MAX_PATH_RESULTS) best.popLast();
        // ```
        if best.len() > MAX_PATH_RESULTS {
            best.pop_last();
        }
    }
    // What: `into_values` consumes the ordered map into the final ranked row list.
    // Why: The map's key order is already the display order, strongest match first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { hits: [...best.values()], capped: false };
    // ```
    return Ok(Collected {
        hits: best.into_values().collect(),
        capped: false,
    });
}

/// Read every content record and retain the first matching line of each file
///  in project-path order up to `MAX_CONTENT_RESULTS`.
async fn collect_contents<R: AsyncBufRead + Unpin>(
    mut reader: R,
    root: &Path,
) -> Result<Collected> {
    let maximum = MAX_CONTENT_RESULTS;
    // What: the map key is the raw project-relative path bytes then the one-based line number.
    // Why: Sorted keys make the first `maximum` matches independent of ripgrep's thread schedule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const best = new SortedMap<[bytes, line], SearchHit>();
    // ```
    let mut best: BTreeMap<(Vec<u8>, usize), SearchHit> = BTreeMap::new();
    loop {
        // What: Some owns one complete JSON line; None means clean EOF.
        // Why: The whole stream is read so no smaller path discovered later can be missed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = await nextRecord(reader); if (record === undefined) break;
        // ```
        let Some(bytes) = search_io::record(&mut reader, b'\n').await? else {
            break;
        };
        if let Some(found) = search_protocol::content(root, &bytes)? {
            let relative = found
                .path
                .strip_prefix(root)
                .context("Validated search path lost its project prefix")?;
            // What: match extracts the line number from a content hit, rejecting an impossible path hit.
            // Why: The line is part of the deterministic ordering key and must exist for content results.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const line = hit.kind.kind === 'content' ? hit.kind.line : throwError();
            // ```
            let line = match found.kind {
                SearchKind::Content {
                    line,
                    ..
                } => line,
                SearchKind::Path => {
                    return Err(anyhow::anyhow!(
                        "Ripgrep content search returned a filename result"
                    ));
                }
            };
            let key = (relative.as_os_str().as_bytes().to_vec(), line);
            best.insert(key, found);
            // What: `if best.len() > maximum` removes the last key when the map grows past its cap.
            // Why: Memory stays bounded by the displayed cap while the whole stream determines the winners.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (best.size > maximum) best.popLast();
            // ```
            if best.len() > maximum {
                best.pop_last();
            }
        }
    }
    // What: `into_values` consumes the ordered map into the final content row list.
    // Why: Map key order is the deterministic display order by path and line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { hits: [...best.values()], capped: false };
    // ```
    return Ok(Collected {
        hits: best.into_values().collect(),
        capped: false,
    });
}

/// Protocol-order inputs prove content rows do not depend on ripgrep's emission order.
#[cfg(test)]
mod tests {
    use super::{
        Stream,
        collect,
    };
    use std::path::Path;

    /// One ripgrep JSON match record for a file under `/project`.
    fn content_record(name: &str) -> Vec<u8> {
        return serde_json::to_vec(&serde_json::json!({
            "type": "match",
            "data": {
                "path": {"text": format!("/project/{name}")},
                "lines": {"text": "needle line\n"},
                "line_number": 1
            }
        }))
        .expect("serialize content record");
    }

    /// Content results are sorted by project path even when records arrive in reverse.
    #[tokio::test]
    async fn content_results_are_ordered_by_project_path() {
        let mut stream = Vec::new();
        for name in ["z.txt", "m.txt", "a.txt"] {
            stream.extend(content_record(name));
            stream.push(b'\n');
        }
        let collected = collect(
            &stream[..],
            Path::new("/project"),
            "needle",
            Stream::Contents,
        )
        .await
        .expect("collect content records");
        let names: Vec<String> = collected
            .hits
            .iter()
            .map(|hit| hit.path.to_string_lossy().to_string())
            .collect();
        assert_eq!(
            names,
            ["/project/a.txt", "/project/m.txt", "/project/z.txt"]
        );
    }
}
