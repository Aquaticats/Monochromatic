//! What:
//!  The guard on the uses the files placed in `starting-and-watching-programs` make of the program's stop of a push,
//!  of the lock files a stopped push can leave,
//!  and of the rule that picks the bound a stalled step is waited for:
//!  no release file placed there names `bounded_push`,
//!  `locks_a_stopped_git_may_leave` or `longest_waits`,
//!  and no sidecar of one of those files names one either except a site the ledger beside this check records.
//! Why:
//!  A library is lifted by moving its folder into a package of its own,
//!  and a file of it that names a file of the program cannot go:
//!  the program is not a crate the library may depend on.
//!  The split's method counts exactly this
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split":
//!  "for every file of a surviving library,
//!  every use of a file that goes into the program is printed with the item names,
//!  and the run reports how many there are.
//!  A surviving library must show none"),
//!  and its round-5 line reads the library's own sidecars as well as its release files,
//!  so a control that read release files alone passed while that line rose.
//!  The coordinating session decided the shape of each closing
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest":
//!  "A library that waits on a child stops the child with its own stop,
//!  and takes the sweep of locks as the after-stop value round 4 built",
//!  and "The rule that picks a stall ceiling stays in the program,
//!  and the wait takes two durations").
//!  So the library ends a child it owns itself,
//!  the caller hands it what to run once that child is gone,
//!  and the caller hands it both bounds of a stalled step.
//! Scope:
//!  every source of this crate,
//!  release and sidecar alike
//!  (`classified_sources`),
//!  placed by the one order `layout-placement/README.md` writes:
//!  a row of the planning data
//!  (`doc/planning/cli-git-source-layout-groups.json`,
//!  `after_the_reformat`),
//!  then the split rule (the longest module of the same source folder that the file's name begins,
//!  on an underscore boundary,
//!  when that module has a row),
//!  then the one target of its source folder,
//!  then a row of `layout-placement/decided/`.
//!  The check reads the library this round clears and not every lifted library,
//!  because the repair library's own four lines naming `longest_waits`
//!  are the plan's to name or the owner's to decide,
//!  as round six's page says
//!  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
//!  "The repair's program folder,
//! 9 uses");
//!
//!  the files they stand in are named in the round's report.
//!  A round closes the uses of the library its brief names.
//!  A file none of those rules places is outside this guard,
//!  because the placement data says nothing about it;
//!  the check prints how many such files it met,
//!  and the number it prints is the one a round reads when it says the data places no file.
//!  A finding is a code line,
//!  never a comment line:
//!  the text is cut at a leading `//`,
//!  as `source_scan_tests::code_lines` cuts it.
//!  A name is matched wherever it stands on the line,
//!  so a line that names a longer module beginning with one of these is a finding too:
//!  that over-reports a program use and never misses one.
//! Excuses:
//!  the ledger beside this file,
//!  `no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits.txt`,
//!  with one line per site a sidecar still holds and the sentence that keeps it.
//!  Every one of those sites is a sidecar whose tests read the program a value it cannot state alone,
//!  which the plan's own rule for a test that needs the program sends back to the program's folder at the lift
//!  (`layout-placement/README.md`,
//!  "A sidecar whose subject moves into a lifted library and whose tests need the program does not follow it");
//!  the check fails on a ledger line whose site the tree no longer holds,
//!  so the list only shrinks.
//! Anchor:
//!  `the_files_this_round_cleared_are_still_placed_in_the_library` fails when the reading stops placing the three files this
//!  round cleared in the library,
//!  and the check itself fails when its reading placed no file in the library,
//!  so a reading that reached nothing cannot pass for a tree with no use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lifted = readLiftedLibraries(); // package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json
//! const placements = readPlacements(); // doc/planning/cli-git-source-layout-groups.json
//! const found = everySource().filter((file) => libraryOf(file) === 'starting-and-watching-programs')
//!   .flatMap((file) => codeLines(file).filter((line) => /bounded_push|locks_a_stopped_git_may_leave|longest_waits/.test(line)));
//! assert(found.every((site) => ledgerNames(site)), found.join('\n'));
//! ```

use super::source_scan_tests::tree::classified_sources;
/// The walk that lists every source of the crate with its kind,
/// so the library's sidecars are read as the split's own command reads them,
/// and the root and the roots of the targets it walks.
use super::source_scan_tests::{
    real_roots,
    source_root,
};
/// The placement reading and the line reader the text-helper guard of this folder holds,
/// which this check asks of its own three module names,
/// and the reader its file reader is.
use super::the_plan_the_placement_data_gives_each_file_tests::{
    ThePlan,
    read_text,
};
/// The borrowed and owned file system paths this reading builds and opens.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `THE_PROGRAM_MODULES` is each program module a file placed in the library may not name,
///  by the last segment of the path that reaches it:
///  `bounded_push` holds the run and the stop of a push,
///  `locks_a_stopped_git_may_leave` the lock files a stopped push leaves and the ledger that finds them,
///  and `longest_waits` the rule that picks the bound a stalled step is waited for.
/// Why:
///   A path names a module by its segments,
///  and the segment that decides which file is meant is the last one,
///  so the check matches these three names wherever a code line writes them.
///  All three are program files
///  (`doc/planning/cli-git-source-layout-groups.json`,
///  `after_the_reformat.placements`,
///  each row's crate `cli`),
///  so naming one is a use the lift cannot carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_MODULES: readonly string[] = ['bounded_push', 'locks_a_stopped_git_may_leave', 'longest_waits'];
/// ```
pub(crate) const THE_PROGRAM_MODULES: &[&str] = &[
    "bounded_push",
    "locks_a_stopped_git_may_leave",
    "longest_waits",
];

/// What:
///  `THE_LIBRARY_THIS_ROUND_CLEARS_FOR` is the lifted library whose files this check reads,
///  as the plan's own list of the libraries it lifts names it.
/// Why:
///   The ban is one library's,
///  so a use that stands in another lifted library is another round's to close and never a red here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY_THIS_ROUND_CLEARS_FOR = 'starting-and-watching-programs';
/// ```
pub(crate) const THE_LIBRARY_THIS_ROUND_CLEARS_FOR: &str = "starting-and-watching-programs";

/// What:
///  `THE_SITES_THAT_STAND` is the ledger beside this control:
///  one line per site a file placed in the library still holds and the sentence that keeps it,
///  written `path | the code line | why it stands`.
/// Why:
///   A site that stands must be one somebody decided,
///  and a list the check reads can be checked against the tree in both directions,
///  which a sentence in a report cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SITES_THAT_STAND = 'src/source_guard/no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits.txt';
/// ```
pub(crate) const THE_SITES_THAT_STAND: &str =
    "src/source_guard/no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits.txt";

/// What:
///  `THE_FILES_THIS_ROUND_CLEARED` is each release file the placement data puts in that library whose use of one of those
///  three modules this round closed:
///  the wait of a step that owns its child and stops it at its ceiling,
///  the wait of a step that owns its child and stops it when the service is stopped,
///  and the clock that judges whether a started program still makes progress.
/// Why:
///   The anchor reads each one again,
///  so a reading that misplaced them fails here instead of passing the ban over a tree it no longer reads,
///  as the text-helper guard's own anchor does for its four readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FILES_THIS_ROUND_CLEARED: readonly string[] = ['process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs', 'process/child_awaited_until_it_exits_or_the_service_is_stopped.rs', 'push/push_progress.rs'];
/// ```
pub(crate) const THE_FILES_THIS_ROUND_CLEARED: &[&str] = &[
    "foundation/shown_so_it_cannot_rewrite_the_line.rs",
    "lock/holder_scan_evidence.rs",
    "lock/index_lock_holder_parsers.rs",
    "lock/index_lock_holders.rs",
    "lock/index_lock_holders_accounts.rs",
    "lock/proc_fd_holder_scan.rs",
    "process/captured_child_run_to_its_end.rs",
    "process/child_awaited_through_a_pidfd.rs",
    "process/child_awaited_until_it_exits_or_the_service_is_stopped.rs",
    "process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
    "process/child_number_told_at_start.rs",
    "process/child_waited_for_within_a_ceiling.rs",
    "process/descriptor_of_a_process_that_may_hold_the_file.rs",
    "process/descriptor_record.rs",
    "process/holder_identity_parts_and_the_readers_own_facts.rs",
    "process/holder_identity_parts_machine_id_test_support.rs",
    "process/member_signalled_through_its_pidfd.rs",
    "process/open_file_of_a_descriptor.rs",
    "process/open_file_of_a_descriptor_in_a_child.rs",
    "process/output_capture.rs",
    "process/process_identity.rs",
    "process/process_start.rs",
    "process/process_tree.rs",
    "process/process_use.rs",
    "process/quiet_ledger.rs",
    "process/signal_relay.rs",
    "process/signal_relay_descriptor.rs",
    "process/signal_relay_relayed_child.rs",
    "process/signal_relay_relayed_stop.rs",
    "process/signal_relay_without_relay.rs",
    "process/signal_report.rs",
    "process/step_output_ceiling_carried_by_the_wait.rs",
    "process/step_output_held_open_by_a_program_the_step_started.rs",
    "process/step_output_pipes_attached_before_the_child_starts.rs",
    "process/step_output_read_whole_through_pipes.rs",
    "process/stop_of_the_service_noticed_by_its_children.rs",
    "process/stop_waits_while_a_member_cannot_be_interrupted.rs",
    "process/stop_word.rs",
    "process/stuck_children_reaped_when_the_kernel_lets_go.rs",
    "process/the_file_a_descriptor_holds_open.rs",
    "process/thread_quiet.rs",
    "process/wait_after_the_stop_saying_the_kernel_holds_it.rs",
    "process/wait_after_the_stop_saying_the_kernel_holds_it_control_window.rs",
    "process/waiting_for_a_step_the_kernel_holds.rs",
    "process/what_a_reader_makes_of_a_holders_identity.rs",
    "push/child_watch.rs",
    "push/child_watch_clock_marks_and_stopping.rs",
    "push/child_watch_one_shot_run.rs",
    "push/child_watch_output_watched_on_the_runtime.rs",
    "push/child_watch_running_task.rs",
    "push/child_watch_step_bounds_and_errors.rs",
    "push/child_watch_task_loop_and_notice.rs",
    "push/push_progress.rs",
    "push/push_progress_meter.rs",
    "push/push_progress_signs.rs",
    "push/start_retry.rs",
    "push/stop_cause_and_words.rs",
    "push/tcp_sockets.rs",
    "push/wait_progress.rs",
];

/// What:
///  `struct Finding` is one code line of a file placed in the library that names one of the banned modules:
///  the file's identity under `src`,
///  the line's number counting from one,
///  the line as written,
///  and the module's name.
/// Why:
///   A red names the file and the line to open,
///  and the ledger keeps a site by its text,
///  so a finding carries both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { file: string; number: number; line: string; module: string };
/// ```
pub(crate) struct Finding {
    /// The file's `/`-separated identity under `src`.
    pub(crate) file: String,
    /// The line's number,
    /// counting from one.
    pub(crate) number: usize,
    /// The line as written,
    /// without its leading blanks.
    pub(crate) line: String,
    /// The banned module's name the line writes.
    pub(crate) module: String,
}

impl Finding {
    /// What:
    ///  `site(self)` is the identity the ledger keeps this site by:
    ///  the file's path under `src`,
    ///  and the line as written.
    /// Why:
    ///  A ledger keyed by a line's number goes stale with every edit above it,
    /// and one keyed by the text only goes stale when the line itself is gone,
    /// which is what the check must notice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const site = `${finding.file} | ${finding.line}`;
    /// ```
    pub(crate) fn site(&self) -> String {
        return format!("{} | {}", self.file, self.line);
    }
}

/// What:
///  `struct TheReading` is what one run of the check read:
///  every finding,
///  how many files the plan placed in the library,
///  and how many sources it placed nowhere.
/// Why:
///  A count of findings says nothing when the reading reached nothing,
///  so the two counts travel with the findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReading = { findings: Finding[]; placed: number; unplaced: number };
/// ```
pub(crate) struct TheReading {
    /// Each code line that names one of the modules and stands in a file placed in the library.
    pub(crate) findings: Vec<Finding>,
    /// How many sources the plan placed in the library.
    pub(crate) placed: usize,
    /// How many sources the plan placed nowhere.
    pub(crate) unplaced: usize,
}

/// What:
///  `count_in_the_library(sources, plan, names) -> TheReading` is the check's one measurement:
///  every code line of a source the plan places in `THE_LIBRARY_THIS_ROUND_CLEARS_FOR` that names one of `names`.
///  `&[(String, String)]` borrows the pairs of file and text a caller read;
///  `&[&str]` borrows the names this guard bans.
/// Why:
///  The check and its fixture both ask one question of one library,
///  so one body answers both,
///  and a fixture's planted data is read exactly as the real data is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const countInTheLibrary = (sources, plan, names) => ({ findings: sources.flatMap(([file, text]) => plan.place(file) === LIBRARY ? findingsIn(file, text, names) : []), placed, unplaced });
/// ```
pub(crate) fn count_in_the_library(
    sources: &[(String, String)],
    plan: &ThePlan,
    names: &[&str],
) -> TheReading {
    let mut findings: Vec<Finding> = Vec::new();
    let mut placed: usize = 0;
    let mut unplaced: usize = 0;
    for (relative, text) in sources {
        // What: The library the placement data puts this source's folder in, or nothing when no rule places it.
        // Why:  A file outside this library is another round's to read, and one no rule places is counted apart.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const library = plan.place(relative);
        // ```
        let Some(library) = plan.place(relative.as_str()) else {
            unplaced += 1;
            continue;
        };
        if library != THE_LIBRARY_THIS_ROUND_CLEARS_FOR {
            continue;
        }
        placed += 1;
        findings.extend(findings_in_a_file(relative.as_str(), text.as_str(), names));
    }
    return TheReading {
        findings,
        placed,
        unplaced,
    };
}

/// What:
///  `findings_in_a_file(relative, text, names) -> Vec<Finding>` is each code line of one file that names one of `names`.
/// Why:
///   A guard over a whole tree needs the line number a reader can open,
///  and a comment line that names a module is a file's own words about it and never a use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').flatMap((line, i) => line.trimStart().startsWith('//') ? [] : names.filter((m) => line.includes(m)).map((m) => ({ file: relative, number: i + 1, line: line.trim(), module: m })))
/// ```
pub(crate) fn findings_in_a_file(
    relative: &str,
    text: &str,
    names: &[&str],
) -> Vec<Finding> {
    let mut found: Vec<Finding> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        for name in names {
            if !line.contains(name) {
                continue;
            }
            found.push(Finding {
                file: String::from(relative),
                number: index + 1,
                line: String::from(line.trim()),
                module: String::from(*name),
            });
        }
    }
    return found;
}

/// What:
///  `sources_with_text_of_every_source(root) -> Result<Vec<(String, String)>, String>` reads every source of this crate,
///  release file and sidecar alike,
///  and keeps the pairs of path and text.
/// Why:
///  The split's command reads the library's files where they stand,
///  sidecars included,
///  so a control that read release files alone would pass while its count rose:
///  a program name written in a sidecar of the library is a use the lift cannot carry,
///  and the plan's own rule sends such a test back to the program's folder at the lift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sources = classifiedSources(root, realRoots()).map((file) => [file.path, readFileSync(root.join(file.path), 'utf8')]);
/// ```
pub(crate) fn sources_with_text_of_every_source(
    root: &Path
) -> Result<Vec<(String, String)>, String> {
    let mut kept: Vec<(String, String)> = Vec::new();
    for file in classified_sources(root, real_roots().as_slice())? {
        let text: String = read_text(root.join(file.path.as_str()).as_path())?;
        kept.push((file.path, text));
    }
    // What: the library's own release files, keyed by the row the data keeps for each and read where they stand now.
    // Why:  the lift took them out of this crate, so a reading of this crate's sources alone reaches none of them,
    //       and a count of zero would say nothing about the uses that keep the library from standing alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [key, path] of THE_LIBRARY_FILES) kept.push([key, readFileSync(join(root, path), 'utf8')]);
    // ```
    for (key, path) in THE_LIBRARY_FILES {
        let text: String = read_text(root.join(path).as_path())?;
        kept.push(((*key).to_owned(), text));
    }
    return Ok(kept);
}

/// What:
///  `fn sites_the_ledger_keeps(crate_folder: &Path) -> Result<Vec<String>, String>` is every site the ledger names,
///  each as `path | the code line`,
///  in the order the file writes them.
/// Why:
///   The check asks the ledger twice:
///  a finding it may pass must stand in this list,
///  and a line of this list must name a finding the tree still holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(ledger, 'utf8').split('\n').filter((line) => line !== '' && !line.startsWith('#')).map((line) => line.split(' | ').slice(0, 2).join(' | '))
/// ```
pub(crate) fn sites_the_ledger_keeps(crate_folder: &Path) -> Result<Vec<String>, String> {
    let path: PathBuf = crate_folder.join(THE_SITES_THAT_STAND);
    let text: String = read_text(path.as_path())?;
    let mut sites: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        // What: The three parts of one row, which the header says are the path, the code line and the reason.
        // Why:  A row the header does not describe must stop the check rather than read as an excuse with no reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [where, said, why] = line.split(' | ');
        // ```
        let parts: Vec<&str> = line.splitn(3, " | ").collect();
        if parts.len() != 3 || parts[2].trim().is_empty() {
            return Err(format!(
                "{}: a row is not `path | the code line | why it stands`: {line}",
                path.display()
            ));
        }
        sites.push(format!("{} | {}", parts[0].trim(), parts[1].trim()));
    }
    return Ok(sites);
}

/// No code line of a source the placement data places in `starting-and-watching-programs` names the program's stop of a
/// push,
/// its lock ledger,
/// or its rule for the bound of a stalled step,
/// but for the sites the ledger beside this check records.
#[test]
fn no_file_of_the_library_names_a_program_stop_or_a_wait_bound() {
    // `root` is the crate's `src` folder, which every source path here is read under.
    let root: PathBuf = source_root();
    // What: Every source of the crate with its text, sidecars included, or the reason one could not be read.
    // Why:  The count asks one question of the whole tree, and a file that cannot be read must stop the check by name
    //       rather than pass as an empty one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = everySource(root).map((p) => [p, readFileSync(p, 'utf8')]);
    // ```
    let sources: Vec<(String, String)> =
        sources_with_text_of_every_source(root.as_path()).expect("this crate's sources");
    // Every source's path alone, which the split rule needs to find a folder's modules.
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    // The placement data, the decided rows and the lifted list, read once.
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    let read: TheReading = count_in_the_library(sources.as_slice(), &plan, THE_PROGRAM_MODULES);
    // The crate's own folder, which the ledger stands in.
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let excused: Vec<String> =
        sites_the_ledger_keeps(crate_folder.as_path()).expect("the ledger of the sites that stand");
    // What: The findings no line of the ledger keeps, each as one text a reader can read.
    // Why:  A site somebody decided is a pass; one nobody wrote down is the red.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unexcused = read.findings.filter((finding) => !excused.includes(finding.site()));
    // ```
    let unexcused: Vec<&Finding> = read
        .findings
        .iter()
        .filter(|finding| return !excused.contains(&finding.site()))
        .collect();
    // What: The one line this check prints, so a passing run says what it read and not only that it passed.
    // Why:  A count of zero over a reading that reached nothing says nothing, and the two counts say what it reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`${LIBRARY}: ${placed} files placed there, ${unplaced} placed nowhere, ${findings.length} sites naming the three, ${unexcused.length} of them unexcused`);
    // ```
    println!(
        "{}: {} files placed there, {} placed nowhere, {} sites naming the program's stop, its lock ledger or its wait ceilings, {} of them unexcused",
        THE_LIBRARY_THIS_ROUND_CLEARS_FOR,
        read.placed,
        read.unplaced,
        read.findings.len(),
        unexcused.len()
    );
    assert!(
        read.placed > 0,
        "the placement data placed no file in {}, so a reading of {} sources says nothing about the uses that keep it from standing alone",
        THE_LIBRARY_THIS_ROUND_CLEARS_FOR,
        sources.len()
    );
    let named: String = unexcused
        .iter()
        .map(|finding| {
            return format!(
                "{}:{} names `{}`, whose row is `{}`",
                finding.file,
                finding.number,
                finding.module,
                finding.site()
            );
        })
        .collect::<Vec<String>>()
        .join("; ");
    assert!(
        unexcused.is_empty(),
        "{} code line(s) of files the plan places in {} name the program's stop, its lock ledger or its wait ceilings, and no line of {} keeps them: {named}",
        unexcused.len(),
        THE_LIBRARY_THIS_ROUND_CLEARS_FOR,
        THE_SITES_THAT_STAND
    );
}

/// What:
///  `THE_LIBRARY_FILES` is each release file the placement data places in
///  `starting-and-watching-programs` by a row:
///  its key under this crate's old `src`,
///  and the path it stands at now inside the program watch library's package.
/// Why:
///  The round that lifted the library took these files out of this crate and renamed them,
///  so a reading of this crate's sources reaches none of them;
///  the guard reads them where they stand and keys them by the row the data keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LIBRARY_FILES: readonly [string, string][] = [['process/descriptor_record.rs', '../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/descriptor_record.rs']];
/// ```
pub(crate) const THE_LIBRARY_FILES: &[(&str, &str)] = &[
    (
        "output_capture",
        "../../../starting-and-watching-programs/core-rust/src/a_start_that_is_tried_again_and_output_that_outlives_the_command/output_capture.rs",
    ),
    (
        "start_retry",
        "../../../starting-and-watching-programs/core-rust/src/a_start_that_is_tried_again_and_output_that_outlives_the_command/start_retry.rs",
    ),
    (
        "child_awaited_through_a_pidfd",
        "../../../starting-and-watching-programs/core-rust/src/holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/child_awaited_through_a_pidfd.rs",
    ),
    (
        "child_waited_for_within_a_ceiling",
        "../../../starting-and-watching-programs/core-rust/src/holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/child_waited_for_within_a_ceiling.rs",
    ),
    (
        "open_file_of_a_descriptor_in_a_child",
        "../../../starting-and-watching-programs/core-rust/src/holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/open_file_of_a_descriptor_in_a_child.rs",
    ),
    (
        "wait_after_the_stop_saying_the_kernel_holds_it",
        "../../../starting-and-watching-programs/core-rust/src/reaping_a_step_that_a_kill_signal_did_not_end/wait_after_the_stop_saying_the_kernel_holds_it.rs",
    ),
    (
        "captured_child_run_to_its_end",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end.rs",
    ),
    (
        "child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started.rs",
    ),
    (
        "child_awaited_until_it_exits_or_the_service_is_stopped",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_or_the_service_is_stopped.rs",
    ),
    (
        "child_awaited_until_it_exits_the_stop_or_the_ceiling",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
    ),
    (
        "child_number_told_at_start",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_number_told_at_start.rs",
    ),
    (
        "signal_relay",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs",
    ),
    (
        "native/foundation/shown_so_it_cannot_rewrite_the_line.rs",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/shown_so_it_cannot_rewrite_the_line.rs",
    ),
    (
        "signal_relay_descriptor",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_descriptor.rs",
    ),
    (
        "signal_relay_relayed_child",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_child.rs",
    ),
    (
        "signal_relay_relayed_stop",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_stop.rs",
    ),
    (
        "signal_relay_without_relay",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_without_relay.rs",
    ),
    (
        "signal_report",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_report.rs",
    ),
    (
        "native/process/step_output_ceiling_carried_by_the_wait.rs",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_ceiling_carried_by_the_wait.rs",
    ),
    (
        "native/process/step_output_held_open_by_a_program_the_step_started.rs",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_held_open_by_a_program_the_step_started.rs",
    ),
    (
        "native/process/step_output_pipes_attached_before_the_child_starts.rs",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_pipes_attached_before_the_child_starts.rs",
    ),
    (
        "step_output_read_whole_through_pipes",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_read_whole_through_pipes.rs",
    ),
    (
        "native/process/waiting_for_a_step_the_kernel_holds.rs",
        "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/waiting_for_a_step_the_kernel_holds.rs",
    ),
    (
        "process_tree",
        "../../../starting-and-watching-programs/core-rust/src/the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets/process_tree.rs",
    ),
    (
        "tcp_sockets",
        "../../../starting-and-watching-programs/core-rust/src/the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets/tcp_sockets.rs",
    ),
    (
        "the_file_a_descriptor_holds_open",
        "../../../starting-and-watching-programs/core-rust/src/the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets/the_file_a_descriptor_holds_open.rs",
    ),
    (
        "child_watch",
        "../../../starting-and-watching-programs/core-rust/src/the_watch_a_caller_starts_and_the_runs_that_use_it/child_watch.rs",
    ),
    (
        "child_watch_one_shot_run",
        "../../../starting-and-watching-programs/core-rust/src/the_watch_a_caller_starts_and_the_runs_that_use_it/child_watch_one_shot_run.rs",
    ),
    (
        "child_watch_output_watched_on_the_runtime",
        "../../../starting-and-watching-programs/core-rust/src/the_watch_a_caller_starts_and_the_runs_that_use_it/child_watch_output_watched_on_the_runtime.rs",
    ),
    (
        "child_watch_one_shot_clear_hold",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_clear_hold.rs",
    ),
    (
        "child_watch_running_task",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_running_task.rs",
    ),
    (
        "child_watch_signalling_only_the_child_that_was_started",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_signalling_only_the_child_that_was_started.rs",
    ),
    (
        "child_watch_task_loop_and_notice",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_task_loop_and_notice.rs",
    ),
    (
        "thread_quiet",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work.rs",
    ),
    (
        "quiet_ledger",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/longest_quiet_gaps.rs",
    ),
    (
        "push_progress",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started.rs",
    ),
    (
        "member_signalled_through_its_pidfd",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/member_signalled_through_its_pidfd.rs",
    ),
    (
        "push_progress_meter",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/push_progress_meter.rs",
    ),
    (
        "push_progress_signs",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/push_progress_signs.rs",
    ),
    (
        "stop_cause_and_words",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_cause_and_words.rs",
    ),
    (
        "stop_of_the_service_noticed_by_its_children",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children.rs",
    ),
    (
        "stop_waits_while_a_member_cannot_be_interrupted",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_waits_while_a_member_cannot_be_interrupted.rs",
    ),
    (
        "stop_word",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_word.rs",
    ),
    (
        "stuck_children_reaped_when_the_kernel_lets_go",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go.rs",
    ),
    (
        "wait_after_the_stop_saying_the_kernel_holds_it_control_window",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_after_the_stop_saying_the_kernel_holds_it_control_window.rs",
    ),
    (
        "wait_progress",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_notice_clock.rs",
    ),
    (
        "child_watch_clock_marks_and_stopping",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watch_clock_marks_and_stopping.rs",
    ),
    (
        "child_watch_step_bounds_and_errors",
        "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watch_step_limits_and_errors.rs",
    ),
    (
        "native/process/descriptor_of_a_process_that_may_hold_the_file.rs",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/descriptor_of_a_process_that_may_hold_the_file.rs",
    ),
    (
        "descriptor_record",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/descriptor_record.rs",
    ),
    (
        "native/process/holder_identity_parts_and_the_readers_own_facts.rs",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_identity_parts_and_the_readers_own_facts.rs",
    ),
    (
        "native/process/holder_identity_parts_machine_id_test_support.rs",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_identity_parts_machine_id_test_support.rs",
    ),
    (
        "holder_scan_evidence",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_scan_evidence.rs",
    ),
    (
        "index_lock_holders_accounts",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/index_lock_holders_accounts.rs",
    ),
    (
        "open_file_of_a_descriptor",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/open_file_of_a_descriptor.rs",
    ),
    (
        "native/lock/proc_fd_holder_scan.rs",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/proc_fd_holder_scan.rs",
    ),
    (
        "process_tree_thread_child_lists",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/process_tree_thread_child_lists.rs",
    ),
    (
        "index_lock_holders",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/programs_holding_a_file_open.rs",
    ),
    (
        "index_lock_holder_parsers",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/reading_the_output_of_a_holder_scan.rs",
    ),
    (
        "process_identity",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/telling_one_process_from_a_reused_number.rs",
    ),
    (
        "native/process/what_a_reader_makes_of_a_holders_identity.rs",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/what_a_reader_makes_of_a_holders_identity.rs",
    ),
    (
        "process_start",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/when_a_process_started.rs",
    ),
    (
        "process_use",
        "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder.rs",
    ),
];

/// Every line of the ledger still names a site the tree holds,
/// so the list cannot keep an excuse for a site that is gone.
#[test]
fn no_ledger_line_outlives_the_site_it_keeps() {
    let root: PathBuf = source_root();
    let sources: Vec<(String, String)> =
        sources_with_text_of_every_source(root.as_path()).expect("this crate's sources");
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    let read: TheReading = count_in_the_library(sources.as_slice(), &plan, THE_PROGRAM_MODULES);
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let excused: Vec<String> =
        sites_the_ledger_keeps(crate_folder.as_path()).expect("the ledger of the sites that stand");
    // What: The ledger's lines whose site the tree no longer holds.
    // Why:  A list that may keep a line the tree has lost stops shrinking, and the next round reads a debt that is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stale = excused.filter((site) => !read.findings.some((finding) => finding.site() === site));
    // ```
    let stale: Vec<&String> = excused
        .iter()
        .filter(|site| {
            return !read
                .findings
                .iter()
                .any(|found| return &found.site() == *site);
        })
        .collect();
    assert!(
        stale.is_empty(),
        "{} line(s) of {THE_SITES_THAT_STAND} keep a site the tree no longer holds, and the list only shrinks: {stale:?}",
        stale.len()
    );
}

/// The three files this round cleared are still placed in the library by the reading,
/// so a reading that misplaced them fails here instead of passing the ban silently.
#[test]
fn the_files_this_round_cleared_are_still_placed_in_the_library() {
    let root: PathBuf = source_root();
    let sources: Vec<(String, String)> =
        sources_with_text_of_every_source(root.as_path()).expect("this crate's sources");
    let files: Vec<String> = sources
        .iter()
        .map(|(relative, _text)| return relative.clone())
        .collect();
    let plan: ThePlan =
        ThePlan::read(files.as_slice()).expect("the placement data and the lifted list");
    for relative in THE_FILES_THIS_ROUND_CLEARED {
        // What: The library the placement data sends this file's folder to, or nothing when no rule places it.
        // Why:  A file the data places nowhere is outside the ban, so an anchor that read it as placed would be wrong.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const placed = plan.place(relative);
        // ```
        let placed: Option<String> = plan.place(relative);
        assert_eq!(
            placed.as_deref(),
            Some(THE_LIBRARY_THIS_ROUND_CLEARS_FOR),
            "the placement data puts {relative} in {placed:?}, so this guard no longer reads the files it was written for"
        );
    }
}

/// A planted name in a file the plan places in the library is a finding,
/// the same name reads as nothing when the plan places the file in the program,
/// a line the ledger keeps passes,
/// and a name in another lifted library is no finding here,
/// so the check fails by name and never because it read nothing.
#[test]
fn a_planted_name_is_a_finding_only_in_the_library_this_round_clears() {
    // What: The planning data a fixture writes, holding one module in this library, one in another lifted library, and one
    //       in the program.
    // Why:  The real data places this crate's files by rules of its own, and a fixture's rows exercise those same rules on
    //       files whose answers the test states itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planning = '{"after_the_reformat":{"placements":{"a_placed_module":["starting-and-watching-programs","reading","a_placed_module"],"a_other_module":["fix-packages-after-copying-a-folder","reading","a_other_module"],"a_program_module":["cli","the_lock","a_program_module"]},"folder_placement":{}}}';
    // ```
    let planning: &str = r#"{"after_the_reformat":{"placements":{"a_placed_module":["starting-and-watching-programs","reading","a_placed_module"],"a_other_module":["fix-packages-after-copying-a-folder","reading","a_other_module"],"a_program_module":["cli","the_lock","a_program_module"]},"folder_placement":{}}}"#;
    // What: The lifted list a fixture writes, naming both libraries the planning data uses.
    // Why:  A file placed in a library the list does not name is no lifted library's file, and the ban must not reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lifted = '{"lifted, in the order of the lifts":["starting-and-watching-programs","fix-packages-after-copying-a-folder"]}';
    // ```
    let lifted: &str = r#"{"lifted, in the order of the lifts":["starting-and-watching-programs","fix-packages-after-copying-a-folder"]}"#;
    // The crate's own folder, which the decided rows are read from.
    let crate_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // What: The four files the fixture hands the reading: one in this library, one in another, one in the program, and one
    //       no rule places.
    // Why:  The fourth is what the check counts as unplaced, and the other library is what it must leave alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = ['lock/a_placed_module.rs', 'lock/a_other_module.rs', 'lock/a_program_module.rs', 'lock/a_module_no_rule_places.rs'];
    // ```
    let files: Vec<String> = vec![
        String::from("lock/a_placed_module.rs"),
        String::from("lock/a_other_module.rs"),
        String::from("lock/a_program_module.rs"),
        String::from("lock/a_module_no_rule_places.rs"),
    ];
    let plan: ThePlan = ThePlan::of(planning, lifted, crate_folder.as_path(), files.as_slice())
        .expect("the planted documents");
    // What: One code line naming two of the banned modules, and one comment line naming a third, which is no use.
    // Why:  The finding must be the code line alone, and each name it writes must be reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planted = 'let a = crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push::stop_push(child, grace, crate::running_the_real_git_program::clearing_leftover_reference_locks::locks_a_stopped_git_may_leave::LockLedger::none());\n// a comment naming `longest_waits` is no use\n';
    // ```
    let planted: &str = "let a_stop = crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_push::stop_push(child, grace, crate::running_the_real_git_program::clearing_leftover_reference_locks::locks_a_stopped_git_may_leave::LockLedger::none());\n// a comment naming `longest_waits` is no use\n";
    let sources: Vec<(String, String)> = files
        .iter()
        .map(|relative| return (relative.clone(), String::from(planted)))
        .collect();
    let read: TheReading = count_in_the_library(sources.as_slice(), &plan, THE_PROGRAM_MODULES);
    // What: The sites the fixture's reading found, in the order it found them.
    // Why:  A red names the file and the module, and the fixture's two findings must be exactly the two the code line writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sites = read.findings.map((finding) => `${finding.file}:${finding.number} names ${finding.module}`);
    // ```
    let sites: Vec<String> = read
        .findings
        .iter()
        .map(|finding| {
            return format!(
                "{}:{} names `{}`",
                finding.file, finding.number, finding.module
            );
        })
        .collect();
    assert_eq!(
        sites,
        vec![
            String::from("lock/a_placed_module.rs:1 names `bounded_push`"),
            String::from("lock/a_placed_module.rs:1 names `locks_a_stopped_git_may_leave`"),
        ],
        "the planted names were read as {sites:?}, and only a file the plan places in this library may be a finding"
    );
    assert_eq!(
        read.placed, 1,
        "the planted files placed in this library, and the one in the other lifted library is not counted here"
    );
    assert_eq!(
        read.unplaced, 1,
        "the planted files no rule places, which the guard must count and cannot read"
    );
    assert!(!plan.is_lifted("cli"), "the program is no lifted library");
}

/// A ledger line keeps one site and no other,
/// so an excuse written for a line cannot pass a different name on the same file.
#[test]
fn a_ledger_line_keeps_the_one_site_its_text_names() {
    // What: A fixture's ledger with one row, and the one site its text names.
    // Why:  The check compares a finding's whole `path | line` text, so a row for one line cannot keep another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = 'push/a_tests.rs | use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING; | the figure is the program\'s';
    // ```
    let row: &str = "push/a_tests.rs | use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING; | a control states the figure the program uses";
    // What: The parts the reader splits a row into.
    // Why:  The reader keeps the path and the line, which is the identity a finding is compared by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [where, said, why] = row.split(' | ');
    // ```
    let parts: Vec<&str> = row.splitn(3, " | ").collect();
    let site: String = format!("{} | {}", parts[0].trim(), parts[1].trim());
    let found: Vec<Finding> = findings_in_a_file(
        "push/a_tests.rs",
        "use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OBJECT_STEP_CEILING;\nuse crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OTHER_CEILING;\n",
        THE_PROGRAM_MODULES,
    );
    assert_eq!(found.len(), 2, "the fixture names two lines");
    assert_eq!(
        found[0].site(),
        site,
        "the row keeps the first line and only it"
    );
    assert_ne!(
        found[1].site(),
        site,
        "the row does not keep the second line, which no one wrote down"
    );
    assert!(
        !parts[2].trim().is_empty(),
        "the row carries the sentence that keeps it"
    );
}
