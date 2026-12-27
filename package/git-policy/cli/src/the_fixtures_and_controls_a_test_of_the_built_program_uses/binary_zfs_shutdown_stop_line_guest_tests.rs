//! What:
//!  Plan step 19's stop line,
//!  read in a real shutdown of the round's own rented machine.
//!  This boot's readiness is published,
//!  one idle clone stands mounted at a slot,
//!  and one clone is held by a process this arm starts.
//!  The machine's own reboot is asked for.
//!  The previous boot's journal then holds what the gate's stop line answered.
//! Why:
//!  The pass's own arm calls `run_the_pass` itself,
//!  so it proves what the pass does with a mount,
//!  and not that a shutdown reaches it.
//!  A shutdown adds two facts no control can make:
//!  the unit's own `TimeoutStopSec`.
//!  The other is a holder alive at the moment the stop line runs.
//!  The document is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 19.
//!  Its acceptance line asks for an actual reboot and shutdown,
//!  with idle and busy legacy clones.
//!  A stop line that ran nothing would leave every clone's mount to the kernel.
//!  That unmount happens at power off.
//!  No line would name a holder,
//!  and no record would say what stood.
//!  Nothing of this runs on a person's machine.
//!  The arm mounts,
//!  publishes readiness,
//!  writes a unit and reboots its machine.
//!  So it prints one `SKIPPED` line where `CLI_GIT_ZFS_STEP19_GUEST` is unset.
//!  The driver splits the arm across one reboot.
//!  No test of this crate reboots the machine under itself.
//!  `e2e/step-19-guest-arms/shutdown.ts` runs the `scene` phase,
//!  asks the guest through the backend's own root words for a reboot,
//!  and runs the `reading` phase once the machine answers from a new boot.
//!  The phase is `CLI_GIT_ZFS_STOP_PHASE`.
//!  The pool,
//!  its userspace and the checkout are the variables below.
//! In TS you'd write (pseudocode):
//! ```ts
//!  if (!process.env.CLI_GIT_ZFS_STEP19_GUEST) return print('SKIPPED');
//!  if (phase === 'scene') scene();      // clones, mounts, holder, readiness
//!  if (phase === 'reading') reading();  // the previous boot's stop line
//! ```

//region Imports

/// What:
///  `now_iso` is the release's own clock,
///  as ISO 8601 with an offset.
/// Why:
///  the readiness record this arm publishes is read by the release's reader,
///  so its time carries the release's own shape.
/// In TS you'd write (pseudocode):
/// ```ts
///  const time = nowIso(); // '2026-12-05T04:11:07-05:00'
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// What:
///  `output_of_within_bound` runs one command under a ceiling of this arm's own,
///  and answers its status and both streams.
/// Why:
///  every wait of this arm has a bound,
///  which is what the crate's own guard asks of a control.
/// In TS you'd write (pseudocode):
/// ```ts
///  const answer = await execWithin(command, 120_000); // { status, stdout, stderr }
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// What:
///  `hold_the_worktrees_parent` opens the folder the slots hang in and reads its identity:
///  its device,
///  inode,
///  owner,
///  mode and the checkout's dataset ID.
///  The call beside it writes that record into the store.
/// Why:
///  the pass compares the folder each slot hangs in with that record,
///  and refuses a mount whose folder is another one.
/// In TS you'd write (pseudocode):
/// ```ts
///  publishParentIdentity(STORE, holdTheWorktreesParent(checkout).identity);
/// ```
use git_policy_cli::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    hold_the_worktrees_parent,
    publish_parent_identity_under_root_control,
};
/// What:
///  `DESIRED_STATE_PROPERTY` is the release's own name for a durable intent.
/// Why:
///  the arm writes the intent in the release's spelling,
///  and reads it back in the same one,
///  so a rename there is one compile error here.
/// In TS you'd write (pseudocode):
/// ```ts
///  const DESIRED_STATE = 'org.monochromatic:git-worktree-clone-mount-desired-state';
/// ```
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::DESIRED_STATE_PROPERTY;
/// What:
///  `ReadinessRecord`,
///  `ReadyState` and `SweepState` are one record of a boot.
/// Why:
///  the pass unmounts only what a record naming this boot proved,
///  so the scene publishes that record through the release's own value.
/// In TS you'd write (pseudocode):
/// ```ts
///  const record: ReadinessRecord = { boot, poolName, poolState: 'ready', ... };
/// ```
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness::{
    ReadinessRecord,
    ReadyState,
    SweepState,
};
/// What:
///  `ReadinessFile::live()` reads and writes the record's installed place.
/// Why:
///  the record lives under `/run`,
///  which the pass's own withdrawal removes,
///  so a file written elsewhere would publish nothing it reads.
/// In TS you'd write (pseudocode):
/// ```ts
///  ReadinessFile.live().publish(record);
/// ```
use git_policy_cli::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_readiness_file::ReadinessFile;
/// What:
///  `Path` is a borrowed filesystem path,
///  and `PathBuf` is an owned one.
///  Their siblings are `&str` and `String`.
/// Why:
///  the scene builds the slot paths it mounts on,
///  and `Path` states that a callee only lends one.
/// In TS you'd write (pseudocode):
/// ```ts
///  function slotPath(checkout: string): string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Command` is one program's invocation,
///  `Stdio` is where its three streams go,
///  and `Output` is what a finished command answered.
/// Why:
///  every program this arm runs is built here and handed to the bounded runner.
/// In TS you'd write (pseudocode):
/// ```ts
///  const command = new Command('zfs'); command.stdin = 'ignore';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};
/// What:
///  `Duration` is a length of time.
/// Why:
///  each command of this arm is given a ceiling,
///  and a `Duration` is what the bounded runner takes.
/// In TS you'd write (pseudocode):
/// ```ts
///  const ceiling = 120_000; // milliseconds
/// ```
use std::time::Duration;

//endregion Imports

//region Constants

///  The variable the driver sets to the guest's own host name.
const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_STEP19_GUEST";

///  The variable that names this run's phase,
///  which is `scene` before the reboot and `reading` after it.
const PHASE_VARIABLE: &str = "CLI_GIT_ZFS_STOP_PHASE";

///  The variable that names the pool the step 19 layout imported.
const POOL_VARIABLE: &str = "CLI_GIT_ZFS_STOP_POOL";

///  The variable that names the OpenZFS userspace the recipe installed.
const SBIN_VARIABLE: &str = "CLI_GIT_ZFS_STOP_SBIN";

///  The variable that names the checkout path the pool serves.
const CHECKOUT_VARIABLE: &str = "CLI_GIT_ZFS_STOP_CHECKOUT";

///  The variable that names the checkout's dataset.
const CHECKOUT_DATASET_VARIABLE: &str = "CLI_GIT_ZFS_STOP_CHECKOUT_DATASET";

///  The variable that names the clone container beside the checkout's dataset.
const CONTAINER_VARIABLE: &str = "CLI_GIT_ZFS_STOP_CONTAINER";

///  The idle clone's slot,
///  which nothing holds.
const IDLE_SLOT: &str = "one";

///  The busy clone's slot,
///  which the holder holds one file inside.
const BUSY_SLOT: &str = "two";

///  The prefix the add route gives its origin snapshots.
const ORIGIN_PREFIX: &str = "git-worktree-clone-origin-";

///  The suffix the idle clone's snapshot carries,
///  which is no slot's name because the boot arm already took that name.
const IDLE_ORIGIN: &str = "shutdown-idle";

///  The suffix the busy clone's snapshot carries.
const BUSY_ORIGIN: &str = "shutdown-busy";

///  The nonce both clones' intent carries.
/// Value:
///  the sixteen bytes the sweep arms' own request uses,
///  so the intent this arm writes is the shape a person reads in a receipt.
const NONCE: &str = "00112233445566778899aabbccddeeff";

///  The store the route records its slots in,
///  which the step 19 layout made.
const STORE: &str = "/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities";

///  The configuration the boot unit's own `ExecStart` reads.
const CONFIGURATION: &str = "/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc";

///  The unit the arm starts to hold one file inside the busy clone's mount.
const HOLDER_UNIT: &str = "step19-stop-holder.service";

///  The path of that unit's file,
///  where the guest's own manager reads it.
const HOLDER_UNIT_PATH: &str = "/etc/systemd/system/step19-stop-holder.service";

///  The gate unit whose `ExecStopPost` runs the pass.
const GATE_UNIT: &str = "reconcile-git-worktree-clone-mounts.service";

///  The file the scene leaves the reading,
///  in the guest's own root folder.
///  That folder survives the reboot,
///  where `/run` does not.
const SCENE_FILE: &str = "/root/step19-stop-scene.txt";

///  The file inside the busy clone's mount that the holder holds open.
const HELD_FILE_NAME: &str = "held-by-the-stop-arm";

///  The folder the journal keeps a boot's entries in when it is persistent,
///  whose presence is what makes `Storage=auto` write to the guest's own disk.
const PERSISTENT_JOURNAL_FOLDER: &str = "/var/log/journal";

///  Milliseconds one `zfs`,
///  `mount`,
///  `install` or `systemctl` call may take.
const COMMAND_CEILING: Duration = Duration::from_secs(120);

///  Milliseconds one `journalctl` read may take,
///  which reads one unit of one boot.
const JOURNAL_CEILING: Duration = Duration::from_secs(120);

///  The characters of a boot id that a line of this arm prints,
///  which tell two boots apart without writing a value that names the machine.
const SHOWN_BOOT_ID_CHARACTERS: usize = 8;

///  The characters one group of the machine-identifying shape holds,
///  in the order the groups stand in it.
const IDENTIFIER_GROUP_LENGTHS: [usize; 5] = [8, 4, 4, 4, 12];

///  The character between two groups of that shape.
const IDENTIFIER_SEPARATOR: char = '-';

///  The digits that shape is written with,
///  which is the lowercase half of hexadecimal and nothing else.
const IDENTIFIER_DIGITS: &str = "0123456789abcdef";

///  The characters one identifier's whole shape holds:
///  its groups and the separators between them.
const IDENTIFIER_SHAPE_LENGTH: usize = IDENTIFIER_GROUP_LENGTHS[0]
    + 1
    + IDENTIFIER_GROUP_LENGTHS[1]
    + 1
    + IDENTIFIER_GROUP_LENGTHS[2]
    + 1
    + IDENTIFIER_GROUP_LENGTHS[3]
    + 1
    + IDENTIFIER_GROUP_LENGTHS[4];

///  The mark a shortened identifier carries,
///  which is no digit and no separator of the shape,
///  so shortening a line twice leaves it as it stands.
const SHORTENED_MARK: &str = "…";

///  The word a line starts with when the arm ran nowhere,
///  which the driver reads as a failed run.
const SKIP_WORD: &str = "SKIPPED";

//endregion Constants

//region The guest and the fixture's variables

/// What:
///  `fn guest()` answers whether this run is inside the guest the driver named.
/// Why:
///  the arm mounts and reboots the machine it runs in.
///  So a run that reached a person's machine must stop at the first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guest(): boolean
/// ```
fn guest() -> bool {
    // What: the guest's name the driver set and the early return when it is absent.
    // Why: a run anywhere but the guest has nothing this arm may act on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = process.env.CLI_GIT_ZFS_STEP19_GUEST;
    // if (name === undefined) { print('SKIPPED …'); return false; }
    // ```
    let Ok(name) = std::env::var(GUEST_VARIABLE) else {
        println!(
            "{SKIP_WORD} the_fixtures_and_controls_a_test_of_the_built_program_uses::zfs_shutdown_stop_line_guest: {GUEST_VARIABLE} is unset, so this arm runs only in the throwaway guest"
        );
        return false;
    };
    // What: the machine's own host name with its newline taken off.
    // Why: the machine's own name is the fact that says whether it is the guest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = readFileOrEmpty('/proc/sys/kernel/hostname').trim();
    // ```
    let running: String = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|text| return text.trim().to_string())
        .unwrap_or_default();
    assert_eq!(running, name, "this arm runs only in the guest {name}");
    return true;
}

/// What:
///  `fn required(variable)` reads one variable the driver sets.
///  It panics naming the variable when that variable is absent.
/// Why:
///  an absent fixture variable would become an empty path.
///  That path is then a mount at the root of the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function required(name: string): string  // throws when unset
/// ```
fn required(variable: &str) -> String {
    return std::env::var(variable).unwrap_or_else(|_error| {
        panic!("{variable} is unset inside the guest, so this arm has no fixture to run against")
    });
}

/// What:
///  `struct Answer` is one finished command's status and both of its streams joined.
/// Why:
///  every assertion reads one value here.
///  So the words and what the program said travel together into a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { succeeded: boolean; said: string };
/// ```
struct Answer {
    /// Whether the command exited with status zero.
    succeeded: bool,
    /// Its standard output followed by its standard error.
    said: String,
}

/// What:
///  `fn output_of(command, ceiling)` runs one built command under a ceiling.
///  That command's answer is one {@link Answer}.
/// Why:
///  every program this arm starts goes through one place.
///  So no wait of the arm is written without a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputOf(command: Command, ceiling: number): Answer
/// ```
fn output_of(
    command: &mut Command,
    ceiling: Duration,
) -> Answer {
    // What: the finished command's `Output` or the runner's own refusal.
    // Why: a program that cannot start is a named failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = await outputWithinBound(command, ceiling);
    // ```
    let output: Output = output_of_within_bound(command, ceiling)
        .unwrap_or_else(|error| panic!("{:?} could not be run: {error}", command.get_program()));
    // What: the two captured streams joined and their bytes read as text.
    // Why: an assertion reads one sentence whichever stream it was written on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = stdout.toString() + stderr.toString();
    // ```
    let mut said: String = String::from_utf8_lossy(output.stdout.as_slice()).to_string();
    said.push_str(String::from_utf8_lossy(output.stderr.as_slice()).as_ref());
    return Answer {
        succeeded: output.status.success(),
        said,
    };
}

/// What:
///  `fn run_within(program, arguments)` runs one program under a ceiling.
///  It answers what that program said.
/// Why:
///  every program this arm starts is one of four and each of them could hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithin(program: string, args: string[]): Answer
/// ```
fn run_within(
    program: &str,
    arguments: &[&str],
) -> Answer {
    // What: one invocation with its words and the null device as its input.
    // Why: a command that read the run's standard input would wait forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command(program, { args: arguments, stdin: 'ignore' });
    // ```
    let mut command: Command = Command::new(program);
    command.args(arguments).stdin(Stdio::null());
    return output_of(&mut command, COMMAND_CEILING);
}

/// What:
///  `fn zfs(sbin, arguments)` runs one `zfs` command.
///  The guest's own OpenZFS userspace stands first on the search path.
/// Why:
///  the datasets this arm reads and writes are the recipe's own build of OpenZFS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zfs(sbin: string, args: string[]): Answer
/// ```
fn zfs(
    sbin: &str,
    arguments: &[&str],
) -> Answer {
    // What: the search path and the two variables `zfs` finds its programs by.
    // Why: the built `zfs` links the built `libzfs` while the image has another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const PATH = `${sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
    // ```
    let path: String =
        format!("{sbin}:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin");
    let mut command: Command = Command::new("zfs");
    command
        .args(arguments)
        .env("PATH", path)
        .env(
            "LD_LIBRARY_PATH",
            format!("{}/lib", sbin.trim_end_matches("/sbin")),
        )
        .stdin(Stdio::null());
    return output_of(&mut command, COMMAND_CEILING);
}

/// What:
///  `fn zfs_ok(sbin, arguments)` runs one `zfs` command the arm requires to succeed.
/// Why:
///  a refused clone or intent write leaves a scene that proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zfsOk(sbin: string, args: string[]): void  // throws on refusal
/// ```
fn zfs_ok(
    sbin: &str,
    arguments: &[&str],
) {
    let answer: Answer = zfs(sbin, arguments);
    assert!(
        answer.succeeded,
        "`zfs {}` was refused: {}",
        arguments.join(" "),
        answer.said
    );
}

/// What:
///  `fn zfs_ignored(sbin, arguments)` runs one `zfs` command.
///  The refusal it answers is the scene's own expectation.
/// Why:
///  the run before this one leaves the names the scene removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zfsIgnored(sbin: string, args: string[]): void
/// ```
fn zfs_ignored(
    sbin: &str,
    arguments: &[&str],
) {
    let _answer: Answer = zfs(sbin, arguments);
}

/// What:
///  `fn mounted(dataset)` answers whether this process's mount table holds a row
///  whose source is that dataset.
/// Why:
///  the kernel's own listing is the only fact that says a clone stands mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mounted(dataset: string): boolean  // reads /proc/self/mountinfo
/// ```
fn mounted(dataset: &str) -> bool {
    // What: the whole mount table and the needle a row's source field writes.
    // Why: no `zfs` call then stands between the assertion and the kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = readFile('/proc/self/mountinfo');
    // const needle = ` - zfs ${dataset} `;
    // ```
    let table: String =
        std::fs::read_to_string("/proc/self/mountinfo").expect("the mount table is readable");
    let needle: String = format!(" - zfs {dataset} ");
    return table
        .lines()
        .any(|line| return line.contains(needle.as_str()));
}

/// What:
///  `fn intent_of(sbin, clone)` answers one clone's durable intent.
///  The answer is the pool's own reading of that property.
/// Why:
///  a `zfs get` before and after the shutdown is what proves the pass changed none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function intentOf(sbin: string, clone: string): string
/// ```
fn intent_of(
    sbin: &str,
    clone: &str,
) -> String {
    let answer: Answer = zfs(
        sbin,
        &["get", "-H", "-o", "value", DESIRED_STATE_PROPERTY, clone],
    );
    assert!(
        answer.succeeded,
        "the intent of {clone} is read: {}",
        answer.said
    );
    return answer.said.trim().to_string();
}

/// What:
///  `fn this_boot()` answers the kernel's own identifier of this boot.
/// Why:
///  the scene publishes a record naming it.
///  The reading then compares its own boot with that value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thisBoot(): string  // reads /proc/sys/kernel/random/boot_id
/// ```
fn this_boot() -> String {
    return std::fs::read_to_string("/proc/sys/kernel/random/boot_id")
        .expect("this boot's identifier is readable")
        .trim()
        .to_string();
}

//endregion The guest and the fixture's variables

//region Identifiers a line may carry

/// What:
///  `fn first_eight(text)` answers the first eight characters of one identifier.
/// Why:
///  a whole boot identifier names the machine it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstEight(text: string): string  // text.slice(0, 8)
/// ```
fn first_eight(text: &str) -> String {
    return text.chars().take(SHOWN_BOOT_ID_CHARACTERS).collect();
}

/// What:
///  `fn shaped_at(characters, place)` answers whether an identifier begins here.
///  `place` is one character position of a text.
///  That shape is five groups of hexadecimal digits between separators.
/// Why:
///  the pass's stop line names the boot it ran in.
///  That value may stand beside a colon or a backtick.
///  Reading the shape at a place rather than inside a whole token is what makes
///  the shortening independent of the punctuation around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapedAt(chars: string[], place: number): boolean
/// ```
fn shaped_at(
    characters: &[char],
    place: usize,
) -> bool {
    // What: the place the shape's last character stands at.
    // Why: a text that ended inside the shape holds no whole identifier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = place + IDENTIFIER_SHAPE_LENGTH;
    // ```
    let end: usize = place + IDENTIFIER_SHAPE_LENGTH;
    if characters.len() < end {
        return false;
    }
    // What: the place this scan stands at inside the shape.
    // Why: each group is read from where the one before it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = place;
    // ```
    let mut at: usize = place;
    for (index, length) in IDENTIFIER_GROUP_LENGTHS.iter().enumerate() {
        if index > 0 {
            if characters.get(at) != Some(&IDENTIFIER_SEPARATOR) {
                return false;
            }
            at += 1;
        }
        for _ in 0..*length {
            // What: the character at this place.
            // Why: a character that is no hexadecimal digit is no identifier.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const character = chars[at];
            // ```
            let character: Option<&char> = characters.get(at);
            let Some(value) = character else {
                return false;
            };
            if !IDENTIFIER_DIGITS.contains(*value) {
                return false;
            }
            at += 1;
        }
    }
    return true;
}

/// What:
///  `fn without_identifier_separators(text)` answers one identifier's digits only.
///  The separators between its groups are what it drops.
/// Why:
///  the kernel writes a boot identifier with its separators.
///  `journalctl --list-boots` writes the same value without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutIdentifierSeparators(text: string): string  // text.replaceAll('-', '')
/// ```
fn without_identifier_separators(text: &str) -> String {
    return text
        .chars()
        .filter(|character| return *character != IDENTIFIER_SEPARATOR)
        .collect();
}

/// What:
///  `fn with_identifiers_shortened(text)` answers a text with short identifiers.
///  A shortened identifier keeps its first eight characters.
/// Why:
///  the arm's log is kept as evidence.
///  So a line has to read as the journal wrote it except for that one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withIdentifiersShortened(text: string): string
/// ```
fn with_identifiers_shortened(text: &str) -> String {
    // What: the text as single characters, so a place is read without splitting a
    // multi-byte character.
    // Why: the scan asks whether a shape begins at one place and moves by one
    // character otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chars = [...text];
    // ```
    let characters: Vec<char> = text.chars().collect();
    // What: the answer being built and the place the scan stands at.
    // Why: one pass in and one pass out, with no second copy of the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answer = ''; let place = 0;
    // ```
    let mut answer: String = String::new();
    let mut place: usize = 0;
    while place < characters.len() {
        if shaped_at(characters.as_slice(), place) {
            // What: the identifier's first eight characters, the mark a shortened
            // value carries and a slash.
            // Why: the mark is no digit and no separator of the shape, so a line
            // shortened twice stands as it was.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answer += chars.slice(place, place + 8).join('') + '…/'; place += 32;
            // ```
            let first: String = characters[place..place + SHOWN_BOOT_ID_CHARACTERS]
                .iter()
                .collect();
            answer.push_str(first.as_str());
            answer.push_str(SHORTENED_MARK);
            answer.push('/');
            place += IDENTIFIER_SHAPE_LENGTH;
            continue;
        }
        // What: one character of the text, kept as it stands.
        // Why: everything that is not an identifier is the producer's sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // answer += chars[place]; place += 1;
        // ```
        answer.push(characters[place]);
        place += 1;
    }
    return answer;
}

//endregion Identifiers a line may carry

//region The scene the shutdown leaves

/// What:
///  `fn write_the_configuration(checkout, container, checkout_dataset)` writes the
///  file the gate's own start and its stop line both read.
/// Why:
///  the pass reads the container and the checkout from this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheConfiguration(checkout, container, dataset): void
/// ```
fn write_the_configuration(
    checkout: &Path,
    container: &str,
    checkout_dataset: &str,
) {
    // What: the file's whole text with the three names the route reads.
    // Why: the surface's own reader takes the same three members.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `{ "cloneMounts": { "checkout": "…", "checkoutDataset": "…", "parent": "…" } }`;
    // ```
    let text: String = format!(
        "{{\n  // written by plan step 19's stop-line arm\n  \"cloneMounts\": {{ \"checkout\": \"{}\", \"checkoutDataset\": \"{checkout_dataset}\", \"parent\": \"{container}\" }}\n}}\n",
        checkout.display()
    );
    // What: the folder the configuration lives in.
    // Why: a write into a missing folder is a refusal at the scene's third line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(CONFIGURATION), { recursive: true });
    // ```
    if let Some(folder) = Path::new(CONFIGURATION).parent() {
        std::fs::create_dir_all(folder).expect("the configuration's folder is made");
    }
    std::fs::write(CONFIGURATION, text.as_bytes()).expect("the configuration is written");
}

/// What:
///  `fn prepare_the_store(checkout)` clears the store.
///  It then publishes the record of the folder the slots hang in,
///  read the way the boot unit reads it.
/// Why:
///  the pass compares each slot's parent with that record,
///  and so does every later boot of this guest.
///  A record without the checkout's dataset ID stops the first boot that gives the checkout another device number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTheStore(checkout: string): void
/// ```
fn prepare_the_store(checkout: &Path) {
    // What: the store folder removed and made again with the release's own mode.
    // Why: a store holding another run's slot records is a store this scene did not
    // write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(STORE, { recursive: true, force: true }); mkdirSync(STORE, { mode: 0o755 });
    // ```
    let _cleared: std::io::Result<()> = std::fs::remove_dir_all(STORE);
    std::fs::create_dir_all(STORE).expect("the store's folder is made");
    // What: the folder the slots hang in, held open, with its identity and the checkout's dataset ID.
    // Why: this is the release's own reading, so the record is one the release would write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = holdTheWorktreesParent(checkout);
    // publishParentIdentity(STORE, held.identity, held.identity);
    // ```
    let held = hold_the_worktrees_parent(checkout).unwrap_or_else(|refusal| {
        panic!("the folder the slots hang in reads: {}", refusal.message())
    });
    publish_parent_identity_under_root_control(Path::new(STORE), &held.identity, &held.identity)
        .expect("the folder's record is published under root control");
}

/// What:
///  `fn make_the_slot(checkout, slot)` makes one slot folder with the Git pointer
///  this checkout's registration gives it.
/// Why:
///  an empty folder is not a fixture the pass may unmount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheSlot(checkout: string, slot: string): void
/// ```
fn make_the_slot(
    checkout: &Path,
    slot: &str,
) {
    let folder: PathBuf = checkout.join(".claude").join("worktrees").join(slot);
    // What: whatever a boot attached at this slot taken down first, its refusal
    // ignored.
    // Why: the gate attaches a clone with durable intent at its slot on every
    // boot, so a run after an earlier one finds this slot mounted and its
    // `.git` the clone's own directory rather than the pointer a slot holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { umount(folder) } catch {}
    // ```
    let _taken: Answer = run_within(
        "umount",
        &[folder.to_str().expect("the slot's path is text")],
    );
    std::fs::create_dir_all(folder.as_path()).expect("the slot's folder is made");
    // What: the pointer file's text.
    // Why: that read is what tells a slot from any folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(join(folder, '.git'), `gitdir: ${join(checkout, '.git/worktrees', slot)}\n`);
    // ```
    let pointer: String = format!(
        "gitdir: {}\n",
        checkout.join(".git").join("worktrees").join(slot).display()
    );
    std::fs::write(folder.join(".git"), pointer.as_bytes())
        .expect("the slot's Git pointer is written");
}

/// What:
///  `fn make_the_clone(...)` makes one clone of the checkout dataset's snapshot with
///  a durable intent and answers the clone's dataset name.
/// Why:
///  the pass unmounts a mount whose source is a dataset directly under the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheClone(sbin, dataset, container, slot, origin, intent): string
/// ```
fn make_the_clone(
    sbin: &str,
    checkout_dataset: &str,
    container: &str,
    slot: &str,
    origin: &str,
    intent: &str,
) -> String {
    // What: the snapshot's whole name and the clone's whole name.
    // Why: a name the run before this one left is a refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = `${dataset}@${ORIGIN_PREFIX}${origin}`;
    // const clone = `${container}/${slot}`;
    // ```
    let snapshot: String = format!("{checkout_dataset}@{ORIGIN_PREFIX}{origin}");
    let clone: String = format!("{container}/{slot}");
    zfs_ignored(sbin, &["unmount", clone.as_str()]);
    zfs_ignored(sbin, &["destroy", "-r", "-f", clone.as_str()]);
    zfs_ignored(sbin, &["destroy", snapshot.as_str()]);
    zfs_ok(sbin, &["snapshot", snapshot.as_str()]);
    zfs_ok(sbin, &["clone", snapshot.as_str(), clone.as_str()]);
    // What: the property write that gives the clone its durable intent.
    // Why: a clone with no intent is one the route was never asked to mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // zfsOk(sbin, ['set', `${DESIRED_STATE}=${intent}`, clone]);
    // ```
    zfs_ok(
        sbin,
        &[
            "set",
            format!("{DESIRED_STATE_PROPERTY}={intent}").as_str(),
            clone.as_str(),
        ],
    );
    return clone;
}

/// What:
///  `fn mount_the_clone(clone, slot_path)` mounts one clone at its slot.
///  It then asserts that the kernel lists it.
/// Why:
///  a clone that is not mounted stands nowhere for the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountTheClone(clone: string, slotPath: string): void
/// ```
fn mount_the_clone(
    clone: &str,
    slot_path: &Path,
) {
    std::fs::create_dir_all(slot_path).expect("the slot's folder is made");
    // What: the mount made with its type named.
    // Why: a mount that guessed the type would mount nothing here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // run('mount', ['--types', 'zfs', clone, slotPath]);
    // ```
    let answer: Answer = run_within(
        "mount",
        &[
            "--types",
            "zfs",
            clone,
            slot_path.to_str().expect("the slot's path is text"),
        ],
    );
    assert!(
        answer.succeeded,
        "the clone {clone} is mounted at {}: {}",
        slot_path.display(),
        answer.said
    );
    assert!(
        mounted(clone),
        "the kernel lists the mount of {clone} at its slot"
    );
}

/// What:
///  `fn write_the_holder_unit(held)` writes the unit that holds one file open.
///  That file stands inside the busy clone's mount.
/// Why:
///  a mount is busy while a task has a file on it open.
///  A shutdown may end a bare child of this process early.
///  A unit is what the manager keeps until its own stop.
///  `Before=` is what makes that stop come after the gate's.
///  `KillMode=none` is what keeps the holder alive even then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheHolderUnit(held: string): void
/// ```
fn write_the_holder_unit(held: &Path) {
    // What: the unit's whole text.
    // Why: `StandardInput=file:` gives `sleep` the held file as its own input.
    // So no shell and no second process stands between it and the kernel's `EBUSY`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `[Unit]\nBefore=${GATE_UNIT}\n[Service]\nStandardInput=file:${held}\nExecStart=/bin/sleep 21600\nKillMode=none\n`;
    // ```
    let text: String = format!(
        "[Unit]\nDescription=plan step 19's stop arm holds one file inside the busy clone\nBefore={GATE_UNIT}\n\n[Service]\nType=simple\nStandardInput=file:{}\nExecStart=/bin/sleep 21600\nKillMode=none\n",
        held.display()
    );
    std::fs::write(HOLDER_UNIT_PATH, text.as_bytes()).expect("the holder's unit file is written");
}

/// What:
///  `fn start_the_holder()` asks the guest's own manager to start the holder and
///  answers the process number the unit reports.
/// Why:
///  the arm ends the holder by that number on every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheHolder(): string  // systemctl start then show MainPID
/// ```
fn start_the_holder() -> String {
    // What: the manager told to read its files again and then the holder started.
    // Why: a manager that has not read the new unit file refuses the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // run('systemctl', ['daemon-reload']); run('systemctl', ['start', HOLDER_UNIT]);
    // ```
    let reloaded: Answer = run_within("systemctl", &["daemon-reload"]);
    assert!(
        reloaded.succeeded,
        "the manager reads its files again: {}",
        reloaded.said
    );
    let started: Answer = run_within("systemctl", &["start", HOLDER_UNIT]);
    assert!(
        started.succeeded,
        "the holder's unit is started: {}",
        started.said
    );
    // What: the number the manager reports for the unit's own main process.
    // Why: a unit whose number is zero started nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = run('systemctl', ['show', '--property=MainPID', '--value', HOLDER_UNIT]).trim();
    // ```
    let shown: Answer = run_within(
        "systemctl",
        &["show", "--property=MainPID", "--value", HOLDER_UNIT],
    );
    assert!(
        shown.succeeded,
        "the holder's process number is read: {}",
        shown.said
    );
    let pid: String = shown.said.trim().to_string();
    assert_ne!(
        pid, "0",
        "the holder's unit reports a process number: {}",
        shown.said
    );
    return pid;
}

/// What:
///  `fn make_the_journal_keep_a_boot()` makes the guest's journal persistent and
///  answers which of the two states it found.
/// Why:
///  a journal that keeps nothing across a boot has no previous boot to read.
///  The machine's own image decides that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheJournalKeepABoot(): string
/// ```
fn make_the_journal_keep_a_boot() -> String {
    // What: whether the persistent folder stood and its creation when it did not.
    // Why: `Storage=auto` writes into that folder from the moment it exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const made = !existsSync(PERSISTENT_JOURNAL_FOLDER); mkdirSync(PERSISTENT_JOURNAL_FOLDER, { recursive: true });
    // ```
    let made: bool = !Path::new(PERSISTENT_JOURNAL_FOLDER).is_dir();
    if made {
        let answer: Answer = run_within("install", &["--directory", PERSISTENT_JOURNAL_FOLDER]);
        assert!(
            answer.succeeded,
            "the journal's folder is made: {}",
            answer.said
        );
        let restarted: Answer = run_within("systemctl", &["restart", "systemd-journald.service"]);
        assert!(
            restarted.succeeded,
            "the journal is restarted: {}",
            restarted.said
        );
    }
    println!("STEP19-STOP journal-folder={PERSISTENT_JOURNAL_FOLDER} made={made}");
    return if made {
        String::from("made-persistent")
    } else {
        String::from("already-persistent")
    };
}

/// What:
///  `fn the_units_stop_bound()` answers the installed gate unit's stop bound.
///  That bound is the value of the unit's own `TimeoutStopSec=` line.
/// Why:
///  the arm sizes no bound of its own.
///  So the value it states comes from the file the boot reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnitsStopBound(): string  // reads TimeoutStopSec= from the gate unit's file
/// ```
fn the_units_stop_bound() -> String {
    // What: the gate unit's whole file, read from the path the guest's manager
    // reads it at.
    // Why: a bound taken from a number in this file would be the arm's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(`/etc/systemd/system/${GATE_UNIT}`, 'utf8');
    // ```
    let text: String = std::fs::read_to_string(format!("/etc/systemd/system/{GATE_UNIT}"))
        .expect("the gate unit's file reads");
    // What: the line whose left side names the stop bound.
    // Why: an absent line is a unit that bounds no stop, which this arm reports
    // rather than assumes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = text.split('\n').find((one) => one.startsWith('TimeoutStopSec='));
    // ```
    let line: Option<&str> = text
        .lines()
        .find(|one| return one.starts_with("TimeoutStopSec="));
    let Some(found) = line else {
        panic!("the gate unit's file carries no `TimeoutStopSec=` line: {text}");
    };
    return found
        .trim_start_matches("TimeoutStopSec=")
        .trim()
        .to_string();
}

/// What:
///  `fn publish_this_boots_readiness(pool, checkout)` writes the record that says
///  this boot verified the pool and the checkout.
/// Why:
///  the pass unmounts only what a record naming this boot proved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishThisBootsReadiness(pool: string, checkout: string): string
/// ```
fn publish_this_boots_readiness(
    pool: &str,
    checkout: &Path,
) -> String {
    let boot: String = this_boot();
    let record: ReadinessRecord = ReadinessRecord {
        boot: boot.clone(),
        pool_name: pool.to_string(),
        pool_state: ReadyState::Ready,
        checkout_path: checkout.display().to_string(),
        checkout_state: ReadyState::Ready,
        folders_state: ReadyState::Ready,
        folders_detail: String::new(),
        sweep_nonce: None,
        sweep_state: SweepState::Finished,
        time: now_iso(),
    };
    ReadinessFile::live()
        .publish(&record)
        .expect("this boot's readiness record is published");
    return boot;
}

/// What:
///  `struct Scene` is what the scene left for the reading.
///  It holds the boot it ran in and the two clones with their intents.
///  It also holds their slot paths and the holder's number.
/// Why:
///  the reading asserts the stop line's answer against exactly these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scene = { boot: string; idleClone: string; busyClone: string; idleIntent: string; busyIntent: string; idleSlot: string; busySlot: string; holderPid: string };
/// ```
struct Scene {
    /// The boot the scene ran in.
    boot: String,
    /// The idle clone's dataset.
    idle_clone: String,
    /// The busy clone's dataset.
    busy_clone: String,
    /// The idle clone's intent as the pool reported it before the reboot.
    idle_intent: String,
    /// The busy clone's intent as the pool reported it before the reboot.
    busy_intent: String,
    /// The path the idle clone stands mounted at.
    idle_slot: PathBuf,
    /// The path the busy clone stands mounted at.
    busy_slot: PathBuf,
    /// The holder's process number.
    holder_pid: String,
}

/// What:
///  `fn leave_the_scene(scene)` writes the facts the reading needs.
///  They are written into the guest's own root folder.
///  It writes one `key value` pair per line.
/// Why:
///  `/run` is a memory filesystem and the reboot empties it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveTheScene(scene: Scene): void  // writeFile(SCENE_FILE, lines.join('\n'))
/// ```
fn leave_the_scene(scene: &Scene) {
    let lines: [String; 8] = [
        format!("boot {}", scene.boot),
        format!("idle-clone {}", scene.idle_clone),
        format!("busy-clone {}", scene.busy_clone),
        format!("idle-intent {}", scene.idle_intent),
        format!("busy-intent {}", scene.busy_intent),
        format!("idle-slot {}", scene.idle_slot.display()),
        format!("busy-slot {}", scene.busy_slot.display()),
        format!("holder-pid {}", scene.holder_pid),
    ];
    // What: the file's whole text written to the guest's own disk.
    // Why: the reading then splits it on the newline and on the first space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(SCENE_FILE, lines.join('\n') + '\n');
    // ```
    let text: String = format!("{}\n", lines.join("\n"));
    std::fs::write(SCENE_FILE, text.as_bytes()).expect("the scene's own file is written");
}

/// What:
///  `fn the_scene()` builds what the shutdown is about.
///  It publishes this boot's readiness too.
/// Why:
///  the arm's first half is the state a shutdown meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theScene(): void
/// ```
fn the_scene() {
    let pool: String = required(POOL_VARIABLE);
    let sbin: String = required(SBIN_VARIABLE);
    let checkout: PathBuf = PathBuf::from(required(CHECKOUT_VARIABLE));
    let checkout_dataset: String = required(CHECKOUT_DATASET_VARIABLE);
    let container: String = required(CONTAINER_VARIABLE);
    println!("STEP19-STOP scene=start pool={pool} container={container}");
    prepare_the_store(checkout.as_path());
    write_the_configuration(
        checkout.as_path(),
        container.as_str(),
        checkout_dataset.as_str(),
    );
    make_the_slot(checkout.as_path(), IDLE_SLOT);
    make_the_slot(checkout.as_path(), BUSY_SLOT);
    // What: the intent both clones carry which is a mount request.
    // Why: a clone with none is a clone the route was not asked to mount.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const intent = `v1:${NONCE}:mount`;
    // ```
    let intent: String = format!("v1:{NONCE}:mount");
    let idle_clone: String = make_the_clone(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        IDLE_SLOT,
        IDLE_ORIGIN,
        intent.as_str(),
    );
    println!("STEP19-STOP clone slot={IDLE_SLOT} dataset={idle_clone}");
    let busy_clone: String = make_the_clone(
        sbin.as_str(),
        checkout_dataset.as_str(),
        container.as_str(),
        BUSY_SLOT,
        BUSY_ORIGIN,
        intent.as_str(),
    );
    println!("STEP19-STOP clone slot={BUSY_SLOT} dataset={busy_clone}");
    let idle_slot: PathBuf = checkout.join(".claude").join("worktrees").join(IDLE_SLOT);
    let busy_slot: PathBuf = checkout.join(".claude").join("worktrees").join(BUSY_SLOT);
    mount_the_clone(idle_clone.as_str(), idle_slot.as_path());
    println!(
        "STEP19-STOP mounted slot={IDLE_SLOT} slot-path={}",
        idle_slot.display()
    );
    mount_the_clone(busy_clone.as_str(), busy_slot.as_path());
    println!(
        "STEP19-STOP mounted slot={BUSY_SLOT} slot-path={}",
        busy_slot.display()
    );
    // What: the file the holder keeps open written inside the busy clone's mount.
    // Why: an open file on that filesystem is what makes `umount(2)` answer `EBUSY`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = join(busySlot, HELD_FILE_NAME); writeFile(held, 'the stop arm holds this\n');
    // ```
    let held: PathBuf = busy_slot.join(HELD_FILE_NAME);
    std::fs::write(held.as_path(), b"the stop arm holds this\n")
        .expect("the held file is written inside the busy clone");
    write_the_holder_unit(held.as_path());
    let holder_pid: String = start_the_holder();
    println!("STEP19-STOP holder=started unit={HOLDER_UNIT} pid={holder_pid}");
    let idle_intent: String = intent_of(sbin.as_str(), idle_clone.as_str());
    let busy_intent: String = intent_of(sbin.as_str(), busy_clone.as_str());
    println!("STEP19-STOP intent-before slot={IDLE_SLOT} value={idle_intent}");
    println!("STEP19-STOP intent-before slot={BUSY_SLOT} value={busy_intent}");
    // What: the bound the installed gate unit gives its stop, printed before the
    // reboot that runs that stop.
    // Why: the arm asserts the pass answered within the unit's own bound and
    // states no number of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`STEP19-STOP stop-bound=${theUnitsStopBound()} unit=${GATE_UNIT}`);
    // ```
    let stop_bound: String = the_units_stop_bound();
    println!("STEP19-STOP stop-bound={stop_bound} unit={GATE_UNIT}");
    let boot: String = publish_this_boots_readiness(pool.as_str(), checkout.as_path());
    println!(
        "STEP19-STOP readiness=published boot={}",
        first_eight(boot.as_str())
    );
    let storage: String = make_the_journal_keep_a_boot();
    println!("STEP19-STOP journal=kept storage={storage}");
    let scene: Scene = Scene {
        boot,
        idle_clone,
        busy_clone,
        idle_intent,
        busy_intent,
        idle_slot,
        busy_slot,
        holder_pid,
    };
    leave_the_scene(&scene);
    println!("STEP19-STOP scene=ready");
}

//endregion The scene the shutdown leaves

//region The reading after the reboot

/// What:
///  `fn read_the_scene()` answers what {@link the_scene} left.
///  The answer is one map from each key to its value.
/// Why:
///  a reading with no scene behind it would compare the stop line with guesses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheScene(): Map<string, string>
/// ```
fn read_the_scene() -> std::collections::BTreeMap<String, String> {
    // What: the file's whole text.
    // Why: a read that failed is a run that never built a scene.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(SCENE_FILE, 'utf8');
    // ```
    let text: String = std::fs::read_to_string(SCENE_FILE).unwrap_or_else(|error| {
        panic!("the scene's own file {SCENE_FILE} reads: {error}");
    });
    let mut pairs: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for line in text.lines() {
        // What: the first space in the line.
        // Why: the key is everything before it and the value everything after.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = line.indexOf(' ');
        // ```
        let at: Option<usize> = line.find(' ');
        if let Some(found) = at {
            pairs.insert(line[..found].to_string(), line[found + 1..].to_string());
        }
    }
    return pairs;
}

/// What:
///  `fn value_of(pairs, key)` answers one fact the scene left.
/// Why:
///  a fact the file lacks is a scene that wrote less than the reading needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valueOf(pairs: Map<string, string>, key: string): string  // throws when absent
/// ```
fn value_of(
    pairs: &std::collections::BTreeMap<String, String>,
    key: &str,
) -> String {
    // What: the value stored under the key.
    // Why: a default would compare the reading with text the scene never wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = pairs.get(key) ?? fail(`no ${key} line`);
    // ```
    let found: Option<&String> = pairs.get(key);
    let Some(value) = found else {
        panic!("the scene's own file holds no `{key}` line");
    };
    return value.clone();
}

/// What:
///  `fn run_journal(arguments)` runs one `journalctl` read under a ceiling.
///  It adds the pager's absence and a line count to the words it was given.
/// Why:
///  the journal of a boot is large and a read with no bound ends the round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runJournal(args: string[]): Answer
/// ```
fn run_journal(arguments: &[&str]) -> Answer {
    // What: the caller's words and then the bound every read here is given.
    // Why: `--no-pager` keeps the output as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [...args, '--no-pager', '--lines=200'];
    // ```
    let mut words: Vec<&str> = arguments.to_vec();
    words.push("--no-pager");
    words.push("--lines=200");
    let mut command: Command = Command::new("journalctl");
    command.args(words.as_slice()).stdin(Stdio::null());
    return output_of(&mut command, JOURNAL_CEILING);
}

/// What:
///  `fn boots_the_journal_keeps()` answers one pair per boot the journal holds.
/// Why:
///  the reading compares the previous boot's identifier with the scene's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootsTheJournalKeeps(): Array<{ index: string; boot: string }>
/// ```
fn boots_the_journal_keeps() -> Vec<(String, String)> {
    let answer: Answer = run_journal(&["--list-boots", "--no-hostname"]);
    assert!(
        answer.succeeded,
        "the journal lists its boots: {}",
        answer.said
    );
    // What: one pair per row taken from the row's first two fields.
    // Why: `--list-boots` writes the index first and the identifier second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = []; for (const line of said.split('\n')) { const [index, boot] = line.trim().split(/\s+/); if (boot) rows.push({ index, boot }); }
    // ```
    let mut rows: Vec<(String, String)> = Vec::new();
    for line in answer.said.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut fields = trimmed.split_whitespace();
        let index: Option<&str> = fields.next();
        let boot: Option<&str> = fields.next();
        if let (Some(first), Some(second)) = (index, boot) {
            rows.push((first.to_string(), second.to_string()));
        }
    }
    return rows;
}

/// What:
///  `fn assert_the_stop_line(...)` asserts one stop line.
///  `boot` is the previous boot's whole identifier.
///  `scene` holds the two clones with their slot paths.
///  `whole_journal` is what a failure prints.
/// Why:
///  the assert's order is the claim's order.
///  The record check comes first so a pass that withdrew nothing fails on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTheStopLine(stopLines, boot, idle, busy): void
/// ```
fn assert_the_stop_line(
    stop_lines: &[&str],
    whole_journal: &str,
    boot: &str,
    scene: &std::collections::BTreeMap<String, String>,
) {
    let idle_clone: String = value_of(scene, "idle-clone");
    let busy_clone: String = value_of(scene, "busy-clone");
    let idle_slot: String = value_of(scene, "idle-slot");
    let busy_slot: String = value_of(scene, "busy-slot");
    // What: the one line that says this boot's readiness was withdrawn first.
    // Why: it is the arm's record check.
    // A pass that refused the withdrawal answers a refusal line instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withdrawal = stopLines.find((line) => line.includes(`readiness for boot ${boot} was withdrawn`));
    // ```
    let withdrawal_wanted: String =
        format!("readiness for boot {boot} was withdrawn before any mount was touched");
    let withdrawal: Option<&&str> = stop_lines
        .iter()
        .find(|line| return line.contains(withdrawal_wanted.as_str()));
    assert!(
        withdrawal.is_some(),
        "the stop line withdrew the readiness published for boot {} before any mount was touched, and no line says so: {}",
        first_eight(boot),
        with_identifiers_shortened(whole_journal)
    );
    println!(
        "STEP19-STOP readiness=withdrawn-by-the-stop boot={}",
        first_eight(boot)
    );
    // What: the idle clone's own line.
    // Why: an idle mount the shutdown left standing is a pass that ran nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const idle = stopLines.find((line) => line.includes(`unmounted slot \`one\` at ${idleSlot} of \`${idleClone}\``));
    // ```
    let idle_wanted: String =
        format!("unmounted slot `{IDLE_SLOT}` at {idle_slot} of `{idle_clone}`");
    let idle_line: Option<&&str> = stop_lines
        .iter()
        .find(|line| return line.contains(idle_wanted.as_str()));
    assert!(
        idle_line.is_some(),
        "the stop line names the idle slot it unmounted, and none says `{idle_wanted}`: {}",
        with_identifiers_shortened(whole_journal)
    );
    println!("STEP19-STOP idle=unmounted slot={IDLE_SLOT} clone={idle_clone}");
    // What: the busy clone's own line.
    // Why: a mount torn down by force would say nothing here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const busy = stopLines.find((line) => line.includes(`held slot \`two\` at ${busySlot} of \`${busyClone}\``));
    // ```
    let busy_wanted: String = format!("held slot `{BUSY_SLOT}` at {busy_slot} of `{busy_clone}`");
    let busy_line: Option<&&str> = stop_lines
        .iter()
        .find(|line| return line.contains(busy_wanted.as_str()));
    let Some(held_line) = busy_line else {
        panic!(
            "the stop line names the busy slot it kept, and none says `{busy_wanted}`: {}",
            with_identifiers_shortened(whole_journal)
        );
    };
    assert!(
        held_line.contains("stays exactly as it was"),
        "the busy line says the mount is where it was, and this one says {held_line}"
    );
    assert!(
        held_line.contains("the kernel answered `"),
        "the busy line quotes the kernel's own answer, and this one says {held_line}"
    );
    assert!(
        held_line.contains("the all-namespace scan"),
        "the busy line names what the holder scan found, and this one says {held_line}"
    );
    assert!(
        !held_line.contains("named no namespace holding a mount of it"),
        "the scan read this process's own namespace, and this line says {held_line}"
    );
    println!("STEP19-STOP busy=held slot={BUSY_SLOT} clone={busy_clone}");
    // What: the pass's summary line with its counts.
    // Why: a summary counting one mount would say the pass never read the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const summary = stopLines.some((line) => line.includes('2 mount(s) of this boot’s clone container stood at a slot, 1 unmounted, 1 held, 0 left'));
    // ```
    let summary_wanted: &str = "2 mount(s) of this boot's clone container stood at a slot, 1 unmounted, 1 held, 0 left, and no durable intent was changed";
    let summary: bool = stop_lines
        .iter()
        .any(|line| return line.contains(summary_wanted));
    assert!(
        summary,
        "the stop line counts two mounts with one unmounted and one held: {}",
        with_identifiers_shortened(whole_journal)
    );
    println!("STEP19-STOP counts=2-1-1-0");
}

/// What:
///  `fn the_reading()` asserts the answer the shutdown wrote.
/// Why:
///  the arm's second half is the whole claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReading(): void
/// ```
fn the_reading() {
    let sbin: String = required(SBIN_VARIABLE);
    let scene: std::collections::BTreeMap<String, String> = read_the_scene();
    let boot: String = value_of(&scene, "boot");
    let idle_clone: String = value_of(&scene, "idle-clone");
    let busy_clone: String = value_of(&scene, "busy-clone");
    let idle_intent: String = value_of(&scene, "idle-intent");
    let busy_intent: String = value_of(&scene, "busy-intent");
    let holder_pid: String = value_of(&scene, "holder-pid");
    let now: String = this_boot();
    println!(
        "STEP19-STOP read=start boot={} scene-boot={}",
        first_eight(now.as_str()),
        first_eight(boot.as_str())
    );
    let rows: Vec<(String, String)> = boots_the_journal_keeps();
    println!("STEP19-STOP journal-boots={}", rows.len());
    assert!(
        rows.len() >= 2,
        "the journal keeps the boot before this one, and it listed {} boot(s)",
        rows.len()
    );
    // What: the row whose index is `-1` which is the boot before this one.
    // Why: the pass ran in that boot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previous = rows.find((row) => row.index === '-1');
    // ```
    let previous: Option<&(String, String)> = rows.iter().find(|row| return row.0 == "-1");
    let Some(previous_boot) = previous else {
        let listed: Vec<String> = rows
            .iter()
            .map(|row| return format!("{} {}", row.0, first_eight(row.1.as_str())))
            .collect();
        panic!(
            "the journal lists no boot before this one: {}",
            listed.join(" / ")
        );
    };
    assert!(
        without_identifier_separators(previous_boot.1.as_str())
            == without_identifier_separators(boot.as_str()),
        "the journal's previous boot is not the boot the scene ran in: {} against {}",
        first_eight(previous_boot.1.as_str()),
        first_eight(boot.as_str())
    );
    println!(
        "STEP19-STOP previous-boot={}",
        first_eight(previous_boot.1.as_str())
    );
    let journal: Answer = run_journal(&[
        "--boot=-1",
        "--unit",
        GATE_UNIT,
        "--no-hostname",
        "--output=cat",
    ]);
    let said: String = journal.said;
    // What: the lines the unit wrote that are the pass's own.
    // Why: the gate's journal holds its start lines too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stopLines = said.split('\n').filter((line) => line.startsWith('shutdown-unmount'));
    // ```
    let stop_lines: Vec<&str> = said
        .lines()
        .filter(|line| return line.starts_with("shutdown-unmount"))
        .collect();
    for line in &stop_lines {
        println!("STEP19-STOP stop-line={}", with_identifiers_shortened(line));
    }
    println!("STEP19-STOP stop-lines={}", stop_lines.len());
    assert_the_stop_line(stop_lines.as_slice(), said.as_str(), boot.as_str(), &scene);
    println!("STEP19-STOP holder=named pid={holder_pid}");
    let idle_after: String = intent_of(sbin.as_str(), idle_clone.as_str());
    let busy_after: String = intent_of(sbin.as_str(), busy_clone.as_str());
    assert_eq!(
        idle_after, idle_intent,
        "the idle clone's durable intent is exactly what the scene wrote"
    );
    assert_eq!(
        busy_after, busy_intent,
        "the busy clone's durable intent is exactly what the scene wrote"
    );
    println!("STEP19-STOP intent=unchanged value={idle_after}");
    // What: whether the holder's number still names a process.
    // Why: every path ends the holder.
    // A machine that came back has no process of the boot before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existsSync(`/proc/${holderPid}`)) run('systemctl', ['stop', HOLDER_UNIT]);
    // const state = run('systemctl', ['is-active', HOLDER_UNIT]).trim();
    // ```
    let alive: bool = Path::new(format!("/proc/{holder_pid}").as_str()).exists();
    if alive {
        let ended: Answer = run_within("systemctl", &["stop", HOLDER_UNIT]);
        assert!(ended.succeeded, "the holder is ended: {}", ended.said);
    }
    let state: Answer = run_within("systemctl", &["is-active", HOLDER_UNIT]);
    assert_ne!(
        state.said.trim(),
        "active",
        "the holder's unit is not active after the shutdown: {}",
        state.said
    );
    assert!(
        !Path::new(format!("/proc/{holder_pid}").as_str()).exists(),
        "the holder's process {holder_pid} is gone after the shutdown"
    );
    println!(
        "STEP19-STOP holder=ended pid={holder_pid} state={}",
        state.said.trim()
    );
    // What: what the readiness record's place holds now.
    // Why: that place is `/run` which the reboot empties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standing = ReadinessFile.live().read();
    // ```
    let standing: Option<ReadinessRecord> = ReadinessFile::live()
        .read()
        .expect("the readiness place reads");
    match standing {
        None => println!("STEP19-STOP readiness-now=none"),
        Some(record) => {
            assert_ne!(
                record.boot, boot,
                "no record of the boot that shut down stands in this boot"
            );
            println!(
                "STEP19-STOP readiness-now=boot-{}",
                first_eight(record.boot.as_str())
            );
        }
    }
    println!("STEP19-STOP read=done");
}

//endregion The reading after the reboot

//region The arm

/// What:
///  `fn the_shutdown_stop_line_guest_arm()` runs one phase of the arm.
///  `CLI_GIT_ZFS_STOP_PHASE` names that phase.
/// Why:
///  no test of this crate reboots the machine under itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const phase = process.env.CLI_GIT_ZFS_STOP_PHASE;
/// if (phase === 'scene') theScene(); else if (phase === 'reading') theReading();
/// ```
#[test]
fn the_shutdown_stop_line_guest_arm() {
    if !guest() {
        return;
    }
    let phase: String = required(PHASE_VARIABLE);
    match phase.as_str() {
        "scene" => the_scene(),
        "reading" => the_reading(),
        other => panic!("`{other}` is no phase of the stop-line arm"),
    }
}

//endregion The arm

//region The shortening's own value tests

/// What:
///  `fn a_made_up_identifier()` answers one made-up identifier.
///  It wears the shape the kernel writes a boot identifier in.
///  Its groups are written apart.
///  So this file holds no whole value.
/// Why:
///  the shortening keeps a machine's identifier out of a kept log.
///  A value test is the only check of it that needs no guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMadeUpIdentifier(): string  // ['01234567','89ab','cdef','0123','456789abcdef'].join('-')
/// ```
fn a_made_up_identifier() -> String {
    return ["01234567", "89ab", "cdef", "0123", "456789abcdef"]
        .join(IDENTIFIER_SEPARATOR.to_string().as_str());
}

/// What:
///  `fn the_shortening_masks_an_identifier_beside_a_colon()` tests the shortening.
/// Why:
///  the pass's stop line writes `in boot <identifier>:` with a colon after it,
///  and one run of this arm kept a whole identifier for that reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shorten(`boot ${value}:`)).toContain('01234567…');
/// expect(shorten(`boot ${value}:`)).not.toContain(value);
/// ```
#[test]
fn the_shortening_masks_an_identifier_beside_a_colon() {
    let whole: String = a_made_up_identifier();
    // What: one line in the pass's own shape, with the value followed by a colon
    // and one in backticks.
    // Why: both are the punctuation the real journal line carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = `shutdown-unmount in boot ${whole}: the readiness of \`${whole}\` was withdrawn`;
    // ```
    let line: String =
        format!("shutdown-unmount in boot {whole}: the readiness of `{whole}` was withdrawn");
    let shortened: String = with_identifiers_shortened(line.as_str());
    assert!(
        !shortened.contains(whole.as_str()),
        "no whole identifier stands in a shortened line, and this one is {shortened}"
    );
    let shown: String = format!("{}{SHORTENED_MARK}", first_eight(whole.as_str()));
    assert!(
        shortened.contains(shown.as_str()),
        "each identifier is its first eight characters and a mark, and this line is {shortened}"
    );
    assert_eq!(
        shortened.matches(shown.as_str()).count(),
        2,
        "both identifiers of the line are shortened, and this line is {shortened}"
    );
}

/// What:
///  `fn the_two_forms_of_one_boot_are_equal()` tests the reading's comparison.
/// Why:
///  the kernel writes a boot identifier with separators and
///  `journalctl --list-boots` writes the same value without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(withoutSeparators(journal)).toBe(withoutSeparators(kernel));
/// ```
#[test]
fn the_two_forms_of_one_boot_are_equal() {
    let kernel: String = a_made_up_identifier();
    // What: the same value as the journal writes it, with no separators at all.
    // Why: that is the form the previous boot's row carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const journal = kernel.replaceAll('-', '');
    // ```
    let journal: String = without_identifier_separators(kernel.as_str());
    assert_eq!(
        without_identifier_separators(journal.as_str()),
        without_identifier_separators(kernel.as_str()),
        "one boot's two forms compare equal"
    );
    assert_ne!(
        without_identifier_separators(journal.as_str()),
        // A second boot, whose groups are written apart for the same reason as the first.
        without_identifier_separators(
            ["a1b2c3d4", "89ab", "cdef", "0123", "456789abcdef"]
                .join(IDENTIFIER_SEPARATOR.to_string().as_str())
                .as_str(),
        ),
        "two different boots never compare equal"
    );
}

//endregion The shortening's own value tests
