//! Reads the module's stdin protocol lines and writes the protocol replies.
//!
//! Starts the stdin reader thread,
//!  parses parameter blocks and message text,
//!  and answers the server commands that need no speech hold.

/// Imports the channel the stdin reader thread sends lines through.
use std::sync::mpsc;

/// Imports `BufRead`,
/// `Read`,
/// and `Write` for stdin lines and protocol replies.
use std::io::{
    BufRead,
    BufReader,
    Write,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// Imports the command-word helper from the module root.
use super::command_word;

/// Writes one protocol line to stdout and flushes it.
///
/// What:
///      `fn emit_protocol(text: &str) -> Result<()>`.
/// Why:
///       `speech-dispatcher` reads each reply immediately,
///  so a buffered line would stall the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emitProtocol(text: string): void { stdout.write(text); }
/// ```
pub(super) fn emit_protocol(text: &str) -> Result<()> {
    let stdout = std::io::stdout();
    let mut handle = stdout.lock();
    handle
        .write_all(text.as_bytes())
        .context("writing to the speech-dispatcher module protocol")?;
    return handle
        .flush()
        .context("flushing the speech-dispatcher module protocol");
}

/// Starts the thread that reads stdin lines into a channel.
///
/// What:
///      `fn start_stdin_line_reader() -> Result<mpsc::Receiver<std::io::Result<String>>>`.
/// Why:
///       The main module loop must wait for a hold deadline and still receive `STOP` or `QUIT`
///  immediately;
///  a channel with a receive timeout allows both without a second protocol parser.
///
/// # Errors
///
/// Fails when the reader thread cannot be started.
pub(super) fn start_stdin_line_reader() -> Result<mpsc::Receiver<std::io::Result<String>>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("speech-module-stdin".to_owned())
        .spawn(move || {
            let stdin = std::io::stdin();
            let mut reader = BufReader::new(stdin.lock());
            loop {
                let mut line = String::new();
                match reader.read_line(&mut line) {
                    Ok(0) => return,
                    Ok(_) => {
                        if sender.send(Ok(line)).is_err() {
                            return;
                        }
                    }
                    Err(error) => {
                        let sent = sender.send(Err(error));
                        if sent.is_err() {
                            return;
                        }
                        return;
                    }
                }
            }
        })
        .context("starting the speech recording module stdin reader")?;
    return Ok(receiver);
}

/// Receives one stdin line,
/// blocking until it arrives.
///
/// What:
///      `fn receive_line(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<Option<String>>`.
///  Returns `None` when the pipe closed.
/// Why:
///       Commands outside a hold wait indefinitely for `speech-dispatcher`.
///
/// # Errors
///
/// Fails when reading stdin reported an error.
pub(super) fn receive_line(
    receiver: &mpsc::Receiver<std::io::Result<String>>
) -> Result<Option<String>> {
    return match receiver.recv() {
        Ok(Ok(line)) => Ok(Some(line)),
        Ok(Err(error)) => Err(error).context("reading a speech-dispatcher module command"),
        Err(_disconnected) => Ok(None),
    };
}

/// Reads parameter lines up to and including the terminating `.` line.
///
/// What:
///      `fn read_parameter_block(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<Vec<String>>`.
/// Why:
///       `SET`,
///      `AUDIO`,
///      and `LOGLEVEL` each send a block ended by `.\n`;
///  reading the block keeps the next command aligned.
///
/// # Errors
///
/// Fails on a stdin error or an unexpected end of pipe before the terminator.
pub(super) fn read_parameter_block(
    receiver: &mpsc::Receiver<std::io::Result<String>>
) -> Result<Vec<String>> {
    let mut parameters: Vec<String> = Vec::new();
    loop {
        let Some(line) = receive_line(receiver)? else {
            bail!("speech-dispatcher closed the module pipe inside a parameter block");
        };
        let word = command_word(&line);
        if word == "." {
            return Ok(parameters);
        }
        parameters.push(word.to_owned());
    }
}

/// Reads the message text of `SPEAK`,
/// `CHAR`,
/// `KEY`,
/// or `SOUND_ICON`.
///
/// What:
///      `fn read_message_text(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<String>`.
///  Removes the doubled leading dot `speech-dispatcher` adds and the final newline,
///  as the reference module's `cmd_speak` does.
/// Why:
///       The client's text may contain lines beginning with a dot and spans several lines.
///
/// # Errors
///
/// Fails on a stdin error or an unexpected end of pipe before the terminator.
pub(super) fn read_message_text(
    receiver: &mpsc::Receiver<std::io::Result<String>>
) -> Result<String> {
    let mut text = String::new();
    loop {
        let Some(line) = receive_line(receiver)? else {
            bail!("speech-dispatcher closed the module pipe inside a message");
        };
        if command_word(&line) == "." {
            if text.ends_with('\n') {
                text.pop();
            }
            return Ok(text);
        }
        if let Some(rest) = line.strip_prefix('.') {
            text.push_str(rest);
        } else {
            text.push_str(&line);
        }
    }
}

/// Handles the `AUDIO` command block and reports whether the module refuses server-side audio.
///
/// What:
///      `fn handle_audio(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<()>`.
///  Rejects an `audio_output_method=server` block so `speech-dispatcher` uses its module-local
///  audio path with no audio device open,
///  and accepts the follow-up block without opening any device.
/// Why:
///       Accepting server audio makes `speech-dispatcher` open the host's real audio device
///  even though this module sends no samples;
///  a recording module must make no sound and touch no host audio.
///
/// # Errors
///
/// Fails on a stdin error or an unexpected end of pipe.
pub(super) fn handle_audio(receiver: &mpsc::Receiver<std::io::Result<String>>) -> Result<()> {
    emit_protocol("207 OK RECEIVING AUDIO SETTINGS\n")?;
    let parameters = read_parameter_block(receiver)?;
    let server_audio = parameters
        .iter()
        .any(|parameter| return parameter == "audio_output_method=server");
    if server_audio {
        emit_protocol("303 ERROR INVALID PARAMETER OR VALUE\n")?;
        return Ok(());
    }
    emit_protocol("203 OK AUDIO INITIALIZED\n")?;
    return Ok(());
}
