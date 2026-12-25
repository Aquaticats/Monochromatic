# winapp 0.9.0 Windows Sandbox commands stop after sixty seconds when a host firewall blocks new programs

Status:
written by an agent on 2026-12-25,
unapproved and non-final.
Source citations are from `microsoft/winappCli` tag `v0.9.0`,
commit `7c85b33841e92c2c0b7cd9cfa80164ebab839bda`,
and from `microsoft/winget-cli` and `microsoft/winget-pkgs`.
The agent cloned those sources and opened every external link in `agent-browser`.
The Windows measurements come from probe runs on 2026-12-25 with winapp 0.9.0 (x64 release zip),
wsb 0.8.114.0 and Windows 10.0.26100.0;
the agent did not connect to the Windows computer.

## Symptom

On a Windows host whose Windows Firewall profiles have `DefaultOutboundAction=Block`,
and whose firewall controller blocks new programs until a person allows them,
every `winapp target` operation against a Windows Sandbox waits about a minute and then fails.
The affected commands are `target exec`,
`target push`,
`target pull` and `target screenshot`.

A fresh `winapp target exec sandbox -- cmd.exe /c exit 7` prints these progress lines:

```text
# winapp target exec sandbox -- cmd.exe /c exit 7, 2026-12-25
Starting Windows Sandbox...
Preparing the Windows Sandbox guest agent...
Copying the Windows Sandbox guest-agent files...
Configuring the Windows Sandbox guest-agent firewall rule...
Starting the Windows Sandbox guest agent and waiting for readiness...
```

It then exits 1.
The wait after the last `wsb ip` call was exactly 60 seconds.
A cold run took 76 to 97 seconds including Sandbox startup.

Earlier warm runs printed this stderr after 64.4 to 65.7 seconds:

```text
# winapp target exec sandbox stderr, earlier warm runs, 2026-12-25
The Windows Sandbox command line failed: Status(StatusCode="Cancelled", Detail="", DebugException="System.OperationCanceledException: The operation was canceled.")
Retry the command. If it keeps failing, restart the host.
```

The later clean run captured the progress lines and did not capture that `wsb` cancellation line.
From the source path in "Root cause",
an unhandled `OperationCanceledException` reaches the top-level catch,
prints `An unexpected error occurred: <message>` and exits 1.
The clean-run measurement did not quote that final stderr line.

`winapp`'s startup update check also showed the blocked outbound socket:
`Failed to check for CLI updates. ... SocketException (10013) ... (api.github.com:443)`.

### Tell it apart in a minute

While `winapp` waits,
or just after it fails:

- Read the host firewall controller's state.
  In `C:\ProgramData\wfwc\service-state.json` on the measured host,
  `stopped` entries for `winapp.exe` to each guest agent port recorded
  `refused_count` 230 to 234 and `last_time` about 60 seconds after the first attempt.
  233 refusals in 60 seconds is one every 0.257 seconds,
  matching the 250 ms retry delay in `GuestTcpTransport.cs`.
  Windows Firewall had rules `wfwc popup-20 block winapp.exe`
  for Outbound and Inbound Block on the winapp path.
- From the same signed-in session,
  connect to the guest address and agent port with a PowerShell `TcpClient`.
  That succeeded in 0.016 seconds and again in 0.002 seconds while winapp was refused.
  A probe repeated every second during winapp's 60-second wait reported `tcp_probe ok=True` every time.
- `wsb ip --id <id> --raw` returned the guest address in 0.33 to 0.60 seconds.
  The guest `netstat` showed `TCP 0.0.0.0:<port> ... LISTENING` owned by the guest `winapp.exe`,
  and the guest firewall rule `WinApp-Sandbox-Agent-<epoch>` existed.
  Host `netstat` polling never showed a connection owned by the winapp process.

A guest agent that is listening and reachable from another program,
while winapp's own connect attempts are refused,
means the block is on the winapp process rather than on the guest.

## Root cause

The host firewall blocks `winapp.exe`,
not the guest agent.

The host had every Windows Firewall profile at `defaultInbound=Block defaultOutbound=Block`.
`wfwc` is this repository's Windows firewall program (`package/windows-firewall/`).
It decides by program and folder,
and creates block rules for new programs outside allowed folders.
`winapp.exe` extracted under `C:\ProgramData\...` was outside every allowed folder.
`wfwc` created `wfwc popup-20 block winapp.exe` Outbound Block and Inbound Block rules for that path,
and refused every outbound connection from it.
A fresh probe binary in the same folder got `wfwc popup-21 block mvm-probe-tcptest.exe` rules
and failed `api.github.com:443` with
`SocketException (10013): An attempt was made to access a socket in a way forbidden by its access permissions`,
while PowerShell connected to the same endpoint in 0.232 seconds.

`winapp` takes every refused connection for "the guest agent is still starting".
The call chain for `target exec` follows.

### Target command and connection preparation

`TargetExecCommand.Handler` prepares the target through `orchestrator.PrepareAsync`,
and catches only `ExecutionTargetException`:

```csharp
// src/winapp-CLI/WinApp.Cli/Commands/TargetCommand.cs:197-199 (tag v0.9.0)
await using var target = await orchestrator
    .PrepareAsync(PrepareTargetOptions.ReadOnly, cancellationToken)
    .ConfigureAwait(false);
```

```csharp
// src/winapp-CLI/WinApp.Cli/Commands/TargetCommand.cs:229-232 (tag v0.9.0)
catch (ExecutionTargetException ex)
{
    return TargetOutput.Fail(console, json, ex.Error);
}
```

[TargetCommand.cs:197-232][target-command]

`ExecutionTargetOrchestrator.PrepareAsync` calls `backend.EnsureConnectedAsync`:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/ExecutionTargetOrchestrator.cs:374-376 (tag v0.9.0)
connection = await backend.EnsureConnectedAsync(
    new EnsureTargetOptions(options.RequireInteractiveDesktop),
    cancellationToken).ConfigureAwait(false);
```

[ExecutionTargetOrchestrator.cs:342-377][orchestrator]

`WindowsSandboxBackend.EnsureConnectedAsync` sets the guest firewall rule,
starts the guest agent and waits for its readiness heartbeat:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxBackend.cs:367-381 (tag v0.9.0)
_progress.Report("Configuring the Windows Sandbox guest-agent firewall rule...");
await AllowGuestAgentConnectionAsync(
    lease.InstanceId,
    lease.Epoch,
    bootstrap.GuestBinaryDirectory,
    agentPort,
    cancellationToken).ConfigureAwait(false);

_progress.Report("Starting the Windows Sandbox guest agent and waiting for readiness...");
var heartbeat = await LaunchReadyAgentAsync(
    lease.InstanceId,
    bootstrap,
    lease.Epoch,
    clientAttached,
    cancellationToken).ConfigureAwait(false);
```

[WindowsSandboxBackend.cs:365-414][sandbox-backend]

The heartbeat timeout is three minutes,
so a guest that never publishes a heartbeat would wait longer than the measured failure:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxBackend.cs:72-73 (tag v0.9.0)
/// <summary>How long the host waits for the agent to publish a readiness heartbeat.</summary>
internal static readonly TimeSpan HeartbeatTimeout = TimeSpan.FromMinutes(3);
```

[WindowsSandboxBackend.cs:72-73][sandbox-heartbeat-timeout]

The guest agent is launched with `wsb exec --run-as ExistingLogin`:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxCli.cs:554-561 (tag v0.9.0)
var launch = RunAsync(
    [
        "exec",
        "--id", id,
        "--command", command,
        "--run-as", "ExistingLogin",
        "--raw",
    ],
```

[WindowsSandboxCli.cs:554-564][sandbox-cli-agent]

Then `GetIpAddressAsync` runs `wsb ip --id <id> --raw`:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxCli.cs:100-103 (tag v0.9.0)
public async Task<string> GetIpAddressAsync(string id, CancellationToken cancellationToken)
{
    var result = await RunAsync(["ip", "--id", id, "--raw"], cancellationToken).ConfigureAwait(false);
    var payload = Deserialize(result.StandardOutput, WindowsSandboxCliJsonContext.Default.WsbNetworkList);
```

[WindowsSandboxCli.cs:100-103][sandbox-cli-ip]

That `wsb ip` call returned in 0.33 to 0.60 seconds.
The heartbeat became ready about 4 seconds in,
so the measured failure happened after the last `wsb` call,
inside the TCP connect that followed:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxBackend.cs:409-414 (tag v0.9.0)
_guestAddress = await cli.GetIpAddressAsync(lease.InstanceId, cancellationToken).ConfigureAwait(false);

var transport = await GuestTcpTransport.ConnectAsync(
    _guestAddress,
    material,
    cancellationToken).ConfigureAwait(false);
```

### Every SocketException is treated as "still starting"

`GuestTcpTransport` waits 60 seconds for the guest agent to accept a connection,
retrying every 250 ms:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs:140-144 (tag v0.9.0)
/// <summary>How long the host waits for the guest agent to accept a connection.</summary>
internal static readonly TimeSpan ConnectTimeout = TimeSpan.FromSeconds(60);

/// <summary>Delay between connection attempts while the agent is still starting.</summary>
private static readonly TimeSpan RetryDelay = TimeSpan.FromMilliseconds(250);
```

[GuestTcpTransport.cs:140-144][guest-tcp-timeout]

`ConnectAsync` arms that deadline on a linked cancellation token:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs:166-170 (tag v0.9.0)
using var timeout = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
timeout.CancelAfter(ConnectTimeout);

var socket = await ConnectSocketAsync(address, material.Port, timeout.Token, cancellationToken)
    .ConfigureAwait(false);
```

[GuestTcpTransport.cs:166-170][guest-tcp-connect]

`ConnectSocketAsync` catches every `SocketException`,
disposes the socket and retries without looking at `SocketErrorCode`:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs:336-368 (tag v0.9.0)
try
{
    socket.NoDelay = true;
    await socket.ConnectAsync(IPAddress.Parse(address), port, timeoutToken).ConfigureAwait(false);
    return socket;
}
catch (SocketException)
{
    socket.Dispose();
}
catch (OperationCanceledException) when (!callerToken.IsCancellationRequested)
{
    socket.Dispose();

    throw ExecutionTargetException.Create(
        ExecutionTargetErrorCodes.TransportFailed,
        "The Windows Sandbox agent did not start accepting connections in time.",
        userAction: "Retry the command. If it keeps failing, close Windows Sandbox and try again.",
        context: new Dictionary<string, string>
        {
            ["guestAddress"] = address,
            ["port"] = port.ToString(CultureInfo.InvariantCulture),
        });
}
catch
{
    socket.Dispose();
    throw;
}

// The agent is still coming up. Only connection refusal reaches here; anything else has
// already been rethrown.
await Task.Delay(RetryDelay, timeoutToken).ConfigureAwait(false);
```

[GuestTcpTransport.cs:332-369][guest-tcp-retry]

A local firewall block raises `SocketException` with `WSAEACCES` (10013),
which lands in the same `catch (SocketException)` as connection refusal.
Every retry is refused,
so the loop repeats every 250 ms for 60 seconds.
The measured `refused_count` of 230 to 234 refusals in 60 seconds,
one every 0.257 seconds,
matches that loop.

The `catch (OperationCanceledException)` at lines 346-359 covers only a cancellation thrown from `socket.ConnectAsync`.
When the 60-second token cancels during `Task.Delay` at line 368,
the exception is outside that try and escapes unclassified.
`TargetExecCommand` does not catch it,
so it reaches the top-level handler:

```csharp
// src/winapp-CLI/WinApp.Cli/Program.cs:749-759 (tag v0.9.0)
catch (Exception ex)
{
    TelemetryFactory.Get<ITelemetry>().LogException(parsedArgs.CommandResult.Command.Name, ex);
    if (!ResolveEffectiveJson(parsedArgs) || !TryEmitCommandJsonError(
        parsedArgs,
        ex.Message,
        devToolsToken: ex is OperationCanceledException ? "cancelled" : "internal"))
    {
        Console.Error.WriteLine($"An unexpected error occurred: {ex.Message}");
    }
    return 1;
}
```

[Program.cs:749-759][program-catch]

The clean run exited 1 after the 60-second wait,
which fits that path.
The unit under test is `microsoft/winappCli` v0.9.0,
the newest release as of 2026-12-25.
`main` at `6a0d8fa79f3078ba94ca1ad174d3cb62902508ad` has no changes in `GuestTcpTransport.cs`,
`TargetCommand.cs`,
`ExecutionTargetOrchestrator.cs`
or the Windows Sandbox backend files since `v0.9.0`.

### Earlier reading that `wsb` was cancelled

An earlier probe run on 2026-12-25 established that `wsb` alone works in the signed-in session,
but read winapp's failures as a cancellation inside winapp's Sandbox command line
because warm runs printed the `Status(StatusCode="Cancelled")` error quoted under "Symptom".
It recorded that the direct cause of the cancellation inside winapp was not isolated.

The later clean run disproved that reading:

- `wsb list`,
  `wsb share`,
  `wsb exec` and `wsb ip` all succeeded in the same session.
- The last `wsb` call,
  `wsb ip --id <id> --raw`,
  returned the guest address in 0.33 to 0.60 seconds.
- The 60-second wait started after `wsb ip` inside `GuestTcpTransport.ConnectAsync`,
  not inside a `wsb` process.
- Direct TCP from PowerShell reached the guest agent in 0.016 seconds during winapp's wait.
- The host firewall state recorded 230 to 234 refused `winapp.exe` connections to the guest port,
  one every 0.257 seconds.
- The same binary in an allowed folder completed every operation,
  with a cold `exec` in 18.761 seconds and warm commands in 0.66 to 2.77 seconds.

The `Status(StatusCode="Cancelled")` line was a symptom seen in earlier runs,
not the cause of the connection failure.

## Verification

Version under test:
`winapp` 0.9.0 (x64 release zip,
tag `v0.9.0`,
commit `7c85b33841e92c2c0b7cd9cfa80164ebab839bda`),
`winapp --version` printed `0.9.0`,
`wsb --version` printed `0.8.114.0`,
and Windows was 10.0.26100.0.
Every Windows command ran non-elevated in the signed-in interactive session,
through a temporary scheduled task with `-LogonType Interactive -RunLevel Limited`:

```powershell
# Temporary session-1 task wrapper, non-elevated
$action = New-ScheduledTaskAction -Execute 'powershell.exe' -Argument '-NoProfile -WindowStyle Hidden -File <task-script>'
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited
Register-ScheduledTask -TaskName 'mvm-probe-...' -Action $action -Principal $principal
Start-ScheduledTask -TaskName 'mvm-probe-...'
# task script redirects stdout, stderr and exit code into files read from the SSH side
Unregister-ScheduledTask -TaskName 'mvm-probe-...' -Confirm:$false
```

`winapp target exec` opened a `WindowsSandboxRemoteSession` window titled `Windows Sandbox`.
The measured runs minimized that window as soon as it appeared and left it minimized.

### What `wsb` does alone

In the same signed-in session,
with no `winapp` in the command:

- `wsb start` took 2.011 seconds with networking disabled and 3.247 seconds with networking enabled.
- `wsb list` took about 0.3 to 0.5 seconds.
- `wsb exec --run-as System --raw` took 0.32 to 0.44 seconds and returned `{"ExitCode":N}` only.
- `wsb share` took 0.307 seconds,
  and `wsb ip --raw` took 0.299 to 0.369 seconds with networking enabled.
- `wsb stop --raw` took 0.742 seconds to stop the sandbox and remove `vmmemWindowsSandbox`.
- A started sandbox outlived an SSH disconnect:
  after 36 seconds the same sandbox GUID and `vmmemWindowsSandbox` process were present,
  and the guest heartbeat had advanced.
- `wsb exec --run-as ExistingLogin` failed in 0.36 seconds on a headless `wsb start` sandbox with
  `A specified logon session does not exist. It may already have been terminated. (0x80070520)`.
- A second `wsb start` failed in 0.487 seconds with
  `Application cannot be run more than once (0x800401F6 (CO_E_APPSINGLEUSE))`.
- Direct `wsb` commands opened no titled window.

`wsb` itself was healthy while winapp failed.

### Working catalog: winapp in a firewall-allowed folder

The control copied the same `winapp` 0.9.0 folder to a subfolder under `%LOCALAPPDATA%\Microsoft\WinGet\Links\`,
a folder already allowed by `wfwc`.
`wfwc` added an allow rule for the new `winapp.exe` within 2.23 seconds
(`dir=Outbound action=Allow`).
Every command then worked:

```powershell
# winapp target operations from a folder the host firewall allows
$winapp = "$env:LOCALAPPDATA\Microsoft\WinGet\Links\<allowed-folder>\winapp.exe"
& $winapp target exec sandbox -- cmd.exe /c exit 7
& $winapp target push sandbox <host-file> mvm-probe-both.cmd
& $winapp target exec sandbox --cwd C:\WinApp\work -- cmd.exe /c mvm-probe-both.cmd
& $winapp target push sandbox <host-binary> mvm-probe-binary.bin
& $winapp target pull sandbox mvm-probe-binary.bin <host-pulled>
& $winapp target exec sandbox --cwd C:\WinApp\work -- cmd.exe /c mvm-probe-stream.cmd
& $winapp target screenshot sandbox -o <host-png> --json
```

Measured results with the Sandbox window minimized:

- Cold `winapp target exec sandbox -- cmd.exe /c exit 7`:
  exit 7 in 18.761 seconds,
  including Sandbox start and guest agent bootstrap.
- Warm `winapp target exec sandbox -- cmd.exe /c exit 7`:
  exit 7 in 0.661 seconds.
- `winapp target push sandbox <host-file> mvm-probe-both.cmd`:
  exit 0 in 0.760 seconds,
  printing `Copied 1 file(s), skipped 0 unchanged, to C:\WinApp\work\mvm-probe-both.cmd on sandbox.`
- `winapp target exec sandbox --cwd C:\WinApp\work -- cmd.exe /c mvm-probe-both.cmd`:
  exit 7 in 0.686 seconds,
  stdout `mvm-probe-stdout-line`,
  stderr `mvm-probe-stderr-line`.
- `winapp target push sandbox <host-binary> mvm-probe-binary.bin`:
  exit 0 in 0.667 seconds.
- `winapp target pull sandbox mvm-probe-binary.bin <host-pulled>`:
  exit 0 in 0.708 seconds,
  original and pulled SHA-256 both `5CA4391417F2082B9CD85331192CC4C16FFC7314E5EEEDC83E2D13BA3BAEFA56`,
  size 65536,
  equal.
- `winapp target exec sandbox --cwd C:\WinApp\work -- cmd.exe /c mvm-probe-stream.cmd`:
  exit 0 in 2.774 seconds,
  first stdout bytes at 0.68 seconds while the script slept 2 seconds between its lines,
  output `stream-line-1` then `stream-line-2`.
- `winapp target screenshot sandbox -o <host-png> --json`:
  exit 0 in 2.015 seconds with the window minimized,
  JSON reported `width: 1514` and `height: 900`,
  file size 1,978,390 bytes with PNG signature `89504E470D0A1A0A`.

`target push` puts files under the guest's managed work area `C:\WinApp\work`.
`target exec` needs `--cwd C:\WinApp\work` or the full path,
or the guest shell reports `'mvm-probe-both.cmd' is not recognized as an internal or external command`.

### Failing catalog: winapp in a blocked folder

`winapp` extracted under `C:\ProgramData\...` was outside every allowed folder
and failed after the connection wait:

- A clean cold `winapp target exec sandbox -- cmd.exe /c exit 7` with no prior Sandbox,
  no prior `winapp` state and no leftover `wsb exec` exited 1 after 76.149 seconds on the first clean run,
  and after 76 to 97 seconds on later clean runs.
  The wait after the last `wsb ip` call was exactly 60 seconds.
  The progress lines matched the "Symptom" section,
  and stderr did not contain the quoted `wsb` cancellation line.
- Against a running Sandbox with the window minimized,
  every command of this list failed with exit 1 (screenshot exit 70),
  empty stdout,
  and the quoted `Status(StatusCode="Cancelled")` stderr after 64.4 to 65.7 seconds:
  `winapp target exec sandbox --json -- cmd.exe /c exit 7`,
  `winapp target push sandbox <cmd-file> mvm-probe-both.cmd`,
  `winapp target push sandbox <binary-file> mvm-probe-binary.bin`,
  `winapp target pull sandbox mvm-probe-binary.bin <local-pulled-path>`,
  and `winapp target screenshot sandbox -o <png-path> --json`.
  No pulled binary or PNG was produced.
- Each failed attempt left one more persistent host `wsb.exe` process
  and one more guest `winapp.exe` process,
  with 12 of each after repeated attempts.

### Source verification of the Links folder behavior

For portable installer packages,
winget creates links in `%LOCALAPPDATA%\Microsoft\WinGet\Links`.
The winget portable specification places the application under `%LOCALAPPDATA%/Microsoft/WinGet/Packages/`
and creates a symlink in `%LOCALAPPDATA%/Microsoft/WinGet/Links/` pointing to it:

```text
# doc/specs/#182 - Support for installation of portable standalone apps.md:40-55 (winget-cli 3cd30920bb9b603bf350f92ec8578a9be9d68543)
The default path for installing these packages is "%LOCALAPPDATA%/Microsoft/WinGet/Packages/" for user based installs.
...
Once the portable application is copied to the appropriate install location based on the preferences of the user, a symlink will be created that points to the portable application. The locations where these symlinks will be stored are "%LOCALAPPDATA%/Microsoft/WinGet/Links/" for user based installs, ...
```

[winget spec:40-57][winget-spec]

`PortableInstaller.cpp` makes that symlink with `Filesystem::CreateSymlink`,
unless the manifest sets `ArchiveBinariesDependOnPath`.
That setting skips the symlink and adds the install directory to `PATH` instead:

```cpp
// src/AppInstallerCLICore/PortableInstaller.cpp:196-205 (winget-cli 3cd30920bb9b603bf350f92ec8578a9be9d68543)
if (BinariesDependOnPath)
{
    // Scenario indicated by 'ArchiveBinariesDependOnPath' manifest entry.
    // Skip symlink creation for portables dependent on binaries that require the install directory to be added to PATH.
    std::filesystem::path installDirectory = symlinkTargetPath.parent_path();
    AddToPathVariable(installDirectory);
    // Only remove the links directory if there are no links in it
    RemoveFromPathVariable(GetPortableLinksLocation(GetScope()), true);
    AICLI_LOG(Core, Info, << "Install directory added to PATH: " << installDirectory);
    CommitToARPEntry(PortableValueName::InstallDirectoryAddedToPath, InstallDirectoryAddedToPath = true);
}
```

[PortableInstaller.cpp:192-238][winget-portable-installer]

If `CreateSymlink` fails,
winget also falls back to adding the package directory to `PATH`
and removes `Links` from `PATH` if no links remain:

```cpp
// src/AppInstallerCLICore/PortableInstaller.cpp:220-237 (winget-cli 3cd30920bb9b603bf350f92ec8578a9be9d68543)
if (Filesystem::CreateSymlink(symlinkTargetPath, filePath))
{
    if (InstallDirectoryAddedToPath)
    {
        // If the install directory was previously added to PATH, remove it now that the symlink has been created.
        RemoveFromPathVariable(symlinkTargetPath.parent_path(), false);
    }
    CommitToARPEntry(PortableValueName::InstallDirectoryAddedToPath, InstallDirectoryAddedToPath = false);
    AICLI_LOG(Core, Info, << "Symlink created at: " << filePath << " with target path: " << symlinkTargetPath);
}
else
{
    // If symlink creation fails, resort to adding the package directory to PATH.
    AICLI_LOG(Core, Info, << "Failed to create symlink at: " << filePath);
    AddToPathVariable(symlinkTargetPath.parent_path());
    // Only remove the links directory if there are no links in it
    RemoveFromPathVariable(GetPortableLinksLocation(GetScope()), true);
    CommitToARPEntry(PortableValueName::InstallDirectoryAddedToPath, InstallDirectoryAddedToPath = true);
}
```

The `Microsoft.WinAppCli` 0.9.0 winget manifest has `msix` entries,
which use the msix installer rather than the portable flow,
and `zip` entries with `NestedInstallerType: portable`.
Both zip entries set `ArchiveBinariesDependOnPath: true`:

```yaml
# manifests/m/Microsoft/WinAppCli/0.9.0/Microsoft.WinAppCli.installer.yaml:26-35 (winget-pkgs 6c8d9997649253c5880342a70322d8f28d6e0c5d)
- Architecture: x64
  InstallerType: zip
  NestedInstallerType: portable
  NestedInstallerFiles:
  - RelativeFilePath: winapp.exe
  InstallerUrl: https://github.com/microsoft/winappcli/releases/download/v0.9.0/winappcli-x64.zip
  InstallerSha256: 6532DD5F90EADC348F9A781DD181EF12A5CCB090E561497C6B754D30BA235915
  AppsAndFeaturesEntries:
  - DisplayName: Windows App Development CLI (x64 portable)
  ArchiveBinariesDependOnPath: true
```

[winget-pkgs manifest:26-45][winget-pkgs-manifest]

Based on that source,
a winget install of WinAppCli 0.9.0 does not land a link in `Links`:
the `msix` path is not the portable flow,
and the `zip` portable path takes the `ArchiveBinariesDependOnPath` branch.
The measured control in "Working catalog:
winapp in a firewall-allowed folder" placed a copy under `Links` by hand
and relied on `wfwc`'s existing allow rule on that folder.
The agent could not show a winget-installed `winapp` link in `Links`,
because the 0.9.0 manifest does not create one.

For a hypothetical portable package whose symlink does land in `Links`,
`wfwc`'s folder rule covers the program the link points to,
by source:
`wfwc` follows links during a folder search,
except links leading into the Windows folder or to a whole drive,
and creates rules naming the program's real path:

- Windows names programs by their real path,
  so a decision about a linked program lies in the folder the link leads to
  (`package/windows-firewall/command-app/src/cmd_program_confirm.rs:473-474`).
- A folder search follows links inside the folder.
  `package/windows-firewall/windows-access-rust/src/links_a_folder_search_follows.rs:1-7`
  says a folder rule that ignored links would cover nothing for tools such as `mise` and `scoop`
  that put programs behind links.
- A folder search records each found link file with both `found_path` and its resolved `real_path`
  in `package/windows-firewall/windows-access-rust/src/walk_through_folders.rs:281-298`.
- `package/windows-firewall/rule-core-rust/src/windows_rules.rs:322-327` groups places by real path,
  because "Windows knows one program by its real path".
- `package/windows-firewall/command-app/src/allow_block_tests.rs:1417-1445`
  has a test where a folder allow matches a rule stored under a present program's real path behind a link.

That link-following behavior is source-derived for `wfwc`.
The live probe checked a real copy under `Links`,
not a symlink.

## Verified workarounds

### Put winapp in a folder the host firewall allows

Run the binary from a folder the host firewall controller already allows,
as in the "Working catalog" command block.
On the measured host,
`%LOCALAPPDATA%\Microsoft\WinGet\Links\` was already allowed,
so extracting or copying `winapp.exe` into a folder under it was enough.
Then `wfwc` added an allow rule for the new `winapp.exe` within 2.23 seconds.

The alternative is asking the firewall's owner to allow the folder holding `winapp.exe`,
for example `wfwc allow <folder>`.
That command was not run by the probe because host firewall settings were out of scope.

Tradeoffs:

- A `wfwc` folder allow covers every program in that folder and any program behind a link it follows.
  Putting `winapp.exe` there extends that rule to the copy.
- The copy under `Links` is not updated by winget.
  A newer winapp binary needs another copy or a rule for its own folder.
- Block rules already created for the old path are not removed by moving the binary.
  On the measured host `wfwc` left four block rules naming deleted paths,
  recorded as `until_restart`.
- The workaround changes which folder is trusted or adds a firewall rule;
  it does not fix winapp's misdiagnosis or its 60-second wait when blocked.

### Winget Links, what is really there

See "Source verification of the Links folder behavior".
For `WinAppCli` 0.9.0,
winget's manifest does not create a link in `Links`,
so a winget install does not land in an allowed `Links` folder by itself.
A future portable manifest without `ArchiveBinariesDependOnPath`,
or another program whose winget portable package does create a symlink,
would put a link in `Links` pointing at `%LOCALAPPDATA%\Microsoft\WinGet\Packages\<package>`.
With `wfwc`,
the folder rule on `Links` would cover that real target because `wfwc` follows folder links
and names real paths in rules.

Tradeoff for relying on this:
it depends on the firewall controller following the link.
`wfwc` does by source and test;
another controller might match the link path only.
The live probe did not test a winget-created symlink.

### If no folder can be allowed

The known fallback is an own agent in a mapped folder or an SSH server inside the Sandbox.
That fallback was not tried,
because the allowed-folder route worked.

Tradeoff:
without an allowed `winapp.exe`,
`mvm` loses winapp's streamed stdout and stderr,
the command exit code,
atomic file push and pull,
and whole-desktop screenshots,
so those features would need another implementation.

## What does not work

- Running `winapp.exe` from a folder outside every allow rule fails after the 60-second wait.
  Retrying the same command repeats the same wait.
- Running from an elevated session-1 task did not help:
  it made winapp fail earlier with `wsb list` returning `Status(StatusCode="Cancelled")`.
  Non-elevated is the working privilege for direct `wsb`.
- Waiting longer than 60 seconds does not help.
  `ConnectTimeout` is 60 seconds and every attempt is refused.
- Building or running a preview `winapp` from `main` was not tried,
  because the relevant paths do not differ from v0.9.0.
- Keeping the Sandbox window visible and not minimized was not tried,
  because the probe required every window to be minimized at once.
- An explicit `wsb connect` before `winapp` was not tried separately;
  `winapp` itself launched `WindowsSandboxRemoteSession.exe` and established the interactive session.
- `wfwc allow` itself was not run.
- The own-agent or in-Sandbox SSH fallback was not tried.

## Upstream filing decision

Nothing was filed or posted.
Filing exposes the poster's account to a public tracker;
see "Risk to the poster",
and filing is the poster's decision.
The `.out-of-scope/` directory was checked on 2026-12-25
and has no entry for `winappCli`,
Microsoft Sandbox tools or this firewall cause.

### Duplicate and work-in-progress search

Searched the `microsoft/winappCli` tracker on 2026-12-25 with `gh issue list --state all --search <term>` and
`gh pr list --state all --search <term>` for:
`firewall`,
`outbound`,
`WSAEACCES`,
`StatusCode Cancelled`,
`sandbox exec cancelled`,
`sandbox agent did not start accepting connections`,
`GuestTcpTransport`,
and `AccessDenied socket sandbox`.

No issue or pull request matched this cause.
Issue #1308 is an open capability question about execution timeout,
process termination and output preservation,
and the maintainer's note in it does not mention this 60-second connect wait.
Pull request #964 is a merged fix for `wsb share` returning `Access is denied` from folder permissions,
a different cause.
Open issue and pull request counts were searched for `sandbox firewall timeout socket access denied` and
`sandbox firewall socket transport timeout`,
and both searches returned nothing.
Branches on the upstream matching `firewall`,
`socket`,
`transport`,
`timeout` or `sandbox` returned nothing.
Recent commits on the code path:
`GuestTcpTransport.cs` was last touched on 2026-09-23 by #930,
and `WindowsSandboxBackend.cs` last on 2026-12-01 by #1407,
which is about the Sandbox window,
not connection errors.
No claimed or in-progress fix was found.

### Constraint check

1.  Is it really upstream's fault?
    Yes,
    for the diagnosis and delay.
    The host's outbound firewall block is local,
    but winapp treats every `SocketException` as a starting agent,
    never reports `WSAEACCES`,
    and lets the timeout exception escape unclassified.
    That is behavior in winapp,
    not wording alone.
2.  Can upstream fix it?
    Yes.
    A change in `GuestTcpTransport.cs` can distinguish `SocketError.AccessDenied`
    from connection refusal and wrap the timeout raised during `Task.Delay`
    as an `ExecutionTargetException` with a host-firewall message.
3.  Are they supporting this use case?
    Unclear.
    Windows Sandbox is a documented target with a guide in `docs/sandbox-execution.md`,
    but the documentation does not mention hosts whose outbound traffic defaults to block,
    or program-based firewalls blocking `winapp.exe`.
    No documented non-goal was found either.
4.  Would the repo welcome our contribution?
    Yes.
    `CONTRIBUTING.md` welcomes bug reports and code changes,
    asks contributors to search issues first,
    and asks for an issue before a fix;
    it sets no AI-assistance ban and requires a CLA for pull requests.
    `SUPPORT.md`,
    `SECURITY.md`,
    `README.md` and `.github/` were searched for `vouch`,
    `blocklist`,
    `block list`,
    `trust list`,
    `AI-assisted` and `AI-generated`:
    no trust or blocklist system was found,
    and the only hit was the AI-generated review footer in `.github/skills/pr-review/SKILL.md`.
    The bug-report form requires description,
    reproduction and expected behavior;
    screenshots and OS details are optional.
    The filer should check the live repository for policy changes on the day of posting.
5.  Will they likely fix it?
    Unknown.
    No matching issue or open fix was found,
    and the last changes on this path are performance and window changes,
    not connection-error classification.
    Absence of signal is not a fail.
6.  Have we prototyped a minimal fix compatible with their architecture?
    No.
    The minimal fix belongs at `GuestTcpTransport.cs:342` and at the `Task.Delay` at line 368:
    catch `SocketException` with `SocketError.AccessDenied` and throw an `ExecutionTargetException`
    naming the host firewall,
    and wrap the delay cancellation into the same "agent did not accept in time" error.
    No build or test ran,
    because this Linux machine has no `dotnet` (`dotnet: command not found`),
    the project targets Windows,
    and this task forbids connecting to the Windows computer.
    The suggested code below is therefore uncompiled and untested,
    and constraint 6 is unmet.

### Readiness check

Checked on 2026-12-25 against `v0.9.0` and `main` `6a0d8fa79f3078ba94ca1ad174d3cb62902508ad`:

1.  Reproduction on the latest release and other maintained lines:
    measured on v0.9.0 only.
    Other release lines were not run.
    `v0.9.0` is the newest release on 2026-12-25,
    and `git diff v0.9.0 main` on the relevant paths is empty.
2.  Prior art in the code the bug touches:
    searched issues and pull requests for the symbols,
    file names and error text that "Symptom" and "Root cause" quote;
    issue #1308 and pull request #964 were read in full and are not duplicates.
3.  Fit the target's intake:
    read `CONTRIBUTING.md`,
    `.github/ISSUE_TEMPLATE/bug-report.yml`,
    `.github/PULL_REQUEST_TEMPLATE.md` and `SUPPORT.md`.
    The draft uses the bug-report form headings and order.
    Required form fields are filled from measurements;
    the optional screenshots field is omitted.
4.  Automation on a new filing:
    `SUPPORT.md` says new issues are automatically reviewed and tagged with labels;
    `.github/workflows/stale-issues.yml` and `.github/scripts/label-needs-author.js` act on `needs-author-response`,
    mainly on pull requests and on issues with that label;
    the CLA bot and `needs-author-response` workflow apply to pull requests.
5.  Duplicate,
    work-in-progress and trust-system searches:
    run on 2026-12-25 as recorded in "Duplicate and work-in-progress search";
    no known limit leaves the source trace weak.
6.  The draft reproduction run exactly as written:
    not run,
    because this machine is not Windows and the brief forbids connecting to the Windows computer.
7.  Runnable reproduction for others as a public repository with CI:
    not created,
    because the brief says to send nothing and open no issue.
8.  Verdict:
    not ready to file as-is.
    Constraint 6 is unmet and the clean-runner reproduction repository was not created.
    The blocker is the missing Windows build and test environment;
    it clears by building and testing the prototype on Windows
    and creating the reproduction repository under the poster's account.
    Filing carries the risk named under "Risk to the poster" and is the poster's decision.

### Risk to the poster

Filing exposes a real person's GitHub account to strangers on a public tracker.
Maintainers or trust systems can close or lock a report they judge low-effort,
and blocklists can be shared across projects,
so a denouncement can follow a person to other repositories,
employers,
colleagues or maintainers.
A reproduction,
a source trace and a verified prototype lower that risk but do not remove it.
No trust or blocklist system was found in this repository on 2026-12-25,
and the live repository should be checked again on the day of posting.
Filing is the poster's decision.
The draft stays here and is not fileable while constraint 6 is unmet.

### Draft (do not file as-is)

<!-- upstream issue draft, do not file as-is -->
~~~~markdown
# [Bug]: Windows Sandbox target commands fail after 60 seconds when the host firewall blocks winapp.exe

## Describe the bug

On a host whose Windows Firewall profiles have `DefaultOutboundAction=Block`,
and whose firewall blocks new programs until allowed,
every `winapp target exec`, `push`, `pull` and `screenshot` against a Windows Sandbox
waits 60 seconds after the guest agent is ready and then exits 1.
The guest agent is listening and reachable by TCP from another program in the same session.
Running the same winapp 0.9.0 binary from a folder the firewall allows makes every operation succeed.

Versions: winapp 0.9.0 (x64 release zip, tag v0.9.0),
wsb 0.8.114.0, Windows 10.0.26100.0.

Cause:
`GuestTcpTransport.ConnectSocketAsync` catches every `SocketException` and retries every 250 ms
for `ConnectTimeout = 60 s`,
so a local `WSAEACCES` (10013) firewall block looks like "the guest agent is still starting".
On timeout, `Task.Delay` at line 368 throws an unclassified `OperationCanceledException`
that `TargetExecCommand` does not catch,
and `Program.cs` reports exit 1.

Source:

- [`GuestTcpTransport.cs:140-144`](https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs#L140-L144): `ConnectTimeout = 60 s`, `RetryDelay = 250 ms`.
- [`GuestTcpTransport.cs:332-369`](https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs#L332-L369): `catch (SocketException)` retries without checking `SocketErrorCode`; `Task.Delay` sits outside the try.
- [`TargetCommand.cs:229-232`](https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/Commands/TargetCommand.cs#L229-L232): catches only `ExecutionTargetException`.
- [`Program.cs:749-759`](https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/Program.cs#L749-L759): top-level catch prints `An unexpected error occurred:` and returns 1.
- [`WindowsSandboxBackend.cs:409-414`](https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxBackend.cs#L409-L414): connects after `wsb ip` returns.

## To Reproduce

On a Windows host with default outbound block,
or with an outbound block rule on the `winapp.exe` path:

1. Start a fresh Windows Sandbox with `winapp target exec sandbox -- cmd.exe /c exit 7`.
2. Observe the guest agent heartbeat ready and `wsb ip --id <id> --raw` succeed.
3. Observe host-to-guest TCP from PowerShell succeed while winapp exits 1 after 60 seconds.
4. Put the same winapp 0.9.0 binary in a folder the firewall allows and repeat:
   the same command exits 7 in 0.7 seconds warm.

## Expected behavior

winapp reports that the host firewall refused its connection to the guest agent,
naming the process and the `WSAEACCES` socket error,
instead of retrying as if the agent were still starting.
When the 60-second timeout still expires,
the error names the guest address and port and the timeout,
not an unclassified `OperationCanceledException`.

## Screenshots

Omitted.

## OS Version and details

Windows 10.0.26100.0; winapp 0.9.0; wsb 0.8.114.0.

## Suggested fix

In `GuestTcpTransport.cs`:

```csharp
// src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs
catch (SocketException ex) when (ex.SocketErrorCode == SocketError.AccessDenied)
{
    socket.Dispose();
    throw ExecutionTargetException.Create(
        ExecutionTargetErrorCodes.TransportFailed,
        $"The host firewall refused the connection to the Windows Sandbox guest agent at {address}:{port}.",
        userAction: "Allow winapp.exe in the host firewall, then retry.",
        context: new Dictionary<string, string>
        {
            ["guestAddress"] = address,
            ["port"] = port.ToString(CultureInfo.InvariantCulture),
            ["socketError"] = ex.SocketErrorCode.ToString(),
        });
}
```

Also wrap the `Task.Delay(RetryDelay, timeoutToken)` cancellation at line 368
into the existing `ExecutionTargetException` for "did not start accepting connections in time".
This fix is uncompiled and untested by the reporter.
~~~~

[target-command]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/Commands/TargetCommand.cs#L197-L232
[orchestrator]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/ExecutionTargetOrchestrator.cs#L342-L377
[sandbox-backend]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxBackend.cs#L365-L414
[sandbox-heartbeat-timeout]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxBackend.cs#L72-L73
[sandbox-cli-agent]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxCli.cs#L554-L564
[sandbox-cli-ip]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/WindowsSandbox/WindowsSandboxCli.cs#L100-L103
[guest-tcp-timeout]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs#L140-L144
[guest-tcp-connect]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs#L166-L170
[guest-tcp-retry]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/ExecutionTargets/Orchestration/GuestTcpTransport.cs#L332-L369
[program-catch]: https://github.com/microsoft/winappCli/blob/7c85b33841e92c2c0b7cd9cfa80164ebab839bda/src/winapp-CLI/WinApp.Cli/Program.cs#L749-L759
[winget-spec]: https://github.com/microsoft/winget-cli/blob/3cd30920bb9b603bf350f92ec8578a9be9d68543/doc/specs/%23182%20-%20Support%20for%20installation%20of%20portable%20standalone%20apps.md?plain=1#L40-L57
[winget-portable-installer]: https://github.com/microsoft/winget-cli/blob/3cd30920bb9b603bf350f92ec8578a9be9d68543/src/AppInstallerCLICore/PortableInstaller.cpp#L192-L238
[winget-pkgs-manifest]: https://github.com/microsoft/winget-pkgs/blob/6c8d9997649253c5880342a70322d8f28d6e0c5d/manifests/m/Microsoft/WinAppCli/0.9.0/Microsoft.WinAppCli.installer.yaml#L26-L45
