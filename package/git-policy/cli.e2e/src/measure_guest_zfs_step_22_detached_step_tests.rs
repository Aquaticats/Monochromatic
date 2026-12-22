//! Sidecar tests for the step 22 detached step timeout and missing-log paths.

use super::{
    Step22LogReaders,
    detached_step,
    readers_of_one_run,
};
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend,
    GuestBackendKind,
    guest_backend_of,
};
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;

fn temp_folder() -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    return tempfile::tempdir_in(parent.as_path()).expect("temp folder");
}

struct SilentRunner {
    writes_launch_log: bool,
    home: PathBuf,
    guest: String,
}

impl ProgramRunner for SilentRunner {
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        let folder: PathBuf = PathBuf::from(request.log_directory.as_str());
        fs::create_dir_all(folder.as_path()).expect("log folder");
        let path: PathBuf = folder.join(request.log.as_str());
        let _file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path.as_path())
            .expect("step log opens");
        return Ok(0);
    }

    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        if self.writes_launch_log
            && let Some(last) = request.argument_words.last()
            && last.ends_with(".launch.sh")
        {
            let base: String = PathBuf::from(last.as_str())
                .file_name()
                .expect("launch name")
                .to_string_lossy()
                .into_owned();
            let step_log: String = base
                .strip_suffix(".launch.sh")
                .unwrap_or("")
                .to_owned();
            let shared: PathBuf = self
                .home
                .join(".local/share/mvm/vms")
                .join(self.guest.as_str())
                .join("shared");
            fs::create_dir_all(shared.as_path()).expect("shared folder");
            fs::write(shared.join(step_log), b"DONE=0\n").expect("launch log");
        }
        return Ok(0);
    }

    fn run_visible(
        &mut self,
        _request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        return Ok(0);
    }

    fn run_host(
        &mut self,
        _request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        return Ok(GuestHostCommandOutcome {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        });
    }
}

#[test]
fn readers_are_selected_by_the_backend_folder_rule() {
    let libvirt: GuestBackend = guest_backend_of(GuestBackendKind::Libvirt);
    let ovh: GuestBackend = guest_backend_of(GuestBackendKind::Ovh);
    assert!(matches!(
        readers_of_one_run("/a/home", &libvirt),
        Step22LogReaders::HostShare { .. }
    ));
    assert!(matches!(
        readers_of_one_run("/a/home", &ovh),
        Step22LogReaders::GuestAsking { .. }
    ));
}

#[test]
fn detached_step_refuses_a_zero_finish_bound_and_an_empty_log() {
    let libvirt: GuestBackend = guest_backend_of(GuestBackendKind::Libvirt);
    for writes_log in [true, false] {
        let scratch: tempfile::TempDir = temp_folder();
        let root: PathBuf = scratch.path().to_path_buf();
        let home: PathBuf = root.join("home");
        let log_dir: PathBuf = root.join("logs");
        fs::create_dir_all(log_dir.as_path()).expect("log folder");
        let chosen: GuestChosen = GuestChosen {
            name: String::from("guest-a"),
            log_dir: log_dir.to_string_lossy().into_owned(),
        };
        let old_log: PathBuf = home
            .join(".local/share/mvm/vms/guest-a/shared/guest-crate-build.log");
        fs::create_dir_all(old_log.parent().expect("shared parent")).expect("shared folder");
        fs::write(old_log.as_path(), b"DONE=1\n").expect("old log");
        let mut prepared: PreparedGuests = PreparedGuests::new();
        let mut runner: SilentRunner = SilentRunner {
            writes_launch_log: writes_log,
            home: home.clone(),
            guest: String::from("guest-a"),
        };
        let outcome: Result<String, GuestScriptRefusal> = detached_step(
            &mut runner,
            &mut prepared,
            &libvirt,
            root.join("provider-records").as_path(),
            home.to_string_lossy().as_ref(),
            &chosen,
            "set -eu\ntrue",
            "guest-crate-build.log",
            1_000,
            0,
        );
        let refusal: GuestScriptRefusal = outcome.expect_err("wait refuses");
        assert_eq!(refusal.name(), "GuestDriverError");
        if writes_log {
            assert_eq!(
                refusal.message(),
                "guest-crate-build.log: the guest script did not finish inside 0 ms; see guest-crate-build.log"
            );
        } else {
            assert_eq!(
                refusal.message(),
                "the pulled log guest-crate-build.log holds no text at all; the guest wrote nothing to it, so no step of this run has anything to report and a slow step is not the explanation"
            );
        }
    }
}
