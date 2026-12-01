//! What:
//!  The controls of the one file the word-level pass reads that it did not write:
//!  whether the index `GIT_INDEX_FILE` names holds a path with conflict stages,
//!  which is what decides whether a person is told the pass did not run.
//! Why:
//!   The call is made after a command that failed,
//!  and the file it reads may be as large as the bound the read takes,
//!  so a control owes two things:
//!  the answer,
//!  and the peak the call holds to reach it.
//!  A peak belongs to one process,
//!  and a threaded run shares one process between its controls
//!  (`doc/how-to-write-this-packages-code-and-tests.md`,
//!  "Tests hold as threads of one process"),
//!  so the measured body runs in a helper of its own
//!  (`testing/helper_process_test_support.rs`),
//!  which writes the figures it measured beside its verdict,
//!  and the control that started it prints them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const helper = startHelper(HELPER, 'named-index-peak', 'merge::merge_second_pass_worktree_watch::tests::the_index_the_pass_reads_is_answered_without_holding_it');
//! const figures = readFileSync(join(helper.root, FIGURES), 'utf8'); expect(figures).toContain('answered false');
//! expect(helper.failures).toEqual([]);
//! ```
//!
//! Gotcha:
//!  The fixture index is written the way Git writes one,
//!  and it ends at its own hash with no extension,
//!  so the whole-file parser this window replaces takes it and answers "no conflict stage";
//!  both readers answer the same and the only difference the control measures is what the read holds.

use super::the_named_index_holds_conflicts;
use crate::forwarded_command::{
    ResolvedCommand,
    Route,
};
use crate::helper_process_test_support::{
    helper_directory,
    in_a_helper_then,
    verdict_in_a_helper,
    wait_for_file_while_a_helper_runs,
};
use crate::index_writer_forward::CoordinatedForward;
use crate::test_support::{
    REAL_GIT,
    isolated_overlay,
    repository,
};
use crate::worktree_identity::{
    WorktreeIdentity,
    resolve_worktree_identity,
};
use std::ffi::OsString;
use std::io::{
    BufWriter,
    Write,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  The variable that tells the helper body apart from the control that starts it,
///  holding the fixture directory of this one run of the body.
///  Its siblings are the variables the other controls of this crate start their helpers with,
///  each one naming a fixture and nothing else.
/// Why:
///  The body is the same test function as the parent's,
///  and the peak it measures is only the helper process's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER = 'CLI_GIT_TEST_ONLY_NAMED_INDEX_HELPER';
/// ```
const HELPER: &str = "CLI_GIT_TEST_ONLY_NAMED_INDEX_HELPER";

/// What:
///  The name of the file the helper writes the figures it measured into,
///  inside the fixture directory its parent handed it.
/// Why:
///  The helper's streams are the null device,
///  so a figure reaches the run through a file the parent reads while the helper still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIGURES = 'figures';
/// ```
const FIGURES: &str = "figures";

/// What:
///  The size of the index file the control hands the call,
///  one sixteenth of a gibibyte.
/// Why:
///  The read's own bound is a gibibyte,
///  so the file stands well inside it and the call must take it,
///  and the size is a fraction of that bound so the fixture costs a fraction of a gibibyte of this machine's disk
///  while still standing far above any window a streamed read holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FILES_BYTES = 1 << 26;
/// ```
const THE_FILES_BYTES: u64 = 1 << 26;

/// What:
///  The most bytes the call may hold to answer,
///  one sixteenth of the file it reads.
/// Why:
///  A reading that holds the whole file lands many times above it,
///  and one that holds a window stays far below it,
///  so the bound separates the two shapes without measuring how much a host adds to a process's own baseline;
///  the fraction is the relation under test and not a measurement of this host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MOST_THE_CALL_MAY_HOLD = THE_FILES_BYTES / 16;
/// ```
const THE_MOST_THE_CALL_MAY_HOLD: u64 = THE_FILES_BYTES / 16;

/// What:
///  Where the kernel lists this process's peak resident size.
///  Its siblings are `/proc/self/stat` (the scheduler's own record of the process)
///  and `/proc/self/status`'s `VmSize`, which `foundation/runtime_limits.rs` reads for the mappings' size.
/// Why:
///  The peak is the figure a read of a large file moves,
///  and the kernel keeps it for the process that read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SELF_STATUS = '/proc/self/status';
/// ```
const SELF_STATUS: &str = "/proc/self/status";

/// What:
///  The line of `/proc/self/status` that holds the peak resident size.
/// Why:
///  `VmRSS` is the size now,
///  which a freed buffer lowers again,
/// so only the peak answers what one call held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PEAK_RESIDENT_FIELD = 'VmHWM:';
/// ```
const PEAK_RESIDENT_FIELD: &str = "VmHWM:";

/// What:
///  The bytes of an index file's header:
///  the signature,
///  the version and the entry count.
///  Its siblings are the fields of one entry, which the writer below writes one at a time.
/// Why:
///  The signature says the file is an index at all,
///  and the count says how many entries follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER_BYTES: usize = 12;
/// ```
const HEADER_BYTES: usize = 12;

/// What:
///  The four bytes every index file opens with.
/// Why:
///  A file that does not open with them is not an index,
///  and the whole-file parser this control compares against refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNATURE = 'DIRC';
/// ```
const SIGNATURE: &[u8; 4] = b"DIRC";

/// What:
///  The bytes of one entry's stat fields,
///  the mode standing at byte 24 of them.
///  Its sibling is the flags word, which follows the object name.
/// Why:
///  Git writes the ten stat fields before every entry's object name,
///  and `parse_index` refuses a mode that is not one of the four it canonicalizes to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAT_BYTES: usize = 40;
/// ```
const STAT_BYTES: usize = 40;

/// What:
///  The bytes of one object name in the fixture's SHA-1 repository.
///  Its siblings are 32 bytes, for a SHA-256 repository, which this fixture is not.
/// Why:
///  The name stands between the stat fields and the flags word,
///  so the entry's length is its stat fields, its name, its flags and its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_BYTES: usize = 20;
/// ```
const NAME_BYTES: usize = 20;

/// What:
///  The mode Git stores for a file a person may write.
///  Its siblings are 0o100_755 for an executable file, 0o120_000 for a symbolic link and 0o160_000 for a gitlink.
/// Why:
///  It is one of the four modes `parse_index` takes,
///  and a directory cannot stand in an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_MODE: number = 0o100644;
/// ```
const FILE_MODE: u32 = 0o100_644;

/// What:
///  The length of the hash that ends an index file,
///  in bytes.
/// Why:
///  The fixture writes one, and the two readers take the file's end to be its length less these bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HASH_BYTES: usize = 20;
/// ```
const HASH_BYTES: usize = 20;

/// What:
///  The peak resident size this process has reached,
///  in bytes,
///  or nothing when the kernel's own record cannot be read.
///  The siblings a reader might expect are the size now (`VmRSS`) and the size of the mappings (`VmSize`).
/// Why:
///  A figure taken before a call and one taken after it tell what that call added to the peak,
///  and only a peak keeps the bytes a call freed again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peakResidentBytes(): number | undefined
/// ```
fn peak_resident_bytes() -> Option<u64> {
    // The whole of the kernel's own record of this process, read once.
    let status: String = std::fs::read_to_string(SELF_STATUS).ok()?;
    // Each line is a field and its value; the peak is the one this control reads.
    for line in status.lines() {
        // The value follows the field's name, in kilobytes and a unit letter.
        let Some(rest) = line.strip_prefix(PEAK_RESIDENT_FIELD) else {
            continue;
        };
        // The number is the first word after the field's name.
        let number: &str = rest.split_whitespace().next()?;
        // The kernel prints kilobytes, so bytes are what a comparison with a file's size takes.
        let kilobytes: u64 = number.parse().ok()?;
        return kilobytes.checked_mul(1024);
    }
    // A record without the field names no peak, which the caller reports as unreadable.
    return None;
}

/// What:
///  The path one entry of the fixture states,
///  `f/<six digits>`,
///  so the entries stand in the order Git writes them.
///  Its sibling is a path of the same length in another folder, which would order differently.
/// Why:
///  An index's entries are sorted by path,
///  and both readers refuse a file whose entries are not,
///  so the fixture's numbering has to be the one that sorts as it counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aPathOf = (entry: number) => `f/${String(entry).padStart(6, '0')}`;
/// ```
fn a_path_of(entry: u64) -> String {
    return format!("f/{entry:06}");
}

/// What:
///  The bytes one entry of the fixture takes:
///  the stat fields,
///  the object name,
///  the flags word and the path with its null, padded to eight bytes.
/// Why:
///  The fixture's size is fixed by how many of these the file holds,
///  so the control asks for the file's size and gets the entry count from this one sum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEntryOf = (entry: number) => 40 + 20 + 2 + aPathOf(entry).length + 1; // rounded to 8
/// ```
fn an_entry_bytes(entry: u64) -> u64 {
    let used: u64 = u64::try_from(STAT_BYTES + NAME_BYTES + 2).expect("a fixed length")
        + u64::try_from(a_path_of(entry).len()).expect("a short path")
        + 1;
    return used.div_ceil(8) * 8;
}

/// What:
///  Write an index file of about `bytes` bytes,
///  in the form Git writes one:
///  a header,
///  its entries in path order with no conflict stage,
///  and the file's own hash,
///  which neither reader checks and Git writes all the same.
///  Its siblings are `git update-index --index-info`, which writes the same file by another route,
///  and the whole-file reader, which is what this control measures against.
/// Why:
///  The call must be handed a file both readers take,
///  so the only thing this control measures is what the read holds,
///  and the file must be the size the memory bound is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anIndexOfAbout(path: string, bytes: number): number   // the entries it wrote
/// ```
fn an_index_of_about(
    path: &Path,
    bytes: u64,
) -> u64 {
    // What: one scratch entry, written again and again with its own path and offsets.
    // Why:  the entry's fixed part is the same for every entry, and only its path changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = Buffer.alloc(anEntryOf(0));
    // ```
    let mut entry: Vec<u8> = vec![0; usize::try_from(an_entry_bytes(0)).expect("a short entry")];
    // What: the mode, at byte 24 of the stat fields, which both readers judge and Git canonicalizes.
    // Why:  an entry with any other mode is one the whole-file parser refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entry.writeUInt32BE(FILE_MODE, 24);
    // ```
    entry[24..28].copy_from_slice(&FILE_MODE.to_be_bytes());
    // What: how many entries the file holds, which is the size asked for divided by one entry's bytes.
    // Why:  the fixture's size is what the memory bound is about, and an entry's bytes are the unit it grows in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = Math.floor(bytes / anEntryOf(0));
    // ```
    let count: u64 = bytes / an_entry_bytes(0);
    // The file, written through one buffer of a page or so.
    let file: std::fs::File = std::fs::File::create(path).expect("the index file");
    // What: the writer, with the page between it and the file.
    // Why:  a write per entry would cost a system call per entry, and this fixture holds tens of thousands of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = createWriteStream(path, { highWaterMark: 1 << 16 });
    // ```
    let mut writer: BufWriter<std::fs::File> = BufWriter::new(file);
    // What: the header, as Git writes it: the signature, version 2 and the entry count.
    // Why:  both readers take the count from it and refuse the file past its bound without it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = Buffer.alloc(HEADER_BYTES); header.write('DIRC', 0, 'latin1'); header.writeUInt32BE(2, 4); header.writeUInt32BE(count, 8);
    // ```
    let mut header: [u8; HEADER_BYTES] = [0; HEADER_BYTES];
    header[..4].copy_from_slice(SIGNATURE);
    header[4..8].copy_from_slice(&2_u32.to_be_bytes());
    header[8..12].copy_from_slice(
        &u32::try_from(count)
            .expect("an entry count the header can hold")
            .to_be_bytes(),
    );
    writer.write_all(&header).expect("the header of the index file");
    for number in 0..count {
        // What: the words this entry states, written after its stat fields.
        // Why:  only the mode and the path are judged, and every other field of the stat is one Git fills and both readers ignore.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = aPathOf(number); entry[24..28] = u32be(FILE_MODE); entry[60] = 0; entry[61] = 0;
        // ```
        let stated: String = a_path_of(number);
        let name_at: usize = STAT_BYTES + NAME_BYTES;
        entry[name_at..name_at + 2].copy_from_slice(&0_u16.to_be_bytes());
        // What: where the path and its null end, and where the padding after them begins.
        // Why:  the entry's length is a multiple of eight counted from its own start,
        //       and the buffer carries exactly one entry's worth of that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathAt = name_at + 2; entry.fill(0, pathAt); entry.write(path, pathAt, 'latin1');
        // ```
        let path_at: usize = name_at + 2;
        entry[path_at..].fill(0);
        entry[path_at..path_at + stated.len()].copy_from_slice(stated.as_bytes());
        writer.write_all(&entry).expect("an entry of the index file");
    }
    // What: the hash that ends the file, which neither reader checks and Git writes.
    // Why:  the file's end is its length less this hash, and a file without one is not an index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.write(Buffer.alloc(HASH_BYTES));
    // ```
    writer.write_all(&[0; HASH_BYTES]).expect("the hash of the index file");
    // What: the page and the file, closed before anything reads them.
    // Why:  a buffered entry not yet written would make the file shorter than the count its header names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.close();
    // ```
    writer.flush().expect("the index file's last page");
    drop(writer);
    return count;
}

/// What:
///  The forward the wrapper makes for the merge `merge` behind `-C <repository>`,
///  whose invocation environment names `index` as `GIT_INDEX_FILE`.
///  Its sibling is the forward a person's own command line makes, in
///  `merge_second_pass_worktree_a_named_repository_tests.rs`, whose prefix also names the repository.
/// Why:
///  `the_named_index_holds_conflicts` reads the variable from the invocation's environment
///  and the repository from the identity the invocation located,
/// so the control hands it exactly those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forwardNamingTheIndex(repository: string, index: string): CoordinatedForward
/// ```
fn forward_naming_the_index(
    repo: &Path,
    index: &Path,
) -> CoordinatedForward {
    // The global options: the directory the command starts in.
    let prefix: Vec<OsString> = vec![
        OsString::from("-C"),
        repo.as_os_str().to_os_string(),
    ];
    // What: the variable the read takes the file's name from, as the invocation inherited it.
    // Why:  the call asks the invocation's environment and not this process's, which a threaded run shares.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = [['GIT_INDEX_FILE', index]];
    // ```
    let environment: Vec<(OsString, OsString)> = vec![(
        OsString::from("GIT_INDEX_FILE"),
        index.as_os_str().to_os_string(),
    )];
    // The isolating overlay every fixture's Git children start with, plus the variable above.
    let mut overlay: Vec<(OsString, OsString)> = isolated_overlay();
    overlay.extend(environment.iter().cloned());
    // What: the repository the invocation names, located by real Git from the command line.
    // Why:  the read takes the repository's object format from this answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = resolveWorktreeIdentity('/usr/bin/git', prefix, overlay);
    // ```
    let identity: WorktreeIdentity =
        resolve_worktree_identity(Path::new(REAL_GIT), prefix.as_slice(), overlay.as_slice())
            .expect("the identity of the fixture's repository");
    // The subcommand starts where the global options end.
    let subcommand_index: usize = prefix.len();
    // The words the wrapper forwards to Git: the merge the person typed.
    let mut arguments: Vec<OsString> = prefix;
    arguments.push(OsString::from("merge"));
    // The command the invocation resolved to, from its arguments.
    let command: ResolvedCommand = ResolvedCommand {
        arguments: arguments.clone(),
        subcommand_index,
        subcommand: Some(OsString::from("merge")),
        route: Route::Direct,
        shell_command: None,
    };
    // What: the whole of what the read takes: the program, its arguments, the environment and the identity.
    // Why:  a field left out would make the call answer about another invocation than the one this control means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { realGit: '/usr/bin/git', arguments, overlay, identity, command, environment, copy: undefined };
    // ```
    return CoordinatedForward {
        real_git: PathBuf::from(REAL_GIT),
        arguments,
        overlay,
        identity,
        command,
        environment,
        copy: None,
    };
}

/// What:
///  One call of `the_named_index_holds_conflicts` on the file the helper wrote,
///  with the peak it moved,
///  written down as the figures file and answered as the sentences this helper failed with.
/// Why:
///  The control's claim is about what one call holds and what it says,
///  and both are facts of the process the call ran in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFiguresOfOneCall(directory: string): string[]
/// ```
fn the_figures_of_one_call(directory: &Path) -> Vec<String> {
    // The sentences this helper failed with.
    let mut failures: Vec<String> = Vec::new();
    // The repository whose identity the call reads.
    let repo: PathBuf = repository(directory, "repo");
    // The index file the invocation names.
    let index: PathBuf = directory.join("named.index");
    // How many entries the file holds, which the figures name.
    let entries: u64 = an_index_of_about(index.as_path(), THE_FILES_BYTES);
    // What: how long the file is, which is what the call's own bound is about.
    // Why:  the entries' count and their bytes are what the figures compare against the peak.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileBytes = statSync(index).size;
    // ```
    let file_bytes: u64 = std::fs::metadata(index.as_path())
        .expect("the index file's length")
        .len();
    // The forward the call reads.
    let forward: CoordinatedForward = forward_naming_the_index(repo.as_path(), index.as_path());
    // What: the peak before the call, or the sentence that says the kernel's record could not be read.
    // Why:  a figure this helper cannot read is a fact about the host, and the helper says so instead of guessing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const heldBefore = peakResidentBytes() ?? fail('the kernel keeps no peak for this process');
    // ```
    let held_before: u64 = match peak_resident_bytes() {
        Some(bytes) => bytes,
        None => {
            failures.push(format!(
                "the peak resident size could not be read from {SELF_STATUS}"
            ));
            return failures;
        }
    };
    // The moment the call starts, so the time below is this call's and not the fixture's.
    let began: Instant = Instant::now();
    // The answer under test.
    let answer: bool = the_named_index_holds_conflicts(&forward);
    // The time the call took, printed for a reader and deciding nothing.
    let took: Duration = began.elapsed();
    // The peak after the call, which the kernel never lowers again.
    let held_after: u64 = match peak_resident_bytes() {
        Some(bytes) => bytes,
        None => {
            failures.push(format!(
                "the peak resident size could not be read from {SELF_STATUS} after the call"
            ));
            return failures;
        }
    };
    // The bytes the call added to the peak of this process.
    let held: u64 = held_after.saturating_sub(held_before);
    // What: the figures, in the words the parent prints.
    // Why:  the record of this measurement is what a reader of the branch reads, and the helper's streams are the null device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(directory, FIGURES), `file ${fileBytes} bytes; entries ${entries}; held ${held}; took ${ms} ms; answered ${answer}\n`);
    // ```
    let figures: String = format!(
        "index file {file_bytes} bytes, {entries} entries; held {held} bytes at the peak; took {} ms; the call answered {answer}\n",
        took.as_millis()
    );
    std::fs::write(directory.join(FIGURES), figures.as_bytes()).expect("the figures file");
    // What: an index whose every entry has stage zero holds no path with a conflict stage.
    // Why:  the sentence the pass is owed is said only for an index that holds one, and this fixture holds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer) failures.push('an index with no conflict stage answered that it holds one');
    // ```
    if answer {
        failures.push(format!(
            "an index with no conflict stage answered that it holds one: {figures}"
        ));
    }
    // What: the claim itself, in the bytes the read added to the peak of this process.
    // Why:  a reading that holds the file lands over this bound and one that reads a window stays under it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held > THE_MOST_THE_CALL_MAY_HOLD) failures.push(`the call held ${held} bytes of a ${fileBytes}-byte file`);
    // ```
    if held > THE_MOST_THE_CALL_MAY_HOLD {
        failures.push(format!(
            "the call held {held} bytes of the peak for a file of {file_bytes} bytes, and the bound is {THE_MOST_THE_CALL_MAY_HOLD}: {figures}"
        ));
    }
    return failures;
}

/// What:
///  The index file the pass reads after a failed command is answered without holding the file.
/// Why:
///   The read exists to answer one yes or no,
///  and a file's whole content is not that answer:
///  a call that holds tens of megabytes of a person's index to say "no conflict stage" is memory no command asked for,
///  and the pass runs inside a command a person is waiting for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = helperDirectory(HELPER);
/// if (directory) process.exit(verdictInAHelper(directory, theFiguresOfOneCall(directory)));
/// const failures = inAHelperThen(HELPER, 'a-named-indexes-peak', 'merge::merge_second_pass_worktree_watch::tests::the_index_the_pass_reads_is_answered_without_holding_it', (root, helper) => { waitForFileWhileAHelperRuns(join(root, FIGURES), helper); print(readFileSync(join(root, FIGURES))); });
/// expect(failures).toEqual([]);
/// ```
#[test]
fn the_index_the_pass_reads_is_answered_without_holding_it() {
    // What: the fixture directory, when this process is the helper the control below started.
    // Why:  the body is the same test function as the parent's, and only the helper holds this variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (directory) { process.exit(verdictInAHelper(directory, theFiguresOfOneCall(directory))); }
    // ```
    if let Some(directory) = helper_directory(HELPER) {
        std::process::exit(verdict_in_a_helper(
            directory.as_path(),
            the_figures_of_one_call(directory.as_path()),
        ));
    }
    // What: the sentences the helper failed with, after printing the figures it measured.
    // Why:  the peak is the helper process's own, and its figures are the measurement this control exists to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures = inAHelperThen(HELPER, 'a-named-indexes-peak', 'merge::merge_second_pass_worktree_watch::tests::the_index_the_pass_reads_is_answered_without_holding_it', printTheFigures);
    // ```
    let failures: Vec<String> = in_a_helper_then(
        HELPER,
        "a-named-indexes-peak",
        "merge::merge_second_pass_worktree_watch::tests::the_index_the_pass_reads_is_answered_without_holding_it",
        |root: &Path, helper: &mut std::process::Child| {
            // The figures the helper writes beside its verdict.
            let figures: PathBuf = root.join(FIGURES);
            // A helper that ended before writing them fails the wait below with its own ending.
            wait_for_file_while_a_helper_runs(figures.as_path(), helper);
            // What: the figures, said where a run's output keeps them.
            // Why:  a measurement a reader of this branch reads is printed by the control, and the helper's own streams are the null device.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write(readFileSync(figures));
            // ```
            let measured: String = std::fs::read_to_string(figures.as_path()).expect("the figures");
            print!("{measured}");
            // What: the run's own output takes the figures before the control ends.
            // Why:  an unflushed buffer would lose the measurement of a passing control.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('');
            // ```
            std::io::stdout().flush().expect("the figures reach the run's output");
        },
    );
    assert!(failures.is_empty(), "{failures:?}");
}
