//! Inert recording gate program backend for the remote verdict tests.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;
use std::sync::Arc;

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    BuiltImage,
    ClippyToolchain,
    ProgramCommandRequest,
    ProgramContainerBounds,
    PulledBase,
    RemoteGateProgramOperations,
    SyscallProfile,
};
use git_policy_cli_container_tests::remote_verdict_stages::{
    StageAnswer,
    StageEnd,
    StageJob,
};
use git_policy_cli_container_tests::remote_verification_program_command::ProgramCommandOutcome;

/// What a test says one stage does:
/// called on the stage's own thread with `controls`,
/// `suite` or `clippy`.
pub type StageScript = Arc<dyn Fn(&'static str) -> StageAnswer + Send + Sync>;

/// A stand-in stage's answer with one second on its clock.
pub fn answered(
    end: StageEnd,
    stdout: &str,
    stderr: &str,
    milliseconds: i64,
) -> StageAnswer {
    return StageAnswer {
        end,
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
        milliseconds,
    };
}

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
    /// What the test image's `cargo nextest list` answers,
    /// a stand-in for a two-test image.
    pub suite_list_answer: ProgramCommandOutcome,
    /// The Git questions asked.
    pub git_questions: RefCell<Vec<ProgramCommandRequest>>,
    /// Replaces the default stages,
    /// which end at once with the statuses above.
    pub stages: Option<StageScript>,
    /// Called while the test image is being built.
    pub while_building: Option<Box<dyn Fn()>>,
    /// The memory this stand-in machine says it holds.
    pub memory: Option<u64>,
    /// The toolchain refusal,
    /// when the toolchain cannot be read.
    pub toolchain_refusal: Option<String>,
    /// The base pull's refusal,
    /// when the pull fails.
    pub pull_refusal: Option<String>,
    /// The derived base's refusal,
    /// when it cannot be made.
    pub base_refusal: Option<String>,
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
            suite_list_answer: ProgramCommandOutcome {
                status: Some(0),
                signal: None,
                stdout: String::from(
                    "{\"rust-suites\":{\"a\":{\"testcases\":{\"alpha::one\":{\"ignored\":false,\"filter-match\":{\"status\":\"matches\"}},\"beta::two\":{\"ignored\":false,\"filter-match\":{\"status\":\"matches\"}}}}}}",
                ),
                stderr: String::new(),
            },
            git_questions: RefCell::new(Vec::new()),
            stages: None,
            while_building: None,
            memory: Some(32 << 30),
            toolchain_refusal: None,
            pull_refusal: None,
            base_refusal: None,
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
                suite_memory: String::from("4g"),
                clippy_memory: String::from("8g"),
            },
        };
    }
}

impl RemoteGateProgramOperations for FakeProgram {
    fn pid_namespace_controls_job(&self) -> StageJob {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("pid-controls-job"));
        let status: i32 = self.pid_status;
        let script: Option<StageScript> = self.stages.clone();
        return Box::new(move || {
            return match script {
                Some(stage) => stage("controls"),
                None => answered(StageEnd::Status(status), "", "", 1_000),
            };
        });
    }

    fn container_job(
        &self,
        request: ProgramCommandRequest,
    ) -> StageJob {
        let role: &'static str = if request
            .args
            .iter()
            .any(|word| return word.ends_with("-suite"))
        {
            "suite"
        } else {
            "clippy"
        };
        let mut calls = self.calls.borrow_mut();
        calls.order.push(format!("{role}-job"));
        calls.commands.push(request);
        let status: i32 = self.command_statuses.borrow_mut().pop_front().unwrap_or(0);
        let script: Option<StageScript> = self.stages.clone();
        return Box::new(move || {
            return match script {
                Some(stage) => stage(role),
                None => answered(StageEnd::Status(status), "", "", 1_000),
            };
        });
    }

    fn machine_memory_bytes(&self) -> Option<u64> {
        return self.memory;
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
        self.calls
            .borrow_mut()
            .order
            .push(String::from("pull-base"));
        if let Some(sentence) = &self.pull_refusal {
            return Err(RemoteVerdictError::verification(sentence.clone()));
        }
        return Ok(self.pulled.clone());
    }

    fn syscall_profile(
        &self,
        evidence_directory: &Path,
    ) -> Result<SyscallProfile, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("syscall-profile"));
        calls
            .syscall_evidence
            .push(evidence_directory.to_path_buf());
        return Ok(self.profile.clone());
    }

    fn ensure_the_base(
        &self,
        _pulled: &PulledBase,
    ) -> Result<String, RemoteVerdictError> {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("ensure-base"));
        if let Some(sentence) = &self.base_refusal {
            return Err(RemoteVerdictError::verification(sentence.clone()));
        }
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
        if let Some(meanwhile) = &self.while_building {
            meanwhile();
        }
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
        if let Some(sentence) = &self.toolchain_refusal {
            return Err(RemoteVerdictError::verification(sentence.clone()));
        }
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
        let is_list: bool = request.args.iter().any(|word| return word == "list");
        if is_list {
            self.calls
                .borrow_mut()
                .order
                .push(String::from("suite-list-question"));
            return Ok(self.suite_list_answer.clone());
        }
        self.calls
            .borrow_mut()
            .order
            .push(String::from("git-question"));
        self.git_questions.borrow_mut().push(request.clone());
        return Ok(self.git_answer.clone());
    }

    fn image_still_exists(
        &self,
        _image: &str,
    ) -> Result<bool, RemoteVerdictError> {
        return Ok(true);
    }
}
