//! What:
//!     The PowerShell scripts the Hyper-V exec command writes on the Windows computer:
//!     the guest wrapper,
//!     the Windows command body,
//!     the exec and stop scripts,
//!     and the PowerShell quoting helpers.
//! Why:
//!     The scripts must match today's TypeScript program exactly so the host's stand-in and a real Windows guest read them alike.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/windows-machine-scripts.ts and windows-machine-guest-scripts.ts
//! ```

/// Import the UTF-16LE and base64 encoders host scripts travel with.
/// What:
///     `utf16le_bytes` writes PowerShell's encoded command bytes and `base64_encode` writes padded base64.
///     Their sibling is `base64_decode_lenient`.
/// Why:
///     Every guest script travels as UTF-16LE base64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(text, 'utf16le').toString('base64').
/// ```
use crate::ssh_to_a_host::{
    base64_encode,
    utf16le_bytes,
};

/// Import the PowerShell single-quote helper shared with host files.
/// What:
///     `power_shell_quote` wraps text in single quotes and doubles embedded single quotes.
///     Its sibling is today's `powerShellSingleQuoted`.
/// Why:
///     Credentials paths and command words stand inside PowerShell scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const powerShellSingleQuoted = (text: string) => `'${text.replaceAll("'", "''")}'`;
/// ```
use crate::notes_on_a_host::power_shell_quote;

/// The local account a Windows Hyper-V guest answers PowerShell Direct as,
/// copied from `HYPERV_WINDOWS_GUEST_USER` in `package/mvm/cli/src/backend/hyper-v/windows-base-facts.ts:62`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPERV_WINDOWS_GUEST_USER = 'Administrator';
/// ```
const HYPERV_WINDOWS_GUEST_USER: &str = "Administrator";

/// Whether a character is whitespace Windows PowerShell wraps a native argument for.
/// What:
///     `fn is_power_shell_wrapped_whitespace` matches JavaScript's `\s`,
/// including its byte-order mark case.
///     Its sibling is `char::is_whitespace`,
/// which follows Unicode White_Space and differs at U+FEFF.
/// Why:
///     Today's native argument quoting wraps a value exactly when PowerShell joins it with spaces around whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wrapped = /\s/u.test(word);
/// ```
fn is_power_shell_wrapped_whitespace(character: char) -> bool {
    return character.is_whitespace() || character == '\u{feff}';
}

/// Quote one caller word for the command line Windows PowerShell 5.1 builds for a native program.
/// What:
///     `pub(crate) fn windows_native_argument_text` escapes quotes,
///     doubles trailing backslashes when the word is wrapped in double quotes,
///     and turns an empty word into two quote characters.
///     Its sibling is today's `windowsNativeArgumentText`.
/// Why:
///     PowerShell 5.1 hands native arguments to a program unchanged only for this spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsNativeArgumentText(word) { if (word === '') return '""'; let result = ''; let backslashes = 0; ... }
/// ```
pub(crate) fn windows_native_argument_text(word: &str) -> String {
    if word.is_empty() {
        return String::from("\"\"");
    }
    let wrapped: bool = word.chars().any(is_power_shell_wrapped_whitespace);
    let mut result: String = String::new();
    let mut backslashes: usize = 0;
    for character in word.chars() {
        if character == '\\' {
            backslashes += 1;
            continue;
        }
        if character == '"' {
            for _index in 0..(backslashes * 2 + 1) {
                result.push('\\');
            }
            result.push('"');
            backslashes = 0;
            continue;
        }
        for _index in 0..backslashes {
            result.push('\\');
        }
        result.push(character);
        backslashes = 0;
    }
    let doubled: usize = if wrapped {
        backslashes * 2
    } else {
        backslashes
    };
    for _index in 0..doubled {
        result.push('\\');
    }
    return result;
}

/// Build the PowerShell body the caller's words become.
/// What:
///     `pub(crate) fn windows_machine_command_body` answers one word as the whole line,
///     or several words as a command name with PowerShell and native argument arrays.
///     Its sibling is today's `windowsMachineCommandBody`.
/// Why:
///     A Windows guest runs one word as a PowerShell line and several words as a program with its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsMachineCommandBody({ words }) { ... }
/// ```
pub(crate) fn windows_machine_command_body(words: &[String]) -> String {
    let mut iterator = words.iter();
    let only: String = match iterator.next() {
        Some(word) => word.clone(),
        None => String::new(),
    };
    let rest: Vec<String> = iterator.cloned().collect();
    let body: String = if rest.is_empty() {
        only.clone()
    } else {
        let mut quoted_arguments: Vec<String> = Vec::with_capacity(rest.len());
        let mut native_arguments: Vec<String> = Vec::with_capacity(rest.len());
        for word in rest.iter() {
            quoted_arguments.push(power_shell_quote(word.as_str()));
            native_arguments.push(power_shell_quote(
                windows_native_argument_text(word.as_str()).as_str(),
            ));
        }
        let mut lines: Vec<String> = Vec::new();
        lines.push(format!("$mvmCommandName = {}", power_shell_quote(only.as_str())));
        lines.push(format!("$mvmArguments = @({})", quoted_arguments.join(", ")));
        lines.push(format!(
            "$mvmNativeArguments = @({})",
            native_arguments.join(", ")
        ));
        lines.push(String::from(
            "$mvmCommand = Get-Command -Name $mvmCommandName -ErrorAction Stop",
        ));
        lines.push(String::from(
            "if ($mvmCommand.CommandType -eq 'Application') { & $mvmCommand.Path @mvmNativeArguments } else { & $mvmCommandName @mvmArguments }",
        ));
        lines.join("\n")
    };
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("$ProgressPreference = 'SilentlyContinue'"));
    lines.push(String::from(
        "$OutputEncoding = New-Object System.Text.UTF8Encoding($false)",
    ));
    lines.push(String::from(
        "[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)",
    ));
    lines.push(String::from("$ErrorActionPreference = 'Stop'"));
    lines.push(String::from("try {"));
    lines.push(body);
    lines.push(String::from(
        "if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }",
    ));
    lines.push(String::from("} catch {"));
    lines.push(String::from(
        "[Console]::Error.WriteLine($_.Exception.Message)",
    ));
    lines.push(String::from("exit 1"));
    lines.push(String::from("}"));
    lines.push(String::new());
    return lines.join("\n");
}

/// Build the PowerShell credential statements for one guest session.
fn credential_statements(machine_id: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("$mvmPw = [Console]::In.ReadLine()"));
    lines.push(String::from(
        "$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force",
    ));
    lines.push(format!(
        "$mvmCred = New-Object System.Management.Automation.PSCredential({}, $mvmSec)",
        power_shell_quote(HYPERV_WINDOWS_GUEST_USER)
    ));
    lines.push(format!("$mvmId = {}", power_shell_quote(machine_id)));
    return lines;
}

/// Build the PowerShell statements that open one PowerShell Direct session.
fn session_open_statements(machine_id: &str) -> Vec<String> {
    let mut lines: Vec<String> = credential_statements(machine_id);
    lines.push(String::from(
        "$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop",
    ));
    return lines;
}

/// The statement that closes the session when one stands.
const SESSION_CLOSE_STATEMENT: &str =
    "Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null";

/// Build the PowerShell statements that write the maker identity into the attempt folder.
/// What:
///     `pub(crate) fn maker_identity_first_act_script` creates the folder and writes this process's number and start time to `maker.json`.
///     Its sibling is today's `makerIdentityFirstActScript`.
/// Why:
///     Each uploaded host script starts with this identity so clean-up can find its maker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makerIdentityFirstActScript({ folder }) { ... }
/// ```
pub(crate) fn maker_identity_first_act_script(folder: &str) -> String {
    let quoted_folder: String = power_shell_quote(folder);
    let file: String = format!("{folder}\\maker.json");
    let quoted_file: String = power_shell_quote(file.as_str());
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "New-Item -ItemType Directory -Force -Path {quoted_folder} | Out-Null"
    ));
    lines.push(String::from(
        "$mvmMaker = [ordered]@{ pid = $PID; startTime = (Get-Process -Id $PID).StartTime.ToUniversalTime().ToString('o') }",
    ));
    lines.push(format!(
        "[System.IO.File]::WriteAllText({quoted_file}, ($mvmMaker | ConvertTo-Json -Compress))"
    ));
    return lines.join("\n");
}

/// Wrap one guest script in the host script that reads the base password and pipes it in.
/// What:
///     `pub(crate) fn windows_guest_host_script` encodes the inner script as UTF-16LE base64 and builds today's `# mvm-windows-guest-host` wrapper.
///     Its sibling is today's `windowsGuestHostScript`.
/// Why:
///     The host script reads the password on the host and hands it to the guest script on standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsGuestHostScript({ credentialsPath, innerScript }) { ... }
/// ```
pub(crate) fn windows_guest_host_script(
    credentials_path: &str,
    inner_script: &str,
) -> String {
    let combined: String = format!("$ProgressPreference = 'SilentlyContinue'\n{inner_script}");
    let inner_encoded: String = base64_encode(utf16le_bytes(combined.as_str()).as_slice());
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("# mvm-windows-guest-host"));
    lines.push(String::from("$ErrorActionPreference = 'Stop'"));
    lines.push(format!(
        "$mvmCredentials = Get-Content -LiteralPath {} -Raw | ConvertFrom-Json",
        power_shell_quote(credentials_path)
    ));
    lines.push(String::from(
        "$mvmPassword = [string]$mvmCredentials.password",
    ));
    lines.push(String::from(
        "if ($mvmPassword -eq '') { throw 'the Windows base credentials file holds no password' }",
    ));
    lines.push(String::from("$mvmForwarded = [Console]::In.ReadLine()"));
    lines.push(format!(
        "$mvmInner = {}",
        power_shell_quote(inner_encoded.as_str())
    ));
    lines.push(String::from(
        r#"($mvmPassword + "`n" + $mvmForwarded) | & powershell.exe -NoProfile -NonInteractive -EncodedCommand $mvmInner"#,
    ));
    lines.push(String::from(
        "if ($null -ne $LASTEXITCODE) { exit $LASTEXITCODE }",
    ));
    lines.push(String::new());
    return lines.join("\n");
}

/// Build the guest PowerShell script that runs one command and prints progress lines.
/// What:
///     `pub(crate) fn windows_machine_exec_script` builds `# mvm-windows-exec`,
///     opens the session,
///     runs the encoded command body,
///     and prints `S`,
/// `O`,
/// `E` and `X` progress lines while it runs.
///     Its sibling is today's `windowsMachineExecScript`.
/// Why:
///     The host wrapper streams these progress lines to the command runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsMachineExecScript({ machineId, words }) { ... }
/// ```
pub(crate) fn windows_machine_exec_script(
    machine_id: &str,
    words: &[String],
) -> String {
    let body: String = windows_machine_command_body(words);
    let encoded_body: String = base64_encode(utf16le_bytes(body.as_str()).as_slice());
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("# mvm-windows-exec"));
    lines.push(String::from("$ErrorActionPreference = 'Stop'"));
    lines.extend(session_open_statements(machine_id));
    lines.push(String::from(
        "$mvmForwarded = [Console]::In.ReadToEnd().Trim()",
    ));
    lines.push(format!(
        "$mvmBody = {}",
        power_shell_quote(encoded_body.as_str())
    ));
    lines.push(String::from("try {"));
    lines.push(String::from(
        "  Invoke-Command -Session $mvmSession -ArgumentList $mvmBody, $mvmForwarded -ScriptBlock {",
    ));
    lines.push(String::from("    param($EncodedBody, $InputBase64)"));
    lines.push(String::from("    $ErrorActionPreference = 'Stop'"));
    lines.push(String::from(
        "    $psi = New-Object System.Diagnostics.ProcessStartInfo",
    ));
    lines.push(String::from("    $psi.FileName = 'powershell.exe'"));
    lines.push(String::from(
        "    $psi.Arguments = '-NoProfile -NonInteractive -EncodedCommand ' + $EncodedBody",
    ));
    lines.push(String::from("    $psi.UseShellExecute = $false"));
    lines.push(String::from("    $psi.RedirectStandardOutput = $true"));
    lines.push(String::from("    $psi.RedirectStandardError = $true"));
    lines.push(String::from("    $psi.RedirectStandardInput = $true"));
    lines.push(String::from("    $psi.CreateNoWindow = $true"));
    lines.push(String::from(
        "    $mvmChild = [System.Diagnostics.Process]::Start($psi)",
    ));
    lines.push(String::from("    Write-Output (\"S \" + $mvmChild.Id)"));
    lines.push(String::from(
        "    if ($InputBase64) { $mvmInBytes = [Convert]::FromBase64String($InputBase64); $mvmChild.StandardInput.BaseStream.Write($mvmInBytes, 0, $mvmInBytes.Length); $mvmChild.StandardInput.BaseStream.Flush() }",
    ));
    lines.push(String::from("    $mvmChild.StandardInput.Close()"));
    lines.push(String::from(
        "    $mvmOutStream = $mvmChild.StandardOutput.BaseStream",
    ));
    lines.push(String::from(
        "    $mvmErrStream = $mvmChild.StandardError.BaseStream",
    ));
    lines.push(String::from("    $mvmOutBuf = New-Object byte[] 8192"));
    lines.push(String::from("    $mvmErrBuf = New-Object byte[] 8192"));
    lines.push(String::from(
        "    $mvmOutTask = $mvmOutStream.ReadAsync($mvmOutBuf, 0, 8192)",
    ));
    lines.push(String::from(
        "    $mvmErrTask = $mvmErrStream.ReadAsync($mvmErrBuf, 0, 8192)",
    ));
    lines.push(String::from("    $mvmOutDone = $false"));
    lines.push(String::from("    $mvmErrDone = $false"));
    lines.push(String::from("    try {"));
    lines.push(String::from(
        "      while ((-not $mvmOutDone) -or (-not $mvmErrDone)) {",
    ));
    lines.push(String::from("        $mvmTasks = @()"));
    lines.push(String::from(
        "        if (-not $mvmOutDone) { $mvmTasks += $mvmOutTask }",
    ));
    lines.push(String::from(
        "        if (-not $mvmErrDone) { $mvmTasks += $mvmErrTask }",
    ));
    lines.push(String::from(
        "        $mvmIndex = [System.Threading.Tasks.Task]::WaitAny([System.Threading.Tasks.Task[]]$mvmTasks, 100)",
    ));
    lines.push(String::from("        if ($mvmIndex -lt 0) { continue }"));
    lines.push(String::from("        $mvmTask = $mvmTasks[$mvmIndex]"));
    lines.push(String::from(
        "        if ([object]::ReferenceEquals($mvmTask, $mvmOutTask)) {",
    ));
    lines.push(String::from("          $mvmRead = $mvmOutTask.Result"));
    lines.push(String::from(
        "          if ($mvmRead -le 0) { $mvmOutDone = $true } else {",
    ));
    lines.push(String::from(
        "            Write-Output (\"O \" + [Convert]::ToBase64String($mvmOutBuf, 0, $mvmRead))",
    ));
    lines.push(String::from(
        "            $mvmOutTask = $mvmOutStream.ReadAsync($mvmOutBuf, 0, 8192)",
    ));
    lines.push(String::from("          }"));
    lines.push(String::from("        } else {"));
    lines.push(String::from("          $mvmRead = $mvmErrTask.Result"));
    lines.push(String::from(
        "          if ($mvmRead -le 0) { $mvmErrDone = $true } else {",
    ));
    lines.push(String::from(
        "            Write-Output (\"E \" + [Convert]::ToBase64String($mvmErrBuf, 0, $mvmRead))",
    ));
    lines.push(String::from(
        "            $mvmErrTask = $mvmErrStream.ReadAsync($mvmErrBuf, 0, 8192)",
    ));
    lines.push(String::from("          }"));
    lines.push(String::from("        }"));
    lines.push(String::from("      }"));
    lines.push(String::from("      $mvmChild.WaitForExit()"));
    lines.push(String::from(
        "      Write-Output (\"X \" + $mvmChild.ExitCode)",
    ));
    lines.push(String::from("    } finally {"));
    lines.push(String::from(
        "      if (-not $mvmChild.HasExited) { try { $mvmChild.Kill() } catch {} }",
    ));
    lines.push(String::from("    }"));
    lines.push(String::from(
        "  } | ForEach-Object { [Console]::Out.WriteLine($_); [Console]::Out.Flush() }",
    ));
    lines.push(String::from("} finally {"));
    lines.push(format!("  {SESSION_CLOSE_STATEMENT}"));
    lines.push(String::from("}"));
    lines.push(String::new());
    return lines.join("\n");
}

/// Build the guest PowerShell script that ends one running command by its process number.
/// What:
///     `pub(crate) fn windows_machine_stop_script` builds `# mvm-windows-stop`,
///     opens the session and kills the guest process tree.
///     Its sibling is today's `windowsMachineStopScript`.
/// Why:
///     An interrupt ends the command in the guest through this script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsMachineStopScript({ machineId, pid }) { ... }
/// ```
pub(crate) fn windows_machine_stop_script(
    machine_id: &str,
    pid: i64,
) -> String {
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("# mvm-windows-stop"));
    lines.push(String::from("$ErrorActionPreference = 'Stop'"));
    lines.extend(session_open_statements(machine_id));
    lines.push(String::from("try {"));
    lines.push(format!(
        "  Invoke-Command -Session $mvmSession -ArgumentList {pid} -ScriptBlock {{ param($mvmPid) & taskkill.exe /PID $mvmPid /T /F 2>$null | Out-Null; Stop-Process -Id $mvmPid -Force -ErrorAction SilentlyContinue }} -ErrorAction Stop | Out-Null"
    ));
    lines.push(String::from("  Write-Output 'STOPPED'"));
    lines.push(String::from("} finally {"));
    lines.push(format!("  {SESSION_CLOSE_STATEMENT}"));
    lines.push(String::from("}"));
    lines.push(String::new());
    return lines.join("\n");
}

/// Join one file name onto a Windows machine's attempt folder with the folder's separator.
/// What:
///     `pub(crate) fn windows_machine_child_path` uses `/` when the folder contains one and `\` otherwise.
///     Its sibling is today's `windowsMachineChildPath`.
/// Why:
///     A throwaway host root spelled with forward slashes and a Windows folder both name the same file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const windowsMachineChildPath = ({ file, folder }) => `${folder}${folder.includes('/') ? '/' : '\\'}${file}`;
/// ```
pub(crate) fn windows_machine_child_path(
    folder: &str,
    file: &str,
) -> String {
    let separator: char = if folder.contains('/') {
        '/'
    } else {
        '\\'
    };
    return format!("{folder}{separator}{file}");
}

/// Join one file name onto a host folder after trimming trailing separators.
/// What:
///     `pub(crate) fn host_path_child` answers today's `hostPath`.
///     Its sibling is `windows_machine_child_path`,
/// which keeps every separator of the folder.
/// Why:
///     An uploaded script's path is built with today's `hostPath` rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostPath({ parts, root }) { const separator = root.includes('/') ? '/' : '\\'; ... }
/// ```
pub(crate) fn host_path_child(
    root: &str,
    file: &str,
) -> String {
    let separator: char = if root.contains('/') {
        '/'
    } else {
        '\\'
    };
    let trimmed: &str = root.trim_end_matches(|character| {
        return character == '/' || character == '\\';
    });
    return format!("{trimmed}{separator}{file}");
}
