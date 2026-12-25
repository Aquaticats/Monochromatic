//! What:
//!  Narrow an upload plan from "scan these refs with `git-lfs`" to the exact objects the push introduces,
//! decided in process,
//! or to nothing.
//! Why:
//!  Most pushes add no LFS object,
//! and then no `git-lfs` process and no request to the LFS server is needed.
//! The tips come from the plan's refs;
//! the commits already known to the destination are the tracking refs the destination itself reports at the
//!  commits held here,
//! ref by ref,
//! so a ref a teammate moved on or a merged branch left behind drops only itself;
//! with none of them the whole history of the pushed refs is scanned,
//! which keeps the case where no tracking ref describes the destination correct.
//! When the readers decline,
//! or an object the scan found is missing
//!  from `.git/lfs` (where `git-lfs push` words the failure and honours `lfs.allowincompletepush`),
//! the plan stays as it was and `git-lfs` scans.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const narrowed = narrowPlan(plan, layout); // undefined: nothing to upload; same plan: ask git-lfs
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan;
use crate::uploading_large_files::reading_what_a_push_would_upload::settings_the_upload_plan_reads::{
    GitQuery,
    GitQueryAwaiting,
};

/// What:
///  The plan to run:
/// the same plan when the readers decline,
/// the plan with its objects named when the scan found some,
///  nothing when it found none.
/// Why:
///   See the module text.
/// Non-Unix hosts have no readers and keep the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function narrowPlan(plan: UploadPlan, layout?: RepoLayout): UploadPlan | undefined;
/// ```
pub fn narrow_plan(
    plan: UploadPlan,
    layout: Option<&RepoLayout>,
) -> Option<UploadPlan> {
    return narrow_plan_with_commits(plan, layout, None);
}

/// What:
///  The same narrowing,
///  given the commit names Git already listed as new.
/// Why:
///   Git's `rev-list` stops at the confirmed tracking refs with its commit-graph,
///   where the in-process walk can expand thousands of tips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// narrowPlanWithCommits(plan, layout, commitNames);
/// ```
pub fn narrow_plan_with_commits(
    plan: UploadPlan,
    layout: Option<&RepoLayout>,
    commits: Option<&[String]>,
) -> Option<UploadPlan> {
    #[cfg(unix)]
    {
        let Some(found) = layout else {
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::scan_said(
                crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::GitLfsWord::NoLayout,
            );
            return Some(plan);
        };
        return match unix::scan(&plan, found, commits) {
            None => Some(plan),
            Some(objects) if objects.is_empty() => None,
            Some(objects) => Some(UploadPlan {
                objects: Some(objects),
                ..plan
            }),
        };
    }
    #[cfg(not(unix))]
    {
        let _unused = layout;
        let _unused_commits = commits;
        crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::scan_said(
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::GitLfsWord::NoReaders,
        );
        return Some(plan);
    }
}

/// The readers' side of the narrowing.
#[cfg(unix)]
mod unix {
    // What:
    //  Whether one byte is the line feed that ends the first line of a tag object.
    // Why:
    //   `split` takes this answer by path where a closure would otherwise stand,
    //  and the line ends the object's kind before its bytes are read.
    //
    // The answer is the shared one: `is_line_feed_byte`.
    use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
    // The scan names to the push's clock the part it is in, so a scan that declines leaves the reason behind.
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::{
        GitLfsWord,
        scan_said,
    };
    use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;
    use crate::uploading_large_files::reading_what_a_push_would_upload::large_files_found_in_the_commits_to_push::{
        SCAN_BUDGET,
        new_pointer_objects_measured,
        new_pointer_objects_of_commits,
    };
    use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan;
    use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
    use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::object_shapes_and_zlib::{
        ObjectKind,
        from_hex,
        name_length,
        to_hex,
    };
    use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_object_database::ObjectDatabase;
    use crate::reading_what_git_saved_on_disk::reading_branches_tags_and_markers::refs_in_files::{
        Lookup,
        RefValue,
        Refs,
        is_listable_ref_name,
    };

    /// The tag of the decision lines.
    const TAG: &str = "monochromatic-git-policy-cli lfs-object-plan";

    /// How many tag objects are followed to a commit.
    const PEEL_LIMIT: usize = 5;

    /// Whether a typed ref name is made only of slash-separated,
    /// non-empty parts of letters,
    /// digits,
    /// dots,
    /// underscores and hyphens.
    fn is_plain_typed_name(typed: &str) -> bool {
        if typed.is_empty() {
            return false;
        }
        for part in typed.split('/') {
            if part.is_empty() {
                return false;
            }
            for byte in part.bytes() {
                if !(byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')) {
                    return false;
                }
            }
        }
        return true;
    }

    /// The commit a name stands for,
    /// through annotated tags;
    /// `None` for anything else.
    fn peel(
        database: &ObjectDatabase,
        layout: &RepoLayout,
        hex: &str,
    ) -> Option<Vec<u8>> {
        let mut name: Vec<u8> = from_hex(hex.as_bytes(), layout.object_format)?;
        for _ in 0..PEEL_LIMIT {
            let object = database.read(name.as_slice())?;
            match object.kind {
                ObjectKind::Commit => return Some(name),
                ObjectKind::Tag => {
                    let first: &[u8] = object.bytes.split(is_line_feed_byte).next()?;
                    name = from_hex(first.strip_prefix(b"object ")?, layout.object_format)?;
                }
                ObjectKind::Tree | ObjectKind::Blob => return None,
            }
        }
        return None;
    }

    /// The hexadecimal name a typed ref (`main`,
    /// `refs/tags/v1`,
    /// `HEAD`,
    /// a full object name) stands for,
    /// by Git's order.
    fn tip_of(
        database: &ObjectDatabase,
        layout: &RepoLayout,
        refs: &Refs,
        typed: &str,
    ) -> Option<String> {
        if typed == "HEAD" {
            return match refs.lookup_head(layout.git_dir.as_path())? {
                RefValue::Direct(hex) => Some(hex),
                RefValue::Symbolic(target) => refs.resolve(target.as_str()),
            };
        }
        if !is_plain_typed_name(typed) {
            return None;
        }
        let candidates: [String; 6] = [
            typed.to_owned(),
            format!("refs/{typed}"),
            format!("refs/tags/{typed}"),
            format!("refs/heads/{typed}"),
            format!("refs/remotes/{typed}"),
            format!("refs/remotes/{typed}/HEAD"),
        ];
        for candidate in &candidates {
            if !is_listable_ref_name(candidate) {
                continue;
            }
            match refs.lookup(candidate) {
                Lookup::Found(_) => return refs.resolve(candidate),
                Lookup::Missing => {}
                Lookup::Unsure => return None,
            }
        }
        let as_name: Vec<u8> = from_hex(typed.as_bytes(), layout.object_format)?;
        if database.contains(as_name.as_slice()) {
            return Some(to_hex(as_name.as_slice()));
        }
        return None;
    }

    /// The names of the LFS objects the plan's push introduces;
    /// `None` when the readers decline.
    pub(crate) fn scan(
        plan: &UploadPlan,
        layout: &RepoLayout,
        commits: Option<&[String]>,
    ) -> Option<Vec<String>> {
        scan_said(GitLfsWord::NoObjectStore);
        let database: ObjectDatabase =
            ObjectDatabase::open_where_the_layout_proved_the_store(layout, None)?;
        scan_said(GitLfsWord::UnreadableRefs);
        let refs: Refs = Refs::new(
            layout.common_dir.as_path(),
            layout.object_format.hex_length(),
        );
        let listing = refs.list()?;
        scan_said(GitLfsWord::UnreadableTip);
        let mut tips: Vec<String> = Vec::new();
        if plan.everything {
            for (_, value) in &listing {
                if let RefValue::Direct(hex) = value {
                    tips.push(hex.clone());
                }
            }
        } else {
            for typed in &plan.refs {
                tips.push(tip_of(&database, layout, &refs, typed.to_str()?)?);
            }
        }
        let mut include: Vec<Vec<u8>> = Vec::new();
        for hex in &tips {
            include.push(peel(&database, layout, hex)?);
        }
        scan_said(GitLfsWord::UnreadableRefs);
        let mut stop: Vec<Vec<u8>> = Vec::new();
        for (name, value) in &listing {
            let mut confirmed = false;
            for listed_name in &plan.confirmed_tracking_refs {
                if listed_name == name {
                    confirmed = true;
                    break;
                }
            }
            if !confirmed {
                continue;
            }
            if let RefValue::Direct(hex) = value {
                stop.push(from_hex(hex.as_bytes(), layout.object_format)?);
            }
        }
        scan_said(GitLfsWord::ScanGaveUp);
        let began: std::time::Instant = std::time::Instant::now();
        let mut elapsed = move || {
            return began.elapsed();
        };
        let supplied: Option<Vec<Vec<u8>>> = match commits {
            Some(lines) => {
                let mut names: Vec<Vec<u8>> = Vec::with_capacity(lines.len());
                for line in lines {
                    names.push(from_hex(line.as_bytes(), layout.object_format)?);
                }
                Some(names)
            }
            None => None,
        };
        let (found, ran_past_budget) = match supplied.as_deref() {
            Some(names) => new_pointer_objects_of_commits(
                &database,
                layout.object_format,
                names,
                SCAN_BUDGET,
                &mut elapsed,
            ),
            None => new_pointer_objects_measured(
                &database,
                layout.object_format,
                include.as_slice(),
                stop.as_slice(),
                SCAN_BUDGET,
                &mut elapsed,
            ),
        };
        let Some(objects) = found else {
            // The scan declines only where it cannot answer;
            //  running past its budget goes on to its end instead.
            return None;
        };
        scan_said(GitLfsWord::ObjectNotStored);
        for name in &objects {
            let stored = layout
                .common_dir
                .join("lfs/objects")
                .join(&name[..2])
                .join(&name[2..4])
                .join(name);
            if !stored.is_file() {
                debug(
                    TAG,
                    &format!("object {name} is not in the local LFS storage; asking git-lfs"),
                );
                return None;
            }
        }
        debug(
            TAG,
            &format!(
                "{} tips, {} known tips, full scan {}: {} objects to upload (hash length {})",
                include.len(),
                stop.len(),
                plan.full_scan,
                objects.len(),
                name_length(layout.object_format)
            ),
        );
        scan_said(GitLfsWord::FoundObjects);
        if ran_past_budget {
            scan_said(GitLfsWord::FoundObjectsPastBudget);
        }
        return Some(objects);
    }
}

/// What:
///  The commits a push adds,
///  listed by Git through the query the plan already uses.
/// Why:
///   `rev-list <pushed tips> --not <confirmed tracking refs>` lets Git's commit-graph find the stops;
///   `None` keeps the in-process walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// newCommitsNamedByGit(plan, query); // string[] | undefined
/// ```
pub fn new_commits_named_by_git(
    plan: &UploadPlan,
    query: &mut dyn GitQuery,
) -> Option<Vec<String>> {
    if plan.everything || plan.refs.is_empty() || plan.confirmed_tracking_refs.is_empty() {
        return None;
    }
    let mut owned: Vec<String> = vec![String::from("rev-list")];
    for reference in &plan.refs {
        owned.push(reference.to_str()?.to_owned());
    }
    owned.push(String::from("--not"));
    for reference in &plan.confirmed_tracking_refs {
        owned.push(reference.clone());
    }
    let arguments: Vec<&str> = owned.iter().map(String::as_str).collect();
    let answer: String = query.ask(arguments.as_slice()).ok()?;
    let mut lines: Vec<String> = Vec::new();
    for line in answer.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_owned());
        }
    }
    return Some(lines);
}

/// What:
///  The awaited form of `new_commits_named_by_git`.
/// Why:
///   A push of the landing round runs as a task and asks Git asynchronously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await newCommitsNamedByGitAwaiting(plan, query);
/// ```
pub async fn new_commits_named_by_git_awaiting(
    plan: &UploadPlan,
    query: &mut (dyn GitQueryAwaiting + Send),
) -> Option<Vec<String>> {
    if plan.everything || plan.refs.is_empty() || plan.confirmed_tracking_refs.is_empty() {
        return None;
    }
    let mut owned: Vec<String> = vec![String::from("rev-list")];
    for reference in &plan.refs {
        owned.push(reference.to_str()?.to_owned());
    }
    owned.push(String::from("--not"));
    for reference in &plan.confirmed_tracking_refs {
        owned.push(reference.clone());
    }
    let arguments: Vec<&str> = owned.iter().map(String::as_str).collect();
    let answer: String = query.ask(arguments.as_slice()).await.ok()?;
    let mut lines: Vec<String> = Vec::new();
    for line in answer.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_owned());
        }
    }
    return Some(lines);
}

/// The narrowing is controlled in the test module.
#[cfg(test)]
#[path = "exact_large_files_a_push_introduces_tests.rs"]
mod tests;
