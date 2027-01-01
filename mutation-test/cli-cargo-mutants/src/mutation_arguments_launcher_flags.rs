//! What:
//!  The typed command-line fields clap reads for one launcher launch.
//! Why:
//!  Clap knows every long option and positional without running commands,
//!  and the options module validates the raw text afterwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseArgs({ args: argv, allowPositionals: true, strict: true, options: { ... } })
//! ```

/// Import the clap parser derive and its trait entry point.
use clap::Parser;

/// What:
///  The raw command-line fields clap reads before validation.
///  Every scalar flag is `Option<String>` until its fallible validator runs;
///  repeated flags are `Vec<String>` in occurrence order.
/// Why:
///  Clap rejects unknown flags and missing values,
///  and repeated single options keep their last value like Node's `parseArgs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawLauncherArgs = {
///   task?: string; tagEnv?: string; imageRepository?: string; fromTag?: string;
///   tagTemplate?: string; setenv: string[]; scopePrefix?: string;
///   scopeFlag?: string; timeout?: string; buildTimeout?: string;
///   examine: string[]; memory?: string; cpus?: string; passes?: string;
///   attempts?: string; retryMarker?: string; unitMemoryMax?: string;
///   unitCpuQuota?: string; unitTasksMax?: string; unitPrefix?: string;
///   root?: string; logDir?: string; tmpDir?: string; logPrefix?: string;
///   slotCount?: string; lockDir?: string; gateSlot?: string;
///   label?: string; files: string[];
/// };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "mutation-parallel.ts",
    disable_help_flag = true,
    disable_version_flag = true,
    args_override_self = true
)]
pub struct LauncherFlags {
    /// Value of `--task`.
    #[arg(long = "task")]
    pub task: Option<String>,
    /// Value of `--tag-env`.
    #[arg(long = "tag-env")]
    pub tag_env: Option<String>,
    /// Value of `--image-repository`.
    #[arg(long = "image-repository")]
    pub image_repository: Option<String>,
    /// Value of `--from-tag`.
    #[arg(long = "from-tag")]
    pub from_tag: Option<String>,
    /// Value of `--tag-template`.
    #[arg(long = "tag-template")]
    pub tag_template: Option<String>,
    /// Values of every `--setenv`.
    #[arg(long = "setenv")]
    pub setenv: Vec<String>,
    /// Value of `--scope-prefix`.
    #[arg(long = "scope-prefix")]
    pub scope_prefix: Option<String>,
    /// Value of `--scope-flag`.
    #[arg(long = "scope-flag")]
    pub scope_flag: Option<String>,
    /// Value of `--timeout`.
    #[arg(long = "timeout")]
    pub timeout: Option<String>,
    /// Value of `--build-timeout`.
    #[arg(long = "build-timeout")]
    pub build_timeout: Option<String>,
    /// Values of every `--examine`.
    #[arg(long = "examine")]
    pub examine: Vec<String>,
    /// Value of `--memory`.
    #[arg(long = "memory")]
    pub memory: Option<String>,
    /// Value of `--cpus`.
    #[arg(long = "cpus")]
    pub cpus: Option<String>,
    /// Value of `--passes`.
    #[arg(long = "passes")]
    pub passes: Option<String>,
    /// Value of `--attempts`.
    #[arg(long = "attempts")]
    pub attempts: Option<String>,
    /// Value of `--retry-marker`.
    #[arg(long = "retry-marker")]
    pub retry_marker: Option<String>,
    /// Value of `--unit-memory-max`.
    #[arg(long = "unit-memory-max")]
    pub unit_memory_max: Option<String>,
    /// Value of `--unit-cpu-quota`.
    #[arg(long = "unit-cpu-quota")]
    pub unit_cpu_quota: Option<String>,
    /// Value of `--unit-tasks-max`.
    #[arg(long = "unit-tasks-max")]
    pub unit_tasks_max: Option<String>,
    /// Value of `--unit-prefix`.
    #[arg(long = "unit-prefix")]
    pub unit_prefix: Option<String>,
    /// Value of `--root`.
    #[arg(long = "root")]
    pub root: Option<String>,
    /// Value of `--log-dir`.
    #[arg(long = "log-dir")]
    pub log_dir: Option<String>,
    /// Value of `--tmp-dir`.
    #[arg(long = "tmp-dir")]
    pub tmp_dir: Option<String>,
    /// Value of `--log-prefix`.
    #[arg(long = "log-prefix")]
    pub log_prefix: Option<String>,
    /// Value of `--slot-count`.
    #[arg(long = "slot-count")]
    pub slot_count: Option<String>,
    /// Value of `--lock-dir`.
    #[arg(long = "lock-dir")]
    pub lock_dir: Option<String>,
    /// Value of `--gate-slot`.
    #[arg(long = "gate-slot")]
    pub gate_slot: Option<String>,
    /// First positional argument:
    /// the campaign label.
    #[arg(value_name = "label")]
    pub label: Option<String>,
    /// Remaining positional arguments:
    /// one or more files.
    #[arg(value_name = "file")]
    pub files: Vec<String>,
}

/// What:
///  Parse the launcher command line into typed raw fields.
/// Why:
///  Clap expects the program name first,
///  while the caller's argument slice starts after the script path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ args: ['mutation-parallel.ts', ...argv], allowPositionals: true, strict: true, options })
/// ```
pub fn parse_launcher_flags(argv: &[String]) -> Result<LauncherFlags, clap::Error> {
    let mut clap_args: Vec<&str> = Vec::new();
    clap_args.push("mutation-parallel.ts");
    for argument in argv {
        clap_args.push(argument.as_str());
    }
    return LauncherFlags::try_parse_from(clap_args);
}
