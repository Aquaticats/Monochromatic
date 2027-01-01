//! The unit tests of the reasons the PATH lookup passes a candidate over:
//! one fixture per reason,
//! and the one case that is no entry at all.

/// Imports the judgement and the reasons under test.
use crate::lookup_skip::{
    Judgement,
    SkipReason,
    judge,
};
/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// Imports the link helper and the executable-mode helper.
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
    symlink,
};
/// Imports the owned path type.
use std::path::PathBuf;
/// Imports the child-process builder,
/// which makes the pipe a test needs.
use std::process::Command;

/// The program name every fixture uses,
/// which is the name the lookup searches for.
const NAME: &str = "pnpm";

/// The mode of a file the owner may run.
const EXECUTABLE_MODE: u32 = 0o755;

/// The mode of a file nobody may run.
const PLAIN_MODE: u32 = 0o644;

/// What:
/// `const EXECUTE_ONLY_FOR_THE_FILES_GROUP_MODE: u32 = 0o010;` is mode `0010` written in base 8:
/// the file's group holds the execute bit,
/// and its owner holds no execute bit at all.
/// Why:
/// One execute bit is set,
/// so a test of "any execute bit" says yes,
/// while the account that owns the file may not run it,
/// which is the state issue 6752 was filed about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXECUTE_ONLY_FOR_THE_FILES_GROUP_MODE = 0o010;
/// ```
const EXECUTE_ONLY_FOR_THE_FILES_GROUP_MODE: u32 = 0o010;

/// What:
/// `fn the_account_is_root() -> bool` answers whether this test process runs as root.
/// Why:
/// Root may execute any file that carries at least one execute bit,
/// so the mode `0010` fixture below denies root nothing and would not be the state the test is about.
/// A test that cannot make its state has to say so rather than pass as if it held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAccountIsRoot(): boolean { return fs.statSync('/proc/self').uid === 0; }
/// ```
fn the_account_is_root() -> bool {
    // What:     `/proc/self` is a link to this process's own folder in `/proc`, and `.uid()` reads the owner number of
    // that folder, which the kernel gives the process's effective user; `.expect(...)` stops the test with the given
    // sentence when the read fails.
    // Why:      One read answers the question, with no extra library call and no started program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.statSync('/proc/self').uid === 0;
    // ```
    let owner: u32 = std::fs::metadata("/proc/self")
        .expect("read /proc/self")
        .uid();
    // What:     `owner == 0` is the tail expression, so it is the answer.
    // Why:      Only root owns a file as user 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owner === 0;
    // ```
    return owner == 0;
}

/// What:
/// `fn reason_of(judgement: Judgement) -> Option<SkipReason>` takes the reason out of a judgement,
/// or answers nothing when the judgement was another case.
/// Why:
/// The tests below ask one question ("was this passed over,
/// and why?"),
/// and this helper asks it in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasonOf = (judgement: Judgement): SkipReason | undefined => judgement.kind === 'passed-over' ? judgement.reason : undefined;
/// ```
fn reason_of(judgement: Judgement) -> Option<SkipReason> {
    // What:     `match judgement { ... }` takes the judgement apart by its case; the arm for a passed-over path hands
    // its reason back, and every other arm answers `None`.
    // Why:      `None` is the absent case of `Option`, and it says the path was not passed over for a reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (judgement.kind) { case 'passed-over': return judgement.reason; default: return undefined; }
    // ```
    return match judgement {
        // What:     `Judgement::PassedOver { reason }` is the case that carries the reason, and the tail of this arm
        // wraps it in `Some`, the present case of `Option`.
        // Why:      Hand the reason to the test's assertion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return judgement.reason;
        // ```
        Judgement::PassedOver {
            reason,
        } => Some(reason),
        // What:     `_ => None` covers the two other cases (a program could stand there, or nothing stands there).
        // Why:      Neither is a reason, and the tests that need those cases match on them by name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return undefined;
        // ```
        _ => None,
    };
}

#[test]
fn a_dangling_link_is_passed_over_as_a_link_that_leads_to_no_file() {
    let folder = scratch();
    let link: PathBuf = folder.path().join(NAME);
    symlink(folder.path().join("gone"), &link).expect("link a file that is not there");

    let reason: Option<SkipReason> = reason_of(judge(&link));

    assert!(
        matches!(reason, Some(SkipReason::DanglingLink)),
        "the dangling link was not read as one"
    );
}

#[test]
fn a_folder_is_passed_over_as_a_folder() {
    let folder = scratch();
    let candidate: PathBuf = folder.path().join(NAME);
    std::fs::create_dir_all(&candidate).expect("make a folder named pnpm");

    let reason: Option<SkipReason> = reason_of(judge(&candidate));

    assert!(
        matches!(reason, Some(SkipReason::Folder)),
        "the folder was not read as one"
    );
}

#[test]
fn a_pipe_is_passed_over_as_no_regular_file() {
    let folder = scratch();
    let candidate: PathBuf = folder.path().join(NAME);
    // What:     `Command::new("mkfifo")` runs the system's own tool for making a pipe, `.arg(&candidate)` names the
    // path to make it at, and `.status()` waits for it.
    // Why:      A pipe is neither a file nor a folder, which is the state this test needs; a socket cannot stand at a
    // path this long, because a socket's path is capped at about a hundred bytes and the build folder is deeper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawnSync('mkfifo', [candidate]);
    // ```
    let status: std::process::ExitStatus = Command::new("mkfifo")
        .arg(&candidate)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo refused the path");

    let reason: Option<SkipReason> = reason_of(judge(&candidate));

    assert!(
        matches!(reason, Some(SkipReason::NotARegularFile)),
        "the pipe was not read as no regular file"
    );
}

#[test]
fn a_file_with_no_execute_bit_is_passed_over_for_the_missing_bit() {
    let folder = scratch();
    let candidate: PathBuf = folder.path().join(NAME);
    std::fs::write(&candidate, "#!/bin/sh\n").expect("write the file");
    std::fs::set_permissions(&candidate, std::fs::Permissions::from_mode(PLAIN_MODE))
        .expect("take the execute bits");

    let reason: Option<SkipReason> = reason_of(judge(&candidate));

    assert!(
        matches!(reason, Some(SkipReason::NoExecuteBit)),
        "the file of mode 0644 was not read as one without an execute bit"
    );
}

#[test]
fn a_link_that_leads_to_itself_is_passed_over_with_the_systems_own_answer() {
    let folder = scratch();
    let link: PathBuf = folder.path().join(NAME);
    symlink(&link, &link).expect("link the name to itself");

    let reason: Option<SkipReason> = reason_of(judge(&link));

    // What:     `matches!(reason, Some(SkipReason::Undescribed { .. }))` asks whether the reason is the one the
    // system's refusal makes, whatever family of failure it belongs to.
    // Why:      A link that leads to itself is a path the system will not describe, and the system's own sentence is
    // what the line prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reason.kind).toBe('undescribed');
    // ```
    assert!(
        matches!(reason, Some(SkipReason::Undescribed { .. })),
        "the looping link was not read as one the system will not describe"
    );
    // What:     `match &reason { Some(SkipReason::Undescribed { system_text, .. }) => system_text.as_str(), _ => "" }`
    // takes the system's own sentence out of the reason, and answers empty text for any other case.
    // Why:      The sentence is what a person reads, so it has to be the system's own words about this link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence = reason.kind === 'undescribed' ? reason.systemText : '';
    // ```
    let sentence: &str = match &reason {
        Some(SkipReason::Undescribed {
            system_text,
            ..
        }) => system_text.as_str(),
        _ => "",
    };
    assert!(
        sentence.contains("Too many levels of symbolic links"),
        "the system's own sentence is not kept: {sentence}"
    );
}

#[test]
fn a_path_with_nothing_at_it_is_no_entry_and_no_reason() {
    let folder = scratch();
    let candidate: PathBuf = folder.path().join(NAME);

    // What:     `matches!(..., Judgement::NothingStandsThere)` asks whether the judgement is the case for a path with
    // nothing at it.
    // Why:      Ordinary `PATH` folders hold no `pnpm`, and recording each of them would bury the real reasons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(judge(candidate).kind).toBe('nothing-there');
    // ```
    assert!(
        matches!(judge(&candidate), Judgement::NothingStandsThere),
        "a path where nothing stands was not read as such"
    );
}

#[test]
fn a_file_whose_only_execute_bit_is_for_its_group_is_passed_over_for_this_account() {
    if the_account_is_root() {
        // What:     `panic!` is the failure this test reports when its fixture can deny nothing.
        // Why:      Root may execute a file that carries any execute bit,
        // so a mode 0010 file denies root nothing and the test would decide no rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('run the suite as an account that is not root');
        // ```
        panic!(
            "this test needs an account root is not: root may execute a file with any execute bit, so the mode 0010 file it makes denies root nothing. Run the suite as an account that is not root."
        );
    }
    let folder = scratch();
    let candidate: PathBuf = folder.path().join(NAME);
    std::fs::write(&candidate, "#!/bin/sh\n").expect("write the file");
    // What:     `std::fs::Permissions::from_mode(mode)` builds the permissions value the mode number names, and
    // `set_permissions` gives it to the file.
    // Why:      The mode is the whole state of this test:
    // an execute bit is set, and it is not one this account may use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.chmodSync(candidate, EXECUTE_ONLY_FOR_THE_FILES_GROUP_MODE);
    // ```
    std::fs::set_permissions(
        &candidate,
        std::fs::Permissions::from_mode(EXECUTE_ONLY_FOR_THE_FILES_GROUP_MODE),
    )
    .expect("give the group the only execute bit");

    let reason: Option<SkipReason> = reason_of(judge(&candidate));

    // What:     `matches!(reason, Some(SkipReason::NotExecutableByThisAccount))` asks whether the reason is the one for a
    // file whose execute bit this account may not use.
    // Why:      The old test of the mode alone answered `Runnable` here,
    // and a repair of "add the execute bit" would be wrong for a file that has one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(reason).toEqual({ kind: 'not-executable-by-this-account' });
    // ```
    assert!(
        matches!(reason, Some(SkipReason::NotExecutableByThisAccount)),
        "the file of mode 0010 was not read as one this account may not run"
    );
}

#[test]
fn a_file_the_owner_may_run_is_a_program() {
    let folder = scratch();
    let candidate: PathBuf = folder.path().join(NAME);
    std::fs::write(&candidate, "#!/bin/sh\n").expect("write the file");
    std::fs::set_permissions(&candidate, std::fs::Permissions::from_mode(EXECUTABLE_MODE))
        .expect("give it the execute bits");

    // What:     `matches!(judge(&candidate), Judgement::Runnable)` asks whether a program could stand at the path.
    // Why:      This is the positive control of the six tests above: the rule that passes things over must still say
    // yes to a program a shell would run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(judge(candidate).kind).toBe('runnable');
    // ```
    assert!(
        matches!(judge(&candidate), Judgement::Runnable),
        "an executable file was not read as a program"
    );
}
