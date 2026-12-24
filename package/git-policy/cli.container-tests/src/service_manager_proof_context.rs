//! What:
//!  The typed context every proof step runs in:
//!  command runner,
//!  printer,
//!  sleeper,
//!  kept machines,
//!  scratch folder and injected disk-weight settings.
//! Why:
//!  The TypeScript module keeps a module-global `kept` list and prints through `console`;
//!  passing one context makes those effects explicit so tests can
//!  replay fake command records and generated files in disposable folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = []; async function run({ args }) { ... } function inside({ machine, script }) { ... }
//! ```

/// What:
///  `trim_javascript_whitespace` trims both ends of a text by the whitespace set JavaScript's `trim` uses.
///  Its sibling `str::trim` follows Unicode's White_Space property and would keep or drop different characters.
/// Why:
///  the proof's printed answers are read with the same trimming its TypeScript form used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = text.trim();
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// What:
///  `CommandOutcome` is one finished command's exit status and captured streams,
///  `ProofCommandRunner` starts one program,
///  and `invoke_bounded_command` applies the allow-failure rule.
///  Their sibling `std::process::Command::output` would neither know the seam nor bound the wait.
/// Why:
///  every proof step runs its podman commands through the same seam,
///  real in production and scripted in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await invokeBoundedCommand({ runner, program, args, deadlineMilliseconds, allowFailure });
/// ```
use crate::service_manager_proof_command_runner::{
    CommandOutcome,
    ProofCommandRunner,
    invoke_bounded_command,
};
/// What:
///  `COMMAND_CEILING_MILLISECONDS` bounds one bounded command,
///  `CONTAINER_RUNTIME_DIRECTORY` and `CONTAINER_USER` name the account paths inside a proof container,
///  and `EXEC_ATTEMPTS` and `EXEC_RETRY_PAUSE_MILLISECONDS` size the `podman exec` retry.
///  Their sibling typing the numbers here would drift from the scripts that spell them.
/// Why:
///  every container command the context starts carries that bound and retries that refusal that many times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandCeilingMilliseconds = 120_000;
/// ```
use crate::service_manager_proof_constants::{
    COMMAND_CEILING_MILLISECONDS,
    CONTAINER_RUNTIME_DIRECTORY,
    CONTAINER_USER,
    EXEC_ATTEMPTS,
    EXEC_RETRY_PAUSE_MILLISECONDS,
};
/// What:
///  `ServiceManagerProofError` is the refusal sentence the proof throws when a step cannot go on.
///  Its sibling a bare `String` would lose the class name the captured outcomes compare.
/// Why:
///  every context method returns it,
///  so a failed command or missing folder reaches the caller typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `ContainerIdentity` names a container's process and clock readings,
///  `KeptMachine` is a started container and its identity file,
///  `Machine` names one container and `RunAnswer` is one trimmed command answer.
///  Their sibling plain tuples would let a podman command and an answer swap places unnoticed.
/// Why:
///  the context starts machines as `KeptMachine`,
///  hands `Machine` to each step and reads answers as `RunAnswer`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
use crate::service_manager_proof_machine_types::{
    ContainerIdentity,
    KeptMachine,
    Machine,
    RunAnswer,
};
/// What:
///  `BTreeMap` is a sorted string-to-string map,
///  used for the injected disk-weight environment.
///  Its sibling `HashMap` would give the environment no stable order.
/// Why:
///  the context keeps an optional complete environment as one ordered value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string> = {};
/// ```
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path and `PathBuf` an owned growable one.
///  Their sibling `String` would lose the platform's path rules.
/// Why:
///  the scratch folder is kept as an owned path while borrowed paths reach the filesystem calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchBase = join(mkdtempSync(join(tmpdir(), 'proof-')), 'fixture');
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Duration` is a span of time,
///  `SystemTime` is a wall-clock instant and `UNIX_EPOCH` is its zero point.
///  Their sibling a bare millisecond number would not say which clock is meant.
/// Why:
///  the context sleeps for a duration and computes the container name's epoch seconds from the wall clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  `ProofPrinter` receives the proof's printed report and diagnostic lines.
/// Why:
///  Binary runs print to the terminal and tests capture the exact lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProofPrinter = { line(text: string): void; error(text: string): void };
/// ```
pub trait ProofPrinter {
    /// Print one ordinary report line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(text);
    /// ```
    fn line(
        &mut self,
        text: &str,
    );
    /// Print one diagnostic error line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(text);
    /// ```
    fn error(
        &mut self,
        text: &str,
    );
}

/// What:
///  `StandardPrinter` writes report lines to standard output and errors to standard error.
/// Why:
///  The runnable proof commands keep the TypeScript console contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(text); console.error(text);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct StandardPrinter;

/// What:
///  `impl ProofPrinter for StandardPrinter` makes the terminal printer usable behind the trait object.
/// Why:
///  the context takes a `Box<dyn ProofPrinter>`,
///  terminal writer in production and recorder in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StandardPrinter implements ProofPrinter { ... }
/// ```
impl ProofPrinter for StandardPrinter {
    /// Print to standard output.
    fn line(
        &mut self,
        text: &str,
    ) {
        println!("{text}");
    }

    /// Print to standard error.
    fn error(
        &mut self,
        text: &str,
    ) {
        eprintln!("{text}");
    }
}

/// What:
///  `ProofSleeper` waits between bounded attempts and desktop reads.
/// Why:
///  Tests inject a recorder so a retry or planted-reload wait runs without spending wall time or adding host load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProofSleeper = { sleep(milliseconds: number): Promise<void> };
/// ```
pub trait ProofSleeper {
    /// Wait for one duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await new Promise((resolve) => setTimeout(resolve, milliseconds));
    /// ```
    fn sleep(
        &mut self,
        duration: Duration,
    );
}

/// What:
///  `SystemSleeper` waits with the host thread sleep.
/// Why:
///  Production keeps the TypeScript pause durations between retries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemSleeper;

/// What:
///  `impl ProofSleeper for SystemSleeper` makes the host thread sleep usable behind the trait object.
/// Why:
///  the context takes a `Box<dyn ProofSleeper>`,
///  host sleep in production and a recorder in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SystemSleeper implements ProofSleeper { ... }
/// ```
impl ProofSleeper for SystemSleeper {
    /// Sleep the requested duration.
    fn sleep(
        &mut self,
        duration: Duration,
    ) {
        std::thread::sleep(duration);
    }
}

/// What:
///  `ProofContextSetup` carries the effect-free settings of one proof context.
/// Why:
///  Grouping the scratch folder,
///  container identity and injected environment keeps the constructor small and the test setup readable.
pub struct ProofContextSetup {
    /// Disposable folder holding machine identity files.
    pub scratch_base: PathBuf,
    /// Process and clock readings used to build the container name.
    pub identity: ContainerIdentity,
    /// Whether the run was asked to keep its containers for diagnosis.
    pub keep_containers: bool,
    /// Injected environment for shared disk-weight arguments;
    /// absent reads the process.
    pub disk_weight_environment: Option<BTreeMap<String, String>>,
}

/// What:
///  `ProofContext` owns every effect a proof run makes.
/// Why:
///  The TypeScript wrote through module globals and child processes;
///  one explicit context makes each run independent and testable.
pub struct ProofContext {
    /// The program runner,
    /// real or scripted.
    runner: Box<dyn ProofCommandRunner>,
    /// Where report and error lines go.
    printer: Box<dyn ProofPrinter>,
    /// How waits are made.
    sleeper: Box<dyn ProofSleeper>,
    /// Every started machine not removed yet.
    kept: Vec<KeptMachine>,
    /// Disposable folder holding machine identity files.
    scratch_base: PathBuf,
    /// Process and clock readings used to build the container name.
    identity: ContainerIdentity,
    /// Whether the run was asked to keep its containers for diagnosis.
    keep_containers: bool,
    /// Injected environment for shared disk-weight arguments;
    /// absent reads the process.
    disk_weight_environment: Option<BTreeMap<String, String>>,
}

/// What:
///  `unix_epoch_seconds_now` reads the current whole Unix epoch seconds.
/// Why:
///  The TypeScript container name uses `Math.trunc(Date.now() / 1000)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.trunc(Date.now() / 1000);
/// ```
pub fn unix_epoch_seconds_now() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => return duration.as_secs(),
        Err(_error) => return 0,
    }
}

/// What:
///  `impl ProofContext` holds the context's setup,
///  command running,
///  container lifetime and scratch-file methods.
/// Why:
///  every proof step receives one context and asks it for these effects,
///  so a test can replay them without a container or bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProofContext { ... }
/// ```
impl ProofContext {
    /// What:
    ///  `new` builds a context from injected parts.
    /// Why:
    ///  Production and tests hand in their own runner,
    ///  printer,
    ///  sleeper,
    ///  scratch folder and identity readings.
    pub fn new(
        runner: Box<dyn ProofCommandRunner>,
        printer: Box<dyn ProofPrinter>,
        sleeper: Box<dyn ProofSleeper>,
        setup: ProofContextSetup,
    ) -> Self {
        return Self {
            runner,
            printer,
            sleeper,
            kept: Vec::new(),
            scratch_base: setup.scratch_base,
            identity: setup.identity,
            keep_containers: setup.keep_containers,
            disk_weight_environment: setup.disk_weight_environment,
        };
    }

    /// What:
    ///  `production_identity` reads this process id and wall clock for a run started by hand.
    /// Why:
    ///  The two readings make a container name unique to the run as TypeScript did.
    pub fn production_identity() -> ContainerIdentity {
        return ContainerIdentity {
            pid: std::process::id(),
            epoch_seconds: unix_epoch_seconds_now(),
        };
    }

    /// Print one report line.
    pub fn line(
        &mut self,
        text: &str,
    ) {
        self.printer.line(text);
    }

    /// Print one diagnostic error line.
    pub fn error(
        &mut self,
        text: &str,
    ) {
        self.printer.error(text);
    }

    /// Borrow the kept machines for inspection after a step.
    pub fn kept(&self) -> &[KeptMachine] {
        return &self.kept;
    }

    /// Return the injected container identity.
    pub fn identity(&self) -> ContainerIdentity {
        return self.identity;
    }

    /// Return the scratch folder identity files are written under.
    pub fn scratch_base(&self) -> &Path {
        return self.scratch_base.as_path();
    }

    /// Return the disk-weight environment injection,
    /// if any.
    pub fn disk_weight_environment(&self) -> Option<&BTreeMap<String, String>> {
        return self.disk_weight_environment.as_ref();
    }

    /// Record one started machine for cleanup.
    pub(crate) fn keep(
        &mut self,
        machine: Machine,
        identity: PathBuf,
    ) {
        self.kept.push(KeptMachine {
            machine,
            identity,
        });
    }

    /// Wait through the injected sleeper.
    pub fn sleep(
        &mut self,
        duration: Duration,
    ) {
        self.sleeper.sleep(duration);
    }

    /// What:
    ///  `run` runs one complete argument array without a shell and trims its output.
    /// Why:
    ///  Every `podman` call of the proof goes through this one entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function run({ args }) { const [command] = args; if (command === undefined) throw ...; const outcome = await runCommand({ command, args: args.slice(1), capture: true, deadlineMilliseconds: 900_000 }); return { status: outcome.status ?? 1, stdout: outcome.stdout.trim() }; }
    /// ```
    pub fn run(
        &mut self,
        args: &[String],
    ) -> Result<RunAnswer, ServiceManagerProofError> {
        let program: &str = match args.first() {
            Some(value) => value.as_str(),
            None => {
                return Err(ServiceManagerProofError::new(
                    "a command needs a program to run",
                ));
            }
        };
        let arguments: &[String] = &args[1..];
        let outcome: CommandOutcome = invoke_bounded_command(
            self.runner.as_mut(),
            program,
            arguments,
            COMMAND_CEILING_MILLISECONDS,
            false,
        )?;
        let status: i32 = outcome.status.unwrap_or(1);
        let stdout: String = trim_javascript_whitespace(outcome.stdout.as_str()).to_owned();
        return Ok(RunAnswer {
            status,
            stdout,
        });
    }

    /// What:
    ///  `inside` runs one script inside the machine under its isolated manager environment.
    /// Why:
    ///  The wrapper proof must reach only this container's manager and user.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inside({ machine, script }) // podman exec --user=0 --env=XDG_RUNTIME_DIR=... --env=HOME=/root --env=DBUS_SESSION_BUS_ADDRESS=... container /bin/sh -ec script
    /// ```
    pub fn inside(
        &mut self,
        machine: &Machine,
        script: &str,
    ) -> Result<String, ServiceManagerProofError> {
        let args: Vec<String> = inside_arguments(machine.container.as_str(), script);
        let mut attempt: u64 = 0;
        loop {
            match self.run(args.as_slice()) {
                Ok(answer) => return Ok(answer.stdout),
                Err(error) => {
                    let can_retry: bool =
                        is_transport_failure(error.message()) && attempt + 1 < EXEC_ATTEMPTS;
                    if !can_retry {
                        return Err(error);
                    }
                    self.sleeper
                        .sleep(Duration::from_millis(EXEC_RETRY_PAUSE_MILLISECONDS));
                    attempt += 1;
                }
            }
        }
    }

    /// What:
    ///  `asked_or_nothing` runs one script and answers empty text when the machine cannot be asked.
    /// Why:
    ///  A manager that is still starting is a state to wait out rather than an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { return await inside({ machine, script }); } catch (error) { if (error instanceof NativeVerificationError) return ''; throw error; }
    /// ```
    pub fn asked_or_nothing(
        &mut self,
        machine: &Machine,
        script: &str,
    ) -> String {
        return self.inside(machine, script).unwrap_or_default();
    }

    /// What:
    ///  `stop_machine` removes one machine's container and its identity file.
    /// Why:
    ///  A container whose init is a system manager does not end with the client
    ///  that started it,
    ///  so it is ended by name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await stopMachine({ machine, identity });
    /// ```
    pub fn stop_machine(
        &mut self,
        machine: &Machine,
        identity: &Path,
    ) -> Result<(), ServiceManagerProofError> {
        let arguments: Vec<String> = vec![
            String::from("rm"),
            String::from("--force"),
            machine.container.clone(),
        ];
        let outcome: CommandOutcome = invoke_bounded_command(
            self.runner.as_mut(),
            "podman",
            arguments.as_slice(),
            COMMAND_CEILING_MILLISECONDS,
            true,
        )?;
        let status: i32 = outcome.status.unwrap_or(1);
        if status != 0 {
            let stderr: &str = trim_javascript_whitespace(outcome.stderr.as_str());
            self.printer.error(
                format!(
                    "the container {} could not be removed: {stderr}",
                    machine.container
                )
                .as_str(),
            );
        }
        match std::fs::remove_file(identity) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(ServiceManagerProofError::new(error.to_string())),
        }
        return Ok(());
    }

    /// What:
    ///  `remove_kept_machines` removes every machine this run started,
    ///  or reports each kept one.
    /// Why:
    ///  A failing proof must not leave a container holding a manager and its units.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await removeKeptMachines();
    /// ```
    pub fn remove_kept_machines(&mut self) -> Result<(), ServiceManagerProofError> {
        let held: Vec<KeptMachine> = std::mem::take(&mut self.kept);
        if self.keep_containers {
            for item in held {
                self.printer.line(
                    format!("machine {} was kept for diagnosis", item.machine.container).as_str(),
                );
            }
            return Ok(());
        }
        let mut first_error: Option<ServiceManagerProofError> = None;
        for item in held {
            if let Err(error) = self.stop_machine(&item.machine, item.identity.as_path())
                && first_error.is_none()
            {
                first_error = Some(error);
            }
        }
        return match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        };
    }
}

/// What:
///  `inside_arguments` builds the exact `podman exec` argument array for one script.
/// Why:
///  The environment flags and container user are command words the capture records preserve byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['podman', 'exec', `--user=${containerUser}`, `--env=XDG_RUNTIME_DIR=${containerRuntimeDirectory}`, '--env=HOME=/root', `--env=DBUS_SESSION_BUS_ADDRESS=unix:path=${containerRuntimeDirectory}/bus`, machine.container, '/bin/sh', '-ec', script]
/// ```
pub fn inside_arguments(
    container: &str,
    script: &str,
) -> Vec<String> {
    return vec![
        String::from("podman"),
        String::from("exec"),
        format!("--user={CONTAINER_USER}"),
        format!("--env=XDG_RUNTIME_DIR={CONTAINER_RUNTIME_DIRECTORY}"),
        String::from("--env=HOME=/root"),
        format!("--env=DBUS_SESSION_BUS_ADDRESS=unix:path={CONTAINER_RUNTIME_DIRECTORY}/bus"),
        container.to_owned(),
        String::from("/bin/sh"),
        String::from("-ec"),
        script.to_owned(),
    ];
}

/// What:
///  `is_transport_failure` says whether a podman refusal says nothing about the wrapper.
/// Why:
///  The fixture retries only a container-runtime refusal and never repeats a script that ran and failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const phrases = ['can only create exec sessions', 'timed out waiting for file', 'container state improper', 'no container with name or ID', 'A dependency job for desktop-probe.target failed']; return phrases.some((phrase) => message.includes(phrase));
/// ```
pub fn is_transport_failure(message: &str) -> bool {
    let phrases: [&str; 5] = [
        "can only create exec sessions",
        "timed out waiting for file",
        "container state improper",
        "no container with name or ID",
        "A dependency job for desktop-probe.target failed",
    ];
    for phrase in phrases {
        if message.contains(phrase) {
            return true;
        }
    }
    return false;
}
