//! Inert recording machine backend for the remote verdict tests.

use std::cell::RefCell;
use std::collections::{
    BTreeMap,
    VecDeque,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
use git_policy_cli_container_tests::remote_machine_destroy::DestroyChoice;
use git_policy_cli_container_tests::remote_ready_program_build::ReadyProgram;
use git_policy_cli_container_tests::remote_ready_program_thread::{
    RunningProgramBuild,
    StartsProgramBuild,
};
use git_policy_cli_container_tests::remote_verdict_checks_machine::{
    ChecksCallEnd,
    ChecksMachineHad,
    ChecksMachineRequest,
    RunningChecks,
};
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_machine_operations::{
    GateMachineDestroy,
    GateScriptRequest,
    HostCommandAnswer,
    HostCommandRequest,
    RemoteGateMachineOperations,
    RemoteGateWatch,
    RunInMachineRequest,
};
use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;

use super::fake_machine_records::{
    CreateRecord,
    FetchRecord,
    PushRecord,
    RunRecord,
    ScriptCall,
};

/// Every call the fake machine recorded,
/// in order.
#[derive(Debug, Default)]
pub struct MachineCalls {
    pub order: Vec<String>,
    pub scripts: Vec<ScriptCall>,
    pub runs: Vec<RunRecord>,
    pub host_commands: Vec<HostCommandRequest>,
    pub copy_tokens: usize,
    pub call_tokens: usize,
    pub creates: Vec<CreateRecord>,
    pub prepares: Vec<(GuestFacts, GuestBackend)>,
    /// The commit each preparation was told to fetch beside itself.
    pub fetched_beside_preparation: Vec<Option<RentedFetchedCommit>>,
    pub fetches: Vec<FetchRecord>,
    pub pushes: Vec<PushRecord>,
    pub destroys: Vec<(GuestFacts, GuestBackend, DestroyChoice)>,
    pub gate_machine_destroys: Vec<(GuestFacts, GuestBackend)>,
    pub kernel_reads: Vec<(GuestFacts, GuestBackend)>,
    pub interrupts: Vec<(GuestFacts, GuestBackend)>,
    pub watch_drops: usize,
    pub destroys_on_interrupt: Vec<bool>,
    pub checks_ended_on_interrupt: Vec<(String, Option<i32>)>,
    pub checks_requests: Vec<ChecksMachineRequest>,
    pub checks_creates: Vec<(CreateRecord, String)>,
    pub program_builds: Vec<(PathBuf, Option<String>)>,
    pub ready_programs: Vec<Option<String>>,
}

struct FakeProgramBuild {
    calls: Rc<RefCell<MachineCalls>>,
    program: ReadyProgram,
}

impl RunningProgramBuild for FakeProgramBuild {
    fn wait(&mut self) -> ReadyProgram {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("program-built"));
        return self.program.clone();
    }
}

struct FakeWatch {
    calls: Rc<RefCell<MachineCalls>>,
}

impl RemoteGateWatch for FakeWatch {
    fn destroy_on_interrupt(
        &self,
        keep_machine: bool,
    ) {
        self.calls
            .borrow_mut()
            .destroys_on_interrupt
            .push(keep_machine);
    }

    fn end_the_checks_on_interrupt(
        &self,
        checks_machine: &str,
        process_group: Option<i32>,
    ) {
        self.calls
            .borrow_mut()
            .checks_ended_on_interrupt
            .push((checks_machine.to_string(), process_group));
    }
}

/// What the stand-in checks call answers.
#[derive(Debug, Clone)]
pub struct FakeChecks {
    pub had: ChecksMachineHad,
    pub end: ChecksCallEnd,
}

struct FakeRunningChecks {
    calls: Rc<RefCell<MachineCalls>>,
    plan: FakeChecks,
}

impl RunningChecks for FakeRunningChecks {
    fn wait_until_the_machine_is_had(&mut self) -> ChecksMachineHad {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("checks-had"));
        return self.plan.had.clone();
    }

    fn wait_until_ended(&mut self) -> ChecksCallEnd {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("checks-ended"));
        return self.plan.end.clone();
    }

    fn stop(&mut self) {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("checks-stopped"));
    }

    fn process_group(&self) -> Option<i32> {
        return Some(4321);
    }
}

impl Drop for FakeWatch {
    fn drop(&mut self) {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("watch-dropped"));
        calls.watch_drops += 1;
    }
}

/// An inert machine backend that records every call and answers scripted values.
pub struct FakeMachine {
    pub calls: Rc<RefCell<MachineCalls>>,
    pub prep_script_text: String,
    pub gate_script_text: String,
    pub checks_script_text: String,
    pub run_statuses: RefCell<VecDeque<i32>>,
    pub pull_files: BTreeMap<String, String>,
    pub pull_write_copy: bool,
    pub pull_status: Option<i32>,
    pub copy_token: String,
    pub call_token: String,
    pub make_made_now: bool,
    pub fetch_ok: bool,
    pub destroy_status: i32,
    pub gate_machine_destroy: GateMachineDestroy,
    pub kernel_release: String,
    /// The checks call a second machine answers with,
    /// or the reason none starts.
    pub checks: Result<FakeChecks, String>,
    /// Whether preparing a machine fails.
    pub prepare_fails: bool,
    pub program: ReadyProgram,
    pub push_status: i32,
}

impl Default for FakeMachine {
    fn default() -> Self {
        return Self {
            calls: Rc::new(RefCell::new(MachineCalls::default())),
            prep_script_text: String::from("fixture-preparation-script"),
            gate_script_text: String::from("fixture-gate-script"),
            checks_script_text: String::from("fixture-checks-script"),
            run_statuses: RefCell::new(VecDeque::new()),
            pull_files: BTreeMap::new(),
            pull_write_copy: true,
            pull_status: None,
            copy_token: String::from("11111111-1111-4111-8111-111111111111"),
            call_token: String::from("9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f"),
            make_made_now: true,
            fetch_ok: true,
            destroy_status: 0,
            gate_machine_destroy: GateMachineDestroy::Destroyed,
            kernel_release: String::from("7.0.0-28-generic"),
            checks: Err(String::from("this stand-in has no second machine")),
            prepare_fails: false,
            program: ReadyProgram::NotBuilt {
                reason: String::from("this stand-in builds no program"),
                build_seconds: 0,
            },
            push_status: 0,
        };
    }
}

impl StartsProgramBuild for FakeMachine {
    fn start_the_program_build(
        &self,
        root: &Path,
        checked_commit: Option<&str>,
    ) -> Box<dyn RunningProgramBuild> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("start-program-build"));
        calls
            .program_builds
            .push((root.to_path_buf(), checked_commit.map(String::from)));
        return Box::new(FakeProgramBuild {
            calls: Rc::clone(&self.calls),
            program: self.program.clone(),
        });
    }
}

impl RemoteGateMachineOperations for FakeMachine {
    fn gate_preparation_script(&self) -> Result<String, RemoteVerdictError> {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("gate-preparation-script"));
        return Ok(self.prep_script_text.clone());
    }

    fn gate_script(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("gate-script"));
        calls.scripts.push(ScriptCall {
            kind: "gate",
            archive_path: request.archive_path.to_string(),
            checks_deadline_seconds: request.checks_deadline_seconds,
            fetched_commit: request.fetched_commit.cloned(),
        });
        calls
            .ready_programs
            .push(request.ready_program.map(String::from));
        return Ok(self.gate_script_text.clone());
    }

    fn checks_script(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("checks-script"));
        calls.scripts.push(ScriptCall {
            kind: "checks",
            archive_path: request.archive_path.to_string(),
            checks_deadline_seconds: request.checks_deadline_seconds,
            fetched_commit: request.fetched_commit.cloned(),
        });
        return Ok(self.checks_script_text.clone());
    }

    fn gate_script_without_checks(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("gate-script-without-checks"));
        calls.scripts.push(ScriptCall {
            kind: "gate-without-checks",
            archive_path: request.archive_path.to_string(),
            checks_deadline_seconds: request.checks_deadline_seconds,
            fetched_commit: request.fetched_commit.cloned(),
        });
        return Ok(String::from("fixture-gate-script-without-checks"));
    }

    fn checks_script_beside_a_gate(
        &self,
        request: &GateScriptRequest<'_>,
    ) -> Result<String, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls
            .order
            .push(String::from("checks-script-beside-a-gate"));
        calls.scripts.push(ScriptCall {
            kind: "checks-beside-a-gate",
            archive_path: request.archive_path.to_string(),
            checks_deadline_seconds: request.checks_deadline_seconds,
            fetched_commit: request.fetched_commit.cloned(),
        });
        return Ok(String::from("fixture-checks-script-beside-a-gate"));
    }

    fn start_the_checks_machine(
        &self,
        request: &ChecksMachineRequest,
    ) -> Result<Box<dyn RunningChecks>, String> {
        self.calls
            .borrow_mut()
            .order
            .push(String::from("start-checks"));
        self.calls
            .borrow_mut()
            .checks_requests
            .push(request.clone());
        let plan: FakeChecks = self.checks.clone()?;
        return Ok(Box::new(FakeRunningChecks {
            calls: Rc::clone(&self.calls),
            plan,
        }));
    }

    fn make_the_checks_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
        gate_machine: &str,
    ) -> Result<bool, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("make-checks-machine"));
        calls.checks_creates.push((
            CreateRecord {
                chosen: chosen.clone(),
                backend: backend.clone(),
                create_words: create_words.to_vec(),
            },
            gate_machine.to_string(),
        ));
        return Ok(self.make_made_now);
    }

    fn run_in_the_machine(
        &self,
        request: &RunInMachineRequest<'_>,
    ) -> Result<i32, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("run-in-the-machine"));
        calls.runs.push(RunRecord {
            chosen: request.chosen.clone(),
            backend: request.backend.clone(),
            script: request.script.to_string(),
            log: request.log.to_string(),
            timeout_milliseconds: request.timeout_milliseconds,
        });
        let status: i32 = self.run_statuses.borrow_mut().pop_front().unwrap_or(0);
        return Ok(status);
    }

    fn host_command(
        &self,
        request: &HostCommandRequest,
    ) -> HostCommandAnswer {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("host-command"));
        calls.host_commands.push(request.clone());
        if request.args.iter().any(|word| return word == "push") {
            return HostCommandAnswer {
                status: self.push_status,
                stdout: String::new(),
                stderr: String::from("no route to the machine\n"),
            };
        }
        if let Some(status) = self.pull_status {
            return HostCommandAnswer {
                status,
                stdout: String::new(),
                stderr: String::new(),
            };
        }
        let source: String = match request.args.iter().rev().nth(1) {
            Some(word) => word.clone(),
            None => String::new(),
        };
        let destination: String = request.args.last().cloned().unwrap_or_default();
        let name: String = basename_posix(source.as_str());
        match self.pull_files.get(&name) {
            Some(content) => {
                if self.pull_write_copy {
                    let _written = fs::write(destination, content);
                }
                return HostCommandAnswer {
                    status: 0,
                    stdout: String::new(),
                    stderr: String::new(),
                };
            }
            None => {
                return HostCommandAnswer {
                    status: 1,
                    stdout: String::new(),
                    stderr: String::from("cat: no such file\n"),
                };
            }
        }
    }

    fn new_copy_token(&self) -> String {
        self.calls.borrow_mut().copy_tokens += 1;
        return self.copy_token.clone();
    }

    fn new_call_token(&self) -> String {
        self.calls.borrow_mut().call_tokens += 1;
        return self.call_token.clone();
    }

    fn make_the_machine_when_none_is_listed(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        create_words: &[String],
    ) -> Result<bool, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("make-machine"));
        calls.creates.push(CreateRecord {
            chosen: chosen.clone(),
            backend: backend.clone(),
            create_words: create_words.to_vec(),
        });
        return Ok(self.make_made_now);
    }

    fn prepare_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        fetched: Option<&RentedFetchedCommit>,
    ) -> Result<(), RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("prepare-machine"));
        calls.fetched_beside_preparation.push(fetched.cloned());
        calls.prepares.push((chosen.clone(), backend.clone()));
        if self.prepare_fails {
            return Err(RemoteVerdictError::plain(String::from(
                "the preparation failed",
            )));
        }
        return Ok(());
    }

    fn fetch_the_commit_in_the_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        fetched: &RentedFetchedCommit,
        call_token: &str,
    ) -> Result<bool, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("fetch-commit"));
        calls.fetches.push(FetchRecord {
            chosen: chosen.clone(),
            backend: backend.clone(),
            fetched: fetched.clone(),
            call_token: call_token.to_string(),
        });
        return Ok(self.fetch_ok);
    }

    fn push_the_gate_snapshot(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        root: &Path,
    ) -> Result<(), RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("push-snapshot"));
        calls.pushes.push(PushRecord {
            chosen: chosen.clone(),
            backend: backend.clone(),
            root: root.to_path_buf(),
        });
        return Ok(());
    }

    fn destroy_the_machines_of_the_round(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
        choice: &DestroyChoice,
    ) -> Result<i32, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("destroy-machines"));
        calls
            .destroys
            .push((chosen.clone(), backend.clone(), choice.clone()));
        return Ok(self.destroy_status);
    }

    fn destroy_the_gate_machine(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<GateMachineDestroy, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("destroy-gate-machine"));
        calls
            .gate_machine_destroys
            .push((chosen.clone(), backend.clone()));
        return Ok(self.gate_machine_destroy.clone());
    }

    fn read_the_machines_kernel_release(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<String, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("read-kernel"));
        calls.kernel_reads.push((chosen.clone(), backend.clone()));
        return Ok(self.kernel_release.clone());
    }

    fn announce_the_machine_on_interrupt(
        &self,
        chosen: &GuestFacts,
        backend: &GuestBackend,
    ) -> Result<Box<dyn RemoteGateWatch>, RemoteVerdictError> {
        let mut calls = self.calls.borrow_mut();
        calls.order.push(String::from("announce-interrupt"));
        calls.interrupts.push((chosen.clone(), backend.clone()));
        let held = Rc::clone(&self.calls);
        return Ok(Box::new(FakeWatch {
            calls: held,
        }));
    }
}
