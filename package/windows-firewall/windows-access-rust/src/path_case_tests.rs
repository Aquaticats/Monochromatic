//! What:
//!     Controls for `path_case.rs`:
//!     correcting each path part,
//!     keeping the known path when a file is gone,
//!     and querying each program once.
//! Why:
//!     These controls run on Linux with a scripted lookup so the resolver and cache are tested without Windows.

/// What:
///     `super::{ disk_case_path_with_cache, resolve_disk_case }` are the functions under test.
/// Why:
///     The controls call the same resolver and cache the Windows lookup uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskCasePathWithCache, resolveDiskCase } from './path_case.ts';
/// ```
use super::{
    disk_case_path_with_cache,
    resolve_disk_case,
};

/// What:
///     `scripted_answer` answers one lookup from a list of stored disk names and records the queried path.
/// Why:
///     A control can prove the resolver corrects components and that a second call reads no key twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scriptedAnswer(entries: Record<string, string>, asked: string[], candidate: string): string | undefined
/// ```
fn scripted_answer(
    entries: &[(&str, &str)],
    asked: &mut Vec<String>,
    candidate: &str,
) -> Option<String> {
    asked.push(candidate.to_string());
    // `find` returns the first entry whose lowercase path matches the lowercase candidate.
    return entries
        .iter()
        .find(|(key, _)| return key.eq_ignore_ascii_case(candidate))
        .map(|(_, value)| return value.to_string());
}

/// What:
///     `resolve_disk_case_replaces_every_part_with_the_stored_case` checks a lowercase path becomes the on-disk path.
/// Why:
///     A lowercase event-log path must show the spelling Windows writes on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(resolveDiskCase(...)).toBe('C:\\Windows\\System32\\svchost.exe');
/// ```
#[test]
fn resolve_disk_case_replaces_every_part_with_the_stored_case() {
    let mut asked: Vec<String> = Vec::new();
    let entries = [
        (r"C:\Windows", "Windows"),
        (r"C:\Windows\System32", "System32"),
        (r"C:\Windows\System32\svchost.exe", "svchost.exe"),
    ];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    let resolved: Option<String> =
        resolve_disk_case(r"C:\windows\system32\SVCHOST.EXE", &mut lookup);
    drop(lookup);
    assert_eq!(
        resolved.as_deref(),
        Some(r"C:\Windows\System32\svchost.exe")
    );
    assert_eq!(
        asked,
        vec![
            r"C:\windows",
            r"C:\Windows\system32",
            r"C:\Windows\System32\SVCHOST.EXE"
        ]
    );
}

/// What:
///     `resolve_disk_case_keeps_the_input_when_a_part_is_missing` checks a gone file resolves to nothing.
/// Why:
///     The caller keeps the path it already knows when Windows cannot name a missing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(resolveDiskCase('C:\\Windows\\Gone\\app.exe', lookup)).toBeUndefined();
/// ```
#[test]
fn resolve_disk_case_keeps_the_input_when_a_part_is_missing() {
    let mut asked: Vec<String> = Vec::new();
    let entries = [(r"C:\Windows", "Windows")];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    let resolved: Option<String> = resolve_disk_case(r"C:\windows\gone\app.exe", &mut lookup);
    drop(lookup);
    assert_eq!(resolved, None);
    assert_eq!(asked, vec![r"C:\windows", r"C:\Windows\gone"]);
}

/// What:
///     `disk_case_path_with_cache_queries_one_program_once` checks a second call reads only the cache.
/// Why:
///     The same program must not cause repeated disk queries for its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const first = diskCasePathWithCache(...); const second = diskCasePathWithCache(...); expect(asked.length).toBe(3);
/// ```
#[test]
fn disk_case_path_with_cache_queries_one_program_once() {
    let mut cache: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut asked: Vec<String> = Vec::new();
    let entries = [
        (r"C:\Program Files", "Program Files"),
        (r"C:\Program Files\App", "App"),
        (r"C:\Program Files\App\app.exe", "app.exe"),
    ];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    let first: String =
        disk_case_path_with_cache(r"c:\program files\app\APP.EXE", &mut lookup, &mut cache);
    let second: String =
        disk_case_path_with_cache(r"C:\PROGRAM FILES\App\app.exe", &mut lookup, &mut cache);
    drop(lookup);
    assert_eq!(first, r"C:\Program Files\App\app.exe");
    assert_eq!(second, first);
    assert_eq!(asked.len(), entries.len());
}

/// What:
///     `disk_case_path_with_cache_keeps_the_known_path_when_the_file_is_gone` checks a cached path survives removal.
/// Why:
///     A stored rule keeps showing the path it knew after the program file disappears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // first lookup succeeds; second lookup with the same path returns the known path and asks nothing.
/// ```
#[test]
fn disk_case_path_with_cache_keeps_the_known_path_when_the_file_is_gone() {
    let mut cache: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut asked: Vec<String> = Vec::new();
    let entries = [
        (r"C:\Program Files", "Program Files"),
        (r"C:\Program Files\App", "App"),
        (r"C:\Program Files\App\app.exe", "app.exe"),
    ];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    let before: String =
        disk_case_path_with_cache(r"C:\program files\app\app.exe", &mut lookup, &mut cache);
    drop(lookup);
    let asked_before: usize = asked.len();
    // `gone_entries` empty simulates the file disappearing after Windows already named it.
    let gone_entries: [(&str, &str); 0] = [];
    let mut gone = |candidate: &str| return scripted_answer(&gone_entries, &mut asked, candidate);
    let after: String =
        disk_case_path_with_cache(r"C:\program files\app\app.exe", &mut gone, &mut cache);
    drop(gone);
    assert_eq!(before, r"C:\Program Files\App\app.exe");
    assert_eq!(after, before);
    assert_eq!(asked.len(), asked_before);
}

/// What:
///     `disk_case_path_with_cache_keeps_a_gone_path_unchanged` checks an unknown missing file keeps its input text.
/// Why:
///     Without a disk answer there is no reason to alter the path already known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(diskCasePathWithCache('C:\\Gone\\app.exe', () => undefined, cache)).toBe('C:\\Gone\\app.exe');
/// ```
#[test]
fn disk_case_path_with_cache_keeps_a_gone_path_unchanged() {
    let mut cache: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut asked: Vec<String> = Vec::new();
    let entries: [(&str, &str); 0] = [];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    let resolved: String = disk_case_path_with_cache(r"C:\Gone\app.exe", &mut lookup, &mut cache);
    drop(lookup);
    assert_eq!(resolved, r"C:\Gone\app.exe");
}

/// What:
///     `resolve_disk_case_does_not_follow_links` checks a linked folder keeps its link name.
/// Why:
///     A path through a link must keep the link name instead of switching to the target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lookup('C:\\Link\\app.exe') returns 'app.exe'; result stays 'C:\\Link\\app.exe'.
/// ```
#[test]
fn resolve_disk_case_does_not_follow_links() {
    let mut asked: Vec<String> = Vec::new();
    let entries = [(r"C:\Link", "Link"), (r"C:\Link\app.exe", "app.exe")];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    let resolved: Option<String> = resolve_disk_case(r"c:\link\APP.EXE", &mut lookup);
    drop(lookup);
    assert_eq!(resolved.as_deref(), Some(r"C:\Link\app.exe"));
}

/// What:
///     `resolve_disk_case_leaves_a_non_drive_path_unchanged` checks relative, UNC and verbatim paths keep their text.
/// Why:
///     Only drive-letter paths have a drive root whose part names can be corrected this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(resolveDiskCase('\\\\server\\share\\app.exe', lookup)).toBeUndefined();
/// ```
#[test]
fn resolve_disk_case_leaves_a_non_drive_path_unchanged() {
    let mut asked: Vec<String> = Vec::new();
    let entries: [(&str, &str); 0] = [];
    let mut lookup = |candidate: &str| return scripted_answer(&entries, &mut asked, candidate);
    assert_eq!(
        resolve_disk_case(r"\\server\share\app.exe", &mut lookup),
        None
    );
    assert_eq!(
        resolve_disk_case(r"\\?\C:\Windows\app.exe", &mut lookup),
        None
    );
    assert_eq!(resolve_disk_case(r"relative\app.exe", &mut lookup), None);
    drop(lookup);
    assert!(asked.is_empty());
}
