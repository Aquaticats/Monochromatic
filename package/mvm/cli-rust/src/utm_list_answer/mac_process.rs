//! What:
//!     Reads and checks Mac process records and attempt folders,
//!     and ends a recorded process with TERM and then KILL.
//! Why:
//!     Listing treats a starter or maker as alive only when both process number and start time match,
//!     and an attempt folder tells whether a machine still stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/{mac-recorded-process,mac-starter-process,mac-guest-note-kind}.ts and hosts/host-maker-process.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's process record parser and answer checks trim like JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = value.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared Mac shell quoting helper and text reader.
use crate::notes_on_a_host::{
    HostOs,
    posix_quote,
    read_host_text,
};

/// Import the host caller and its call answer type.
use crate::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
    base64_encode,
    run_on_host,
};

/// One process a Mac attempt folder recorded.
/// What:
///     `MakerProcess` holds the process number and its `ps -o lstart=` start time.
///     Its sibling is today's `MakerProcess`.
/// Why:
///     Matching both number and start time keeps a reused number from being mistaken for the old process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MakerProcess = { readonly pid: number; readonly startedAt: string };
/// ```
pub(super) struct MakerProcess {
    /// Process number the record names.
    pub(super) pid: i64,
    /// Start time as `ps -o lstart=` printed it.
    pub(super) started_at: String,
}

/// Whether a note names a machine run by mvm's own starter.
/// What:
///     `pub(super) fn is_mac_starter_note(folder: &str) -> bool` checks whether the attempt folder's last part begins `macos-` or `windows-`.
///     Its sibling is today's `isMacStarterNote`.
/// Why:
///     Starter notes read their state from a process record while Linux notes read UTM's rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMacStarterNote = (note) => note.folder.slice(note.folder.lastIndexOf('/') + 1).match(/^(macos|windows)-/) !== null;
/// ```
pub(super) fn is_mac_starter_note(folder: &str) -> bool {
    let base: &str = match folder.rfind('/') {
        Some(index) => &folder[index + 1..],
        None => folder,
    };
    return base.starts_with("macos-") || base.starts_with("windows-");
}

/// Parse one process record.
/// What:
///     `pub(super) fn parse_maker_process` answers nothing for empty text,
///     a process for `<pid><TAB><start time>`,
///     and today's failure sentence for a damaged record.
///     Its sibling is today's `parseMakerProcess`.
/// Why:
///     A damaged process record must name what is wrong instead of silently reading as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMakerProcess(text) { const trimmed = text.trim(); if (trimmed === '') return NO_MAKER_PROCESS; ... }
/// ```
pub(super) fn parse_maker_process(text: &str) -> Result<Option<MakerProcess>, String> {
    let trimmed: String = trim_javascript(text).to_owned();
    if trimmed.is_empty() {
        return Ok(Option::None);
    }
    let tab: usize = match trimmed.find('\t') {
        Some(index) => index,
        None => {
            return Err(String::from(
                "the maker process record holds no start time beside the process number",
            ));
        }
    };
    let pid_text: &str = &trimmed[..tab];
    let pid_trimmed: String = trim_javascript(pid_text).to_owned();
    let pid: i64 = match pid_trimmed.parse::<i64>() {
        Ok(found) if found > 0 => found,
        _other => {
            return Err(format!(
                "the maker process record names an invalid process number \"{pid_text}\""
            ));
        }
    };
    let started_at: String = trim_javascript(&trimmed[tab + 1..]).to_owned();
    if started_at.is_empty() {
        return Err(format!(
            "the maker process record names no start time for process {pid}"
        ));
    }
    return Ok(Some(MakerProcess {
        pid,
        started_at,
    }));
}

/// Read the maker process record of a cut-off create,
/// when the attempt folder holds one.
/// What:
///     `pub(super) fn read_maker_process` reads `maker-process` and parses it.
///     Its sibling is today's `readMakerProcess`.
/// Why:
///     Ending a machine first ends any maker process the attempt recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readMakerProcess({ alias, folder }) { return parseMakerProcess(await readHostText({ alias, os: 'macos', path: `${folder}/maker-process` })); }
/// ```
pub(super) fn read_maker_process(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> Result<Option<MakerProcess>, String> {
    let path: String = format!("{folder}/maker-process");
    let text: String = read_host_text(host, alias, HostOs::Macos, path.as_str())?;
    return parse_maker_process(text.as_str());
}

/// Read the starter process record of a Mac guest attempt.
/// What:
///     `pub(super) fn read_mac_starter_process` reads `guest-process` and parses it.
///     Its sibling is today's `readMacStarterProcess`.
/// Why:
///     A starter machine's state comes from whether this recorded process still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readMacStarterProcess({ alias, folder }) { return parseMakerProcess(await readHostText({ alias, os: 'macos', path: `${folder}/guest-process` })); }
/// ```
pub(super) fn read_mac_starter_process(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> Result<Option<MakerProcess>, String> {
    let path: String = format!("{folder}/guest-process");
    let text: String = read_host_text(host, alias, HostOs::Macos, path.as_str())?;
    return parse_maker_process(text.as_str());
}

/// Read one allowed word from the Mac or refuse any other answer.
/// What:
///     `fn answer_word` answers the trimmed word when the status is zero and the word is allowed,
///     else today's sentence naming status,
///     word,
///     expected words and trimmed standard error.
///     Its sibling is today's `answerWord`.
/// Why:
///     A two-word question whose answer is neither word is a failure,
/// never a no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerWord({ alias, allowed, answer, question }) { ... }
/// ```
fn answer_word(
    alias: &str,
    allowed: &[&str],
    answer: &HostCommandAnswer,
    question: &str,
) -> Result<String, String> {
    let word: String = trim_javascript(answer.stdout.as_str()).to_owned();
    let failed: bool = answer.status != 0;
    let known: bool = allowed.iter().any(|item| return *item == word);
    if failed || !known {
        let expected: String = allowed.join(" or ");
        let trimmed_stderr: String = trim_javascript(answer.stderr.as_str()).to_owned();
        let shown_stderr: String = if trimmed_stderr.is_empty() {
            String::from("none")
        } else {
            trimmed_stderr
        };
        let shown_word: String = serde_json::to_string(word.as_str())
            .unwrap_or_else(|_error| return String::from("\"\""));
        return Err(format!(
            "host {alias} answered {question} with status {} and word {shown_word}; expected {expected} (stderr: {shown_stderr})",
            answer.status
        ));
    }
    return Ok(word);
}

/// Ask the Mac whether an attempt folder still stands.
/// What:
///     `pub(super) fn folder_stands` runs a `sh -c` existence test and reads YES or NO.
///     Its sibling is today's `folderStands`.
/// Why:
///     An attempt folder gone means the machine's files are gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderStands({ alias, folder }) { return answerWord({ allowed: ['YES', 'NO'], answer: await runOnHost({ alias, words: ['sh', '-c', posixQuote(`if [ -e ${posixQuote(folder)} ]; then printf YES; else printf NO; fi`)] }), question: `whether folder ${folder} stands` }) === 'YES'; }
/// ```
pub(super) fn folder_stands(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> Result<bool, String> {
    let script: String = format!(
        "if [ -e {} ]; then printf YES; else printf NO; fi",
        posix_quote(folder)
    );
    let words: Vec<String> = vec![
        String::from("sh"),
        String::from("-c"),
        posix_quote(script.as_str()),
    ];
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host(host, alias, words.as_slice(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    let question: String = format!("whether folder {folder} stands");
    let word: String = answer_word(alias, &["YES", "NO"], &answer, question.as_str())?;
    return Ok(word == "YES");
}

/// Ask the Mac whether a recorded process is still alive.
/// What:
///     `pub(super) fn recorded_process_alive` compares both process number and start time there and reads ALIVE or GONE.
///     Its sibling is today's `recordedProcessAlive`.
/// Why:
///     A reused process number must never read as the recorded process still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recordedProcessAlive({ alias, pid, startedAt }) { ... }
/// ```
pub(super) fn recorded_process_alive(
    host: &mut HostSsh,
    alias: &str,
    pid: i64,
    started_at: &str,
) -> Result<bool, String> {
    let encoded: String = base64_encode(started_at.as_bytes());
    let script: String = format!(
        "current=\"$(ps -p {pid} -o lstart= 2>/dev/null | sed \"s/^ *//;s/ *$//\")\"\nstarted=\"$(printf %s {encoded} | base64 -d)\"\nif kill -0 {pid} 2>/dev/null && [ \"$current\" = \"$started\" ]; then printf ALIVE; else printf GONE; fi"
    );
    let words: Vec<String> = vec![
        String::from("sh"),
        String::from("-c"),
        posix_quote(script.as_str()),
    ];
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host(host, alias, words.as_slice(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    let question: String = format!("whether process {pid} is alive");
    let word: String = answer_word(alias, &["ALIVE", "GONE"], &answer, question.as_str())?;
    return Ok(word == "ALIVE");
}

/// End one recorded process with TERM,
/// a bounded wait,
/// then KILL.
/// What:
///     `pub(super) fn end_recorded_process` runs that script within its bound and answers whether the process is gone.
///     Its sibling is today's `endRecordedProcess`.
/// Why:
///     A process that ignores TERM is still ended after its wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endRecordedProcess({ alias, pid, startedAt, waitTicks }) { ... }
/// ```
pub(super) fn end_recorded_process(
    host: &mut HostSsh,
    alias: &str,
    pid: i64,
    started_at: &str,
    wait_ticks: u64,
) -> Result<bool, String> {
    let encoded: String = base64_encode(started_at.as_bytes());
    let script: String = format!(
        "pid={pid}\nstarted=\"$(printf %s {encoded} | base64 -d)\"\ncurrent=\"$(ps -p \"$pid\" -o lstart= 2>/dev/null | sed \"s/^ *//;s/ *$//\")\"\nif ! kill -0 \"$pid\" 2>/dev/null || [ \"$current\" != \"$started\" ]; then printf GONE; exit 0; fi\nkill -TERM \"$pid\" 2>/dev/null || true\ni=0\nwhile kill -0 \"$pid\" 2>/dev/null && [ \"$i\" -lt {wait_ticks} ]; do sleep 0.1; i=$((i + 1)); done\nif kill -0 \"$pid\" 2>/dev/null; then kill -KILL \"$pid\" 2>/dev/null || true; sleep 0.2; fi\nif kill -0 \"$pid\" 2>/dev/null; then printf LEFT; else printf GONE; fi"
    );
    let words: Vec<String> = vec![
        String::from("sh"),
        String::from("-c"),
        posix_quote(script.as_str()),
    ];
    let deadline_ms: u64 = (wait_ticks * 100) + 30_000;
    let answer: HostCommandAnswer =
        match run_on_host(host, alias, words.as_slice(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
    return Ok(answer.status == 0 && trim_javascript(answer.stdout.as_str()) == "GONE");
}

/// Run one POSIX shell script on the Mac and answer what it printed.
/// What:
///     `pub(super) fn run_mac_script` runs `sh -c` with the quoted script and refuses a nonzero status in today's words.
///     Its sibling is today's `runMacScript`.
/// Why:
///     Ending a machine removes its folder and launch agents through such scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runMacScript({ alias, script }) { const answer = await runOnHost({ alias, words: ['sh', '-c', posixQuote(script)] }); if (answer.status !== 0) throw new Error(...); return answer.stdout; }
/// ```
pub(super) fn run_mac_script(
    host: &mut HostSsh,
    alias: &str,
    script: &str,
) -> Result<String, String> {
    let words: Vec<String> = vec![String::from("sh"), String::from("-c"), posix_quote(script)];
    let deadline_ms: u64 = host.settings.command_timeout_ms;
    let answer: HostCommandAnswer =
        match run_on_host(host, alias, words.as_slice(), Option::None, deadline_ms) {
            Ok(finished) => finished,
            Err(error) => return Err(error.message),
        };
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
            "script on host {alias} failed with status {}: {said}",
            answer.status
        ));
    }
    return Ok(answer.stdout);
}
