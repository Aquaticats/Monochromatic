//! CLI grammar and local wire protocol.
//! Only a leading sequence of target arguments can route a post.
/// What:
///     `Caller` is the record from `sessions` that names the calling process and its possible session hints.
///     Re-exporting it here makes it part of the command protocol surface.
/// Why:
///     `Request` stores a `Caller` and the hook module imports it through `command` beside `Response`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Caller } from './sessions.rs';
/// ```
pub use crate::sessions::Caller;
/// Import the application error result and validation helpers.
/// What:
///     `anyhow` is the common application error library for Rust.
///     `Result` is its alias for `Result<T, anyhow::Error>`.
///     The sibling of `Result` is `std::result::Result<T, E>` with one concrete error type.
///     `Context` is a trait adding `.context(...)` to fallible values.
///     `ensure` is a macro that returns an error when its condition is false.
///     The sibling of `ensure` is the `bail` macro that returns an error unconditionally.
/// Why:
///     `parse` returns a `Result` and explains missing targets or malformed hook JSON with `Context`.
///     It also uses `ensure` to reject an empty send body before building an `Action`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw new Error('message', { cause }) propagates a failure with context.
/// ```
use anyhow::{
    Context,
    Result,
    ensure,
};
/// Import the command line parser and its subcommand derive macro.
/// What:
///     `clap` is the most used command line parser library for Rust.
///     It derives help text and error suggestions from one description of the options.
///     `Parser` is the derive macro that builds a top-level parser from a struct and its fields.
///     `Subcommand` is the derive macro that builds one subcommand variant per enum variant.
///     The sibling of these derive macros is clap's builder API which describes options with function calls.
/// Why:
///     `Options` and `Action` describe every `aw` command and clap turns them into the typed command.
///     `parse_from` lets `parse` inspect raw arguments first and still use clap for the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command, option, subcommand } from '@optique/core';
/// const action = command('aw', { /* subcommands */ });
/// ```
use clap::{
    Parser,
    Subcommand,
};
/// Import the serialization and deserialization derive macros.
/// What:
///     `serde` is Rust's standard framework for converting data to and from formats.
///     `Serialize` is the trait and derive macro that writes a value into a format.
///     `Deserialize` is the trait and derive macro that rebuilds a value from a format.
///     The sibling of these derives is a hand-written implementation of the two traits.
/// Why:
///     `Action` and the wire messages travel as JSON through the service socket.
///     Deriving both traits keeps the enum variants and struct fields in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(value) and JSON.parse(text).
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the standard input module and the read trait.
/// What:
///     `std` is Rust's standard library and `io` is its input and output module.
///     `Read` is the trait that gives a stream methods such as `read_to_string`.
///     The sibling of `Read` is `Write` for streams written to.
/// Why:
///     `parse` reads a piped post body from standard input when `aw send` has no text words.
///     It also reads the hook event JSON object from standard input for `Action::Hook`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// const text = readFileSync(0, 'utf8');
/// ```
use std::io::{
    self,
    Read,
};

/// What:
///     `Options` is the root clap parser for the `aw` binary.
///     `#[derive(Parser)]` generates the parser and the help output at build time.
///     The `#[command(...)]` attribute sets the program name and version and the one-line description.
///     Its one field holds the subcommand the user chose.
/// Why:
///     `parse` calls `Options::parse_from` and reads the `command` field from the result.
///     Keeping the root metadata here lets clap build `--help` and `--version` without manual code.
/// Gotcha:
///     A derive macro runs during compilation and writes code.
///     It is not a runtime decorator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { command: Action };
/// const options = { name: 'aw', version, about: 'One account-wide inbox for local agent sessions' };
/// ```
#[derive(Parser)]
#[command(
    name = "aw",
    version,
    about = "One account-wide inbox for local agent sessions"
)]
struct Options {
    /// What:
    ///     `command` is the `Action` variant that matches the subcommand word the user typed.
    ///     The `#[command(subcommand)]` attribute tells clap this field is a nested command and not an option.
    /// Why:
    ///     `parse` extracts this field as the complete action to send to the service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const command: Action = options.command;
    /// ```
    #[command(subcommand)]
    command: Action,
}

/// What:
///     `Action` is the complete set of commands `aw` accepts.
///     Each variant carries the arguments that belong to that command.
///     The `Subcommand` derive makes clap build one subcommand from each variant.
///     The `Serialize` and `Deserialize` derives let the same value cross the service socket as JSON.
/// Why:
///     One enum is both the command line grammar and the wire protocol so client and service cannot drift.
///     The service matches on every variant and must handle each one.
/// Gotcha:
///     A Rust enum variant with fields is a tagged union with its data stored inline in the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Action =
///   | { kind: 'Send'; targets: string[]; words: string[] }
///   | { kind: 'Notify'; id: number; targets: string[] }
///   | { kind: 'Serve' };
/// ```
#[derive(Subcommand, Deserialize, Serialize)]
pub enum Action {
    /// Post quietly,
    /// or prefix with @everyone, @agent, @name or @id.
    /// Read stdin when no text follows.
    #[command(
        after_help = "aw send @claude @fern -- 'Check the patch'\naw send -- '@everyone is literal'"
    )]
    Send {
        /// What:
        ///     `targets` holds the leading `@` addresses that route the post.
        ///     `#[arg(skip)]` hides this field from clap because `parse` fills it before clap runs.
        ///     `Vec<String>` is an owned growable list.
        ///     Its siblings are the borrowed slice `&[String]` and the fixed array `[String; N]`.
        /// Why:
        ///     `parse` must inspect leading targets itself so a literal `--` and later text stay unchanged.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const targets: string[] = [];
        /// ```
        #[arg(skip)]
        targets: Vec<String>,
        /// What:
        ///     `words` holds the message text and any trailing words after the targets.
        ///     The clap attributes ask for trailing arguments and allow values that start with a hyphen.
        ///     `Vec<String>` is owned and growable because the argument count is only known while parsing.
        /// Why:
        ///     The service joins these words with spaces to build the post body.
        ///     When no words follow the targets `parse` replaces the list with text read from stdin.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// let words: string[] = rawArgs.slice(targetEnd);
        /// if (words.length === 0) words = [readStdinText()];
        /// ```
        #[arg(
            value_name = "TARGET_OR_TEXT",
            trailing_var_arg = true,
            allow_hyphen_values = true
        )]
        words: Vec<String>,
    },
    /// Retry missed recipients of an existing post without reposting.
    Notify {
        /// What:
        ///     `id` is the existing post ID whose missed recipients should be notified again.
        ///     `i64` is the 64-bit signed integer that matches SQLite row IDs and history queries.
        ///     The sibling integers are `i32` and `u64` which do not match SQLite's signed row ID type.
        /// Why:
        ///     `store::send` looks up this post row and verifies that the retry names only its missed targets.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: bigint | number = postId;
        /// ```
        id: i64,
        /// What:
        ///     `targets` is the list of recipient addresses to retry for that post.
        ///     `Vec<String>` is an owned growable list because the user may provide several addresses.
        ///     The clap `required` attribute refuses a notification with no target.
        /// Why:
        ///     Routing checks each address against the stored list of missed targets and stores replacements.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const targets: string[] = [];
        /// ```
        #[arg(required = true)]
        targets: Vec<String>,
    },
    /// Read the newest page or a single post.
    Read {
        /// What:
        ///     `id` is an optional single post ID to print instead of a page.
        ///     `Option<i64>` can be absent with no sentinel number.
        ///     The sibling of `Option` is an `i64` sentinel such as zero which would collide with validation.
        /// Why:
        ///     `history::read` refuses paging options together with an ID and returns just that post when present.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: number | undefined = option('--id');
        /// ```
        id: Option<i64>,
        /// What:
        ///     `before` is an optional post ID used as an exclusive upper page cursor.
        ///     `Option<i64>` keeps absence distinct from any valid positive post ID.
        /// Why:
        ///     The history reader returns posts older than this cursor so a terminal can page backward.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const before: number | undefined = cursor;
        /// ```
        #[arg(long)]
        before: Option<i64>,
        /// What:
        ///     `limit` is the optional maximum number of posts on one page.
        ///     `u32` is the unsigned 32-bit integer that matches `history::PAGE_SIZE`.
        ///     The sibling integers are `usize` for memory indexes and `i32` for signed values.
        /// Why:
        ///     `history::read` converts it to a SQLite row limit and defaults to its page size when absent.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const limit: number | undefined = pageSize;
        /// ```
        #[arg(long)]
        limit: Option<u32>,
        /// What:
        ///     `json` is a true or false flag asking for machine readable JSON output.
        ///     A `bool` needs no sibling enum because the option only toggles one output format.
        /// Why:
        ///     `history::read` chooses between JSON arrays and human terminal text from this flag.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const json: boolean = args.includes('--json');
        /// ```
        #[arg(long)]
        json: bool,
    },
    /// List registered live recipients.
    Who {
        /// What:
        ///     `json` asks the roster listing to print JSON instead of tab separated columns.
        ///     A `bool` is enough because the option has only an on and off state.
        /// Why:
        ///     Scripts read the JSON form while a person reads the table form.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const json: boolean = args.includes('--json');
        /// ```
        #[arg(long)]
        json: bool,
    },
    /// Give a live session a wall name,
    /// even if its host lacks titles.
    Name {
        /// What:
        ///     `agent` is the host family of the session to rename.
        ///     `String` is an owned growable UTF-8 buffer with sibling the borrowed view `&str`.
        /// Why:
        ///     The service receives this value from JSON.
        ///     It looks up the session by family and ID before storing the alias.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const agent: string = familyName;
        /// ```
        agent: String,
        /// What:
        ///     `id` is the host's own session identifier for the live session.
        ///     `String` is owned because the value travels over the socket and outlives the argument list.
        /// Why:
        ///     The lookup matches both family and ID so a session on another host is never renamed by mistake.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: string = sessionId;
        /// ```
        id: String,
        /// What:
        ///     `name` is the new wall alias to address the session with.
        ///     `String` is owned because the service stores it and validates its characters.
        /// Why:
        ///     `service::dispatch` refuses empty names and reserved group names before writing the alias row.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const name: string = alias;
        /// ```
        name: String,
    },
    /// Inspect pending and attempted delivery of a post.
    Status {
        /// What:
        ///     `id` is the post ID whose notice deliveries should be inspected.
        ///     `i64` matches the SQLite post row ID and the history command integer type.
        /// Why:
        ///     `history::status` queries the deliveries table for this post and explains queued or failed notices.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: number = postId;
        /// ```
        id: i64,
    },
    /// Preview or confirm deleting history older than a post ID.
    /// Pending notices are kept.
    Clear {
        /// What:
        ///     `before` is the exclusive post ID cutoff for clearing history.
        ///     `i64` matches the post ID type used by SQLite and the other history commands.
        /// Why:
        ///     `history::clear` deletes only posts with a smaller ID and leaves pending notices untouched.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const before: number = cutoffId;
        /// ```
        #[arg(long)]
        before: i64,
        /// What:
        ///     `preview` asks for a list of eligible posts without deleting anything.
        ///     A `bool` is enough because this is a one-shot mode flag.
        ///     The clap `conflicts_with` setting refuses combining it with `confirm`.
        /// Why:
        ///     A person can check what the cutoff would remove before approving the deletion.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const preview: boolean = args.includes('--preview');
        /// ```
        #[arg(long, conflicts_with = "confirm")]
        preview: bool,
        /// What:
        ///     `confirm` asks for the actual deletion of eligible posts.
        ///     A `bool` is enough because this is a one-shot mode flag.
        /// Why:
        ///     `history::clear` requires exactly one of `preview` or `confirm` so a clear is never implicit.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const confirm: boolean = args.includes('--confirm');
        /// ```
        #[arg(long)]
        confirm: bool,
    },
    /// Manage journal rules:
    /// status,
    /// preview,
    /// add,
    /// route,
    /// remove,
    /// show.
    #[command(
        after_help = "aw journal preview --user-unit=sleigh.service --priority=err\naw journal add --unit=workshop.service --priority=warning\naw journal route workshop @claude\naw journal show 12"
    )]
    Journal {
        /// What:
        ///     `args` holds the raw words after the `journal` subcommand for `journal::command` to read.
        ///     The clap attributes accept trailing arguments and values that start with a hyphen.
        ///     `Vec<String>` is an owned growable list because the journal subcommands have their own option shapes.
        /// Why:
        ///     Journal command parsing lives in the journal module so clap only has to pass the words through.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const args: string[] = argv.slice(journalIndex + 1);
        /// ```
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Stop this account's service.
    /// The next command starts it again.
    Shutdown,
    /// Bind a live session to its process.
    /// Prints its signal path.
    Register {
        /// What:
        ///     `agent` is the host family of the session being registered.
        ///     `String` is owned because the value travels over the socket and into SQLite.
        /// Why:
        ///     `sessions::register` checks that it is one of the known host families.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const agent: string = familyName;
        /// ```
        agent: String,
        /// What:
        ///     `id` is the host's own identifier for this session.
        ///     `String` is owned because the service stores it as a session key.
        /// Why:
        ///     Registration rejects empty or control-character IDs and uses the ID to match hooks later.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: string = sessionId;
        /// ```
        id: String,
        /// What:
        ///     `name` is an optional wall alias for the session.
        ///     `Option<String>` distinguishes no name from an empty name.
        ///     The sibling of `Option` is an empty string which cannot tell omission from a deliberate blank name.
        /// Why:
        ///     When omitted `sessions::register` keeps the session's existing stored name.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const name: string | undefined = option('--name');
        /// ```
        #[arg(long)]
        name: Option<String>,
        /// What:
        ///     `pid` is an optional owning process ID for the session.
        ///     `Option<u32>` uses no sentinel PID and `u32` matches Linux process IDs.
        ///     The sibling integer types are `i32` for signed values and `usize` for memory sizes.
        /// Why:
        ///     When omitted `service::dispatch` uses the calling process's parent as the owner process.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const pid: number | undefined = option('--pid');
        /// ```
        #[arg(long)]
        pid: Option<u32>,
        /// What:
        ///     `wake` chooses how the session's notices are signalled.
        ///     The value `event` waits for a host event.
        ///     The value `file` writes a signal file that a Claude watch hook reads.
        ///     `String` holds one of those two words because the session table also stores `codex` from hooks.
        ///     The sibling of a plain string is a dedicated enum for the closed set of modes.
        /// Why:
        ///     `delivery::Signals::tick` checks this mode to decide whether to write a file or queue an event wake.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const wake: 'file' | 'event' = option('--wake') ?? 'event';
        /// ```
        #[arg(long,default_value="event",value_parser=["file","event"])]
        wake: String,
    },
    /// Retire a session.
    Unregister {
        /// What:
        ///     `agent` is the host family of the session to retire.
        ///     `String` is owned because it arrives from the command line and crosses the socket.
        /// Why:
        ///     The service matches both family and ID before deleting the session and its signal file.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const agent: string = familyName;
        /// ```
        agent: String,
        /// What:
        ///     `id` is the host's own identifier for the session to retire.
        ///     `String` is owned because it is serialized in the wire message and compared in the database.
        /// Why:
        ///     The pair of family and ID identifies exactly one live registration to remove.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: string = sessionId;
        /// ```
        id: String,
    },
    /// Fetch notices for a registered adapter.
    Pending {
        /// What:
        ///     `agent` is the host family of the adapter asking for notices.
        ///     `String` is owned because the value travels over the socket to the service.
        /// Why:
        ///     The service looks up the live session by family and ID before claiming its queued notices.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const agent: string = familyName;
        /// ```
        agent: String,
        /// What:
        ///     `id` is the host's own identifier for the adapter session.
        ///     `String` is owned because it is stored in and compared against the session table.
        /// Why:
        ///     The lookup refuses an unknown or offline session instead of returning another session's notices.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: string = sessionId;
        /// ```
        id: String,
        /// What:
        ///     `json` asks for the claimed notices as a JSON array instead of reference lines.
        ///     A `bool` is enough because this flag only selects the output encoding.
        /// Why:
        ///     Host adapters can parse the JSON notice list while a shell reads the text references.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const json: boolean = args.includes('--json');
        /// ```
        #[arg(long)]
        json: bool,
    },
    /// Confirm a list of handed-off notices.
    Ack {
        /// What:
        ///     `agent` is the host family of the adapter that received the notices.
        ///     `String` is owned because it travels over the socket and matches the session key.
        /// Why:
        ///     The service locates the session by family and ID before marking these posts delivered.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const agent: string = familyName;
        /// ```
        agent: String,
        /// What:
        ///     `id` is the host's own identifier for the adapter session.
        ///     `String` is owned because it is serialized in the wire message and compared to the session row.
        /// Why:
        ///     Only notices belonging to this exact live session may be marked as handed off.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const id: string = sessionId;
        /// ```
        id: String,
        /// What:
        ///     `posts` is the list of post IDs the host has received.
        ///     `Vec<i64>` is an owned growable list of 64-bit SQLite post IDs.
        ///     Its siblings are a borrowed slice `&[i64]` and a fixed array `[i64; N]`.
        ///     The clap `required` attribute refuses an acknowledgement with no post.
        /// Why:
        ///     `delivery::ack` changes only claimed deliveries for this session and these post IDs to handed off.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const posts: number[] = [];
        /// ```
        #[arg(required = true)]
        posts: Vec<i64>,
    },
    /// Host integration.
    /// Reads one JSON event on standard input.
    Hook {
        /// What:
        ///     `agent` is the host family that sent the hook event.
        ///     `String` is owned because it is part of the wire request sent to the service.
        /// Why:
        ///     The hook handler validates it and uses it to choose the wake mode and response shape.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const agent: string = familyName;
        /// ```
        agent: String,
        /// What:
        ///     `event` is the host's event name such as `SessionStart` or `UserPromptSubmit`.
        ///     `String` is owned because it arrives on the command line and crosses the socket.
        /// Why:
        ///     The hook handler decides whether to register or retire sessions or inject notices from this name.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const event: string = eventName;
        /// ```
        event: String,
        /// What:
        ///     `payload` is the host event as a dynamic JSON `Value`.
        ///     `#[arg(skip)]` hides it from clap because `parse` reads and filters it from standard input.
        ///     `Value` is an owned JSON tree with typed structs as its sibling for a fixed event shape.
        /// Why:
        ///     Hosts differ in their event fields.
        ///     `parse` keeps only safe identity and path strings before dispatch.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const payload: unknown = JSON.parse(readStdinText());
        /// ```
        #[arg(skip)]
        payload: serde_json::Value,
    },
    /// Start the long-running wall service without a client request.
    /// The clap `hide` setting keeps this internal command out of help text.
    #[command(hide = true)]
    Serve,
}

/// What:
///     `Request` is the one-line JSON envelope a client sends to the service over the Unix socket.
///     `version` records the client binary's version and `action` is the command to run.
///     `caller` carries the identity of the process that started the request.
/// Why:
///     The service checks the version to restart a stale daemon and uses the caller to verify the sender.
///     Keeping the envelope in one struct makes the wire format shared by client and server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { version: string; action: Action; caller: Caller };
/// ```
#[derive(Serialize, Deserialize)]
pub struct Request {
    /// What:
    ///     `version` is the client's package version compiled in by `env!`.
    ///     `String` is owned because deserialization must build a value with its own bytes.
    /// Why:
    ///     The service compares it with its own version and drops the socket when they differ.
    ///     The client then retries once against the newly started matching service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const version: string = packageJson.version;
    /// ```
    pub version: String,
    /// What:
    ///     `action` is the parsed command the user wants the service to execute.
    ///     `Action` is the same enum clap builds from the command line.
    /// Why:
    ///     The service matches on this value and dispatches to the matching store or history or hook handler.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const action: Action = parsedAction;
    /// ```
    pub action: Action,
    /// What:
    ///     `caller` is the identity record of the process that sent this request.
    ///     `Caller` is the record from `sessions` holding the PID and environment hints.
    /// Why:
    ///     The service verifies the caller against live sessions before routing a post or accepting a hook.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const caller: Caller = Caller.current();
    /// ```
    pub caller: Caller,
}

/// What:
///     `Response` is the JSON reply the service sends for one request.
///     Its flags tell `main` what to print and which exit status to return.
///     `#[derive(Default)]` provides the all-false and empty starting value.
/// Why:
///     One reply type carries normal output and hook wake behavior without a second socket format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Response = {
///   restart: boolean; out: string; warning: string;
///   failed: boolean; wake: boolean; ack: [string, string, number[]] | null;
/// };
/// ```
#[derive(Default, Serialize, Deserialize)]
pub struct Response {
    /// What:
    ///     `restart` tells the client that the service is stopping or refused this version and should retry.
    ///     A `bool` is enough because the reply either asks for one retry or does not.
    /// Why:
    ///     `service::request` exchanges the request a second time only when this flag is true.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const restart: boolean = false;
    /// ```
    pub restart: bool,
    /// What:
    ///     `out` is the normal standard output text that `main` prints before exiting.
    ///     `String` is owned because the value is decoded from JSON over the socket.
    ///     Its sibling `&str` would borrow from the received buffer and cannot live in a decoded struct.
    /// Why:
    ///     Commands return their human or JSON output through this field and an empty string prints nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const out: string = '';
    /// ```
    pub out: String,
    /// What:
    ///     `warning` is the standard error text that `main` prints for warnings or hook wake references.
    ///     `String` is owned because it is decoded from the wire response.
    /// Why:
    ///     Warnings must not mix with stdout and Claude's async wake contract expects its reference on stderr.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const warning: string = '';
    /// ```
    pub warning: String,
    /// What:
    ///     `failed` marks a command that ran but failed and should leave a nonzero exit status.
    ///     A `bool` separates a reported failure from a transport error that has no response at all.
    /// Why:
    ///     `main` returns `ExitCode::FAILURE` when this flag is true while still printing the reply text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const failed: boolean = false;
    /// ```
    pub failed: bool,
    /// What:
    ///     `wake` asks the hook client to exit with status 2 after printing the reference on stderr.
    ///     A `bool` matches the single Claude async wake signal.
    /// Why:
    ///     `main` checks this before `failed` so a wake keeps Claude's exit code contract of 2.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const wake: boolean = false;
    /// ```
    pub wake: bool,
    /// What:
    ///     `ack` is an optional triple of host agent and session ID and post IDs to confirm after printing.
    ///     `Option` gives absence without an empty tuple because no acknowledgement is not the same as none to send.
    ///     The sibling of a tuple is a named struct with three fields.
    ///     `Vec<i64>` is owned because the decoded reply owns the dynamic list of post IDs.
    /// Why:
    ///     `main` sends `Action::Ack` after the host receives the printed text.
    ///     Hooks leave it `None` when no notice was claimed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ack: [string, string, number[]] | null = null;
    /// ```
    pub ack: Option<(String, String, Vec<i64>)>,
}

/// What:
///     The inherent methods of `Response` provide small constructors for replies.
/// Why:
///     Construction lives beside the fields so every caller starts from the same defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Response {
///   static text(out: string): Response { return { ...new Response(), out }; }
/// }
/// ```
impl Response {
    /// What:
    ///     `Response::text` builds a response whose only non-default field is `out`.
    ///     `String` is owned because the reply keeps the text after the caller returns.
    /// Why:
    ///     Normal service replies have output text and no restart or failure flag.
    ///     The struct update syntax copies every other field from `Response::default`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static text(out: string): Response {
    ///   return { restart: false, out, warning: '', failed: false, wake: false, ack: null };
    /// }
    /// ```
    pub fn text(out: String) -> Self {
        return Self {
            out,
            ..Self::default()
        };
    }
}

/// What:
///     `parse` turns the process arguments into one `Action`.
///     It reads `std::env::args` as an owned `Vec<String>` and handles `aw send` itself before clap sees it.
///     The send branch collects leading `@` targets and preserves a literal `--` before collecting message words.
///     When no words remain it reads the post body from standard input and rejects a blank body.
///     Every other command is parsed by clap from the same raw argument list.
///     For `Hook` it reads the JSON event object from standard input and keeps only safe string fields.
///     `Result<Action>` returns the parsed action or an error with context describing what was wrong.
/// Why:
///     Target addresses before `--` need custom handling so text after them is never treated as an address.
///     Filtering hook payloads here keeps prompts and tool output out of the service protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parse(): Action {
///   const raw = process.argv;
///   if (raw[1] === 'send' && !['-h', '--help'].includes(raw[2] ?? '')) {
///     const targets = takeWhile(raw.slice(2), arg => arg.startsWith('@'));
///     let words = raw.slice(2 + targets.length);
///     if (words[0] === '--') words = words.slice(1);
///     if (words.length === 0) words = [readStdinText()];
///     if (!words.some(word => word.trim() !== '')) throw new Error('Provide message text or pipe it into aw send');
///     return { kind: 'Send', targets, words };
///   }
///   const action = clapParse(raw);
///   if (action.kind === 'Hook') action.payload = keepSafeFields(JSON.parse(readStdinText()));
///   return action;
/// }
/// ```
pub fn parse() -> Result<Action> {
    let raw: Vec<String> = std::env::args().collect();
    // Preserve a literal -- even before the first word. Clap normally removes it.
    if raw.get(1).map(String::as_str) == Some("send")
        && !matches!(raw.get(2).map(String::as_str), Some("-h" | "--help"))
    {
        let mut it = raw.into_iter().skip(2).peekable();
        let mut targets = Vec::new();
        while it.peek().is_some_and(|arg| return arg.starts_with('@')) {
            targets.push(it.next().context("Missing leading target")?);
        }
        if it.peek().is_some_and(|arg| return arg == "--") {
            it.next();
        }
        let mut words: Vec<String> = it.collect();
        if words.is_empty() {
            let mut body = String::new();
            io::stdin().read_to_string(&mut body)?;
            words.push(body);
        }
        ensure!(
            words.iter().any(|s| return !s.trim().is_empty()),
            "Provide message text or pipe it into aw send"
        );
        return Ok(Action::Send {
            targets,
            words,
        });
    }
    let mut action = Options::parse_from(raw).command;
    if let Action::Hook {
        payload,
        ..
    } = &mut action
    {
        *payload = serde_json::from_reader(io::stdin().lock())
            .context("Expected a JSON hook event on stdin")?;
        // Keep the prompt, tool arguments and result out of the service protocol.
        payload
            .as_object_mut()
            .context("Expected a JSON object from the host")?
            .retain(|key, value| {
                return value.is_string()
                    && matches!(
                        key.as_str(),
                        "session_id"
                            | "thread_id"
                            | "conversationId"
                            | "session_title"
                            | "session_name"
                            | "conversationTitle"
                            | "thread_name"
                            | "file_path"
                    );
            });
    }
    return Ok(action);
}
