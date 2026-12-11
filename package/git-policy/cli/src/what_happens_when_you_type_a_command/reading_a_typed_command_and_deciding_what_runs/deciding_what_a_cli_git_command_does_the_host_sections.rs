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
///  its line about the repository's link to the 860 drive below the home the
///  invocation names,
///  and its report on the account companion's group drop where the checkout stands
///  on a ZFS dataset.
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
///  so the test that the report lands in the doctor's own words does not depend on
///  the host it runs on,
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
    let said: String = match the_route_applies {
        true => report(),
        false => String::new(),
    };
    return format!("{}{}", filesystem_section_with_link_line(viewpoint), said);
}

/// The doctor's filesystem section followed by its line about the repository's link to the 860 drive (plan item W15),
/// read from the identity file below the home the invocation names.
///  Nothing is read about a file system when Git named no checkout.
#[cfg(target_os = "linux")]
pub fn filesystem_section_with_link_line(viewpoint: &CheckoutViewpoint<'_>) -> String {
    let facts: String = match viewpoint.checkout {
        Some(checkout) => {
            crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem::checkout_section(checkout, viewpoint.layout)
        }
        None => String::new(),
    };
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
