//! What:
//!  Controls for the recorded fallback of `resolve_real_git`:
//!  when `PATH` offers no real Git,
//! the Git the commit service's unit records is used after the `PATH` candidate checks,
//!  with a notice,
//! and otherwise the stop stays and names the record.
//! Why:
//!  The coordinator picked this fallback under the owner's delegation,
//! open to the owner's veto
//!  (`doc/planning/cli-git-no-self-invocation.md`).
//! It must never become a way back to the wrapper,
//!  to a launcher of it,
//! or to a file that is not there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writeUnit(root, { git: join(root, 'real/git') });
//! // expect(resolveRealGit({ path: 'wrapper', serviceUnit })).toMatchObject({ path: join(root, 'real/git') });
//! ```
#![cfg(unix)]

/// The resolver under test and the pieces its results are made of.
use super::{
    Platform,
    RealGitNotFound,
    RecordedGit,
    ResolutionInputs,
    ResolvedGit,
    SearchedCandidate,
    process_resolution_inputs,
    resolve_real_git,
};
use crate::real_git_candidate::CandidateKind;
use crate::test_support::{
    executable,
    fixture,
    remove,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Inputs for a `PATH` that holds only this wrapper,
///  and the folder the record of this worktree's real Git sits in.
/// Why:
///  The fixture file `root/wrapper/git` stands in for the running wrapper,
/// so every control can name it as a record.
///  The folder is the one the service writes its record in
///  (`real_git_record.rs`,
///  `record_folder_below`),
///  and a control that writes no record there leaves the resolver with none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inputs = (root) => ({ platform: 'unix', path: `${root}/wrapper`, ownExecutable: `${root}/wrapper/git`, currentDirectory: root, recordFolder: `${root}/monochromatic-git-policy-cli` });
/// ```
fn only_the_wrapper(root: &Path) -> ResolutionInputs {
    std::fs::create_dir_all(root.join("wrapper")).expect("wrapper directory");
    executable(root.join("wrapper/git").as_path(), b"\x7fELF wrapper");
    return ResolutionInputs {
        platform: Platform::Unix,
        path: root.join("wrapper").into_os_string(),
        path_extensions: OsString::new(),
        current_directory: root.to_path_buf(),
        common_paths: Vec::<PathBuf>::new(),
        own_executable: root.join("wrapper/git"),
        // What: the field that named an earlier release's unit text, which this release no longer looks for; its value is
        //       nothing here whatever the field is called after the unit templates go.
        // Why:  a control of this file is about the record beside the socket, and no unit text is read by it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // serviceUnit: undefined
        // ```
        service_unit: None,
        record_folder: Some(root.join(crate::service_instance::SOCKET_DIRECTORY)),
    };
}

/// What:
///  Write the record of the real Git a worktree's commit service runs,
///  where the service writes it:
///  `root/<the instance's folder>/<instance>.git`,
///  one line and one absolute path,
///  with `root/.git` as the worktree the command runs in.
/// Why:
///  The record is the file the resolver falls back to (`real_git_record.rs`,
///  `written_beside`),
///  named after the instance this worktree's Git directory gives,
///  so the fixture writes that file and not a text of this build's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(root, '.git'), { recursive: true }); writeRecordedGit(recordFile(folder, instanceOf(join(root, '.git'))), git);
/// ```
fn write_the_record(
    root: &Path,
    git: &Path,
) {
    // What: the worktree the command runs in, marked by the `.git` directory the instance is read above.
    // Why:  the resolver finds the record from the directory the command runs in, and no Git can be run to ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(root, '.git'), { recursive: true });
    // ```
    std::fs::create_dir_all(root.join(".git")).expect("a worktree's Git directory");
    let record: PathBuf = the_record_of(root);
    std::fs::create_dir_all(
        record
            .parent()
            .expect("the record sits in the instance's own folder"),
    )
    .expect("the folder this worktree's service files sit in");
    crate::real_git_record::write_recorded_git(record.as_path(), git).expect("the record");
}

/// What:
///  The file the record of this worktree's real Git is written at:
///  the folder this runtime directory carries,
///  and the instance this worktree's Git directory gives.
/// Why:
///  a control that judges the failure names the record's file,
///  so it needs the name the service writes it under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRecordOf = (root) => recordFile(join(root, SOCKET_DIRECTORY), instanceOf(join(root, '.git')));
/// ```
fn the_record_of(root: &Path) -> PathBuf {
    let instance: String = crate::service_instance::instance_of(root.join(".git").as_path());
    let folder: PathBuf = root.join(crate::service_instance::SOCKET_DIRECTORY);
    return crate::real_git_record::record_file(folder.as_path(), instance.as_str());
}

/// A Git that `PATH` does not show,
///  recorded beside the worktree's socket by its commit service,
///  is used with a one-line notice that names the `PATH`,
///  the file,
///  the record and the way to silence it.
#[test]
fn a_recorded_real_git_is_used_with_a_one_line_notice_when_path_has_only_the_wrapper() {
    let root: PathBuf = fixture("fallback-used");
    let resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    std::fs::create_dir(root.join("recorded")).expect("directory");
    executable(root.join("recorded/git").as_path(), b"\x7fELF real");
    write_the_record(root.as_path(), root.join("recorded/git").as_path());
    let resolved: ResolvedGit = resolve_real_git(&resolution).expect("the record is usable");
    assert_eq!(resolved.path, root.join("recorded/git"));
    let notice: String = resolved.notice.expect("a fallback is announced");
    assert_eq!(notice.matches('\n').count(), 1, "{notice}");
    assert!(notice.ends_with('\n'), "{notice}");
    assert!(
        notice.starts_with(
            "monochromatic-git-policy-cli: no real Git follows this wrapper on PATH ("
        ),
        "{notice}"
    );
    for named in [
        root.join("wrapper").display().to_string(),
        root.join("recorded/git").display().to_string(),
        the_record_of(root.as_path()).display().to_string(),
        format!("add {} to the PATH", root.join("recorded").display()),
    ] {
        assert!(notice.contains(named.as_str()), "{named}: {notice}");
    }
    remove(root.as_path());
}

/// What:
///  A record beside the socket of the worktree the command runs in:
///  that record is used,
///  and the notice names the record's file.
/// Why:
///  The record is the one this worktree's own service wrote (`real_git_record.rs`),
///  and it is the only file the fallback reads.
///  The worktree is found from the directory the command ran in,
///  because the record is named after the instance that directory's Git directory gives.
#[test]
fn the_record_beside_the_worktrees_socket_is_the_git_the_fallback_is_given() {
    let root: PathBuf = fixture("fallback-beside-socket");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(worktree.join(".git")).expect("a worktree's Git directory");
    std::fs::create_dir(root.join("beside")).expect("directory");
    executable(root.join("beside/git").as_path(), b"\x7fELF beside");
    let instance: String = crate::service_instance::instance_of(worktree.join(".git").as_path());
    let folder: PathBuf = root.join(crate::service_instance::SOCKET_DIRECTORY);
    std::fs::create_dir_all(folder.as_path()).expect("the instance's folder");
    let record: PathBuf = crate::real_git_record::record_file(folder.as_path(), instance.as_str());
    let mut resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    resolution.record_folder = Some(folder.clone());
    resolution.current_directory = worktree.clone();
    crate::real_git_record::write_recorded_git(record.as_path(), root.join("beside/git").as_path())
        .expect("the record is written");
    let resolved: ResolvedGit = resolve_real_git(&resolution).expect("the record is usable");
    assert_eq!(resolved.path, root.join("beside/git"));
    let notice: String = resolved.notice.expect("a fallback is announced");
    assert!(
        notice.contains(record.display().to_string().as_str()),
        "the notice names the record's file: {notice}"
    );
    remove(root.as_path());
}

/// An unset `PATH` is said in words in the notice,
///  as the failure says it.
#[test]
fn the_notice_names_an_empty_path_in_words() {
    let root: PathBuf = fixture("fallback-empty-path");
    let mut resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    resolution.path = OsString::new();
    std::fs::create_dir(root.join("recorded")).expect("directory");
    executable(root.join("recorded/git").as_path(), b"\x7fELF real");
    write_the_record(root.as_path(), root.join("recorded/git").as_path());
    let notice: String = resolve_real_git(&resolution)
        .expect("usable")
        .notice
        .expect("announced");
    assert!(notice.contains("PATH (empty or unset);"), "{notice}");
    remove(root.as_path());
}

/// A real Git on `PATH` is used as before:
///  the record is not consulted and no notice is made.
#[test]
fn a_real_git_on_path_wins_and_gives_no_notice() {
    let root: PathBuf = fixture("fallback-not-needed");
    let mut resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    std::fs::create_dir(root.join("real")).expect("directory");
    executable(root.join("real/git").as_path(), b"\x7fELF real");
    std::fs::create_dir(root.join("recorded")).expect("directory");
    executable(root.join("recorded/git").as_path(), b"\x7fELF other");
    write_the_record(root.as_path(), root.join("recorded/git").as_path());
    resolution.path = OsString::from(format!(
        "{}:{}",
        root.join("wrapper").display(),
        root.join("real").display()
    ));
    let resolved: ResolvedGit = resolve_real_git(&resolution).expect("PATH has a real Git");
    assert_eq!(
        resolved,
        ResolvedGit {
            path: root.join("real/git"),
            notice: None
        }
    );
    remove(root.as_path());
}

/// No unit file named by the inputs,
///  and a unit file that is not there,
///  and a unit that names no Git,
///  each leave the stop with nothing recorded.
#[test]
fn no_record_keeps_the_stop_and_names_no_record() {
    let root: PathBuf = fixture("fallback-no-record");
    let mut resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    resolution.service_unit = None;
    let without_unit: RealGitNotFound = resolve_real_git(&resolution).expect_err("no unit named");
    assert_eq!(without_unit.recorded, None);
    resolution.service_unit = Some(root.join("unit"));
    let missing_file: RealGitNotFound = resolve_real_git(&resolution).expect_err("no unit file");
    assert_eq!(missing_file.recorded, None);
    std::fs::write(
        root.join("unit"),
        b"[Service]\nExecStart=/bin/service --instance x\n",
    )
    .expect("unit without Git");
    let names_nothing: RealGitNotFound =
        resolve_real_git(&resolution).expect_err("no Git in the unit");
    assert_eq!(names_nothing.recorded, None);
    assert!(
        !names_nothing.to_string().contains("recorded in"),
        "{names_nothing}"
    );
    remove(root.as_path());
}

/// A record that names this wrapper,
///  a link to it,
///  or a launcher with a launch record beside it is refused as a `PATH` candidate is,
///  and the failure names the record and the verdict.
#[test]
fn a_record_naming_the_wrapper_a_link_to_it_or_its_launcher_is_refused() {
    let root: PathBuf = fixture("fallback-wrapper-forms");
    let resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    std::fs::create_dir(root.join("linked")).expect("directory");
    std::os::unix::fs::symlink(root.join("wrapper/git"), root.join("linked/git")).expect("link");
    std::fs::create_dir(root.join("launchers")).expect("directory");
    executable(
        root.join("launchers/monochromatic-git-policy-cli")
            .as_path(),
        b"\x7fELF launcher",
    );
    std::fs::write(
        root.join("launchers/monochromatic-git-policy-cli.launch"),
        b"{\"toolId\":\"cargo:monochromatic-git-policy-cli\",\"lockFile\":\"/l\",\"real\":\"/r\"}",
    )
    .expect("launch record");
    for named in [
        root.join("wrapper/git"),
        root.join("linked/git"),
        root.join("launchers/monochromatic-git-policy-cli"),
    ] {
        write_the_record(root.as_path(), named.as_path());
        let failure: RealGitNotFound =
            resolve_real_git(&resolution).expect_err("the record is refused");
        assert_eq!(
            failure.recorded,
            Some(RecordedGit {
                record_file: the_record_of(root.as_path()),
                candidate: SearchedCandidate {
                    path: named.clone(),
                    kind: CandidateKind::Wrapper
                },
            }),
            "{}",
            named.display()
        );
        let said: String = failure.to_string();
        assert!(
            said.contains(
                format!(
                    "{}: recorded in {} as the Git the commit service starts",
                    named.display(),
                    the_record_of(root.as_path()).display()
                )
                .as_str()
            ),
            "{said}"
        );
    }
    remove(root.as_path());
}

/// A record that names a missing file,
///  a file that is not executable,
///  or a directory is refused as unusable,
///  and a record whose first line is not an absolute path is no record at all.
#[test]
fn a_record_naming_a_missing_or_non_executable_file_is_refused_and_a_relative_one_is_ignored() {
    let root: PathBuf = fixture("fallback-unusable");
    let resolution: ResolutionInputs = only_the_wrapper(root.as_path());
    std::fs::create_dir(root.join("plain")).expect("directory");
    std::fs::write(root.join("plain/git"), b"\x7fELF not executable").expect("plain file");
    for named in [
        root.join("gone/git"),
        root.join("plain/git"),
        root.join("plain"),
    ] {
        write_the_record(root.as_path(), named.as_path());
        let failure: RealGitNotFound =
            resolve_real_git(&resolution).expect_err("the record is refused");
        let recorded: RecordedGit = failure.recorded.expect("the record is named");
        assert_eq!(recorded.candidate.path, named);
        assert_eq!(
            recorded.candidate.kind,
            CandidateKind::Unusable,
            "{}",
            named.display()
        );
    }
    // What: a record whose first line is not an absolute path, which names nothing.
    // Why:  a relative path would name a different file for each directory a command runs in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(theRecordOf(root), 'git\n'); expect(recorded(relative)).toBe(undefined);
    // ```
    std::fs::write(the_record_of(root.as_path()), b"git\n").expect("a record of a relative line");
    assert_eq!(
        resolve_real_git(&resolution)
            .expect_err("relative")
            .recorded,
        None
    );
    remove(root.as_path());
}

/// The inputs of a process look for the unit below an absolute runtime directory only.
#[test]
fn process_inputs_name_the_unit_below_an_absolute_runtime_directory_only() {
    let named = |value: Option<&str>| -> Option<PathBuf> {
        let mut environment: Vec<(OsString, OsString)> = Vec::<(OsString, OsString)>::new();
        if let Some(text) = value {
            environment.push((OsString::from("XDG_RUNTIME_DIR"), OsString::from(text)));
        }
        // The unit is read from the environment alone, so any directory this command was started in answers the same.
        return process_resolution_inputs(
            environment.as_slice(),
            &crate::start_directory::StartDirectory::at(std::path::Path::new("/")),
        )
        .expect("process inputs")
        .service_unit;
    };
    assert_eq!(
        named(Some("/run/user/7")),
        Some(PathBuf::from(
            "/run/user/7/systemd/user/monochromatic-git-policy-cli@.service"
        ))
    );
    assert_eq!(named(None), None);
    assert_eq!(named(Some("")), None);
    assert_eq!(named(Some("run/user/7")), None);
}

/// What:
///  The inputs of a process name the folder a worktree's service keeps its own files in:
///  the runtime directory's folder when one is named,
///  the home's own folder when it is not,
///  and nothing when the two name none or when the named one is relative.
/// Why:
///  The record of a worktree's real Git sits in that folder,
///  and a session with no `XDG_RUNTIME_DIR` keeps its service there too (`service_host_of_a_worktree.rs`),
///  so the folder is read from the same two variables the service's own start reads.
#[test]
fn process_inputs_name_the_record_folder_below_the_runtime_directory_or_the_home() {
    let with_variables = |runtime: Option<&str>, home: Option<&str>| -> Option<PathBuf> {
        let mut environment: Vec<(OsString, OsString)> = Vec::<(OsString, OsString)>::new();
        for (name, value) in [("XDG_RUNTIME_DIR", runtime), ("HOME", home)] {
            if let Some(text) = value {
                environment.push((OsString::from(name), OsString::from(text)));
            }
        }
        return process_resolution_inputs(
            environment.as_slice(),
            &crate::start_directory::StartDirectory::at(std::path::Path::new("/")),
        )
        .expect("process inputs")
        .record_folder;
    };
    assert_eq!(
        with_variables(Some("/run/user/7"), Some("/home/person")),
        Some(PathBuf::from("/run/user/7/monochromatic-git-policy-cli"))
    );
    assert_eq!(
        with_variables(None, Some("/home/person")),
        Some(PathBuf::from(
            "/home/person/.run/monochromatic-git-policy-cli"
        ))
    );
    assert_eq!(
        with_variables(Some(""), Some("/home/person")),
        Some(PathBuf::from(
            "/home/person/.run/monochromatic-git-policy-cli"
        ))
    );
    assert_eq!(with_variables(None, None), None);
    assert_eq!(
        with_variables(Some("run/user/7"), Some("/home/person")),
        None
    );
}
