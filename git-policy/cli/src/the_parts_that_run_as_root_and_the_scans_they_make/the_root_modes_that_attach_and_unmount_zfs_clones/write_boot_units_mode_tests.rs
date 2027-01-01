//! What:
//!  Controls of the `write-boot-units` mode:
//!  the deciding half,
//!  where a fact set the plan refuses answers the refusal and writes no file
//!  and an accepted one answers one file per plan entry in the plan's order,
//!  and the writing half,
//!  where the files land under a fixture root and a second run over bytes
//!  another writer left refuses without replacing them unless the person asked.
//! Why:
//!  The texts are the release's and the paths are systemd's,
//!  so each control holds one of the two against a fixture folder that stands in for `/etc/systemd/system`:
//!  no control writes under `/etc`,
//!  none reads this machine's record and none runs `systemctl`
//!  (`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
//!  "One fixture folder per test").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = runWith(places, { checkout: fixture.checkout, print: false, replace: false }, true, 0);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::{
    WriteBootUnitsPlaces,
    run_with,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::InstalledUnitFile;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_facts::CheckoutBootFacts;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_install_plan::install_plan;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_boot_units_that_reconcile_zfs_clones::boot_unit_names::SYSTEM_UNIT_DIRECTORY;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::ROOT_MODE_INSTALL_PATH;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_arguments_requests::WriteBootUnitsRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::write_boot_units_mode_refusals::WriteBootUnitsFailure;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::write_boot_units_mode_writing::{
    WhatOneFileNeeds,
    target_of,
    what_each_file_needs,
    write_one,
};
use std::path::{
    Path,
    PathBuf,
};

/// The dataset the record names.
const DATASET: &str = "zpcachyos/nosnap/monochromatic-git-checkout";

/// The GUID the record holds.
const GUID: &str = "1234567890123456789";

/// The container the record holds.
const CONTAINER: &str = "zpcachyos/nosnap/monochromatic-git-worktree-clone-datasets";

/// The pool the record holds.
const POOL: &str = "zpcachyos";

/// What:
///  One control's own folder:
///  the record the mode reads,
///  the folder that stands in for `/etc/systemd/system`,
///  and the checkout the record names.
/// Why:
///  the record's folder is proved to be root's and no group or other account may write it,
///  and the fixture holds the checkout inside its own folder,
///  so no control reads or writes anything this machine owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = new Fixture('deciding');
/// ```
struct Fixture {
    /// The folder the record and the unit root live in.
    folder: PathBuf,
}

impl Fixture {
    /// A fixture of this control's own,
    /// with a record naming a checkout inside it.
    fn new(name: &str) -> Fixture {
        let folder: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(
            format!("write-boot-units-{name}").as_str(),
        );
        let fixture: Fixture = Fixture {
            folder,
        };
        let _made: std::io::Result<()> = std::fs::create_dir_all(fixture.unit_root());
        fixture.write_record(fixture.checkout().display().to_string().as_str());
        return fixture;
    }

    /// The checkout the record names.
    fn checkout(&self) -> PathBuf {
        return self.folder.join("checkout");
    }

    /// The folder that stands in for `/etc/systemd/system`.
    fn unit_root(&self) -> PathBuf {
        return self.folder.join("systemd");
    }

    /// The record's path.
    fn record(&self) -> PathBuf {
        return self.folder.join("git-worktree-clone-checkout.json");
    }

    /// The places one run reads and writes.
    fn places(&self) -> WriteBootUnitsPlaces {
        return WriteBootUnitsPlaces {
            record: self.record(),
            unit_root: self.unit_root(),
        };
    }

    /// The record this control stands at the mode's path.
    fn write_record(
        &self,
        checkout: &str,
    ) {
        let document: String = format!(
            "{{\"version\":1,\"checkout\":\"{checkout}\",\"dataset\":\"{DATASET}\",\"guid\":\"{GUID}\",\"container\":\"{CONTAINER}\",\"pool\":\"{POOL}\"}}\n"
        );
        std::fs::write(self.record(), document).expect("the fixture record");
    }

    /// The request this control makes,
    /// naming the recorded checkout unless the control names another.
    fn request(&self) -> WriteBootUnitsRequest {
        return WriteBootUnitsRequest {
            checkout: self.checkout(),
            print: false,
            replace: false,
        };
    }
}

/// One run over the fixture,
/// with the facts the record and the release's own constants give the plan.
fn write(
    fixture: &Fixture,
    wanted: &WriteBootUnitsRequest,
    running_as_root: bool,
) -> Result<String, WriteBootUnitsFailure> {
    return run_with(
        &fixture.places(),
        wanted,
        running_as_root,
        if running_as_root { 0 } else { 1_000 },
    );
}

/// The plan this build builds for one checkout,
/// which every control compares a written file with.
fn plan_for(checkout: &Path) -> Vec<InstalledUnitFile> {
    let facts: CheckoutBootFacts = CheckoutBootFacts {
        checkout: checkout.to_path_buf(),
        root_file: PathBuf::from(ROOT_MODE_INSTALL_PATH),
        key_unit: None,
    };
    return install_plan(&facts, &[]).expect("the route's own plan");
}

/// What:
///  The place a person's own setup run writes to:
///  each planned path under the folder systemd reads this route's units from,
///  and never under the file system's root.
/// Why:
///  a `Path::join` given an absolute path replaces the root,
///  so a root of `/` answered `/reconcile-…service`,
///  and the mode wrote five files at the file system's root
///  while the plan's own paths stayed untouched.
///  A guest of this round's read met it:
///  the write answered "0 written and 5 already as this build writes them" for paths that began at `/`,
///  and the gate in `/etc/systemd/system` was the one another arm had written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(targetOf(installed().unitRoot, BOOT_GATE_UNIT_PATH)).toBe(BOOT_GATE_UNIT_PATH);
/// ```
#[test]
fn the_installed_places_write_each_planned_file_where_systemd_reads_it() {
    // What:     the places a person's setup run reaches, which name the unit folder itself as the root.
    // Why:      The release's own places are what a guest run measured, and this control holds them to the plan's paths.
    let places: WriteBootUnitsPlaces = WriteBootUnitsPlaces::installed();
    // What:     the gate's own planned path, which is the one file every finding names.
    // Why:      One path proves the join; every other plan path carries the same folder.
    let planned: PathBuf =
        Path::new(SYSTEM_UNIT_DIRECTORY).join("reconcile-git-worktree-clone-mounts.service");
    let target: PathBuf = target_of(places.unit_root.as_path(), planned.as_path())
        .expect("a plan path inside the folder");
    assert_eq!(target, planned);
}

/// The file one plan path names under the fixture root.
fn written(
    fixture: &Fixture,
    planned: &Path,
) -> PathBuf {
    return target_of(fixture.unit_root().as_path(), planned)
        .expect("every plan path is inside the unit folder");
}

/// What:
///  A caller that is not root is refused before it reads the record or writes a file.
/// Why:
///  the files are the ones root's boot unit runs,
///  so the refusal has to come before anything is read or written,
///  and its sentence names the mode and the effective user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(write(fixture, request, false)).toEqual({ kind: 'not-root', user: 1000 });
/// ```
#[test]
fn a_caller_that_is_not_root_is_refused_first() {
    let fixture: Fixture = Fixture::new("not-root");
    let failure: WriteBootUnitsFailure = write(&fixture, &fixture.request(), false)
        .expect_err("an account may not write root's units");
    assert_eq!(
        failure,
        WriteBootUnitsFailure::NotRoot {
            effective_user: 1_000
        }
    );
    assert!(
        failure.message().starts_with(&format!(
            "{}: ",
            crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_install_paths::root_modes_name()
        )),
        "the refusal opens with the words: {}",
        failure.message()
    );
    assert_eq!(
        std::fs::read_dir(fixture.unit_root())
            .expect("the fixture's folder")
            .count(),
        0,
        "nothing stands in the folder that stands in for /etc"
    );
}

/// What:
///  A checkout path a systemd line cannot carry is the plan's own refusal,
///  answered by the mode,
///  with nothing written.
/// Why:
///  the plan is the only thing that builds the texts,
///  so its refusal is the mode's,
///  and a mode that wrote the four files before the fifth refused would leave a machine half set up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fixture.writeRecord('~/Mono chrome');
/// expect(write(fixture, request, true)).toEqual({ kind: 'plan', refusal: { kind: 'path-not-one-word' } });
/// ```
#[test]
fn a_fact_set_the_plan_refuses_answers_the_refusal_and_writes_no_file() {
    let fixture: Fixture = Fixture::new("plan-refuses");
    fixture.write_record(control_home("user", "Mono chrome"));
    let request = WriteBootUnitsRequest {
        checkout: PathBuf::from(control_home("user", "Mono chrome")),
        print: false,
        replace: false,
    };
    let failure: WriteBootUnitsFailure = write(&fixture, &request, true)
        .expect_err("a path carrying a space is two words on a unit line");
    let WriteBootUnitsFailure::Plan(refusal) = &failure else {
        panic!("the plan's own refusal, and this was {failure:?}");
    };
    assert!(
        refusal
            .message()
            .contains(control_home("user", "Mono chrome")),
        "the refusal names the value: {}",
        refusal.message()
    );
    assert!(
        failure.message().contains("no file was written"),
        "the mode says nothing was written: {}",
        failure.message()
    );
    assert_eq!(
        std::fs::read_dir(fixture.unit_root())
            .expect("the fixture's folder")
            .count(),
        0,
        "the folder that stands in for /etc holds no file"
    );
}

/// What:
///  An accepted fact set answers one file per plan entry,
///  in the plan's own order,
///  with each text equal to the plan's.
/// Why:
///  the answer is the list a person compares with `doctor`'s boot setup,
///  and a mode that wrote the release's texts in another order would leave a gate whose drop-ins were read before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = write(fixture, request, true);
/// plan.forEach((file) => expect(read(written(fixture, file.path))).toBe(file.text));
/// ```
#[test]
fn an_accepted_fact_set_writes_one_file_per_plan_entry_in_the_plans_order() {
    let fixture: Fixture = Fixture::new("writes");
    let request: WriteBootUnitsRequest = fixture.request();
    let answer: String = write(&fixture, &request, true).expect("the route's own facts");
    let plan: Vec<InstalledUnitFile> = plan_for(fixture.checkout().as_path());
    assert!(!plan.is_empty(), "the plan holds the route's files");
    for file in &plan {
        let at: PathBuf = written(&fixture, file.path.as_path());
        let text: String = std::fs::read_to_string(at.as_path())
            .unwrap_or_else(|error| panic!("{} is written: {error}", at.display()));
        assert_eq!(text, file.text, "{} holds this build's text", at.display());
        assert!(
            answer.contains(&format!("wrote: {}", at.display())),
            "the answer names the file it wrote, and it lacks {}: {answer}",
            at.display()
        );
    }
    let order: Vec<usize> = plan
        .iter()
        .map(|file| {
            return answer
                .find(&format!(
                    "wrote: {}",
                    written(&fixture, file.path.as_path()).display()
                ))
                .expect("each written path stands in the answer");
        })
        .collect();
    assert!(
        order.windows(2).all(|pair| return pair[0] < pair[1]),
        "the answer names the files in the plan's order: {answer}"
    );
}

/// What:
///  A second run that changes nothing answers every file as standing and writes none of them again.
/// Why:
///  a setup runbook that runs twice must be harmless,
///  and the answer says which files this run wrote rather than which exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(fixture, request, true);
/// expect(write(fixture, request, true)).toContain('0 written');
/// ```
#[test]
fn a_second_run_that_changes_nothing_says_every_file_stands() {
    let fixture: Fixture = Fixture::new("again");
    let request: WriteBootUnitsRequest = fixture.request();
    let plan: Vec<InstalledUnitFile> = plan_for(fixture.checkout().as_path());
    let _first: String = write(&fixture, &request, true).expect("the route's own facts");
    let second: String = write(&fixture, &request, true).expect("the route's own facts");
    assert!(
        second.contains(&format!("0 written and {} already", plan.len())),
        "the second run wrote nothing: {second}"
    );
    for file in &plan {
        assert!(
            second.contains(&format!(
                "stands: {}",
                written(&fixture, file.path.as_path()).display()
            )),
            "each file stands: {second}"
        );
    }
}

/// What:
///  A file another writer left is refused without being replaced,
///  and every other file of the plan is left unwritten beside it.
/// Why:
///  a person's hand edit or an older release's file is the case this refusal exists for,
///  and the run that refused must write nothing at all,
///  because it read every file before it wrote one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(written(fixture, plan[0].path), 'other');
/// expect(write(fixture, request, true)).toEqual({ kind: 'differs', path });
/// ```
#[test]
fn a_second_run_over_bytes_another_writer_left_refuses_and_replaces_nothing() {
    let fixture: Fixture = Fixture::new("differs");
    let request: WriteBootUnitsRequest = fixture.request();
    let plan: Vec<InstalledUnitFile> = plan_for(fixture.checkout().as_path());
    let first: &InstalledUnitFile = plan.first().expect("the plan's first file");
    let second: &InstalledUnitFile = plan.get(1).expect("the plan's second file");
    let at: PathBuf = written(&fixture, first.path.as_path());
    let absent: PathBuf = written(&fixture, second.path.as_path());
    let _mine: String = write(&fixture, &request, true).expect("the route's own facts");
    // A file the refused run must not recreate is taken away, so "nothing was written" is a fact about this run rather
    // than about the first one.
    std::fs::remove_file(absent.as_path()).expect("the second file is taken away");
    const ANOTHER_WRITER: &str = "[Service]\nExecStart=/bin/false\n";
    std::fs::write(at.as_path(), ANOTHER_WRITER).expect("the other writer's file");
    let failure: WriteBootUnitsFailure = write(&fixture, &request, true)
        .expect_err("a file another writer left is not replaced unasked");
    assert_eq!(
        failure,
        WriteBootUnitsFailure::Differs {
            path: at.clone()
        }
    );
    assert_eq!(
        std::fs::read_to_string(at.as_path()).expect("the other writer's file stands"),
        ANOTHER_WRITER,
        "the file another writer left stands exactly as it was"
    );
    assert!(
        !absent.exists(),
        "the run that refused wrote {} as well",
        absent.display()
    );
}

/// What:
///  The replacement the person asked for writes this build's text over the bytes another writer left.
/// Why:
///  `--replace` is the one way a hand-edited file is replaced,
///  and the answer says it wrote that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(write(fixture, { ...request, replace: true }, true)).toContain('wrote: ' + at);
/// ```
#[test]
fn a_replacement_asked_for_writes_this_builds_text_over_the_bytes_another_writer_left() {
    let fixture: Fixture = Fixture::new("replace");
    let plan: Vec<InstalledUnitFile> = plan_for(fixture.checkout().as_path());
    let first: &InstalledUnitFile = plan.first().expect("the plan's first file");
    let at: PathBuf = written(&fixture, first.path.as_path());
    std::fs::create_dir_all(at.parent().expect("the file's folder")).expect("the folder");
    std::fs::write(at.as_path(), "[Service]\nExecStart=/bin/false\n").expect("the hand edit");
    let request = WriteBootUnitsRequest {
        checkout: fixture.checkout(),
        print: false,
        replace: true,
    };
    let answer: String = write(&fixture, &request, true).expect("the replacement was asked for");
    assert_eq!(
        std::fs::read_to_string(at.as_path()).expect("the file this run wrote"),
        first.text,
        "the file holds this build's text"
    );
    assert!(
        answer.contains(&format!("wrote: {}", at.display())),
        "the answer names the replaced file: {answer}"
    );
}

/// What:
///  `--print` answers every text of the plan,
///  in the plan's order,
///  and writes no file.
/// Why:
///  a person writing the units by hand on a machine this build cannot reach,
///  or comparing them with what stands,
///  needs the release's own texts and nothing written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = write(fixture, { ...request, print: true }, true);
/// plan.forEach((file) => expect(answer).toContain(file.text));
/// ```
#[test]
fn print_answers_every_text_and_writes_nothing() {
    let fixture: Fixture = Fixture::new("print");
    let request = WriteBootUnitsRequest {
        checkout: fixture.checkout(),
        print: true,
        replace: false,
    };
    let answer: String = write(&fixture, &request, true).expect("the route's own facts");
    let plan: Vec<InstalledUnitFile> = plan_for(fixture.checkout().as_path());
    for file in &plan {
        assert!(
            answer.contains(&file.path.display().to_string()),
            "the answer names {}: {answer}",
            file.path.display()
        );
        assert!(
            answer.contains(&file.text),
            "the answer holds the whole text of {}: {answer}",
            file.path.display()
        );
        assert!(
            !written(&fixture, file.path.as_path()).exists(),
            "{} was not written",
            file.path.display()
        );
    }
    assert!(
        answer.contains("nothing was written"),
        "the answer says nothing was written: {answer}"
    );
}

/// What:
///  A request naming a checkout the record does not hold is refused,
///  with both paths in the sentence.
/// Why:
///  the units' lines name the path the route's record proved,
///  so a text built for another checkout would serve a folder this machine's route does not own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(write(fixture, { ...request, checkout: '/elsewhere' }, true)).toEqual({ kind: 'not-the-recorded-checkout' });
/// ```
#[test]
fn a_checkout_the_record_does_not_name_is_refused() {
    let fixture: Fixture = Fixture::new("other-checkout");
    let asked: PathBuf = fixture.folder.join("elsewhere");
    let request = WriteBootUnitsRequest {
        checkout: asked.clone(),
        print: false,
        replace: false,
    };
    let failure: WriteBootUnitsFailure =
        write(&fixture, &request, true).expect_err("the record names another checkout");
    assert_eq!(
        failure,
        WriteBootUnitsFailure::NotTheRecordedCheckout {
            asked,
            recorded: fixture.checkout(),
        }
    );
    assert!(
        failure.message().contains("Nothing was written"),
        "the refusal says nothing was written: {}",
        failure.message()
    );
}

/// What:
///  A machine with no record is refused,
///  and the refusal names the mode that writes one.
/// Why:
///  the record is what proves the checkout against the kernel,
///  and the repair is one command the sentence names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rm(fixture.record());
/// expect(write(fixture, request, true)).toEqual({ kind: 'no-record' });
/// ```
#[test]
fn a_machine_with_no_record_is_refused() {
    let fixture: Fixture = Fixture::new("no-record");
    std::fs::remove_file(fixture.record()).expect("the fixture record is removed");
    let failure: WriteBootUnitsFailure =
        write(&fixture, &fixture.request(), true).expect_err("nothing records the checkout");
    let WriteBootUnitsFailure::NoRecord {
        path,
    } = &failure
    else {
        panic!("the record's absence, and this was {failure:?}");
    };
    assert_eq!(path, &fixture.record());
    assert!(
        failure.message().contains("record-checkout"),
        "the refusal names the mode that writes the record: {}",
        failure.message()
    );
}

/// What:
///  A plan path outside `/etc/systemd/system` is refused as the build's own defect,
///  and nothing under any other folder is written.
/// Why:
///  the mode writes no file systemd does not read for this route,
///  and a plan that named another folder would be a defect of the build rather
///  than of the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(targetOf('/', '/etc/motd')).toEqual({ kind: 'outside' });
/// ```
#[test]
fn a_plan_path_outside_the_unit_folder_is_refused() {
    let fixture: Fixture = Fixture::new("outside");
    let outside: PathBuf = PathBuf::from("/etc/motd");
    let failure: WriteBootUnitsFailure =
        target_of(fixture.unit_root().as_path(), outside.as_path())
            .expect_err("that path is not this route's folder");
    assert_eq!(
        failure,
        WriteBootUnitsFailure::OutsideTheUnitFolder {
            path: outside.clone()
        }
    );
    assert!(
        failure.message().contains(SYSTEM_UNIT_DIRECTORY),
        "the refusal names the one folder this mode writes: {}",
        failure.message()
    );
    assert_eq!(
        std::fs::read_dir(fixture.unit_root())
            .expect("the fixture's folder")
            .count(),
        0,
        "the refused run wrote nothing under the fixture root"
    );
}

/// What:
///  The reading of the plan's files answers write for a path nothing stands at
///  and stand for one that already holds this build's text,
///  in the plan's order.
/// Why:
///  the read is what decides the whole run before one file is written,
///  so its three answers are held against a fixture folder alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needs = whatEachFileNeeds(root, tail, false); // [{ write }, { stands }]
/// ```
#[test]
fn the_read_answers_write_for_a_missing_file_and_stand_for_this_builds_text() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("write-boot-units-needs");
    let missing: InstalledUnitFile = InstalledUnitFile {
        path: Path::new(SYSTEM_UNIT_DIRECTORY).join("a.service"),
        text: String::from("[Unit]\nDescription=a\n"),
    };
    let standing: InstalledUnitFile = InstalledUnitFile {
        path: Path::new(SYSTEM_UNIT_DIRECTORY).join("b.service"),
        text: String::from("[Unit]\nDescription=b\n"),
    };
    let at: PathBuf =
        target_of(root.as_path(), standing.path.as_path()).expect("a plan path inside the folder");
    write_one(at.as_path(), standing.text.as_str()).expect("the standing file is written");
    let needs: Vec<WhatOneFileNeeds> =
        what_each_file_needs(root.as_path(), &[missing.clone(), standing.clone()], false)
            .expect("one path nothing stands at is written and the other stands");
    assert_eq!(
        needs,
        vec![
            WhatOneFileNeeds::Write {
                path: target_of(root.as_path(), missing.path.as_path())
                    .expect("a plan path inside the folder"),
            },
            WhatOneFileNeeds::Stands {
                path: at,
            },
        ]
    );
}
