//! Real ripgrep subprocesses verify bounded results,
//!  independent errors,
//!  native paths,
//!  and latest-query ownership.

use monochromatic_empty_home as _;

/// Disposable fixture directories,
///  in memory when the system has one.
mod memory_fixture;

/// Search replies preserve typed source locations and stream-specific errors.
use ide_app::{
    search::{
        MAX_CONTENT_RESULTS,
        MAX_PATH_RESULTS,
        MAX_SEARCH_RECORD,
        SearchHit,
        SearchKind,
    },
    search_worker::{
        SearchReply,
        SearchWorker,
    },
    workspace::Workspace,
};
/// Fixtures are disposable and waits are bounded independently of child output timing.
use std::{
    ffi::{
        OsStr,
        OsString,
    },
    fs,
    io::{
        BufWriter,
        Write,
    },
    os::unix::ffi::OsStringExt,
    sync::Arc,
    time::{
        Duration,
        Instant,
    },
};

/// Whether some hit is the unabridged content match on this line with this preview.
fn has_content_hit(
    hits: &[SearchHit],
    line: usize,
    preview: &str,
) -> bool {
    let wanted = SearchKind::Content {
        line,
        preview: preview.to_string(),
        truncated: false,
    };
    for hit in hits {
        if hit.kind == wanted {
            return true;
        }
    }
    return false;
}

/// Whether every hit is a content match on the first line of its file.
fn all_on_first_line(hits: &[SearchHit]) -> bool {
    for hit in hits {
        if !matches!(
            hit.kind,
            SearchKind::Content {
                line: 1,
                ..
            }
        ) {
            return false;
        }
    }
    return true;
}

/// Whether some hit is a file of exactly this name.
fn has_file_name(
    hits: &[SearchHit],
    name: &OsStr,
) -> bool {
    for hit in hits {
        if hit.path.file_name() == Some(name) {
            return true;
        }
    }
    return false;
}

/// Whether some hit's path ends with these components.
fn has_path_ending(
    hits: &[SearchHit],
    tail: &str,
) -> bool {
    for hit in hits {
        if hit.path.ends_with(tail) {
            return true;
        }
    }
    return false;
}

/// Wait for the currently requested reply without polling a subprocess directly from the GUI boundary.
fn reply(worker: &mut SearchWorker) -> Arc<SearchReply> {
    let start = Instant::now();
    loop {
        if let Some(result) = worker.try_take().expect("search worker remains available")
            && !result.results.paths_pending
            && !result.results.contents_pending
        {
            return result;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "search did not complete"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Hidden/ignored files stay outside default ripgrep search,
///  while path and content streams retain their own semantics.
#[test]
fn real_search_preserves_path_and_content_semantics() {
    let fixture = memory_fixture::directory("ide-search-worker-");
    fs::write(
        fixture.path().join("Needle-path.txt"),
        "needle first\nneedle second\n",
    )
    .expect("matching fixture");
    fs::write(
        fixture.path().join("other.txt"),
        "unmatched\nneedle elsewhere\n",
    )
    .expect("content fixture");
    fs::write(fixture.path().join(".hidden-needle.txt"), "needle hidden").expect("hidden fixture");
    fs::write(fixture.path().join("ignored.txt"), "needle ignored").expect("ignored fixture");
    fs::write(fixture.path().join(".ignore"), "ignored.txt\n").expect("ignore fixture");
    let workspace = Workspace::new(fixture.path()).expect("workspace");
    let mut worker = SearchWorker::new(workspace).expect("search worker");
    assert!(worker.try_take().expect("idle poll").is_none());
    let generation = worker
        .request("needle".to_string())
        .expect("search request");
    let result = reply(&mut worker);
    assert_eq!(result.generation, generation);
    assert_eq!(result.query, "needle");
    let paths = result.results.paths.as_ref().expect("filename search");
    let contents = result.results.contents.as_ref().expect("content search");
    assert_eq!(paths.len(), 2);
    assert!(paths.iter().any(|hit| hit.path.ends_with("Needle-path.txt")));
    assert!(has_file_name(paths, OsStr::new(".hidden-needle.txt")));
    assert!(!has_file_name(paths, OsStr::new("ignored.txt")));
    for hit in paths {
        assert_eq!(hit.kind, SearchKind::Path);
    }
    assert_eq!(contents.len(), 3);
    assert!(has_content_hit(contents, 1, "needle first"));
    assert!(has_content_hit(contents, 2, "needle elsewhere"));
    assert!(has_content_hit(contents, 1, "needle hidden"));
    assert!(!has_content_hit(contents, 1, "needle ignored"));
}

/// Each result cap is independent,
///  and only the first matching line in each file enters content results.
#[test]
fn both_result_streams_stop_at_their_approved_caps() {
    let fixture = memory_fixture::directory("ide-search-worker-");
    for index in 0..45 {
        fs::write(
            fixture.path().join(format!("needle-{index}.txt")),
            "needle first\nneedle second\n",
        )
        .expect("bounded source fixture");
    }
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker.request("needle".to_string()).expect("capped search");
    let result = reply(&mut worker);
    assert_eq!(
        result.results.paths.as_ref().expect("path cap").len(),
        MAX_PATH_RESULTS
    );
    let contents = result.results.contents.as_ref().expect("content cap");
    assert_eq!(contents.len(), MAX_CONTENT_RESULTS);
    assert!(all_on_first_line(contents));
}

/// Invalid content regexes retain useful literal filename results instead of silently returning no matches.
#[test]
fn invalid_regex_and_argument_like_queries_remain_data() {
    let fixture = memory_fixture::directory("ide-search-worker-");
    fs::write(fixture.path().join("literal[.txt"), "--hidden\n").expect("punctuation fixture");
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker
        .request("[".to_string())
        .expect("invalid regex request");
    let invalid = reply(&mut worker);
    assert_eq!(
        invalid
            .results
            .paths
            .as_ref()
            .expect("literal filename results")
            .len(),
        1
    );
    assert!(
        invalid
            .results
            .contents
            .as_ref()
            .expect_err("regex diagnostic")
            .to_string()
            .contains("regex parse error")
    );
    worker
        .request("--hidden".to_string())
        .expect("argument-like query");
    let literal = reply(&mut worker);
    assert_eq!(
        literal
            .results
            .contents
            .as_ref()
            .expect("literal dash pattern")
            .len(),
        1
    );
    worker
        .request("absent-pattern".to_string())
        .expect("no match query");
    let empty = reply(&mut worker);
    assert!(
        empty
            .results
            .paths
            .as_ref()
            .expect("no filenames")
            .is_empty()
    );
    assert!(
        empty
            .results
            .contents
            .as_ref()
            .expect("no content matches")
            .is_empty()
    );
}

/// Actual NUL filename output and base64 JSON preserve invalid UTF-8 and newline-containing names.
#[test]
fn subprocess_results_preserve_native_filename_bytes() {
    let fixture = memory_fixture::directory("ide-search-worker-");
    let native = OsString::from_vec(b"needle-\xff.txt".to_vec());
    fs::write(fixture.path().join(&native), "needle native").expect("native byte fixture");
    fs::write(
        fixture.path().join("needle-line\nbreak.txt"),
        "needle newline",
    )
    .expect("newline fixture");
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker
        .request("needle".to_string())
        .expect("native filename search");
    let result = reply(&mut worker);
    for stream in [&result.results.paths, &result.results.contents] {
        let hits = stream.as_ref().expect("native path stream");
        assert_eq!(hits.len(), 2);
        assert!(has_file_name(hits, native.as_os_str()));
        assert!(has_path_ending(hits, "needle-line\nbreak.txt"));
    }
}

/// Replacing and clearing requests prevents obsolete replies from entering the result model.
#[test]
fn latest_generation_wins_and_clear_discards_unread_results() {
    let fixture = memory_fixture::directory("ide-search-worker-");
    fs::write(fixture.path().join("first.txt"), "first value").expect("first fixture");
    fs::write(fixture.path().join("last.txt"), "last value").expect("last fixture");
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    for _request in 0..20 {
        worker
            .request("first".to_string())
            .expect("superseded request");
    }
    let generation = worker.request("last".to_string()).expect("latest request");
    let current = reply(&mut worker);
    assert_eq!(current.generation, generation);
    assert_eq!(current.query, "last");
    assert!(
        current.results.paths.as_ref().expect("latest paths")[0]
            .path
            .ends_with("last.txt")
    );
    worker
        .request("first".to_string())
        .expect("request before clear");
    worker.clear().expect("clear pending search");
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(100) {
        assert!(worker.try_take().expect("cleared worker").is_none());
        std::thread::sleep(Duration::from_millis(2));
    }
    worker
        .request("last".to_string())
        .expect("request before shutdown");
    drop(worker);
}

/// A huge matching JSON line fails only the content stream,
///  without allocating an unbounded result or losing path hits.
#[test]
fn oversized_content_record_retains_filename_results() {
    let fixture = memory_fixture::directory("ide-search-worker-");
    let mut line = vec![b'x'; MAX_SEARCH_RECORD + 100];
    line[..6].copy_from_slice(b"needle");
    fs::write(fixture.path().join("needle-long.txt"), line).expect("bounded oversized fixture");
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker
        .request("needle".to_string())
        .expect("long-line search");
    let result = reply(&mut worker);
    assert_eq!(
        result
            .results
            .paths
            .as_ref()
            .expect("retained path result")
            .len(),
        1
    );
    assert!(
        format!(
            "{:#}",
            result.results.contents.as_ref().expect_err("record limit")
        )
        .contains("exceeds the")
    );
}

/// Hidden files that git does not ignore are searched like the file tree shows them,
///  while `.git` metadata and ignored hidden folders stay out of both streams.
#[test]
fn hidden_files_git_tracks_are_searched_and_git_metadata_is_not() {
    let fixture = memory_fixture::directory("ide-search-worker-hidden-");
    fs::create_dir_all(fixture.path().join(".github/workflows"))
        .expect("tracked hidden directory fixture");
    fs::write(
        fixture.path().join(".github/workflows/ide-release.yml"),
        "ide-release workflow",
    )
    .expect("tracked hidden file fixture");
    fs::create_dir_all(fixture.path().join(".git/objects")).expect("git metadata fixture");
    fs::write(
        fixture.path().join(".git/objects/ide-release.txt"),
        "ide-release git object",
    )
    .expect("git object fixture");
    fs::create_dir_all(fixture.path().join(".hidden-only")).expect("ignored hidden fixture");
    fs::write(
        fixture.path().join(".hidden-only/ide-release.txt"),
        "ide-release ignored",
    )
    .expect("ignored hidden file fixture");
    fs::write(fixture.path().join(".gitignore"), ".hidden-only/\n").expect("ignore fixture");
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker
        .request("ide-release".to_string())
        .expect("hidden file search");
    let result = reply(&mut worker);
    for stream in [&result.results.paths, &result.results.contents] {
        let hits = stream.as_ref().expect("search stream");
        assert!(
            has_path_ending(hits, ".github/workflows/ide-release.yml"),
            "hidden tracked file missing from stream: {hits:?}"
        );
        for hit in hits {
            assert!(
                !hit.path.components().any(|part| part.as_os_str() == ".git"),
                "search entered .git metadata: {:?}",
                hit.path
            );
            assert!(
                !hit.path
                    .components()
                    .any(|part| part.as_os_str() == ".hidden-only"),
                "search entered an ignored hidden folder: {:?}",
                hit.path
            );
        }
    }
}

/// Regex that matches no run of ten letters in the one-letter-line fixture,
///  while making ripgrep scan slowly enough for a partial reply to be observed.
const SLOW_CONTENT_QUERY: &str = r"(?:\p{L}{10})";

/// Number of tiny non-matching lines written in each prebuilt block.
///  Many short lines make the content scan spend more time per byte than listing two filenames.
const SLOW_CONTENT_LINES_PER_BLOCK: usize = 4_096;

/// Number of record-limit-sized chunks in the slow content fixture.
const SLOW_CONTENT_CHUNKS: usize = 2;

/// Write a many-line non-matching text file so its content scan stays busy after filenames arrive.
fn write_slow_content(path: &std::path::Path) {
    let block = "x\n".repeat(SLOW_CONTENT_LINES_PER_BLOCK);
    let clock = std::time::Instant::now();
    let file = fs::File::create(path).expect("slow content fixture");
    let mut writer = BufWriter::new(file);
    let target = MAX_SEARCH_RECORD * SLOW_CONTENT_CHUNKS;
    let mut written = 0;
    while written < target {
        writer
            .write_all(block.as_bytes())
            .expect("write slow content");
        written += block.len();
    }
    writer.flush().expect("flush slow content");
    assert!(
        clock.elapsed() < Duration::from_secs(10),
        "slow content fixture took too long to write"
    );
}

/// Filename rows are published while the slow content search is still pending.
#[test]
fn filename_reply_arrives_while_content_search_is_still_pending() {
    let fixture = memory_fixture::directory("ide-search-worker-stream-");
    let match_name = format!("{SLOW_CONTENT_QUERY}-short.txt");
    fs::write(fixture.path().join(&match_name), "x\n").expect("name fixture");
    write_slow_content(&fixture.path().join("slow.txt"));
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker
        .request(SLOW_CONTENT_QUERY.to_string())
        .expect("streaming search");
    let start = Instant::now();
    loop {
        if let Some(reply) = worker.try_take().expect("search worker remains available") {
            assert!(
                !reply.results.paths_pending,
                "content reply arrived before the much faster filename listing"
            );
            assert!(
                reply.results.contents_pending,
                "content search was not still pending when filenames arrived"
            );
            let paths = reply.results.paths.as_ref().expect("partial path results");
            assert!(
                paths.iter().any(|hit| hit.path.ends_with(&match_name)),
                "partial filename rows lack the filename match"
            );
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "filename search did not publish a partial reply"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Filename results are ranked across the whole walk,
///  not only its first cap-sized prefix,
///  with exact,
///  prefix,
///  contained,
///  and path matches in that order and shorter paths first among equals.
#[test]
fn filename_results_rank_over_the_whole_list_and_keep_the_cap() {
    let fixture = memory_fixture::directory("ide-search-worker-rank-");
    for index in 0..(MAX_PATH_RESULTS + 5) {
        let folder = fixture.path().join(format!("needle-holder-{index:02}"));
        fs::create_dir_all(&folder).expect("path-only filler folder");
        fs::write(folder.join(format!("plain-{index:02}.txt")), "text").expect("filler");
    }
    for relative in [
        "a-needle-b.txt",
        "contains-needle.txt",
        "needle-1",
        "zzzz/needle",
        "long-dir/needle-long.txt",
        "path/needle-dir/plain.txt",
    ] {
        let path = fixture.path().join(relative);
        fs::create_dir_all(path.parent().expect("fixture parent")).expect("fixture folder");
        fs::write(&path, "text").expect("ranked fixture");
    }
    let expected_prefix = ["needle-1", "long-dir/needle-long.txt"];
    let expected_contains = ["a-needle-b.txt", "contains-needle.txt"];
    let mut worker =
        SearchWorker::new(Workspace::new(fixture.path()).expect("workspace")).expect("worker");
    worker
        .request("needle".to_string())
        .expect("ranking search");
    let result = reply(&mut worker);
    let paths = result.results.paths.as_ref().expect("path ranking");
    assert_eq!(paths.len(), MAX_PATH_RESULTS, "path cap is not MAX_PATH_RESULTS");
    assert!(
        paths[0].path.ends_with("zzzz/needle"),
        "exact filename was not first: {:?}",
        paths[0].path
    );
    let position = |tail: &str| {
        return paths
            .iter()
            .position(|hit| hit.path.ends_with(tail))
            .unwrap_or_else(|| panic!("missing ranked path {tail}"));
    };
    let prefix_positions: Vec<usize> = expected_prefix.iter().map(|tail| position(tail)).collect();
    let contains_positions: Vec<usize> =
        expected_contains.iter().map(|tail| position(tail)).collect();
    let path_only = position("path/needle-dir/plain.txt");
    assert!(
        prefix_positions[0] < prefix_positions[1]
            && prefix_positions[1] < contains_positions[0]
            && contains_positions[0] < contains_positions[1]
            && contains_positions[1] < path_only,
        "ranked positions out of order: prefix {prefix_positions:?}, contains {contains_positions:?}, path {path_only}"
    );
}
