//! What:
//!  One `git merge` run through the built executable while another program holds `index.lock`:
//!  how many merge records it leaves behind,
//!  what each record says,
//!  and what later commands do with them.
//! Why:
//!  The wrapper writes an intent record before it looks at `index.lock`,
//!  and a merge it saves behind a held lock writes a second record that names the side ref.
//!  A reader needs the records side by side and each later command's outcome
//!  to judge whether two records for one merge can lose work or move a branch backwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! write('.git/index.lock', ''); const saved = await wrapped(['merge', '--no-edit', 'feature']);
//! expect(records()).toHaveLength(2); print(records().map(readJson));
//! ```

use super::commit::{
    git_text,
    remove_settled,
    run_commit,
};
use super::merge_isolation::{
    diverged,
    records_in,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_running_a_command_and_reading_the_answer::git;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A record as the fields that tell the two records of one saved merge apart,
///  read from its JSON text.
/// Why:
///  The transaction identifier and the timestamps differ on every run,
///  so the comparison names the fields the page claims and keeps a reader from matching UUIDs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = (record) => ({ sideRef: record.sideRef ?? null, carried: record.carried?.reference ?? null, oldOid: record.oldOid, newOid: record.newOid, typedRef: record.typedRef ?? null, conflictPathsHex: record.conflictPathsHex ?? null });
/// ```
fn record_fields(path: &Path) -> String {
    // What: the record's JSON value.
    // Why:  each field below is read from the record the merge wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = JSON.parse(readFileSync(path, 'utf8'));
    // ```
    let text: String = std::fs::read_to_string(path).expect("the merge record");
    let value: serde_json::Value = serde_json::from_str(text.as_str()).expect("record JSON");
    let side_ref: &str = value["sideRef"].as_str().unwrap_or("<none>");
    let carried: &str = value["carried"]["reference"].as_str().unwrap_or("<none>");
    let old_oid: &str = value["oldOid"].as_str().unwrap_or("<none>");
    let new_oid: &str = value["newOid"].as_str().unwrap_or("<none>");
    let typed_ref: &str = value["typedRef"].as_str().unwrap_or("<none>");
    let conflict_paths: &str = value["conflictPathsHex"].as_str().unwrap_or("<none>");
    return format!(
        "sideRef={side_ref} carried={carried} oldOid={old_oid} newOid={new_oid} typedRef={typed_ref} conflictPathsHex={conflict_paths}"
    );
}

/// What:
///  The line a merge saved behind a held lock prints names a side ref,
///  and the ref read from that line.
/// Why:
///  the side ref is chosen from the clock,
///  so the control reads its name from the command's own sentence rather than typing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sideRef = (said) => 'refs/' + said.split('saved on refs/')[1].split(/\s/)[0];
/// ```
fn side_ref_of(said: &str) -> String {
    let (_, rest) = said
        .split_once("saved on refs/")
        .expect("the saved merge's line names its side ref");
    return format!(
        "refs/{}",
        rest.split_whitespace().next().expect("a ref name")
    );
}

/// What:
///  One `git merge` behind a held `index.lock` leaves two `.json` records in the merge folder:
///  the first names no side ref and the second names the saved merge's side ref,
///  and both name the same carried work and the same old and new commits.
/// Why:
///  This is the state the page describes,
///  printed before and after the one merge command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(recordsBefore).toHaveLength(0); write(lock, '');
/// const saved = await wrapped(['merge', '--no-edit', 'feature']);
/// expect(recordsAfter).toHaveLength(2); print(recordsAfter.map(fields));
/// ```
#[test]
fn one_merge_behind_a_held_index_lock_leaves_two_records() {
    let fixture: Fixture = fixture("merge-held-lock-two-records");
    let repo: PathBuf = diverged(&fixture, "repo");
    let records_dir: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let before: Vec<PathBuf> = records_in(records_dir.as_path());
    println!("records before merge: {}", before.len());
    assert!(
        before.is_empty(),
        "a fresh repository holds no merge record: {before:?}"
    );
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(lock.as_path(), b"").expect("an empty index.lock");
    let saved = run_commit(&fixture, repo.as_path(), &["merge", "--no-edit", "feature"]);
    let said: String = String::from_utf8_lossy(saved.stderr.as_slice()).into_owned();
    assert_eq!(saved.code, Some(0), "the merge saves itself: {said}");
    let after: Vec<PathBuf> = records_in(records_dir.as_path());
    println!("records after one git merge with index.lock held: {}", after.len());
    assert_eq!(
        after.len(),
        2,
        "one merge leaves two records in the merge folder"
    );
    let side_ref: String = side_ref_of(said.as_str());
    let mut fields: Vec<String> = Vec::new();
    for record in &after {
        let described: String = record_fields(record.as_path());
        println!("record {}: {described}", record.display());
        fields.push(described);
    }
    let without_side: usize = fields
        .iter()
        .filter(|one| {
            return one.contains("sideRef=<none>");
        })
        .count();
    let with_side: usize = fields
        .iter()
        .filter(|one| {
            return one.contains(format!("sideRef={side_ref}").as_str());
        })
        .count();
    assert_eq!(without_side, 1, "one record names no side ref: {fields:?}");
    assert_eq!(with_side, 1, "one record names the saved side ref: {fields:?}");
    let carried_refs: Vec<String> = fields
        .iter()
        .map(|one| {
            return one
                .split("carried=")
                .nth(1)
                .expect("a carried field")
                .split_whitespace()
                .next()
                .expect("a carried ref")
                .to_owned();
        })
        .collect();
    assert_eq!(
        carried_refs[0], carried_refs[1],
        "both records name the same capture ref: {fields:?}"
    );
    assert_ne!(
        carried_refs[0], "<none>",
        "both records name a capture: {fields:?}"
    );
    let old_oids: Vec<String> = fields
        .iter()
        .map(|one| {
            return one
                .split("oldOid=")
                .nth(1)
                .expect("an oldOid field")
                .split_whitespace()
                .next()
                .expect("an old oid")
                .to_owned();
        })
        .collect();
    let new_oids: Vec<String> = fields
        .iter()
        .map(|one| {
            return one
                .split("newOid=")
                .nth(1)
                .expect("a newOid field")
                .split_whitespace()
                .next()
                .expect("a new oid")
                .to_owned();
        })
        .collect();
    assert_eq!(old_oids[0], old_oids[1], "both records name one old commit");
    assert_eq!(new_oids[0], new_oids[1], "both records name one merge commit");
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]).trim(),
        old_oids[0],
        "the branch has not moved yet"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", side_ref.as_str()]).trim(),
        new_oids[0],
        "the side ref names the merge commit"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the held lock is the fixture's and stays"
    );
    std::fs::remove_file(lock.as_path()).expect("the held lock goes");
    remove_settled(&fixture);
}
