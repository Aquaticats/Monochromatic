//! Agent wall.
//! Session identity feeds routing,
//! routing creates deliveries,
//! and host adapters
//! claim them.
//! The service serializes changes and owns the journal follower.
mod command;
mod delivery;
mod history;
mod hooks;
mod journal;
mod service;
mod sessions;
mod store;

use anyhow::{
    Context,
    Result,
};
use command::{
    Action,
    Response,
};
use std::{
    io::{
        self,
        Write,
    },
    process::ExitCode,
};

fn run() -> Result<ExitCode> {
    let action = command::parse()?;
    let paths = service::Paths::private()?;
    if matches!(action, Action::Serve) {
        service::serve(&paths)?;
        return Ok(ExitCode::SUCCESS);
    }
    let Response {
        out,
        warning,
        failed,
        wake,
        ack,
        ..
    } = service::request(&paths, action)?;
    if !out.is_empty() {
        let mut stdout = io::stdout().lock();
        writeln!(stdout, "{out}")?;
        stdout.flush()?;
    }
    if !warning.is_empty() {
        writeln!(io::stderr().lock(), "{warning}")?;
    }
    if let Some((agent, id, posts)) = ack {
        // ACK only after handing the reference to the host's output channel.
        service::request(
            &paths,
            Action::Ack {
                agent,
                id,
                posts,
            },
        )
        .context("Acknowledging the wall notice")?;
    }
    if wake {
        // Claude's asyncRewake contract is exit 2 with a fixed reference on stderr.
        return Ok(ExitCode::from(2));
    }
    if failed {
        return Ok(ExitCode::FAILURE);
    }
    return Ok(ExitCode::SUCCESS);
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => return code,
        Err(error) => {
            eprintln!("aw: {error:#}");
            return ExitCode::FAILURE;
        }
    }
}
