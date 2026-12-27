//! CLI grammar and local wire protocol.
//! Only a leading sequence of target arguments can route a post.
pub use crate::sessions::Caller;
use anyhow::{
    Context,
    Result,
    ensure,
};
use clap::{
    Parser,
    Subcommand,
};
use serde::{
    Deserialize,
    Serialize,
};
use std::io::{
    self,
    Read,
};

#[derive(Parser)]
#[command(
    name = "aw",
    version,
    about = "One account-wide inbox for local agent sessions"
)]
struct Options {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand, Deserialize, Serialize)]
pub enum Action {
    /// Post quietly,
    /// or prefix with @everyone, @agent, @name or @id.
    /// Read stdin when no text follows.
    #[command(
        after_help = "aw send @claude @fern -- 'Check the patch'\naw send -- '@everyone is literal'"
    )]
    Send {
        #[arg(skip)]
        targets: Vec<String>,
        #[arg(
            value_name = "TARGET_OR_TEXT",
            trailing_var_arg = true,
            allow_hyphen_values = true
        )]
        words: Vec<String>,
    },
    /// Retry missed recipients of an existing post without reposting.
    Notify {
        id: i64,
        #[arg(required = true)]
        targets: Vec<String>,
    },
    /// Read the newest page or a single post.
    Read {
        id: Option<i64>,
        #[arg(long)]
        before: Option<i64>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        json: bool,
    },
    /// List registered live recipients.
    Who {
        #[arg(long)]
        json: bool,
    },
    /// Give a live session a wall name,
    /// even if its host lacks titles.
    Name {
        agent: String,
        id: String,
        name: String,
    },
    /// Inspect pending and attempted delivery of a post.
    Status { id: i64 },
    /// Preview or confirm deleting history older than a post ID.
    /// Pending notices are kept.
    Clear {
        #[arg(long)]
        before: i64,
        #[arg(long, conflicts_with = "confirm")]
        preview: bool,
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
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Stop this account's service.
    /// The next command starts it again.
    Shutdown,
    /// Bind a live session to its process.
    /// Prints its signal path.
    Register {
        agent: String,
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        pid: Option<u32>,
        #[arg(long,default_value="event",value_parser=["file","event"])]
        wake: String,
    },
    /// Retire a session.
    Unregister { agent: String, id: String },
    /// Fetch notices for a registered adapter.
    Pending {
        agent: String,
        id: String,
        #[arg(long)]
        json: bool,
    },
    /// Confirm a list of handed-off notices.
    Ack {
        agent: String,
        id: String,
        #[arg(required = true)]
        posts: Vec<i64>,
    },
    /// Host integration.
    /// Reads one JSON event on standard input.
    Hook {
        agent: String,
        event: String,
        #[arg(skip)]
        payload: serde_json::Value,
    },
    #[command(hide = true)]
    Serve,
}

#[derive(Serialize, Deserialize)]
pub struct Request {
    pub version: String,
    pub action: Action,
    pub caller: Caller,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Response {
    pub restart: bool,
    pub out: String,
    pub warning: String,
    pub failed: bool,
    pub wake: bool,
    pub ack: Option<(String, String, Vec<i64>)>,
}

impl Response {
    pub fn text(out: String) -> Self {
        return Self {
            out,
            ..Self::default()
        };
    }
}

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
