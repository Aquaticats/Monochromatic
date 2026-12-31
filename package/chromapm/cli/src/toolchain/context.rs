//! What:
//! The bundle every provider,
//! observer and resolver receives:
//! the scope,
//! the environment,
//! the program runner,
//!           the HTTP client,
//! the host description and the locked tools.
//! Why:
//! One value carries every seam,
//! so a test builds a context from fakes and a disposable scope and no function reaches for the real process,
//! network or home directory on its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // context.ts
//! export type Context = { scope: Scope; env: EnvMap; runner: Runner; http: HttpGet; host: Host; tools: LockedTool[] };
//! ```

/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;
/// Imports `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `HttpGet` from `super::http`.
use super::http::HttpGet;
/// Imports `the_deadline_failure` from `super::install_support`,
/// the sentence a question this command ended becomes.
use super::install_support::the_deadline_failure;
/// Imports what this module uses from `super::layout`.
use super::layout::{
    current_family,
    current_platform_id,
    find_tool_bin,
};
/// Imports what this module uses from `super::model`.
use super::model::{
    LockedTool,
    OsFamily,
    Route,
};
/// Imports what this module uses from `super::runner`.
use super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
    THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS,
    pnpm_env,
    toolchain_path_env,
};
/// Imports what this module uses from `super::scope`.
use super::scope::{
    EnvMap,
    Scope,
};
/// Imports the tool lookup.
use super::util::find_tool;

/// What:
/// The machine the commands run on,
/// as the lock names it:
/// the platform id (`linux-x64`),
/// the OS family,
/// and the host tuple `rustup` answered with,
/// remembered so one run asks that question once.
/// Why:
/// Injected so tests exercise `linux-arm64-musl` or `macos-arm64` on any host,
/// and the tuple is remembered here because every place a run needs it reads the same `Host`:
/// the plan asks it once,
/// and each entry it judges and each removal's read-back reuses that answer instead of
/// starting `rustup show` again (the second-pass read of `0.2.7-alpha.28`,
/// L5).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Host = {
///   platform: string;
///   family?: OsFamily;
///   rustupHost: { answer?: { kind: 'answered'; tuple: string } | { kind: 'unreadable'; why: string } };
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Host {
    /// The key of the host's artifact row in the lock.
    pub platform: String,
    /// The OS family,
    /// or `None` for a family the plan cannot name.
    pub family: Option<OsFamily>,
    /// What `rustup show` answered about the host tuple,
    /// or nothing while no question of this run has needed it.
    pub rustup_host: std::cell::RefCell<Option<TheRustupHostTuple>>,
}

/// What:
/// What a run learned when it asked `rustup show` for the host tuple.
/// Why:
/// The tuple is what `rustup toolchain uninstall` resolves a channel with,
/// so the answer decides whether a recorded channel is the toolchain that channel names on this machine;
/// a question that could not be answered has to travel with its own words,
/// because the line a person reads says what rustup answered instead of silently comparing by channel text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRustupHostTuple = { kind: 'answered'; tuple: string } | { kind: 'unreadable'; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TheRustupHostTuple {
    /// What:
    ///  The tuple `rustup show` printed.
    /// Why:
    ///  It is the tuple `rustup toolchain uninstall` resolves a channel with,
    ///  so it is the one answer that tells a channel's own toolchain from the same channel for another target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'answered'; tuple: string }
    /// ```
    Answered {
        /// The host tuple as rustup printed it.
        tuple: String,
    },
    /// What:
    ///  The question `rustup show` was asked and could not answer.
    /// Why:
    ///  The words travel with the answer,
    ///  so the one line a run prints names what rustup said rather than only that it said nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'unreadable'; why: string }
    /// ```
    Unreadable {
        /// What rustup answered,
        /// or the sentence naming what its answer lacked.
        why: String,
    },
}

/// The methods of `Host`.
impl Host {
    /// The running machine.
    pub fn current() -> Host {
        return Host {
            platform: current_platform_id(),
            family: current_family(),
            rustup_host: std::cell::RefCell::new(None),
        };
    }

    /// What:
    /// The host tuple `rustup show` printed,
    /// asked with `ask` the first time a run needs it and remembered for the rest of the run.
    /// Why:
    /// One `rustup show` answers every entry a run judges and every removal's read-back,
    /// so a run that judges ten rustup entries starts rustup once;
    /// the closure's `None` is remembered as well,
    /// because a question that could not be answered would not answer on the next try in the same run either.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rustupHostOrAsk(ask: () => string | undefined): string | undefined {
    ///   const remembered = this.rustupHost.answer;
    ///   if (remembered !== undefined) return remembered ?? undefined;
    ///   const answer = ask();
    ///   this.rustupHost.answer = answer ?? null;
    ///   return answer;
    /// }
    /// ```
    pub fn the_rustup_host_tuple(
        &self,
        ask: impl FnOnce() -> TheRustupHostTuple,
    ) -> TheRustupHostTuple {
        // What: what an earlier question in this run answered, or nothing when no question has been asked yet.
        // Why: the borrow ends before the question is asked, because asking it writes the same field again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remembered = this.rustupHost.answer;
        // if (remembered !== undefined) return remembered;
        // ```
        let remembered: Option<TheRustupHostTuple> = self.rustup_host.borrow().clone();
        if let Some(answer) = remembered {
            return answer;
        }
        // What: the answer itself, asked once and kept for every later caller of this run.
        // Why: a run that judges many rustup entries asks this question once, and a removal's read-back reuses it,
        //  rather than starting `rustup show` once per entry and once per removal.
        let answer: TheRustupHostTuple = ask();
        self.rustup_host.replace(Some(answer.clone()));
        return answer;
    }
}

/// Everything a provider,
/// observer or resolver needs;
/// borrowed,
/// never owned,
/// so building one is free.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    /// The scope (paths).
    pub scope: &'a Scope,
    /// The environment variables.
    pub env: &'a EnvMap,
    /// Starts programs.
    pub runner: &'a dyn Runner,
    /// Reaches the network.
    pub http: &'a dyn HttpGet,
    /// The machine.
    pub host: &'a Host,
    /// Every locked tool of the scope (providers look up prerequisites such as `uv` and `pnpm` here).
    pub tools: &'a [LockedTool],
}

/// The methods of `Context<'_>`.
impl Context<'_> {
    /// The locked tool with this id,
    /// or an error naming the id.
    pub fn tool(
        &self,
        id: &str,
    ) -> Result<&LockedTool, ToolchainError> {
        return match find_tool(self.tools, id) {
            Some(found) => Ok(found),
            None => Err(ToolchainError::failure(format!(
                "the toolchain plan has no tool {id:?}"
            ))),
        };
    }

    /// The executable `name` of the tool `tool_id`,
    /// searched where that tool's route installs it,
    /// or `None`,
    /// with the failure of a `rustup` question this command ended kept apart from "not installed".
    pub fn find_bin_of(
        &self,
        tool_id: &str,
        name: &str,
        extra_dirs: &[PathBuf],
    ) -> Result<Option<PathBuf>, ToolchainError> {
        // What:
        // the row this lookup names,
        // or the answer that the plan declares no such tool.
        // Why:
        // A manager's own program (`pnpm`,
        // `uv`,
        // `bin`) need not be a row of the plan,
        // so its absence is an answer and not a failure;
        // only a `rustup` question this command ended at its deadline is a failure here.
        // In TS you'd write (pseudocode):
        // ```ts
        // const tool = findTool(this.tools, toolId); if (tool === undefined) return undefined;
        // ```
        let tool: &LockedTool = match self.tool(tool_id) {
            Ok(tool) => tool,
            Err(_) => return Ok(None),
        };
        // What:
        // the toolchain `rustup` says this row's channel is, which is `None` for every route but
        // `rustup-toolchain`, so a manager's lookup starts nothing.
        // Why:
        // A `rustup-toolchain` row's programs are read from that one directory and no other,
        // and a caller asking for one program pays one question.
        let the_toolchains_bin: Option<PathBuf> = self.the_toolchains_bin_dir(tool)?;
        return Ok(self.find_bin_of_in(tool, name, extra_dirs, the_toolchains_bin.as_deref()));
    }

    /// What:
    /// The executable `name` of `tool`,
    /// searched where its route installs it,
    /// with `the_toolchains_bin` handed to the search as the `bin` directory of the toolchain a
    /// `rustup-toolchain` row's channel is.
    /// Why:
    /// A caller that reads every program of one row asks `rustup` which toolchain the channel is
    /// once for the row and passes that answer here,
    /// because asking once per program would start `rustup` once per program;
    /// `None` is the answer for a row of another route and for a question `rustup` did not answer.
    pub fn find_bin_of_in(
        &self,
        tool: &LockedTool,
        name: &str,
        extra_dirs: &[PathBuf],
        the_toolchains_bin: Option<&Path>,
    ) -> Option<PathBuf> {
        if let Some(program) = self
            .scope
            .reused_programs
            .get(&tool.declaration.id)
            .and_then(|bins| return bins.get(name))
        {
            return Some(program.clone());
        }
        if let Some(directory) = self.scope.system_tools.get(&tool.declaration.id)
            && tool
                .declaration
                .bins
                .iter()
                .any(|label| return super::system_packages::primary(tool, label) == name)
        {
            return Some(directory.join(name));
        }
        return find_tool_bin(
            tool,
            name,
            self.scope,
            self.env,
            extra_dirs,
            the_toolchains_bin,
        );
    }

    /// The environment installs run with (see `toolchain_path_env`).
    pub fn path_env(&self) -> BTreeMap<String, String> {
        return toolchain_path_env(self.scope, self.env);
    }

    /// The environment `pnpm` runs with (see `pnpm_env`).
    pub fn pnpm_env(&self) -> BTreeMap<String, String> {
        return pnpm_env(self.scope, self.env);
    }

    /// A request for `pnpm` run with the pnpm environment.
    pub fn pnpm_request(
        &self,
        command: &str,
        args: &[&str],
    ) -> RunRequest {
        return RunRequest::new(command, args).with_env(self.pnpm_env());
    }

    /// A request for `command` run with the toolchain environment.
    pub fn request(
        &self,
        command: &str,
        args: &[&str],
    ) -> RunRequest {
        return RunRequest::new(command, args).with_env(self.path_env());
    }

    /// What:
    /// A request for a `rustup` question,
    /// run with the toolchain environment plus `RUSTUP_AUTO_INSTALL=0`.
    /// Why:
    /// A question must not install a toolchain.
    /// `rustup` reads this variable before its `auto-install` setting,
    /// and without it `rustup 1.29.2` answers a query about a channel that is not installed by
    /// downloading and installing it;
    /// with it the same query fails,
    /// which is what a reader of the answer can act on.
    /// The reading is `should_auto_install` in rustup's own `src/config.rs` (1.29.2),
    /// which asks `RUSTUP_AUTO_INSTALL` first and the settings file after.
    pub fn rustup_query(
        &self,
        args: &[&str],
    ) -> RunRequest {
        let mut env: BTreeMap<String, String> = self.path_env();
        env.insert("RUSTUP_AUTO_INSTALL".to_string(), "0".to_string());
        // What: the colour settings this crate's own code decides, which a caller's environment may not change.
        // Why: rustup reads `RUSTUP_TERM_COLOR` and paints the line that says which toolchain it lists and the first
        //  line of `show` (`src/process.rs`, `color_choice`: `always` asks for colour whatever the stream is;
        //  `src/cli/common.rs`, `print_toolchain`, puts a style escape after the name and `show` puts one before
        //  `Default host: `), and a real `rustup 1.29.3` run in a throwaway `RUSTUP_HOME` printed
        //  `ESC[1mESC[92mDefault host: ESC[0mx86_64-unknown-linux-gnu` and
        //  `nightly-x86_64-unknown-linux-gnu ESC[1mESC[94mESC[0m` with `always` and nothing with `never` or unset in
        //  a pipe. Left to the caller, a person who exported `RUSTUP_TERM_COLOR=always` made both questions
        //  unreadable, and every judged rustup record was forgotten under words that were false
        //  (the second-pass read of `0.2.7-alpha.28`, L3).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // env.RUSTUP_TERM_COLOR = 'never';
        // ```
        env.insert("RUSTUP_TERM_COLOR".to_string(), "never".to_string());
        return RunRequest::new("rustup", args).with_env(env);
    }

    /// What:
    /// The first of the two questions that say what a `rustup` toolchain holds:
    /// `rustup which --toolchain <channel> rustc`,
    /// the toolchain a channel names.
    /// Why:
    /// Every program of a `rustup-toolchain` row is read from the `bin` directory of the toolchain this answers,
    /// and the owner's answer of 2026-11-30 gives this question a deadline (`THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS`),
    /// because a `rustup` that never answers it stops an unattended run and ending it costs no state.
    /// No other request this module builds carries a deadline,
    /// so the bound cannot reach a program whose answer this command has no way to report as unreadable.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theToolchainAChannelNames(channel: string): RunRequest { return rustupQuery(['which', '--toolchain', channel, 'rustc']).withDeadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS); }
    /// ```
    pub fn the_toolchain_a_channel_names(
        &self,
        channel: &str,
    ) -> RunRequest {
        return self
            .rustup_query(&["which", "--toolchain", channel, "rustc"])
            .with_deadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    }

    /// What:
    /// The second of the two questions that say what a `rustup` toolchain holds:
    /// `rustup component list --installed --toolchain <channel>`,
    /// the parts that toolchain holds.
    /// Why:
    /// The components are the one listing that answers both declared components and declared targets,
    /// and the owner's answer of 2026-11-30 gives this question the same deadline as the first,
    /// so an `install` or a `list` that never got an answer stops instead of waiting for ever.
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function thePartsTheToolchainHolds(channel: string): RunRequest { return rustupQuery(['component', 'list', '--installed', '--toolchain', channel]).withDeadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS); }
    /// ```
    pub fn the_parts_the_toolchain_holds(
        &self,
        channel: &str,
    ) -> RunRequest {
        return self
            .rustup_query(&["component", "list", "--installed", "--toolchain", channel])
            .with_deadline(THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS);
    }

    /// What:
    /// The `bin` directory of the toolchain `rustup` says `channel` is,
    /// from `rustup which --toolchain <channel> rustc`,
    /// or `None` for a row of another route,
    /// a channel `rustup` does not resolve,
    /// and an answer that names no path,
    /// with the question this command ended at its deadline reported as a failure.
    /// Why:
    /// Which installed toolchain a channel is belongs to `rustup` alone,
    /// and the two answers it is read from are in its own source:
    /// `which` resolves the name with `cfg.default_host_tuple()`
    /// (`src/cli/rustup_mode.rs` of `rustup 1.29.3`) and prints `toolchain.binary_file("rustc")`,
    /// which is `<toolchain path>/bin/rustc` (`src/toolchain.rs`);
    /// and that host tuple is the kernel's own answer
    /// plus rustup's build-time C library
    /// (`TargetTuple::from_host` in `src/dist/mod.rs`),
    /// or the `default_host_tuple` of its settings.
    /// So a program other than `rustup` cannot work the directory name out for itself:
    /// `uname` does not say `gnu` or `musl`,
    /// a custom linked toolchain's directory is the link's own name and no triple,
    /// and the same channel can be installed for more than one host triple.
    /// The farm linked another toolchain's programs while `rustup which` named the right one
    /// (L-1 of the read of issue 6634).
    pub fn the_toolchains_bin_dir(
        &self,
        tool: &LockedTool,
    ) -> Result<Option<PathBuf>, ToolchainError> {
        // A row of another route has no toolchain `rustup` would name, so no question is asked for it.
        if tool.declaration.route != Route::RustupToolchain {
            return Ok(None);
        }
        // What:
        // the request for the first question,
        // which carries the deadline,
        // and the answer this command waits for.
        // Why:
        // The request is kept because the failure sentence names the question a person can run themselves.
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = this.theToolchainAChannelNames(tool.rustupChannel()); const outcome = this.run(request);
        // ```
        let request: RunRequest = self.the_toolchain_a_channel_names(tool.rustup_channel());
        let outcome: RunOutcome = self.run(&request);
        // What:
        // whether a deadline ended the question,
        // which is a failure rather than an answer.
        // Why:
        // `rustup which` exits non-zero for a channel that is not installed,
        // which is an answer,
        // while a question this command ended gave no answer at all;
        // reading the second as the first would tell the rest of the run that the toolchain is absent.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.end.theDeadlineEndedIt()) throw theDeadlineFailure(request, outcome.end);
        // ```
        if outcome.end.the_deadline_ended_it() {
            return Err(the_deadline_failure(&request, &outcome.end));
        }
        // A question that failed or printed no path proves nothing about where the toolchain is.
        if !outcome.succeeded() {
            return Ok(None);
        }
        let printed: &str = outcome.stdout.trim();
        if printed.is_empty() {
            return Ok(None);
        }
        let program: PathBuf = PathBuf::from(printed);
        // What:
        // `program.parent()` is the directory holding the program, which is the toolchain's `bin`,
        // or `None` for a path with no directory in it.
        // Why:
        // The search adds file names to a directory, so the parent is the value it needs.
        // In TS you'd write (pseudocode):
        // ```ts
        // const bin = path.dirname(program);
        // ```
        let bin: &std::path::Path = match program.parent() {
            Some(directory) => directory,
            None => return Ok(None),
        };
        // What:
        // `Some(bin.to_path_buf())` is the success variant of `Result` holding the present variant of `Option`:
        // the question was answered and the answer names a directory.
        // Why:
        // The caller has to tell "answered,
        // and that is where the toolchain is" from "answered,
        // and it is not installed",
        // and both from the failure above.
        // In TS you'd write (pseudocode):
        // ```ts
        // return bin;
        // ```
        return Ok(Some(bin.to_path_buf()));
    }

    /// Runs a request.
    pub fn run(
        &self,
        request: &RunRequest,
    ) -> RunOutcome {
        return self.runner.run(request);
    }

    /// What:
    /// The GitHub token for API calls and `bin` downloads:
    /// `GITHUB_TOKEN`,
    /// else the output of `gh auth token`,
    /// else `None`.
    /// Why:
    /// Unauthenticated GitHub API calls run out of quota in the middle of a sync or an update.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolveGithubToken(): Promise<string | undefined>
    /// ```
    pub fn github_token(&self) -> Option<String> {
        if let Some(token) = self.env.get("GITHUB_TOKEN") {
            return Some(token.to_string());
        }
        let outcome: RunOutcome = self
            .runner
            .run(&RunRequest::new("gh", &["auth", "token"]).with_env(self.env.all().clone()));
        let token: String = outcome.stdout.trim().to_string();
        if outcome.succeeded() && !token.is_empty() {
            return Some(token);
        }
        return None;
    }
}
