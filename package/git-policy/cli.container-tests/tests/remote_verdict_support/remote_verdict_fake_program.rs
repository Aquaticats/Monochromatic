//! Inert recording gate program backend for the remote verdict tests.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verification_program_command::ProgramCommandOutcome;
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    BuiltImage,
    ClippyToolchain,
    ProgramCommandRequest,
    ProgramContainerBounds,
    PulledBase,
    RemoteGateProgramOperations,
    SyscallProfile,
};

/// Every call the fake gate program recorded,
/// in order.
#[derive(Debug, Default)]
pub struct ProgramCalls {
    pub order: Vec<String>,
    pub syscall_evidence: Vec<PathBuf>,
    pub built_inputs: Vec<(String, PathBuf, String)>,
    pub clippy_crates: Vec<PathBuf>,
    pub commands: Vec<ProgramCommandRequest>,
    pub bounds: Vec<(bool, SyscallProfile)>,
}

/// An inert gate program backend with scripted answers.
pub struct FakeProgram {
    pub calls: Rc<RefCell<ProgramCalls>>,
    pub pid_status: i32,
    pub disk_weights: Vec<String>,
    pub pulled: PulledBase,
    pub profile: SyscallProfile,
    pub base_id: String,
    pub built: BuiltImage,
    pub toolchain: ClippyToolchain,
    pub command_statuses: RefCell<VecDeque<i32>>,
    pub bounds: ProgramContainerBounds,
    /// What the test image's `git --version` answers.
    pub git_answer: ProgramCommandOutcome,
    /// The Git questions asked.
    pub git_questions: RefCell<Vec<ProgramCommandRequest>>,
}

impl Default for FakeProgram {
    fn default() -> Self {
        return Self {
            // The output line was captured from `git --version` in a gate test image on 2026-12-23.
            git_answer: ProgramCommandOutcome {
                status: Some(0),
                signal: None,
                stdout: String::from("git version 2.56.1\n"),
                stderr: String::new(),
            },
            git_questions: RefCell::new(Vec::new()),
            calls: Rc::new(RefCell::new(ProgramCalls::default())),
            pid_status: 0,
            disk_weights: vec![
                String::from("--blkio-weight=10"),
                String::from("--cgroup-conf=io.weight=10"),
            ],
            pulled: PulledBase {
                cachyos_image: String::from("docker.io/cachyos/cachyos-v4:latest"),
            },
            profile: SyscallProfile {
                arguments: vec![
                    String::from("--env"),
                    String::from("CLI_GIT_STATMOUNT_ALLOWED_IN_CONTAINERS=1"),
                ],
                lines: vec![String::from("seccomp profile line")],
            },
            base_id: String::from("sha256:base-id"),
            built: BuiltImage::Built {
                image: String::from("sha256:image-id"),
            },
            toolchain: ClippyToolchain {
                toolchain: String::from("nightly-2026-11-16"),
                sysroot: String::from("/sysroot"),
            },
            command_statuses: RefCell::new(VecDeque::new()),
            bounds: ProgramContainerBounds {
                suite: vec![
                    String::from("--memory=4g"),
                    String::from("--cpus=4"),
                    String::from("--pids-limit=1024"),
                ],
                clippy: vec![
                    String::from("--memory=8g"),
                    String::from("--cpus=4"),
                    String::from("--pids-limit=1024"),
                ],
            },
        };
    }
}

impl RemoteGateProgramOperations for FakeProgram {
    fn pid_namespace_controls(&self) -> Result<i32, RemoteVerdictError> {
        self.calls.borrow_mut().order.push(String::from("pid-controls"));
        return Ok(self.pid_status);
    }

    fn disk_weight_arguments(&self) -> Vec<String> {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("disk-weight-arguments"));
        return self.disk_weights.clone();
    }

    fn container_bounds(
        &self,
        include_disk_weight: bool,
        syscall_profile: &SyscallProfile,
    ) -> ProgramContainerBounds {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("container-bounds"));
        calls
            .bounds
            .push((include_disk_weight, syscall_profile.clone()));
        return self.bounds.clone();
    }

    fn pull_the_base(&self) -> Result<PulledBase, RemoteVerdictError> {
        self.calls.borrow_mut().order.push(String::from("pull-base"));
        return Ok(self.pulled.clone());
    }

    fn syscall_profile(
        &self,
        evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("syscall-profile"));
        calls.syscall_evidence.push(evidence_directory.to_path_buf());
        return Ok(self.profile.clone());
    }

    fn ensure_the_base(
        &self,
        _pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError> {
        self.calls.borrow_mut().order.push(String::from("ensure-base"));
        return Ok(self.base_id.clone());
    }

    fn build_the_test_image(
        &self,
        base: &str,
        context: &Path,
        test_image: &str,
    ) -> Result<BuiltImage, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("build-image"));
        calls.built_inputs.push((
            base.to_string(),
            context.to_path_buf(),
            test_image.to_string(),
        ));
        return Ok(self.built.clone());
    }

    fn gate_clippy_toolchain(
        &self,
        crate_directory: &Path,
    ) -> Result<ClippyToolchain, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("clippy-toolchain"));
        calls.clippy_crates.push(crate_directory.to_path_buf());
        return Ok(self.toolchain.clone());
    }

    fn run_command(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<i32, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("run-command"));
        calls.commands.push(request.clone());
        let status: i32 = self.command_statuses.borrow_mut().pop_front().unwrap_or(0);
        return Ok(status);
    }

    fn run_command_for_answer(
        &self,
        request: &ProgramCommandRequest,
    ) -> Result<ProgramCommandOutcome, RemoteVerdictError> {
        self.calls.borrow_mut().order.push(String::from("git-question"));
        self.git_questions.borrow_mut().push(request.clone());
        return Ok(self.git_answer.clone());
    }
}
