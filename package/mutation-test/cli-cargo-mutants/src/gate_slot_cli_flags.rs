//! What:
//!  Clap command definition and raw typed fields of the gate slot limiter.
//! Why:
//!  The limiter accepts its own long options only before the command,
//!  leaves flags after the command to that command,
//!  and ends its options at `--`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseArgs({ args: argv, allowPositionals: true, strict: true, options: { ... } })
//! ```

/// Import clap's parser trait and derive macro.
use clap::Parser;

/// What:
///  Raw fields clap reads before option validation runs.
///  Every scalar option is `Option<String>` until its positive whole-number check;
///  the command is a `Vec<String>` of trailing words.
/// Why:
///  Clap reports unknown options and missing values while the typed record carries every accepted word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateSlotFlags = {
///   slotCount?: string; lockDir?: string; pollIntervalMs?: string;
///   noticeIntervalMs?: string; command: string[];
/// };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Parser)]
#[command(
    name = "gate-slot.ts",
    disable_help_flag = true,
    disable_version_flag = true,
    args_override_self = true,
    trailing_var_arg = true
)]
pub struct GateSlotFlags {
    /// Value of `--slot-count`,
    /// accepting a hyphen-leading value like the raw splitter.
    #[arg(long = "slot-count", value_name = "count", allow_hyphen_values = true)]
    pub slot_count: Option<String>,
    /// Value of `--lock-dir`,
    /// accepting a hyphen-leading directory name.
    #[arg(long = "lock-dir", value_name = "dir", allow_hyphen_values = true)]
    pub lock_dir: Option<String>,
    /// Value of `--poll-interval-ms`.
    #[arg(
        long = "poll-interval-ms",
        value_name = "ms",
        allow_hyphen_values = true
    )]
    pub poll_interval_ms: Option<String>,
    /// Value of `--notice-interval-ms`.
    #[arg(
        long = "notice-interval-ms",
        value_name = "ms",
        allow_hyphen_values = true
    )]
    pub notice_interval_ms: Option<String>,
    /// Command and arguments after every option,
    /// including words that begin with a hyphen.
    #[arg(value_name = "command", num_args = 0.., allow_hyphen_values = true)]
    pub command: Vec<String>,
}

/// What:
///  Parses the limiter command line into raw fields through clap.
/// Why:
///  Clap expects the program name first while callers hand arguments after the script path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// GateSlotFlags.tryParseFrom(['gate-slot.ts', ...argv]);
/// ```
pub fn parse_gate_slot_flags(argv: &[String]) -> Result<GateSlotFlags, clap::Error> {
    // What: Build a borrowed argument vector with the synthetic program name first.
    // Why: Clap's `try_parse_from` takes an iterator of OsStr-like items.
    let mut arguments: Vec<&str> = Vec::with_capacity(argv.len() + 1);
    arguments.push("gate-slot.ts");
    for argument in argv {
        arguments.push(argument.as_str());
    }
    return GateSlotFlags::try_parse_from(arguments);
}
