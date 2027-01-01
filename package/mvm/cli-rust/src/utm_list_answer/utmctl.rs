//! What:
//!     Runs one bounded `utmctl` call on the Mac over the kept SSH connection.
//! Why:
//!     UTM's list is read and an ended machine is stopped or deleted through `utmctl`,
//!     with today's timeout and failure words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utmctl.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentence trims `utmctl`'s streams the way JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared Mac shell quoting helper.
/// What:
///     `posix_quote` quotes one word for the Mac's shell.
///     Its sibling is PowerShell quoting.
/// Why:
///     The `utmctl` command line is passed as one `sh -c` word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const posixQuote = (text) => `'${text.replaceAll("'", "'\\''")}'`;
/// ```
use crate::host_notes_and_files::host_files::posix_quote;

/// Import the host caller and its call answer.
/// What:
///     `HostSsh` holds settings and warnings and `HostCommandAnswer` holds status and streams.
///     Their sibling is today's `runOnHost` and `HostCommandAnswer`.
/// Why:
///     Every `utmctl` call travels the kept SSH connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from '../hosts/index.ts';
/// ```
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    run_on_host,
};

/// Import the UTM settings that name the `utmctl` program.
use super::utm_settings::UtmSettings;

/// Run one bounded `utmctl` call over the kept SSH connection.
/// What:
///     `pub(super) fn run_utmctl` quotes the command words and arguments into one `sh -c` line,
///     runs it within the call's bound and turns a host timeout into today's UTM sentence.
///     Its sibling is today's `runUtmctl`.
/// Why:
///     A call that never answers must be named as UTM's own silence,
///     and no call is retried or closes UTM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runUtmctl({ alias, args, deadlineMs }) { ... }
/// ```
pub(super) fn run_utmctl(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    args: &[&str],
) -> Result<HostCommandAnswer, String> {
    let mut words: Vec<String> = settings.command.clone();
    for arg in args {
        words.push((*arg).to_owned());
    }
    let quoted: Vec<String> = words
        .iter()
        .map(|word| return posix_quote(word.as_str()))
        .collect();
    let script: String = quoted.join(" ");
    let remote_words: Vec<String> = vec![
        String::from("sh"),
        String::from("-c"),
        posix_quote(script.as_str()),
    ];
    let deadline_ms: u64 = settings.timeout_ms;
    return match run_on_host(
        host,
        alias,
        remote_words.as_slice(),
        Option::None,
        deadline_ms,
    ) {
        Ok(answer) => Ok(answer),
        Err(error) => {
            // A host no-answer sentence names the host and the command bound; UTM's own sentence says a question may stand at the screen.
            if error.message.contains("did not answer") {
                return Err(format!(
                    "UTM does not answer; a question may stand at the Mac's screen (host {alias} gave no answer within {deadline_ms} ms)"
                ));
            }
            return Err(error.message);
        }
    };
}

/// Run one `utmctl` call and refuse a nonzero answer.
/// What:
///     `pub(super) fn utmctl_or_throw` runs the call and answers standard output or today's failure sentence.
///     Its sibling is today's `utmctlOrThrow`.
/// Why:
///     Listing UTM's rows refuses a failed `utmctl list` in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function utmctlOrThrow({ alias, args }) { const answer = await runUtmctl({ alias, args }); if (answer.status !== 0) throw new UtmCommandFailedError(...); return answer.stdout; }
/// ```
pub(super) fn utmctl_or_throw(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    args: &[&str],
) -> Result<String, String> {
    let answer: HostCommandAnswer = run_utmctl(host, alias, settings, args)?;
    if answer.status != 0 {
        let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
        let stdout_trimmed: String = trim_javascript(answer.stdout.as_str()).to_owned();
        let said: String = if !stderr_trimmed.is_empty() {
            stderr_trimmed
        } else if !stdout_trimmed.is_empty() {
            stdout_trimmed
        } else {
            String::from("no output")
        };
        return Err(format!(
            "utmctl {} failed with status {}: {said}",
            args.join(" "),
            answer.status
        ));
    }
    return Ok(answer.stdout);
}
