//! Sends recorded utterances to the user's speech service over SSIP.
//!
//! Only the hidden recording module uses this client.
//! It connects outside Orca's sandbox to the address the session resolved,
//! makes one speech-dispatcher SSIP connection,
//! and sends each utterance after the recording module appends its record.
//! Connection,
//! write,
//! reply,
//! and protocol errors all name the service address,
//! so an unreachable or broken service can never look like silence.

/// Imports `BufRead`,
///  `BufReader`,
///  `Read`,
///  `Write`,
///  and `io` for line-oriented SSIP reads and writes over either stream kind.
use std::io::{
    self,
    BufRead,
    BufReader,
    Read,
    Write,
};

/// Imports TCP networking types for an `inet_socket` speech service.
use std::net::{
    TcpStream,
    ToSocketAddrs,
};

/// Imports the Unix socket stream type for a `unix_socket` speech service.
use std::os::unix::net::UnixStream;

/// Imports `Result` and `bail` from anyhow.
use anyhow::{
    Result,
    bail,
};

/// Imports the shared bound that ends a stalled step instead of waiting forever.
use crate::bus_step_bound::BUS_STEP_BOUND;

/// Imports lazy error text for failures that build a message only when they happen.
use crate::lazy_error_text::with_message;

/// Imports the parsed speech service address,
///  its plain description,
///  and the service label used in errors.
use crate::speech_service_address::{
    SpeechServiceAddress,
    USER_SPEECH_SERVICE_LABEL,
};

/// A connected stream to either kind of speech service.
///
/// What:
///      `enum SpeechServiceStream { Unix(UnixStream), Inet(TcpStream) }`.
///  One value implements `Read` and `Write` over whichever stream the address selected.
/// Why:
///       The SSIP client reads and writes one stream without duplicating line parsing per transport.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpeechServiceStream = { kind: 'unix'; socket: UnixSocket } | { kind: 'inet'; socket: TcpSocket };
/// ```
enum SpeechServiceStream {
    /// Unix-domain socket stream.
    Unix(
        /// Connected Unix stream.
        UnixStream,
    ),
    /// TCP socket stream.
    Inet(
        /// Connected TCP stream.
        TcpStream,
    ),
}

/// Implementing `Read` so `BufReader` reads SSIP replies from either stream kind.
impl Read for SpeechServiceStream {
    /// Reads bytes from the underlying stream into `buffer`.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        return match self {
            SpeechServiceStream::Unix(stream) => stream.read(buffer),
            SpeechServiceStream::Inet(stream) => stream.read(buffer),
        };
    }
}

/// Implementing `Write` so the SSIP client writes commands and messages to either stream kind.
impl Write for SpeechServiceStream {
    /// Writes bytes to the underlying stream.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> io::Result<usize> {
        return match self {
            SpeechServiceStream::Unix(stream) => stream.write(buffer),
            SpeechServiceStream::Inet(stream) => stream.write(buffer),
        };
    }

    /// Flushes buffered bytes to the underlying stream.
    fn flush(&mut self) -> io::Result<()> {
        return match self {
            SpeechServiceStream::Unix(stream) => stream.flush(),
            SpeechServiceStream::Inet(stream) => stream.flush(),
        };
    }
}

/// A live SSIP connection to the user's speech service.
///
/// What:
///      `pub(crate) struct AudibleSpeechService { address: SpeechServiceAddress, reader: BufReader<SpeechServiceStream> }`.
///  Holds the parsed address for error messages and a buffered reader over the stream.
/// Why:
///       The recording module keeps one connection for the session and forwards every utterance and stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AudibleSpeechService {
///   address: SpeechServiceAddress;
///   reader: BufferedReader<SpeechServiceStream>;
/// }
/// ```
pub(crate) struct AudibleSpeechService {
    /// Parsed address of the user's speech service.
    address: SpeechServiceAddress,
    /// Line reader and writer over the connected stream.
    reader: BufReader<SpeechServiceStream>,
}

/// Applies the shared step bound to a connected stream.
///
/// What:
///      `fn bound_stream(stream: &SpeechServiceStream, address: &SpeechServiceAddress) -> Result<()>`.
/// Why:
///       A service that accepts the connection but stops answering must fail at the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boundStream(stream: SpeechServiceStream, address: SpeechServiceAddress): void {
///   stream.setTimeout(5000);
/// }
/// ```
fn bound_stream(
    stream: &SpeechServiceStream,
    address: &SpeechServiceAddress,
) -> Result<()> {
    let description = address.describe();
    match stream {
        SpeechServiceStream::Unix(unix_stream) => {
            with_message(
                unix_stream.set_read_timeout(Some(BUS_STEP_BOUND)),
                format_args!(
                    "setting the read timeout on the {USER_SPEECH_SERVICE_LABEL} at {description}"
                ),
            )?;
            with_message(
                unix_stream.set_write_timeout(Some(BUS_STEP_BOUND)),
                format_args!(
                    "setting the write timeout on the {USER_SPEECH_SERVICE_LABEL} at {description}"
                ),
            )?;
        }
        SpeechServiceStream::Inet(tcp_stream) => {
            with_message(
                tcp_stream.set_read_timeout(Some(BUS_STEP_BOUND)),
                format_args!(
                    "setting the read timeout on the {USER_SPEECH_SERVICE_LABEL} at {description}"
                ),
            )?;
            with_message(
                tcp_stream.set_write_timeout(Some(BUS_STEP_BOUND)),
                format_args!(
                    "setting the write timeout on the {USER_SPEECH_SERVICE_LABEL} at {description}"
                ),
            )?;
        }
    }
    return Ok(());
}

/// Connects a stream to the parsed address.
///
/// What:
///      `fn connect_stream(address: &SpeechServiceAddress) -> Result<SpeechServiceStream>`.
/// Why:
///       Separates the transport choice from the SSIP handshake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectStream(address: SpeechServiceAddress): SpeechServiceStream { ... }
/// ```
fn connect_stream(address: &SpeechServiceAddress) -> Result<SpeechServiceStream> {
    let description = address.describe();
    let stream = match address {
        SpeechServiceAddress::UnixSocket(path) => {
            let unix_stream = with_message(
                UnixStream::connect(path),
                format_args!("connecting to the {USER_SPEECH_SERVICE_LABEL} at {description}"),
            )?;
            SpeechServiceStream::Unix(unix_stream)
        }
        SpeechServiceAddress::InetSocket {
            host,
            port,
        } => {
            let mut addresses = with_message(
                (host.as_str(), *port).to_socket_addrs(),
                format_args!("resolving the {USER_SPEECH_SERVICE_LABEL} host at {description}"),
            )?;
            // What: `addresses.next()` borrows the first resolved socket address or None.
            // Why:  connect_timeout needs one concrete socket address.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const socketAddress = addresses.next();
            // ```
            let Some(socket_address) = addresses.next() else {
                bail!(
                    "resolving the {USER_SPEECH_SERVICE_LABEL} host at {description} returned no address"
                );
            };
            let tcp_stream = with_message(
                TcpStream::connect_timeout(&socket_address, BUS_STEP_BOUND),
                format_args!("connecting to the {USER_SPEECH_SERVICE_LABEL} at {description}"),
            )?;
            SpeechServiceStream::Inet(tcp_stream)
        }
    };
    bound_stream(&stream, address)?;
    return Ok(stream);
}

/// Builds the SSIP body for one utterance.
///
/// What:
///      `fn ssip_speak_body(text: &str) -> String`.
///  Normalizes line endings to CRLF and prepends a dot to every body line beginning with a dot.
/// Why:
///       SSIP ends a `SPEAK` body at a line containing only `.`,
///  so a literal dot line must be escaped by doubling its leading dot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ssipSpeakBody(text: string): string {
///   const normalized = text.replaceAll('\r\n', '\n').replaceAll('\r', '\n');
///   return normalized.split('\n').map(line => line.startsWith('.') ? '.' + line : line).join('\r\n');
/// }
/// ```
fn ssip_speak_body(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut body = String::with_capacity(normalized.len() + 2);
    for (index, line) in normalized.split('\n').enumerate() {
        if index > 0 {
            body.push_str("\r\n");
        }
        if line.starts_with('.') {
            body.push('.');
        }
        body.push_str(line);
    }
    return body;
}

/// Connecting and forwarding speech.
impl AudibleSpeechService {
    /// Connects to the user's speech service and sets this client's SSIP name.
    ///
    /// What:
    ///      `pub(crate) fn connect(configuration_text: &str) -> Result<Self>`.
    ///  Parses the canonical address,
    ///      opens the stream,
    ///  bounds its timeouts,
    ///  and sends `SET SELF CLIENT_NAME`.
    /// Why:
    ///       Startup performs the handshake so a missing or refusing service fails before ready.
    ///
    /// # Errors
    ///
    /// Fails naming the user speech service address when parsing,
    ///  connecting,
    ///  or the handshake fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static connect(configurationText: string): AudibleSpeechService { ... }
    /// ```
    pub(crate) fn connect(configuration_text: &str) -> Result<Self> {
        let address = with_message(
            SpeechServiceAddress::parse_configuration_text(configuration_text),
            format_args!(
                "parsing the {USER_SPEECH_SERVICE_LABEL} address {configuration_text:?}"
            ),
        )?;
        let stream = connect_stream(&address)?;
        let reader = BufReader::new(stream);
        let mut service = Self {
            address,
            reader,
        };
        // What: `service.send_command(...)` writes one SSIP command and checks its final reply.
        // Why:  speech-dispatcher expects a client name before it accepts speech from the connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // service.sendCommand('SET SELF CLIENT_NAME "orca:recorder:audible"');
        // ```
        service.send_command("SET SELF CLIENT_NAME \"orca:recorder:audible\"")?;
        return Ok(service);
    }

    /// Writes raw SSIP bytes to the user's speech service.
    ///
    /// What:
    ///      `fn write_ssip(&mut self, text: &str) -> Result<()>`.
    /// Why:
    ///       Commands,
    ///  the body,
    ///  and its terminator all share one write error message naming the service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeSsip(text: string): void { this.stream.write(text); this.stream.flush(); }
    /// ```
    fn write_ssip(
        &mut self,
        text: &str,
    ) -> Result<()> {
        let stream = self.reader.get_mut();
        with_message(
            stream.write_all(text.as_bytes()),
            format_args!(
                "writing to the {USER_SPEECH_SERVICE_LABEL} at {}",
                self.address.describe(),
            ),
        )?;
        return with_message(
            stream.flush(),
            format_args!(
                "flushing the {USER_SPEECH_SERVICE_LABEL} at {}",
                self.address.describe(),
            ),
        );
    }

    /// Writes one SSIP command line ending in CRLF.
    ///
    /// What:
    ///      `fn write_command(&mut self, command: &str) -> Result<()>`.
    /// Why:
    ///       Every SSIP command shares the protocol's required CRLF line ending.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeCommand(command: string): void { this.writeSsip(command + '\r\n'); }
    /// ```
    fn write_command(
        &mut self,
        command: &str,
    ) -> Result<()> {
        let line = format!("{command}\r\n");
        return self.write_ssip(line.as_str());
    }

    /// Reads one complete SSIP reply,
    /// joining continuation lines with `-` after the code.
    ///
    /// What:
    ///      `fn read_reply(&mut self) -> Result<String>`.
    ///  Skips lines whose fourth byte is `-` and returns the final line whose fourth byte is a space.
    /// Why:
    ///       SSIP replies may span multiple lines;
    ///  only the last line carries the result code.
    ///
    /// # Errors
    ///
    /// Fails when the service closes the connection or sends a line that is not an SSIP reply.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readReply(): string {
    ///   while (true) {
    ///     const line = this.reader.readLine();
    ///     if (!line) throw new Error(`the service at ${address} closed the connection`);
    ///     if (line[3] === ' ') return line;
    ///   }
    /// }
    /// ```
    fn read_reply(&mut self) -> Result<String> {
        let description = self.address.describe();
        loop {
            let mut line = String::new();
            let bytes_read = with_message(
                self.reader.read_line(&mut line),
                format_args!(
                    "reading a reply from the {USER_SPEECH_SERVICE_LABEL} at {description}"
                ),
            )?;
            if bytes_read == 0 {
                bail!(
                    "the {USER_SPEECH_SERVICE_LABEL} at {description} closed the connection"
                );
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            let bytes = trimmed.as_bytes();
            let valid_code = bytes.len() >= 4
                && bytes[0].is_ascii_digit()
                && bytes[1].is_ascii_digit()
                && bytes[2].is_ascii_digit()
                && matches!(bytes[3], b' ' | b'-');
            if !valid_code {
                bail!(
                    "the {USER_SPEECH_SERVICE_LABEL} at {description} sent an invalid SSIP reply {trimmed:?}"
                );
            }
            if bytes[3] == b'-' {
                continue;
            }
            // What: `trimmed.to_owned()` copies the final reply line into an owned String.
            // Why:  The caller keeps it past this loop iteration and puts it in errors.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return trimmed;
            // ```
            return Ok(trimmed.to_owned());
        }
    }

    /// Checks that a final SSIP reply starts with a 2xx success code.
    ///
    /// What:
    ///      `fn check_success(&self, command: &str, reply: &str) -> Result<()>`.
    /// Why:
    ///       Any 3xx,
    ///  4xx,
    ///  5xx,
    ///  or event line means the service did not accept the command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function checkSuccess(command: string, reply: string): void {
    ///   const code = Number(reply.slice(0, 3));
    ///   if (code < 200 || code >= 300) throw new Error(`... rejected ${command}: ${reply}`);
    /// }
    /// ```
    fn check_success(
        &self,
        command: &str,
        reply: &str,
    ) -> Result<()> {
        let code_text = reply.get(..3).unwrap_or("");
        let code = with_message(
            code_text.parse::<u16>(),
            format_args!(
                "reading the SSIP reply code from the {USER_SPEECH_SERVICE_LABEL} at {}: {reply:?}",
                self.address.describe(),
            ),
        )?;
        if !(200..300).contains(&code) {
            bail!(
                "the {USER_SPEECH_SERVICE_LABEL} at {} rejected {command:?}: {reply}",
                self.address.describe(),
            );
        }
        // What: `Ok(())` is the successful Result with no payload.
        // Why:  The reply code is in the success range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// Sends one SSIP command and verifies its final reply.
    ///
    /// What:
    ///      `fn send_command(&mut self, command: &str) -> Result<()>`.
    /// Why:
    ///       The handshake and the stop command follow the same write,
    ///  read,
    ///  and check sequence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sendCommand(command: string): void {
    ///   this.writeCommand(command);
    ///   const reply = this.readReply();
    ///   this.checkSuccess(command, reply);
    /// }
    /// ```
    fn send_command(
        &mut self,
        command: &str,
    ) -> Result<()> {
        self.write_command(command)?;
        let reply = self.read_reply()?;
        return self.check_success(command, reply.as_str());
    }

    /// Forwards one utterance to the user's speech service.
    ///
    /// What:
    ///      `pub(crate) fn speak(&mut self, text: &str) -> Result<()>`.
    ///  Sends `SPEAK`,
    ///      then the escaped body and its `.` terminator,
    ///      and checks both replies.
    /// Why:
    ///       This is the audible half of recording each utterance.
    ///
    /// # Errors
    ///
    /// Fails naming the service address when writing,
    ///  reading,
    ///  or the service reply fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// speak(text: string): void {
    ///   this.sendCommand('SPEAK');
    ///   this.writeSsip(ssipSpeakBody(text) + '\r\n.\r\n');
    ///   const reply = this.readReply();
    ///   this.checkSuccess('SPEAK', reply);
    /// }
    /// ```
    pub(crate) fn speak(
        &mut self,
        text: &str,
    ) -> Result<()> {
        // What: `self.write_command("SPEAK")` starts the two-step SSIP message transfer.
        // Why:  The first reply confirms that the service is ready to receive the body.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.writeCommand('SPEAK');
        // ```
        self.write_command("SPEAK")?;
        let ready_reply = self.read_reply()?;
        self.check_success("SPEAK", ready_reply.as_str())?;
        let body = ssip_speak_body(text);
        let payload = format!("{body}\r\n.\r\n");
        self.write_ssip(payload.as_str())?;
        let queued_reply = self.read_reply()?;
        return self.check_success("SPEAK", queued_reply.as_str());
    }

    /// Stops the message this connection is speaking at the user's speech service.
    ///
    /// What:
    ///      `pub(crate) fn stop(&mut self) -> Result<()>`.
    ///  Sends `STOP self` and checks its reply.
    /// Why:
    ///       When Orca cancels or replaces an utterance,
    ///  the audible service must stop the old one too.
    ///
    /// # Errors
    ///
    /// Fails naming the service address when the command or reply fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stop(): void { this.sendCommand('STOP self'); }
    /// ```
    pub(crate) fn stop(&mut self) -> Result<()> {
        return self.send_command("STOP self");
    }
}

/// Unit tests for the SSIP speech service client.
#[cfg(test)]
#[path = "speech_audible_service_tests.rs"]
mod tests;
