//! What:
//!  The doctor's filesystem section,
//!  which the executable reads from the running system
//!  and every control hands in as text of its own.
//! Why:
//!  The report's own body reads no host fact:
//!  the section is read here,
//!  the report prints it,
//!  and a control compares the lines it gave with the lines it read.
//!  The hosts that are not Linux answer nothing,
//!  so the gate every reader of the section needs stays in this file beside the Linux one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hostFilesystemSection(viewpoint); hostSectionWith(viewpoint, report, theRouteApplies); filesystemSectionWithLinkLine(viewpoint)
//! ```

/// The checkout a report is asked about,
///  which a control hands in as a value of its own.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::CheckoutViewpoint;

/// What:
///  The doctor's filesystem section read from the running system:
///  its filesystem facts,
///  its line about the repository's link to the 860 drive below the home the invocation names,
///  and its report on the account companion's group drop where the checkout stands on a ZFS dataset.
/// Why:
///  This is the section the executable hands the report,
///  and every fact of it is read here rather than by the report's own body,
///  so a control passes text of its own and reads the same lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostFilesystemSection(viewpoint: CheckoutViewpoint): string;
/// ```
#[cfg(target_os = "linux")]
pub fn host_filesystem_section(viewpoint: &CheckoutViewpoint<'_>) -> String {
    // What: whether this checkout is where the ZFS clone route can serve an add.
    // Why: the group drop's report says every managed ZFS add goes ahead, so it is a sentence about such a host.
    let the_route_applies: bool =
        crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem::the_checkout_is_a_zfs_dataset(viewpoint.checkout);
    return host_section_with(
        viewpoint,
        &crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::group_drop_report_line::group_drop_report,
        the_route_applies,
    );
}

/// What:
///  The same section with the group drop's report and that route verdict given,
///  the report being empty on a host that wrote the `deny`.
/// Why:
///  The executable passes the report this host answers and the verdict this
///  checkout answers (`host_filesystem_section`),
///  and a control passes its own,
///  so the test that the report lands in the doctor's own words does not depend on the host it runs on,
///  and the test that it is left out where the route cannot apply does not depend
///  on the file system the fixtures are made on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostSectionWith(viewpoint: CheckoutViewpoint, report: () => string, theRouteApplies: boolean): string;
/// ```
#[cfg(target_os = "linux")]
pub fn host_section_with(
    viewpoint: &CheckoutViewpoint<'_>,
    report: &dyn Fn() -> String,
    the_route_applies: bool,
) -> String {
    // What: the report, or nothing where the route cannot serve an add on this checkout.
    // Why: a person on another file system would otherwise read four lines about every managed ZFS add.
    let mut said: String = match the_route_applies {
        true => report(),
        false => String::new(),
    };
    // What:     `if let ... && ...` runs the block only for a short report whose group drop says
    //           nothing needs doing; `clear` empties the text.
    // Why:      every add prints the same skip on its own line as it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (viewpoint.counted && said.includes(NOTHING)) { counted.push(...); said = ''; }
    // ```
    if let Some(list) = viewpoint.counted
        && said.contains("nothing needs doing, because every managed ZFS add")
    {
        list.borrow_mut().push(String::from(
            "doctor: the group drop every managed add skips on this host",
        ));
        said.clear();
    }
    return format!("{}{}", filesystem_section_with_link_line(viewpoint), said);
}

/// Whether a filesystem section is one of the three that only describe the file system,
/// judged by the words of its first line.
#[cfg(target_os = "linux")]
fn states_the_filesystem_only(section: &str) -> bool {
    let first: &str = section.lines().next().unwrap_or("");
    // `ends_with` and `contains` compare text, as their TS namesakes do.
    return first.ends_with(" is on a ZFS dataset.")
        || first.ends_with(" is on overlayfs.")
        || first.contains(" is on a filesystem other than btrfs, overlayfs or ZFS.");
}

/// The doctor's filesystem section followed by its line about the repository's link to the 860 drive (plan item W15),
/// read from the identity file below the home the invocation names.
///  Nothing is read about a file system when Git named no checkout.
#[cfg(target_os = "linux")]
pub fn filesystem_section_with_link_line(viewpoint: &CheckoutViewpoint<'_>) -> String {
    let mut facts: String = match viewpoint.checkout {
        Some(checkout) => {
            crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem::checkout_section(checkout, viewpoint.layout)
        }
        None => String::new(),
    };
    // A section that only names the file system asks nothing of a person; a btrfs section may carry
    // commands to run and stays.
    if let Some(list) = viewpoint.counted
        && states_the_filesystem_only(facts.as_str())
    {
        list.borrow_mut()
            .push(String::from("doctor: filesystem of the checkout"));
        facts.clear();
    }
    return format!(
        "{}{}",
        facts,
        crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_doctor_line::doctor_link_line(viewpoint.home)
    );
}

/// Other platforms have no btrfs or overlayfs section.
#[cfg(not(target_os = "linux"))]
pub fn host_filesystem_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}

/// What:
///  The doctor's owed index records section:
///  one line for each record the selected Git directory holds,
///  read from the record files themselves.
/// Why:
///  The report's own folder may not name the folder that holds the record's shape,
///  because that would join a loop of three folders,
///  so the section is read here and handed to the report like the other host sections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostOwedIndexRecordsSection(viewpoint: CheckoutViewpoint): string {
///   return owedIndexRecordLines(viewpoint.gitDir);
/// }
/// ```
pub fn host_owed_index_records_section(viewpoint: &CheckoutViewpoint<'_>) -> String {
    return crate::the_background_commit_helper::landing_commits::owed_index_record_report::owed_index_record_lines(viewpoint.git_dir);
}

/// What:
///  One path quoted the way a shell reads it,
///  for a printed command a person can copy.
/// Why:
///  A path holding a space or a quote must reach the shell as one word,
///  and the crate already owns the quoting every shell reads alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quoted = shellQuote(path);
/// ```
#[cfg(unix)]
fn worktree_place_quoted_path(path: &std::path::Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(
        path.as_os_str().as_bytes(),
    );
}

/// What:
///  The doctor's worktree-place section:
///  one line for each registered worktree outside the repository's place,
///  naming the worktree,
///  the place and the commands that move or remove it,
///  and never changing the exit status or the worktree itself.
/// Why:
///  Existing worktrees are left where they are,
///  and the person who asks `doctor` learns which ones stand outside the place and how to move one.
///  A repository whose settings do not list `worktree-place` prints nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostWorktreePlaceSection(viewpoint: CheckoutViewpoint): string;
/// ```
#[cfg(unix)]
pub(crate) fn host_worktree_place_section(viewpoint: &CheckoutViewpoint<'_>) -> String {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::registered_worktree_paths::registered_paths;
    use crate::running_every_check_in_order::the_built_in_policies::worktree_place_destination::resolved_worktree_place;
    use std::ffi::{
        OsStr,
        OsString,
    };
    use std::os::unix::ffi::OsStrExt;
    use std::path::PathBuf;
    let Some(place_option) = viewpoint.worktree_place else {
        return String::new();
    };
    let main_root: PathBuf = if viewpoint.git_dir == viewpoint.common_dir {
        match viewpoint.checkout {
            Some(checkout) => checkout.to_path_buf(),
            None => return String::new(),
        }
    } else if viewpoint.common_dir.file_name() == Some(OsStr::new(".git"))
        && let Some(parent) = viewpoint.common_dir.parent()
    {
        parent.to_path_buf()
    } else {
        match viewpoint.checkout {
            Some(checkout) => checkout.to_path_buf(),
            None => return String::new(),
        }
    };
    let Some(place) = resolved_worktree_place(main_root.as_path(), place_option) else {
        return String::new();
    };
    let worktrees: PathBuf = viewpoint.common_dir.join("worktrees");
    let Ok(listed) = registered_paths(viewpoint.common_dir, worktrees.as_path()) else {
        return String::new();
    };
    let mut text: String = String::new();
    for entry in listed {
        if entry.id.is_none() {
            continue;
        }
        let path: PathBuf = PathBuf::from(OsStr::from_bytes(entry.path.as_slice()));
        let resolved: PathBuf = match std::fs::canonicalize(path.as_path()) {
            Ok(found) => found,
            Err(_error) => path.clone(),
        };
        if resolved == place || resolved.starts_with(place.as_path()) {
            continue;
        }
        let name: OsString = match path.file_name() {
            Some(found) => found.to_os_string(),
            None => OsString::from("worktree"),
        };
        let target: PathBuf = place.join(name);
        text.push_str(
            format!(
                "git monochromatic-git-policy-cli doctor: worktree place: the worktree \"{}\" is registered by this repository and is not under its place, \"{}\" (monochromatic-git-policy-cli.config.jsonc, option policies.worktree-place.place). A command this wrapper did not see may have made it, or the place may have changed after it was made. Nothing was moved and nothing was refused. Ways forward: move it with `git worktree move -- {} {}`; or remove it with `git worktree remove -- {}`; a worktree added later outside the place is refused.\n",
                path.display(),
                place.display(),
                worktree_place_quoted_path(path.as_path()),
                worktree_place_quoted_path(target.as_path()),
                worktree_place_quoted_path(path.as_path()),
            )
            .as_str(),
        );
    }
    return text;
}

/// Other platforms register no worktree the wrapper reads.
#[cfg(not(unix))]
pub(crate) fn host_worktree_place_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}
