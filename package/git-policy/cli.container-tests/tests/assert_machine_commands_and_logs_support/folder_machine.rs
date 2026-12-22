//! A folder-backed stand-in `mvm` that runs the detached scripts written by the Rust port.

use super::shell::{
    CLOSED_PATH, ClosedEnvironment, EXECUTABLE_MODE, ShellFixture,
};
use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackend, GuestBackendKind, guest_backend_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::time::Duration;

/// The guest shared folder every pushed file and guest script names.
const GUEST_SHARED_FOLDER: &str = "/mnt/shared";

/// The verbs the stand-in reads a command's verb from.
const MVM_VERBS: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];

/// The machine every two-call control drives.
pub const MACHINE_NAME: &str = "zh-r1";

/// One folder-backed machine:
/// the host log folder,
/// the guest shared folder and stand-in programs.
pub struct FolderMachineFixture {
    pub shell: ShellFixture,
    pub shared_folder: PathBuf,
    pub log_dir: PathBuf,
    pub programs_folder: PathBuf,
    pub machine_name: String,
}

impl FolderMachineFixture {
    /// Make one machine's folders and its stand-in `hostname` program.
    pub fn new(
        prefix: &str,
        machine_name: &str,
    ) -> Self {
        let shell: ShellFixture = ShellFixture::new(prefix);
        let shared_folder: PathBuf = shell.root().join("shared");
        let log_dir: PathBuf = shell.root().join("logs");
        let programs_folder: PathBuf = shell.root().join("programs");
        fs::create_dir_all(shared_folder.as_path()).expect("shared folder");
        fs::create_dir_all(log_dir.as_path()).expect("host log folder");
        fs::create_dir_all(programs_folder.as_path()).expect("programs folder");
        let hostname_path: PathBuf = programs_folder.join("hostname");
        let hostname_text: String = format!("#!/bin/sh\nprintf '%s\\n' '{machine_name}'\n");
        fs::write(hostname_path.as_path(), hostname_text.as_bytes()).expect("hostname stand-in");
        fs::set_permissions(hostname_path.as_path(), fs::Permissions::from_mode(EXECUTABLE_MODE))
            .expect("hostname stand-in mode");
        return Self {
            shell,
            shared_folder,
            log_dir,
            programs_folder,
            machine_name: machine_name.to_owned(),
        };
    }

    /// The guest facts one call is given.
    pub fn chosen(&self) -> GuestFacts {
        return GuestFacts {
            name: self.machine_name.clone(),
            log_dir: self.log_dir.to_string_lossy().into_owned(),
        };
    }

    /// The libvirt backend whose command needs no root words so it runs in this folder.
    pub fn backend(&self) -> GuestBackend {
        return guest_backend_of(GuestBackendKind::Libvirt);
    }

    /// A fresh runner over this machine's folders.
    pub fn runner(&self) -> FolderMachineRunner {
        return FolderMachineRunner {
            environment: self.shell.environment().clone(),
            shared_folder: self.shared_folder.clone(),
            programs_folder: self.programs_folder.clone(),
        };
    }

    /// The host path of one file inside the machine's shared folder.
    pub fn shared_file(&self, name: &str) -> PathBuf {
        return self.shared_folder.join(name);
    }
}

/// An inert folder-backed `mvm` that maps `/mnt/shared` to a fixture folder.
pub struct FolderMachineRunner {
    environment: ClosedEnvironment,
    shared_folder: PathBuf,
    programs_folder: PathBuf,
}

impl FolderMachineRunner {
    fn in_the_machine(&self, text: &str) -> String {
        let folder_text: String = self.shared_folder.to_string_lossy().into_owned();
        return text.replace(GUEST_SHARED_FOLDER, folder_text.as_str());
    }

    fn push(
        &self,
        args: &[String],
    ) -> CommandOutcome {
        if args.len() < 2 {
            return failure("push needs a source and destination");
        }
        let from: &str = args[args.len() - 2].as_str();
        let Some(name) = Path::new(from).file_name().and_then(OsStr::to_str) else {
            return failure("pushed file has no base name");
        };
        let contents: String = match fs::read_to_string(from) {
            Ok(text) => text,
            Err(error) => return failure(error.to_string().as_str()),
        };
        let target: PathBuf = self.shared_folder.join(name);
        let mapped: String = self.in_the_machine(contents.as_str());
        if let Err(error) = fs::write(target.as_path(), mapped.as_bytes()) {
            return failure(error.to_string().as_str());
        }
        return CommandOutcome {
            status: 0,
            stdout: format!("pushed {from} -> {}\n", target.to_string_lossy()),
            stderr: String::new(),
            timed_out: false,
            problem: None,
        };
    }

    fn exec(
        &self,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome {
        let Some(separator) = args.iter().position(|arg| return arg == "--") else {
            return failure("exec has no -- separator");
        };
        let words: &[String] = &args[separator.saturating_add(1)..];
        if words.is_empty() {
            return failure("exec has no words after --");
        }
        let raw_line: String = if words.len() == 1 {
            words[0].clone()
        } else {
            words
                .iter()
                .map(|word| return shell_quote(word.as_str()))
                .collect::<Vec<String>>()
                .join(" ")
        };
        let line: String = self.in_the_machine(raw_line.as_str());
        let path_text: String = format!(
            "{}:{CLOSED_PATH}",
            self.programs_folder.to_string_lossy()
        );
        let mut command: Command = Command::new(OsStr::new("sh"));
        command.arg("-c").arg(line);
        self.environment.apply(&mut command, path_text.as_str());
        let millis: u64 = u64::try_from(timeout_milliseconds.max(0)).unwrap_or(0);
        let ran: std::io::Result<Output> =
            output_of_within_bound(&mut command, Duration::from_millis(millis));
        return match ran {
            Ok(output) => CommandOutcome {
                status: output.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
                stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
                timed_out: false,
                problem: None,
            },
            Err(error) => failure(error.to_string().as_str()),
        };
    }
}

fn failure(message: &str) -> CommandOutcome {
    return CommandOutcome {
        status: -1,
        stdout: String::new(),
        stderr: message.to_owned(),
        timed_out: false,
        problem: Some(message.to_owned()),
    };
}

impl RemoteMachineProgramRunner for FolderMachineRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        timeout_milliseconds: i64,
    ) -> CommandOutcome {
        if program != "mvm" {
            return failure("the stand-in answers only mvm");
        }
        let verb: &str = args
            .iter()
            .map(String::as_str)
            .find(|word| return MVM_VERBS.contains(word))
            .unwrap_or("");
        return match verb {
            "push" => self.push(args),
            "exec" => self.exec(args, timeout_milliseconds),
            "" => failure("mvm command has no verb"),
            _ => CommandOutcome {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            },
        };
    }
}
