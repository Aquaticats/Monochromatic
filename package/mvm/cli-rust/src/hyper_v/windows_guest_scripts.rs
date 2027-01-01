//! What:
//!     Builds the PowerShell guest scripts for a Windows Hyper-V machine:
//!     credentials,
//!     session open and close,
//!     the maker identity,
//!     the guest host wrapper,
//!     the exec script and the stop script.
//! Why:
//!     These scripts travel to the host and stand in today's TypeScript program's exact words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/windows-machine-scripts.ts and windows-machine-guest-scripts.ts
//! ```

/// Import the command body builder from the parent script module.
use super::powershell_scripts::windows_machine_command_body;
/// Import the PowerShell single-quote helper.
use crate::starting_programs_and_ssh::notes_on_a_host::power_shell_quote;
/// Import the UTF-16LE and base64 encoders host scripts travel with.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    base64_encode,
    utf16le_bytes,
};

/// The local account a Windows Hyper-V guest answers PowerShell Direct as,
/// copied from `HYPERV_WINDOWS_GUEST_USER` in `package/mvm/cli/src/backend/hyper-v/windows-base-facts.ts:62`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPERV_WINDOWS_GUEST_USER = 'Administrator';
/// ```
const HYPERV_WINDOWS_GUEST_USER: &str = "Administrator";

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
