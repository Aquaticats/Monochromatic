//! What:
//!  The typed command seam for the rented branch check:
//!  Git queries,
//!  rented task actions,
//!  backend prefix listings and landing commands.
//! Why:
//!  The TypeScript branch check accepts injected runners for tests
//!  and otherwise starts programs through the gate's bounded runner.
//!  Rust tests inject native stand-ins with no shell or Node fixture program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
//! ```

/// Import the bounded one-shot runner of the shared process library.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the existing outcome record shape used by the gate runner.
pub use crate::release_smoke_running_a_command::CommandOutcome;
/// Import the backend record and kind spelling.
use crate::guest_options_backend::{
    GuestBackend,
    kind_word,
};
/// Import the shared host-command timeout.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import the task argument builder.
use crate::remote_branch_task::rented_task_args;
/// Import the existing commit source library's Git program and deadline.
use crate::rented_commit_git_query::{
    GIT_DEADLINE_MILLISECONDS as COMMIT_GIT_DEADLINE_MILLISECONDS,
    GIT_PROGRAM,
};
/// Import ordered environment storage.
use std::collections::BTreeMap;
/// Import the process builder and status handling.
use std::process::{
    Command,
    Stdio,
};
/// Import the open file handed to the landing command as its standard input.
use std::fs::File;
/// Import the deadline span type.
use std::time::Duration;

/// The program word that starts the landing script.
pub const NODE_PROGRAM: &str = "node";

/// The program word that builds and runs the branch worktree's rented-machine program.
pub const CARGO_PROGRAM: &str = "cargo";

/// Milliseconds one rented task call may take.
pub const RENTED_TASK_DEADLINE_MILLISECONDS: u64 = 10_800_000;

/// Milliseconds one landing command may take.
pub const LANDING_DEADLINE_MILLISECONDS: u64 = 10_800_000;

/// What:
///  `BranchEnvironment` holds the variables passed to one child command.
///  Its sibling `Vec<(String, String)>` would allow duplicate names.
/// Why:
///  Tests build isolated environments without mutating the process,
///  and production copies the process environment once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchEnvironment = NodeJS.ProcessEnv;
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BranchEnvironment {
    /// What:
    ///  `variables` maps each variable name to its value.
    ///  Its sibling `HashMap` has no stable iteration order.
    /// Why:
    ///  command construction sets variables deterministically and tests compare records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const env: Record<string, string> = {};
    /// ```
    variables: BTreeMap<String, String>,
}

/// Construction and lookup of a branch command environment.
impl BranchEnvironment {
    /// What:
    ///  `empty` builds an environment with no variables.
    /// Why:
    ///  tests start from an empty map and add only the variables a case names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {};
    /// ```
    pub fn empty() -> Self {
        // What: `BTreeMap::new` makes an empty ordered map.
        // Why:  the struct owns the variables it will pass to a child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { variables: new Map() };
        // ```
        return Self {
            variables: BTreeMap::new(),
        };
    }

    /// What:
    ///  `from_pairs` builds an environment from borrowed name and value pairs.
    /// Why:
    ///  production reads the process environment and tests pass fixed maps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.fromEntries(pairs);
    /// ```
    pub fn from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        // What: `into_iter` visits each owned pair once.
        // Why:  the loop copies each pair into the ordered map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const env = {};
        // for (const [k, v] of pairs) env[k] = v;
        // ```
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in pairs {
            map.insert(name, value);
        }
        return Self {
            variables: map,
        };
    }

    /// What:
    ///  `from_process` copies this process's environment variables.
    /// Why:
    ///  the production CLI inherits the environment as TypeScript `process.env` does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { ...process.env };
    /// ```
    pub fn from_process() -> Self {
        // What: `env::vars` yields the current process's name and value pairs.
        // Why:  production children inherit the caller's environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ...process.env };
        // ```
        return Self::from_pairs(std::env::vars());
    }

    /// What:
    ///  `insert` stores one variable and returns nothing.
    /// Why:
    ///  callers add promptless or backend settings for one child only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// env[name] = value;
    /// ```
    pub fn insert(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) {
        // What: `insert` places the owned name and value into the map.
        // Why:  later child setup iterates every stored variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.variables.set(name, value);
        // ```
        self.variables.insert(name.into(), value.into());
    }

    /// What:
    ///  `get` borrows one variable value by name.
    /// Why:
    ///  tests and production read the backend variable without copying the map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// env[name];
    /// ```
    pub fn get(
        &self,
        name: &str,
    ) -> Option<&str> {
        // What: `get` borrows the stored value as a `&str`.
        // Why:  the map stays owned by the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.variables[name];
        // ```
        return self.variables.get(name).map(|value| return value.as_str());
    }

    /// What:
    ///  `iter` yields every stored variable pair in name order.
    /// Why:
    ///  child commands receive every variable the environment holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Object.entries(env);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        // What: `iter` borrows each key and value from the ordered map.
        // Why:  no allocation is needed to apply the variables to a child.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Object.entries(this.variables);
        // ```
        return self
            .variables
            .iter()
            .map(|(name, value)| return (name.as_str(), value.as_str()));
    }
}

/// The machine slot a rented action runs on.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum MachineSlot {
    /// The lint machine slot.
    R1,
    /// The test machine slot.
    R2,
}

/// The TypeScript spelling of one machine slot.
impl MachineSlot {
    /// What:
    ///  `word` returns `r1` or `r2`.
    /// Why:
    ///  printed step lines and log names use this word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// slot;
    /// ```
    pub fn word(self) -> &'static str {
        // What: `match self` maps each closed variant to its printed word.
        // Why:  one place owns both spellings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self === 'r1' ? 'r1' : 'r2';
        // ```
        match self {
            MachineSlot::R1 => {
                return "r1";
            }
            MachineSlot::R2 => {
                return "r2";
            }
        }
    }
}

/// One rented task call request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RentedTaskRequest {
    /// The branch worktree where the rented machine script stands.
    pub worktree: String,
    /// The backend every command names.
    pub backend: GuestBackend,
    /// The action word such as `check` or `test:binary`.
    pub action: String,
    /// The machine slot.
    pub slot: MachineSlot,
    /// The prefixed machine name.
    pub machine: String,
    /// The filter words the action takes.
    pub filter_words: Vec<String>,
    /// The environment the call runs with.
    pub environment: BranchEnvironment,
}

/// One backend prefix listing request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrefixListingRequest {
    /// The two-letter prefix and hyphen.
    pub prefix: String,
    /// The main checkout the command runs in.
    pub repository_root: String,
    /// The backend whose words and variable the listing uses.
    pub backend: GuestBackend,
    /// The environment the listing runs with.
    pub environment: BranchEnvironment,
}

/// One landing command request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LandingCommandRequest {
    /// The program word to start.
    pub program: String,
    /// The program arguments after its name.
    pub args: Vec<String>,
    /// The landing settings file,
    /// which the command reads from its standard input.
    pub settings_path: String,
    /// The main checkout the command runs in.
    pub cwd: String,
    /// The environment the command runs with.
    pub environment: BranchEnvironment,
}

/// What:
///  `RemoteBranchCommands` is the typed seam for everything the branch check starts.
///  Its siblings would be free function injection per call or a command-as-data runner.
/// Why:
///  tests replace external backend calls and landing commands with native stand-ins,
///  and production keeps one bounded program runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Commands {
///   runTask(request): Promise<GateCommandOutcome>;
///   runLanding(request): Promise<GateCommandOutcome>;
///   git(root, args, env): Promise<GateCommandOutcome>;
/// }
/// ```
pub trait RemoteBranchCommands {
    /// Run one Git command in a worktree.
    fn git(
        &self,
        root: &str,
        args: &[&str],
        environment: &BranchEnvironment,
    ) -> CommandOutcome;

    /// Run one rented task action through the branch worktree's script.
    fn rented_task(
        &self,
        request: &RentedTaskRequest,
    ) -> Result<CommandOutcome, RemoteBranchError>;

    /// List one round prefix through the resolved backend.
    fn list_prefix(
        &self,
        request: &PrefixListingRequest,
    ) -> CommandOutcome;

    /// Run one landing command.
    fn landing(
        &self,
        request: &LandingCommandRequest,
    ) -> Result<CommandOutcome, RemoteBranchError>;
}

/// Run one program directly with a deadline and captured output.
pub fn run_bounded_command(
    program: &str,
    args: &[String],
    cwd: &str,
    environment: &BranchEnvironment,
    deadline_milliseconds: u64,
) -> CommandOutcome {
    return run_bounded_command_reading(
        program,
        args,
        cwd,
        environment,
        deadline_milliseconds,
        None,
    );
}

/// `run_bounded_command` with a file as the program's standard input,
/// when one is given.
fn run_bounded_command_reading(
    program: &str,
    args: &[String],
    cwd: &str,
    environment: &BranchEnvironment,
    deadline_milliseconds: u64,
    standard_input: Option<File>,
) -> CommandOutcome {
    // What: `Command::new` describes the child without starting it yet.
    // Why:  the shared runner attaches output capture and starts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // execFile(program, args, { cwd, env, timeout });
    // ```
    let mut command: Command = Command::new(program);
    for argument in args {
        command.arg(argument);
    }
    command.current_dir(cwd);
    // What: `Stdio::from` hands the open file to the child as its standard input.
    // Why:  the landing command reads its settings from there and from nowhere else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stdio: [openSync(settingsPath), 'pipe', 'pipe']
    // ```
    if let Some(opened) = standard_input {
        command.stdin(Stdio::from(opened));
    }
    // What: `env_clear` removes inherited variables before the explicit map is applied.
    // Why:  Node's execFile with an `env` object replaces the child environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env: environment
    // ```
    command.env_clear();
    for (name, value) in environment.iter() {
        command.env(name, value);
    }
    // What: `Duration::from_millis` converts the public bound into the span the runner takes.
    // Why:  a hung command ends at the ceiling instead of waiting forever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // timeout: deadlineMilliseconds
    // ```
    let bound: Duration = Duration::from_millis(deadline_milliseconds);
    // What: `match` turns the shared runner result into the TypeScript outcome shape.
    // Why:  published status and both streams are read identically by every caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return { status: 0, stdout, stderr, timedOut: false }; }
    // catch (error) { return failureOf(error); }
    // ```
    match output_of_within_bound(&mut command, bound) {
        Ok(output) => {
            return CommandOutcome {
                status: output.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                timed_out: false,
                problem: None,
            };
        }
        Err(error) => {
            // What: `kind` distinguishes a deadline stop from a refused start.
            // Why:  TypeScript records timedOut separately from a start problem sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const timedOut = error.killed === true;
            // ```
            let timed_out: bool = error.kind() == std::io::ErrorKind::TimedOut;
            // What: `problem` carries the start failure only when no deadline stopped it.
            // Why:  the outcome shape keeps a timed-out route without a problem sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // problem: timedOut ? undefined : error.message
            // ```
            let problem: Option<String> = if timed_out {
                None
            } else {
                Some(error.to_string())
            };
            return CommandOutcome {
                status: -1,
                stdout: String::new(),
                stderr: String::new(),
                timed_out,
                problem,
            };
        }
    }
}

/// Production command seam using real Git,
/// Node,
/// mvm and landing programs.
#[derive(Clone, Debug, Default)]
pub struct PlainRemoteBranchCommands {
    /// What:
    ///  `cargo_program` is the program word that runs the branch worktree's rented-machine program.
    ///  Its sibling a hardcoded path cannot follow the test environment's search path.
    /// Why:
    ///  production resolves Cargo from PATH while tests override the seam entirely.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'cargo'
    /// ```
    cargo_program: Option<String>,
}

/// Constructors of the production command seam.
impl PlainRemoteBranchCommands {
    /// What:
    ///  `new` builds the default production runner for the word `cargo`.
    /// Why:
    ///  the binary uses one runner for every branch check command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PlainRemoteBranchCommands();
    /// ```
    pub fn new() -> Self {
        // What: `None` selects the default constant at call time.
        // Why:  no allocation is needed until a custom word is given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { cargoProgram: undefined };
        // ```
        return Self {
            cargo_program: None,
        };
    }

    /// What:
    ///  `cargo_program` borrows the Cargo program word.
    /// Why:
    ///  every rented action of a branch starts through the same selected word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.cargoProgram ?? 'cargo'
    /// ```
    pub fn cargo_program(&self) -> &str {
        // What: `as_deref` borrows an override or falls back to the constant.
        // Why:  both borrowed slices outlive the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.cargoProgram ?? CARGO_PROGRAM;
        // ```
        return self.cargo_program.as_deref().unwrap_or(CARGO_PROGRAM);
    }
}

/// Production implementation of the branch command seam.
impl RemoteBranchCommands for PlainRemoteBranchCommands {
    /// Run one Git command with the gate's host Git deadline.
    fn git(
        &self,
        root: &str,
        args: &[&str],
        environment: &BranchEnvironment,
    ) -> CommandOutcome {
        // What: `args` is converted to owned strings for the bounded runner.
        // Why:  the runner accepts one owned argument vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runGateCommand({ program: 'git', args, deadlineMilliseconds: 600_000 });
        // ```
        let owned_args: Vec<String> = args.iter().map(|word| return (*word).to_owned()).collect();
        return run_bounded_command(
            GIT_PROGRAM,
            owned_args.as_slice(),
            root,
            environment,
            COMMIT_GIT_DEADLINE_MILLISECONDS,
        );
    }

    /// Run one rented task through the branch worktree's own rented-machine program.
    fn rented_task(
        &self,
        request: &RentedTaskRequest,
    ) -> Result<CommandOutcome, RemoteBranchError> {
        // What: `destroy` is the branch cleanup action and `mvm` ends the named machine itself.
        // Why:  `mvm destroy` takes seconds and needs no rented task script on the machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (request.action === 'destroy') return run('mvm', [...request.backend.mvmArgumentWords, 'destroy', request.machine], ...);
        // ```
        if request.action == "destroy" {
            // What: `mvm_args` holds the backend words, the destroy action and the named machine.
            // Why:  `mvm` resolves the backend from its explicit words and ends that machine.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const mvmArgs = [...request.backend.mvmArgumentWords, 'destroy', request.machine];
            // ```
            let mut mvm_args: Vec<String> = request.backend.mvm_argument_words.clone();
            mvm_args.push(String::from("destroy"));
            mvm_args.push(request.machine.clone());
            // What: `environment` clones the caller environment and adds the backend variable.
            // Why:  the child sees the resolved backend without mutating the parent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { ...environment, MVM_BACKEND: backend.kind }
            // ```
            let mut environment: BranchEnvironment = request.environment.clone();
            environment.insert("MVM_BACKEND", kind_word(request.backend.kind));
            // What: `u64::try_from` converts the shared signed timeout constant.
            // Why:  the runner takes an unsigned millisecond bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // HOST_COMMAND_TIMEOUT_MS
            // ```
            let deadline: u64 = u64::try_from(HOST_COMMAND_TIMEOUT_MS).unwrap_or(u64::MAX);
            return Ok(run_bounded_command(
                "mvm",
                mvm_args.as_slice(),
                request.worktree.as_str(),
                &environment,
                deadline,
            ));
        }
        // What: `args` holds Cargo's words, then the task's action, backend words, machine and filters.
        // Why:  the task module owns these exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ['run', ..., '--', scriptActionOf(action), ...backend.mvmArgumentWords, machine, ...filterWords]
        // ```
        let args: Vec<String> = rented_task_args(
            request.worktree.as_str(),
            request.action.as_str(),
            request.backend.mvm_argument_words.as_slice(),
            request.machine.as_str(),
            request.filter_words.as_slice(),
        );
        // What: `environment` clones the caller environment and adds the backend variable.
        // Why:  the child sees the resolved backend without mutating the parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { ...environment, MVM_BACKEND: backend.kind }
        // ```
        let mut environment: BranchEnvironment = request.environment.clone();
        environment.insert("MVM_BACKEND", kind_word(request.backend.kind));
        return Ok(run_bounded_command(
            self.cargo_program(),
            args.as_slice(),
            request.worktree.as_str(),
            &environment,
            RENTED_TASK_DEADLINE_MILLISECONDS,
        ));
    }

    /// List one round prefix through the resolved backend.
    fn list_prefix(
        &self,
        request: &PrefixListingRequest,
    ) -> CommandOutcome {
        // What: `args` lists the backend words followed by `list --prefix <prefix>`.
        // Why:  mvm resolves the backend from its explicit words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...backend.mvmArgumentWords, 'list', '--prefix', prefix]
        // ```
        let mut args: Vec<String> = Vec::new();
        for word in &request.backend.mvm_argument_words {
            args.push(word.clone());
        }
        args.push(String::from("list"));
        args.push(String::from("--prefix"));
        args.push(request.prefix.clone());
        // What: `environment` adds the backend kind variable beside the caller's variables.
        // Why:  the command and any script it starts see the resolved backend.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { ...environment, MVM_BACKEND: backend.kind }
        // ```
        let mut environment: BranchEnvironment = request.environment.clone();
        environment.insert("MVM_BACKEND", kind_word(request.backend.kind));
        // What: `u64::try_from` converts the shared signed timeout constant.
        // Why:  the runner takes an unsigned millisecond bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // HOST_COMMAND_TIMEOUT_MS
        // ```
        let deadline: u64 = u64::try_from(HOST_COMMAND_TIMEOUT_MS).unwrap_or(u64::MAX);
        return run_bounded_command(
            "mvm",
            args.as_slice(),
            request.repository_root.as_str(),
            &environment,
            deadline,
        );
    }

    /// Run one landing command with the landing deadline.
    fn landing(
        &self,
        request: &LandingCommandRequest,
    ) -> Result<CommandOutcome, RemoteBranchError> {
        // What: `File::open` opens the settings the command reads from its standard input.
        // Why:  landing is one bounded command with captured output,
        //  and it takes no settings file as a word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // runGateCommand({ program, args, deadlineMilliseconds: 10_800_000 });
        // ```
        let settings: File = match File::open(request.settings_path.as_str()) {
            Ok(opened) => opened,
            Err(error) => {
                return Err(RemoteBranchError::rented_machine(format!(
                    "the landing settings file {} could not be opened: {error}",
                    request.settings_path
                )));
            }
        };
        return Ok(run_bounded_command_reading(
            request.program.as_str(),
            request.args.as_slice(),
            request.cwd.as_str(),
            &request.environment,
            LANDING_DEADLINE_MILLISECONDS,
            Some(settings),
        ));
    }
}
