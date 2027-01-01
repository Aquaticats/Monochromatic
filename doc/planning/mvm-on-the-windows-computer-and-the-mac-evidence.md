# Evidence for mvm on the Windows computer and the Mac

**Written by Claude**,
2026-12-25,
unapproved and non-final.
This page distils the trial reports of 2026-12-25 on `x13-win` and `m1`;
no command here was run again for this page.
The design that uses it is [the design](mvm-on-the-windows-computer-and-the-mac.md).
Where two reports disagree,
the measurement checked last holds,
and this page records that one.

## Reading the commands

`<name>`,
`<guest>`,
`<allowed-folder>`,
`<instance-folder>`,
`<uuid>`,
`<guid>`,
`<loopback>`,
`<relay-port>` and `<host-file>` stand for values the backend supplies.
The trials used temporary folders under `C:\ProgramData` and `/Volumes/MacData`,
and all trial machines and folders were removed.
Names of the owner's machines and disks,
windows,
programs,
processes,
services,
firewall rules,
files,
accounts,
addresses,
ports,
drive sizes and machine identifiers are left out.

Each machine kind has one heading per operation,
with the command that worked,
what it printed,
its measured time,
what failed,
and what nobody tried.
Times are the trial's own and include boot where the trial included it.

## What the firewall on `x13-win` forces

On `x13-win` programs have to be allowed before they may connect out.
What follows from that:

- `winapp` must lie in a folder the owner has allowed;
  from any other folder its outbound connections are refused,
  and it retries for about 60 seconds before failing.
- A `winget` install does not put `winapp` in the allowed Links folder;
  its manifest adds its own folder to PATH or installs an MSIX.
  The trial copied the same binary by hand into a folder the owner allowed.
- OpenSSH outbound connections from `x13-win` to a guest are refused,
  so `ssh -J x13-win` cannot reach a guest.
- A loopback forwarding channel from `x13-win` itself still works,
  and a PowerShell TCP relay in a live SSH session works.
- PowerShell Direct works with no network at all.

## Windows host facts

- Hyper-V is enabled and one internal switch named `Default Switch` exists.
- `WindowsSandbox.exe` is version 10.0.26100.1;
  `wsb` is 0.8.114.0;
  `winapp` is 0.9.0.
- An interactive signed-in session existed during the probes.
  A host with nobody signed in or a locked desktop was not tried.
- The owner's own Hyper-V machine was present and off;
  it must never be listed,
  used,
  or ended by mvm.

## Windows Sandbox with `winapp`

### Create and answer with `winapp`

`winapp` 0.9.0 runs in the signed-in interactive session (session 1),
non-elevated,
through a temporary scheduled task with `-LogonType Interactive -RunLevel Limited`.
An elevated task made `wsb list` fail with `Status(StatusCode="Cancelled")`.
`winapp` must lie in a folder the owner has allowed.
A `winget` install does not place it in the allowed Links folder;
its manifest adds its own folder to PATH or installs an MSIX.
The trial copied the same 0.9.0 binary by hand into an allowed folder.
It starts or adopts a Sandbox itself;
no `wsb start`,
`wsb connect` or `--on` option was needed.

```powershell
# file: winapp-in-session-1.ps1
$winapp = '<allowed-folder>\winapp.exe'
& $winapp target snapshot sandbox --json
& $winapp target exec sandbox -- cmd.exe /c exit 7
```

- `target snapshot sandbox --json`:
  exit 0 in 0.348 s;
  printed host ready,
  Sandbox feature enabled,
  client Ok,
  `wsb.exe answered with version 0.8.114.0.`,
  `running:false`.
- Cold `target exec` with no prior Sandbox:
  exit 7 in 18.761 s,
  including Sandbox start and guest-agent bootstrap.
- Warm `target exec`:
  exit 7 in 0.661 s.
- Progress lines printed during a cold start:
  `Starting Windows Sandbox...`,
  `Preparing the Windows Sandbox guest agent...`,
  `Copying the Windows Sandbox guest-agent files...`,
  `Configuring the Windows Sandbox guest-agent firewall rule...`,
  `Starting the Windows Sandbox guest agent and waiting for readiness...`.
- The first `target exec` opened a visible,
  non-minimized window titled `Windows Sandbox`.
  The window was minimized at once;
  no option to start it minimized was found.
- From SSH without session 1,
  `target snapshot` reported ready,
  but every `target exec`,
  `push`,
  `pull` and `screenshot` failed;
  see `Failures on Windows Sandbox with winapp`.

### Run a command with both streams and its status with `winapp`

```powershell
# file: winapp-streams.ps1
& $winapp target push sandbox <host-batch-file> <guest-batch-file>
& $winapp target exec sandbox --cwd C:\WinApp\work -- cmd.exe /c <guest-batch-file>
```

- `target push`:
  exit 0 in 0.760 s;
  printed `Copied 1 file(s), skipped 0 unchanged, to C:\WinApp\work\<guest-batch-file> on sandbox.`
- `target exec`:
  exit 7 in 0.686 s;
  stdout `mvm-probe-stdout-line`;
  stderr `mvm-probe-stderr-line`.
- The command exit status is returned as the `winapp` exit status.
- `target push` puts files in the guest's managed work area `C:\WinApp\work`.
  Without `--cwd C:\WinApp\work` or a full path,
  the shell reported `'<guest-batch-file>' is not recognized as an internal or external command`.
- A second warm `exec` right after a screenshot returned exit 7 in 0.661 s.

### Stream output with `winapp`

```powershell
# file: winapp-stream.ps1
& $winapp target exec sandbox --cwd C:\WinApp\work -- cmd.exe /c <guest-stream-file>
```

- Exit 0 in 2.774 s.
- First stdout bytes appeared at 0.68 s,
  while the guest script slept 2 s between its lines.
- Printed `stream-line-1` then `stream-line-2`.
- This is genuine live streaming of both streams.

### Copy files both ways with `winapp`

```powershell
# file: winapp-files.ps1
& $winapp target push sandbox <host-binary> <guest-binary>
& $winapp target pull sandbox <guest-binary> <host-pulled>
```

- `target push`:
  exit 0 in 0.667 s.
- `target pull`:
  exit 0 in 0.708 s.
- Original and pulled files were 65536 bytes and their SHA-256 values were equal.
- Binary push and pull are binary-safe.

### Copy a machine with `winapp`

Not tried.
Windows Sandbox guest state is disposable,
and no clone command exists in the tested `winapp` path.

### List with `winapp`

No `winapp` list command was measured.
Use `wsb list --raw` in session 1,
as recorded under `List with wsb alone`.

### End with `winapp`

No `winapp` stop command was measured.
The trial ended the sandbox through `wsb stop --id <guid> --raw` in session 1,
as recorded under `End with wsb alone`.

### Picture of the screen with `winapp`

```powershell
# file: winapp-screenshot.ps1
& $winapp target screenshot sandbox -o <host-png> --json
```

- Exit 0 in 2.015 s with the Sandbox window minimized.
- JSON reported `width: 1514`,
  `height: 900`.
- File was 1,978,390 bytes with a valid PNG signature.
- The window was minimized before the screenshot;
  a visible,
  non-minimized window was never tried.

### Network off with `winapp`

Not tried.
No `winapp` option for the Sandbox network setting was measured.
The tested network-off path uses `wsb start` with a configuration,
recorded under `Network off with wsb alone`.

### End after a time without the calling computer with `winapp`

Not tried.
No native expiry exists;
a host-side scheduled task to stop a sandbox was not measured.

### Failures on Windows Sandbox with `winapp`

#### Folder not allowed by the firewall

Every `target exec`,
`push`,
`pull` and `screenshot` failed after 64.4 to 65.7 s,
exit 1 (screenshot exit 70),
empty stdout,
and this stderr:

```text
The Windows Sandbox command line failed: Status(StatusCode="Cancelled", Detail="", DebugException="System.OperationCanceledException: The operation was canceled.")
Retry the command. If it keeps failing, restart the host.
```

A first clean `exec` including Sandbox start took 76.149 s and failed the same way.
Each failed attempt left one host `wsb.exe` process and one guest `winapp.exe` process;
repeated attempts left 12 of each.

#### Cause of the 60-second failure

The host firewall refused every outbound connection from `winapp`.
`winapp` treats every `SocketException` from `socket.ConnectAsync` as "the guest agent is still starting",
retries every 250 ms,
and gives up at `ConnectTimeout = 60 s`
(`GuestTcpTransport.cs:141,144,326-369` in `microsoft/winappCli` v0.9.0,
tag `7c85b33`).
On timeout,
the delay at line 368 throws an unclassified `OperationCanceledException`
that `TargetExecCommand` does not catch (`TargetCommand.cs:196-232`),
and `Program.cs:741-758` reports exit 1.

#### Control

The same `winapp` 0.9.0 binary under a folder already allowed by the owner succeeded on every measured test here.
The 65-second waits in the SSH trial had the same cause.
This is the measurement that holds.

#### From SSH without session 1

`winapp target exec sandbox -- cmd.exe /c echo hello-from-winapp` exited 1 after one second,
with no stdout,
and this stderr:

```text
The Windows Sandbox command line failed: An error occurred trying to start process 'WindowsSandboxServer.exe' with working directory ... The system cannot find the file specified.
```

The SSH PATH lacked `%LOCALAPPDATA%\Microsoft\WindowsApps`.
With that directory added,
`wsb list` failed with `Status(StatusCode="Cancelled")` and `wsb list --raw` failed with:

```text
Status(StatusCode="Internal", Detail="Error starting gRPC call. HttpRequestException: The operation has timed out. ... TimeoutException: The operation has timed out.")
```

Starting `WindowsSandboxServer.exe` directly produced `System.UnauthorizedAccessException: Access is denied`
in `Microsoft.Windows.AppLifecycle.AppInstance.GetActivatedEventArgs` called from `SandboxServer.Program.Main`.
No `winapp` target operation succeeded from SSH.

#### Elevated task

An elevated session-1 task made `winapp` fail with `Status(StatusCode="Cancelled")`.
Non-elevated is the working privilege.

### Not tried on Windows Sandbox with `winapp`

- Keeping the Sandbox window visible and not minimized.
- An explicit `wsb connect` before `winapp`.
- Building or running a preview `winapp` from `main` (0.10.0 development);
  the relevant source paths did not differ from 0.9.0.
- An own guest agent or an SSH server inside the Sandbox as a fallback,
  because the allowed-folder route worked.
- Changing a firewall rule,
  or answering the firewall prompt.

## A repository job in Windows Sandbox and in a baked Hyper-V machine, 2026-12-31 at 03:15 to 03:46

**Written by Claude**,
measured on `x13-win` through `mvm`;
one run each where no second number stands.
The question was whether Windows Sandbox makes the baked Hyper-V base unnecessary.

- A sandbox was started with a shared folder,
  read-only,
  through `wsb start --config` and `MappedFolders`.
  The folder held Git,
  Git LFS,
  Node,
  PowerShell 7 and a bare store of `main` with its `shallow` file.
- Git,
  Node and PowerShell 7 answered within 5.0 seconds,
  and the fetch from GitHub was done after 12.8.
- The checkout of 60,590 files took 180 seconds.
  The baked Hyper-V machine took 34.6 and 35.2 seconds for the same step.
- The whole run took 274 seconds in the sandbox.
  The Hyper-V runs took 118 and 146.
- One earlier try could not resolve `github.com` right after the start,
  so a job in a sandbox has to ask again.
- Why the checkout is slower was not looked into.

So a repository job stays on the baked Hyper-V machine,
and Windows Sandbox stays the quick way to try one thing.

Limits of the `windows-sandbox` backend this showed:

- `mvm` ends the wait for a command after two minutes
  (`SANDBOX_TASK_WAIT_MS` in `package/mvm/cli/src/backend/windows-sandbox/sandbox-task.ts`),
  and prints `An error was suppressed during disposal` instead of the reason.
- The command then goes on running on the host and holds files of its folder,
  so `destroy` ends the sandbox but keeps the note.
  Ending those programs by hand let `destroy` finish.

## Windows Sandbox with `wsb` alone

### Create and answer with `wsb` alone

`wsb` 0.8.114.0 must run in the signed-in session 1,
non-elevated,
through a temporary scheduled task with `-LogonType Interactive -RunLevel Limited`.
`wsb start` requires `--id` to be a GUID;
a plain name was refused with `Cannot parse argument '<name>' for option '--id' as expected type 'System.Guid'`.
`wsb start` did not run the `.wsb` `LogonCommand`;
a heartbeat was started with `wsb exec -r System`.

```powershell
# file: register-session-1-task.ps1
$action = New-ScheduledTaskAction -Execute 'powershell.exe' `
  -Argument '-NoProfile -WindowStyle Hidden -File <task-script>'
$principal = New-ScheduledTaskPrincipal -UserId $env:USERNAME -LogonType Interactive -RunLevel Limited
Register-ScheduledTask -TaskName <task-name> -Action $action -Principal $principal
Start-ScheduledTask -TaskName <task-name>
```

```powershell
# file: task-script.ps1
$wsb = Join-Path $env:LOCALAPPDATA 'Microsoft\WindowsApps\wsb.exe'
& $wsb --version
& $wsb start --id <guid> -c '<config-xml>' --raw
& $wsb list --raw
```

Configuration passed as the `-c` string:

```xml
<!-- file: wsb-config.xml -->
<Configuration>
  <Networking>Disable</Networking>
  <VGpu>Disable</VGpu>
  <ClipboardRedirection>Disable</ClipboardRedirection>
  <MemoryInMB>2048</MemoryInMB>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>C:\ProgramData\mvm-probe-s1\mvm-probe-share</HostFolder>
      <SandboxFolder>C:\mvm-probe</SandboxFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
</Configuration>
```

- Scheduled-task overhead was 1.3 to 2.3 s for fast scripts;
  the first harmless test took 1.675 s.
- `wsb --version`:
  0.554 s inside the task,
  1.474 s from order to done;
  printed `0.8.114.0`.
- `wsb start` with `Networking Disable`:
  2.011 s,
  exit 0,
  printed `{"Id":"<guid>"}`;
  the mapped folder worked.
- `wsb start` with `Networking Enable`:
  3.247 s.
- `wsb list --raw`:
  0.3 to 0.5 s,
  exit 0;
  printed `{"WindowsSandboxEnvironments": []}` before start and then showed the started GUID.
- A second `wsb start` while one sandbox ran failed in 0.487 s,
  exit `-2147221002`,
  with `Application cannot be run more than once (0x800401F6 (CO_E_APPSINGLEUSE))`;
  the first sandbox kept running.
- No window with a title was opened by any `wsb` command.

### Answer and run with both streams and status with `wsb` alone

```powershell
# file: task-script.ps1
& $wsb exec --id <guid> -c 'cmd.exe /c exit 7' -r System --raw
```

- `wsb exec --run-as System --raw`:
  0.32 to 0.44 s,
  exit 0,
  printed `{"ExitCode":7}` only.
- `cmd.exe /c exit 7` returned `{"ExitCode":7}` while `wsb` itself exited 0.
- No command stdout or stderr came back.
  Guest redirection to a mapped-folder file did come back on the host.
  The recorded shape for both streams is:

```powershell
# file: task-script.ps1
& $wsb exec --id <guid> -c 'cmd.exe /c <command> > C:\mvm-probe\out.txt 2> C:\mvm-probe\err.txt' -r System --raw
```

- The report does not print a separate measured run of both streams and an exit code together.
  Treat this as the recorded shape,
  not a measured combined result.
- `wsb exec --run-as ExistingLogin --raw` failed in 0.36 s with
  `A specified logon session does not exist. It may already have been terminated. (0x80070520)`.
  A headless `wsb start` sandbox has no interactive logon session for that option.

### Stream output with `wsb` alone

`wsb exec` has no output stream.
A guest watcher writing incremental output to a mapped folder and the host polling it was not tried.
`winapp` streamed output live,
as recorded under `Stream output with winapp`.

### Copy files both ways with `wsb` alone

```powershell
# file: task-script.ps1
& $wsb share --id <guid> -f <host-folder> -s <sandbox-folder> -w --raw
```

- `wsb share`:
  0.307 s,
  exit 0.
  A `System` exec then wrote a file the host immediately read.
- Static mapped folders worked before launch:
  the host writes into `HostFolder`,
  the guest reads at `SandboxFolder`,
  and the guest writes results the host reads after.
- Mapped folders are shared as SYSTEM;
  a writable mapping can change host files.
- No `scp` file round trip is printed for the `wsb`-only path.
  File transfer inside a sandbox was measured with `winapp`.

### Copy a machine with `wsb` alone

Not tried.
A sandbox is disposable and no clone operation exists.

### List with `wsb` alone

```powershell
# file: task-script.ps1
& $wsb list --raw
```

- 0.3 to 0.5 s,
  exit 0,
  returns GUIDs and status/uptime for the current user's sandboxes.
- After `wsb stop`,
  the list was empty.
- Keep a name-to-GUID map in backend state because the list returns GUIDs only.

### End with `wsb` alone

```powershell
# file: task-script.ps1
& $wsb stop --id <guid> --raw
```

- 0.742 s from the call until `wsb list` was empty and `vmmemWindowsSandbox` was gone.

### Picture of the screen with `wsb` alone

Not tried.
`wsb` has no screenshot command.
`winapp target screenshot` worked from an allowed folder,
as recorded under `Picture of the screen with winapp`.

### Network off with `wsb` alone

- `<Networking>Disable</Networking>` in the `wsb start` configuration booted;
  the start took 2.011 s.
- `wsb ip --raw` with networking disabled failed with `The network was not found. (0x803B0001)`.
- With networking enabled,
  `wsb ip --raw` returned IPv4 JSON in 0.299 to 0.369 s;
  the value is not printed here.
- No outbound network probe inside a `Networking Disable` guest was tried.

### End after a time without the calling computer with `wsb` alone

Not tried with `wsb`.
A sandbox made with `wsb start` in session 1 outlived SSH while the host stayed up:
after the task ended and SSH disconnected,
a reconnect after 36 s saw the same GUID in `wsb list`,
the same `vmmemWindowsSandbox` process ID,
and a guest heartbeat still advancing.
This is the measurement that holds.
A host reboot kills a sandbox;
no guest-initiated restart was tried.

### Failures on Windows Sandbox with `wsb` alone

- From plain SSH.
  With the SSH PATH,
  `wsb list` failed with:

  ```text
  An error occurred trying to start process 'WindowsSandboxServer.exe' with working directory ... The system cannot find the file specified.
  ```

  With `%LOCALAPPDATA%\Microsoft\WindowsApps` added,
  `wsb list` failed with `Status(StatusCode="Cancelled")` and `wsb list --raw` failed with a timed-out gRPC call;
  the application log held `System.UnauthorizedAccessException: Access is denied`
  at `Microsoft.Windows.AppLifecycle.AppInstance.GetActivatedEventArgs` called from `SandboxServer.Program.Main`.
  Starting the server directly produced the same exception.
  Running `wsb list` through `runas /trustlevel:0x20000` did not return a list;
  it left a server process that was killed.
  `wsb start`,
  `exec`,
  `share`,
  `connect`,
  `ip` and `stop` were therefore never exercised from SSH.
- `LogonCommand` not run.
  The `.wsb` `LogonCommand` did not run under `wsb start`;
  the heartbeat had to be started with `wsb exec -r System`.
- `ExistingLogin`.
  `wsb exec -r ExistingLogin` failed with `0x80070520`.
- Second sandbox.
  A second `wsb start` failed with `CO_E_APPSINGLEUSE`.
- Networking disabled.
  `wsb ip` failed with `0x803B0001` as expected.

### Not tried on Windows Sandbox with `wsb` alone

- `wsb connect` (it would open a window).
- An outbound network probe inside a networking-disabled sandbox.
- A second sandbox under a different logon session.
- A guest watcher for streamed output or file polling.

## Windows Sandbox from an SSH session with the classic launcher

### Create and answer from SSH with `WindowsSandbox.exe`

`WindowsSandbox.exe` version 10.0.26100.1 accepted a `.wsb` file from an SSH session
with no visible desktop and ran it.
The report does not quote the launcher line;
the launcher is invoked as `WindowsSandbox.exe <path>\machine.wsb`.

```xml
<!-- file: machine.wsb -->
<Configuration>
  <Networking>Disable</Networking>
  <VGpu>Disable</VGpu>
  <ClipboardRedirection>Disable</ClipboardRedirection>
  <MemoryInMB>2048</MemoryInMB>
  <MappedFolders>
    <MappedFolder>
      <HostFolder>C:\ProgramData\mvm-probe-sandbox</HostFolder>
      <SandboxFolder>C:\mvm-probe</SandboxFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>cmd.exe /c C:\mvm-probe\heartbeat.cmd</Command>
  </LogonCommand>
</Configuration>
```

- First measured start:
  the guest wrote `hello-from-sandbox`,
  the Windows version string,
  the sandbox's default user,
  and `exit-ok` into the mapped file;
  the file was present at the 10-second poll.
- Launcher stdout and stderr were empty,
  and it supplied no exit code;
  all output and status had to be written by the guest.
- Second measured start:
  launcher started at `02:47:21.07`;
  guest heartbeat began at `02:47:27.76`,
  about 6.7 s after the launcher.
- `vmmemSandbox` working set was about 1330 MB while running.
- `.wsb` supports vGPU,
  networking,
  mapped folders,
  one logon command,
  audio/video input,
  protected client,
  printer redirection,
  clipboard redirection and memory in MB.
  Values for Yes/No settings are `Enable`,
  `Disable` and `Default`.
  `<MemoryInMB>` is raised to the minimum 2048 MB if the requested value cannot boot.
  `<Networking>` defaults to enabled through the Hyper-V Default Switch.

### Run a command with both streams and its status from SSH with `WindowsSandbox.exe`

Only the guest `LogonCommand` ran.
There is no exec API after startup.
Guest stdout,
stderr and status can be redirected into the mapped folder and read back;
the trial wrote output and `exit-ok` there.

### Stream output from SSH with `WindowsSandbox.exe`

Not tried.
Only the one-shot `LogonCommand` path was measured.

### Copy files both ways from SSH with `WindowsSandbox.exe`

Measured through `MappedFolders`:
the host wrote files into its folder and the guest read them,
and the guest wrote results the host read after.
No `wsb share` path was used here.

### Copy a machine from SSH with `WindowsSandbox.exe`

Not tried.
Guest state is disposable.

### List from SSH with `WindowsSandbox.exe`

Not tried.
`wsb list` failed from SSH in the same trial.

### End from SSH with `WindowsSandbox.exe`

Stopping the recorded `WindowsSandbox` and `WindowsSandboxClient` process IDs
made `vmmemSandbox` disappear within about 3 s.

### Picture of the screen from SSH with `WindowsSandbox.exe`

Not tried.
The classic launcher has no screenshot command.

### Network off from SSH with `WindowsSandbox.exe`

The `.wsb` value `<Networking>Disable</Networking>` is documented and booted.
No network probe inside the guest was tried.
The CLI example uses `<Networking>Disabled</Networking>`,
while the configuration page lists `Disable`;
the spelling difference is in Microsoft's own pages.

### End after a time without the calling computer from SSH with `WindowsSandbox.exe`

Not tried.
When the SSH command ended,
the guest heartbeat stopped at tick 8,
and on reconnect no `WindowsSandbox`,
`WindowsSandboxClient` or `vmmemSandbox` process remained.
The direct launch did not outlive SSH;
this is the reason the session-1 `wsb start` result is the one that holds.

### Not tried with the classic launcher over SSH

- Detaching the launcher through WMI `Win32_Process.Create`,
  a temporary scheduled task,
  or a held-open SSH session.
- A concurrent second Sandbox;
  Microsoft documents one Sandbox at a time.
- A host with nobody signed in or a locked desktop.
- Sideloading `wsb` on a Store-less system.

## Linux under Hyper-V on `x13-win`

Hyper-V is enabled on `x13-win`.
A direct SSH path into a guest is refused;
a PowerShell TCP relay on loopback held open by a long-lived SSH session worked,
and SSH over that relay gave both streams and the exit status.

### Create a Linux machine under Hyper-V

```sh
# file: convert-and-copy-linux-image.sh
qemu-img convert -f qcow2 -O raw -S 4k <cloud-image>.img <guest>.raw
qemu-img convert -f raw -O vhdx -o subformat=dynamic,block_size=2M <guest>.raw <guest>.vhdx
genisoimage -output seed.iso -volid cidata -joliet -rock meta-data user-data
scp -C seed.iso <guest>.vhdx x13-win:C:/ProgramData/<instance-folder>/
```

```powershell
# file: create-linux-vm.ps1
New-VM -Name <name> -MemoryStartupBytes 2GB -Generation 2 `
  -Path 'C:\ProgramData\<instance-folder>' `
  -VHDPath 'C:\ProgramData\<instance-folder>\<guest>.vhdx' `
  -SwitchName 'Default Switch'
Set-VMProcessor -VMName <name> -Count 2
Set-VMFirmware -VMName <name> -EnableSecureBoot Off
Add-VMDvdDrive -VMName <name> -Path 'C:\ProgramData\<instance-folder>\seed.iso'
Set-VMFirmware -VMName <name> -BootOrder (Get-VMHardDiskDrive -VMName <name>)
Set-VM -VMName <name> -AutomaticCheckpointsEnabled $false
Start-VM -Name <name>
```

- The test image was Ubuntu 24.04 cloud image (`noble-server-cloudimg-amd64.img`),
  checked against Canonical's checksum.
- `noble.vhdx`:
  virtual 3.5 GiB,
  disk size 658 MiB,
  file length 1.82 GiB;
  seed ISO was 366 KiB.
- Cloud-init ran from `/dev/sr0`,
  finished at guest uptime 8.26 s,
  and configured DHCP.
  The guest received an address in the Default Switch subnet.
- A read-only inspection of the baked libvirt Windows image is under `Create a Windows machine under Hyper-V`.

### Answer a Linux machine under Hyper-V

```sh
# file: ssh-through-relay.sh
ssh -i <key> \
  -o "ProxyCommand=ssh -o BatchMode=yes x13-win -W <loopback>:<relay-port>" \
  <cloud-init-user>@<guest> 'echo READY'
```

- Returned `READY`.
- Using `ssh -J x13-win` fails:
  `channel 0: open failed: connect failed: open failed`
  and `stdio forwarding failed`.
- On `x13-win`,
  `ssh -W <loopback>:<relay-port> x13-win` returned the SSH server banner;
  forwarding to the guest's address failed.
- The Windows OpenSSH client on `x13-win` failed with
  `ssh: connect to host <guest> port <ssh-port>: Permission denied`.
  OpenSSH outbound connections from `x13-win` are refused.
- A PowerShell `TcpClient` on `x13-win` reached the guest directly.
- The relay must remain in a live SSH session or be relaunched;
  a `Start-Process` relay died when its SSH command returned.

### Run a command with both streams and its status on Linux under Hyper-V

```sh
# file: run-with-streams.sh
ssh -i <key> \
  -o "ProxyCommand=ssh -o BatchMode=yes x13-win -W <loopback>:<relay-port>" \
  <cloud-init-user>@<guest> "sh -c 'echo stdout-line; echo stderr-line >&2; exit 7'"
```

Printed:

```text
rc=7
stdout=[stdout-line]
stderr=[stderr-line]
```

- Exit status,
  stdout and stderr came back separately.
- The report does not give a separate duration for this command;
  readiness from `Start-VM` to the first SSH answer on the clone was 8.35 s,
  with guest uptime at that answer 6.00 s.

### Stream output on Linux under Hyper-V

Line streaming over SSH is the recorded path;
the report does not give a measured first-byte time.

### Copy files both ways on Linux under Hyper-V

```sh
# file: copy-with-relay.sh
# the report records scp with this ProxyCommand; its full scp flags are not printed
scp -i <key> \
  -o "ProxyCommand=ssh -o BatchMode=yes x13-win -W <loopback>:<relay-port>" \
  <file> <cloud-init-user>@<guest>:<guest-path>
scp -i <key> \
  -o "ProxyCommand=ssh -o BatchMode=yes x13-win -W <loopback>:<relay-port>" \
  <cloud-init-user>@<guest>:<guest-path> <file>
```

- The report records `scp` with the same `ProxyCommand` moving files in and out;
  it prints the exit statuses and hashes,
  not the full `scp` command line.
- 131072 random bytes were pushed in and pulled out:
  `scp_in_exit=0`,
  `scp_out_exit=0`,
  and local and remote SHA-256 values matched;
  `remote_equal=yes`,
  `out_equal=yes`.

### Copy a machine on Linux under Hyper-V

The parent machine was stopped,
its guest network configuration was changed to match a wildcard interface,
and the clone was created with a differencing disk:

```powershell
# file: clone-linux-vm.ps1
New-VHD -Path 'C:\ProgramData\<instance-folder>\<clone>.vhdx' -Differencing `
  -ParentPath 'C:\ProgramData\<base-folder>\<guest>.vhdx'
New-VM -Name <clone> -MemoryStartupBytes 2GB -Generation 2 `
  -Path 'C:\ProgramData\<instance-folder>' `
  -VHDPath 'C:\ProgramData\<instance-folder>\<clone>.vhdx' `
  -SwitchName 'Default Switch'
Set-VMProcessor -VMName <clone> -Count 2
Set-VMFirmware -VMName <clone> -EnableSecureBoot Off
Set-VMFirmware -VMName <clone> -BootOrder (Get-VMHardDiskDrive -VMName <clone>)
Set-VM -VMName <clone> -AutomaticCheckpointsEnabled $false
Set-VMMemory -VMName <clone> -DynamicMemoryEnabled $false -StartupBytes 2GB
```

- `clone_seconds=4.33`;
  `VhdType : Differencing`;
  `FileSize : 4194304`.
- `vm2_ssh_ready_seconds=8.35`;
  printed `READY`.
- Before removing the clone,
  host-free memory fell by about 2 GB while it ran:
  `host_free_before_remove_MB=15520`,
  `vm_mem_assigned_MB=2048 demand_MB=0`,
  `host_free_after_remove_MB=17488`.
- `remove_seconds=1.48`;
  `vm2_exists=False`,
  `vm2_folder_exists=False`.
- The clone's guest network configuration had to stop binding the parent's MAC
  so it could receive its own DHCP address.
- Parent lock and multiple children.
  Hyper-V locks the parent disk while a child runs;
  starting the parent machine while a child ran failed with `…being used by another process`.
  Microsoft documents that more than one differencing disk can be associated with one parent,
  which lets virtual machines share one parent disk,
  and recommends write-protecting the parent
  ([Using differencing disks][differencing-disks]).
  Hyper-V also locks the parent while a child runs;
  many children can share one parent as long as the parent's own machine is off.
  The trial measured one child only;
  this is the documented rule plus the measured lock,
  not a separate trial measurement.
  The reading that two live machines need a merged disk is not what the lock shows:
  the parent's own machine must stay off.

### List on Linux under Hyper-V

Only plain `Get-VM` was used,
and the cleanup filter used exact own names and the own folder,
not a broad wildcard:

```powershell
# file: list-vms.ps1
Get-VM
```

- `Get-VM` showed the owner's own machine (off) and another run's machine as well as the trial's.
- No VM Notes marker or JSON state folder was tested for Linux.
  The proposed filter was:
  store `mvm:{...}` in VM Notes and join state files by VMId.
- Never list or touch the owner's own machine.

### End a Linux machine under Hyper-V

```powershell
# file: destroy-vm.ps1
Stop-VM -Name <name> -Force
Remove-VM -Name <name> -Force
Remove-Item -LiteralPath 'C:\ProgramData\<instance-folder>' -Recurse -Force
```

- Running clone plus folder removal:
  1.48 s.
- Verified afterwards with `Get-VM -Name <name>` and `Test-Path` on the folder.

### Picture of the screen on Linux under Hyper-V

Not tried.
The headless Ubuntu probe guest had no desktop to capture.
The Hyper-V PowerShell module on `x13-win` had no screenshot cmdlet.
The WMI thumbnail path worked for a Windows guest,
as recorded under `Picture of the screen on Windows under Hyper-V`.

### Network off on Linux under Hyper-V

Not tried.
The proposed command was `Disconnect-VMNetworkAdapter -VMName <name>`,
with `Connect-VMNetworkAdapter -VMName <name> -SwitchName 'Default Switch'` to reconnect.
Creating the machine without a network adapter was the alternative.

### End after a time without the calling computer on Linux under Hyper-V

Not tried.
Hyper-V has no native expiry.
The proposed shape is a deadline in state or VM Notes
plus a Windows Scheduled Task on `x13-win` that runs `Stop-VM`,
`Remove-VM` and `Remove-Item` for expired machines.
The Windows-guest trial measured a one-shot scheduled task;
see `End after a time without the calling computer on Windows under Hyper-V`.

### Failures and not tried on Linux under Hyper-V

- Direct SSH through `x13-win` failed.
  `ssh -J x13-win` and `ssh.exe -W <guest>:<ssh-port>` failed because
  OpenSSH outbound connections from `x13-win` are refused.
- PowerShell relay limits.
  A `Start-Process` relay died when its SSH command returned.
  The relay works only while a live SSH session holds it.
- Not tried.
  A baked libvirt Windows image under Hyper-V;
  PowerShell Direct against a Linux guest;
  a guest-side screenshot for Linux;
  `Disconnect-VMNetworkAdapter`;
  a scheduled-task expiry;
  two Hyper-V guests running at once;
  any firewall,
  switch,
  SSH server or service change.

## Windows under Hyper-V on `x13-win`

A Windows Server 2025 Standard Evaluation guest was installed from the evaluation ISO
with WIM index 1 (Server Core) or index 2 (Desktop Experience).
The evaluated licence printed `Windows(R), ServerStandardEval edition`,
`TIMEBASED_EVAL`,
`Initial grace period`,
`Time remaining: 14399 minute(s) (10 day(s))`.
The chosen route was to install anew,
not to convert a baked libvirt image.
The read-only analysis of that baked image found:
qcow2 versus VHD/VHDX,
legacy BIOS/MBR versus Generation 2 UEFI/GPT,
VirtIO and QEMU guest-agent devices that do not exist under Hyper-V,
and no SSH server or WinRM in the template.
The natural command path under Hyper-V is PowerShell Direct.

### Create a Windows machine under Hyper-V

```powershell
# file: create-windows-vm.ps1
New-VM -Name <name> -Generation 2 -MemoryStartupBytes 4GB `
  -Path 'C:\ProgramData\<instance-folder>' `
  -NewVHDPath 'C:\ProgramData\<instance-folder>\<name>.vhdx' `
  -NewVHDSizeBytes 40GB -SwitchName 'Default Switch'
Set-VMProcessor -VMName <name> -Count 4
Set-VMMemory -VMName <name> -DynamicMemoryEnabled $false -StartupBytes 4GB
Set-VM -VMName <name> -AutomaticCheckpointsEnabled $false
Set-VMFirmware -VMName <name> -EnableSecureBoot Off
Add-VMDvdDrive -VMName <name> -Path <answer-iso>
Start-VM -Name <name>
```

- Observed settings:
  `Generation 2`,
  `ProcessorCount 4`,
  `MemoryStartup 4294967296`,
  `DynamicMemoryEnabled False`,
  `VhdFormat VHDX`,
  `VhdType Dynamic`,
  `Size 42949672960`,
  `FileSize 4194304`.
- The answer ISO was an xorriso ISO holding GPT `Autounattend.xml`,
  attached on SCSI DVD 0,2;
  the report does not print the exact `Add-VMDvdDrive` line for this guest.
- The evaluation ISO prompts `Press any key to boot from CD or DVD.....`.
  A WMI keyboard press for about 15 s booted Setup:

```powershell
# file: press-boot-key.ps1
Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_ComputerSystem -Filter "ElementName='<name>'"
# on the returned computer system:
# GetRelated('Msvm_Keyboard') then PressKey(0x0D) and ReleaseKey(0x0D)
```

- With Secure Boot on,
  the first attempt ended at the UEFI boot summary:
  `1. SCSI DVD (0,2) The boot loader failed.` `Set-VMFirmware -EnableSecureBoot Off` fixed it;
  a clone also failed to boot with Secure Boot on,
  so Secure Boot stayed off.
- Guest start to first PowerShell Direct answer:
  `03:36:27` to `03:46:06`,
  9 min 39 s.
- First logon installed an OpenSSH server;
  it was not the route used for commands.
- The base disk was 40 GB dynamic VHDX;
  the kept base VHDX was 16,479,420,416 bytes.
- Creating a new VM from that kept base needs `-Generation 2`,
  `-EnableSecureBoot Off`,
  and a boot entry or ESP fallback loader;
  `bcdboot C:\Windows /s S: /f UEFI` made cloning bootable.

### Answer a Windows machine under Hyper-V

```powershell
# file: psdirect-answer.ps1
$s = New-PSSession -VMName <name> -Credential $cred
Invoke-Command -Session $s -ScriptBlock { hostname }
Remove-PSSession $s
```

- PowerShell Direct answered after 9 min 39 s from cold VM start during installation.
- Later cold boot of the base took 34 s.
- A clone answered PowerShell Direct after 33.1 s.
- PowerShell Direct works with the network off:
  after `Disconnect-VMNetworkAdapter`,
  it printed `with network off: psdirect-still-works`.

### Run a command with both streams and its status on Windows under Hyper-V

```powershell
# file: psdirect-streams.ps1
$out = Invoke-Command -VMName <name> -Credential $cred -ErrorVariable errs -ErrorAction SilentlyContinue -ScriptBlock {
  & cmd.exe /c 'echo out-line & echo err-line 1>&2 & exit 7'
  "LASTEXITCODE=$LASTEXITCODE"
}
```

Printed:

```text
stdout-objects:
  [out-line ]
  [LASTEXITCODE=7]
stderr-records: 1
  [err-line  ]
```

- Plain `Invoke-Command` returns the exit code only as `$LASTEXITCODE` inside the block,
  or through `Start-Process -PassThru`.
- Stderr arrives as ErrorRecords.
- A guest process with redirected streams gave `ExitCode=7`,
  `out=ok`,
  `err=Write-Output ok; Write-Error bad; exit 7 : bad ...`.

### Stream output on Windows under Hyper-V

```powershell
# file: psdirect-stream-job.ps1
Invoke-Command -VMName <name> -Credential $cred -AsJob -ScriptBlock { <streaming command> }
Receive-Job -Keep <job>
```

- The report records `Invoke-Command -AsJob` plus `Receive-Job -Keep` arriving progressively.
- Printed progress:
  `+2s received: tick 1`,
  `+4s ... tick 2`,
  `+5s ... tick 3`,
  `+7s ... tick 4`,
  `job state=Completed`.
- The report does not print the full job script.

### Copy files both ways on Windows under Hyper-V

```powershell
# file: psdirect-copy.ps1
$s = New-PSSession -VMName <name> -Credential $cred
Copy-Item -LiteralPath <host-file> -DestinationPath <guest-file> -ToSession $s
Copy-Item -LiteralPath <guest-file> -DestinationPath <host-file> -FromSession $s
Remove-PSSession $s
```

- The report names `New-PSSession -VMName` with `Copy-Item -ToSession` and `-FromSession`;
  the exact `Copy-Item` arguments are not printed,
  so this is the recorded shape.
- 1,048,576 random bytes were copied in and out;
  host-in,
  guest-in,
  host-out SHA-256 values matched,
  `equal: True`.
- `Copy-VMFile` needs the Guest Service Interface enabled and was not tried.

### Copy a machine on Windows under Hyper-V

```powershell
# file: clone-windows-vm.ps1
New-VHD -Path 'C:\ProgramData\<instance-folder>\<clone>.vhdx' `
  -ParentPath 'C:\ProgramData\<base-folder>\<name>.vhdx' -Differencing
New-VM -Name <clone> -Generation 2 -MemoryStartupBytes 4GB `
  -Path 'C:\ProgramData\<instance-folder>' `
  -VHDPath 'C:\ProgramData\<instance-folder>\<clone>.vhdx' `
  -SwitchName 'Default Switch'
```

- The first clone failed because automatic checkpoints had created a differencing file;
  the parent used lacked the installed OS,
  and the clone showed `1. SCSI Disk (0,0) The boot loader did not load an operating system.` Fix:
  `Set-VM -AutomaticCheckpointsEnabled $false`,
  then `Remove-VMSnapshot`,
  which merged into a 16.5 GB standalone parent,
  and then clone.
- Working clone:
  `New-VHD differencing took 1242 ms; child size 4194304 bytes`;
  `VhdType Differencing`,
  40 GB.
- Clone start `04:10:23.834`;
  clone answered PowerShell Direct after 33.1 s with `same-name=True`.
- Remove clone:
  0.4 s.
- Base cold boot:
  34 s;
  clean shutdown:
  7.2 s.
- Parent lock and multiple children.
  Starting the parent while the child ran failed with `…being used by another process`.
  Microsoft documents that more than one differencing disk can be associated with one parent,
  which lets virtual machines share one parent disk,
  and recommends write-protecting the parent
  ([Using differencing disks][differencing-disks]).
  Hyper-V also locks the parent while a child runs;
  many children can share one parent as long as the parent's own machine is off.
  The trial measured one child only;
  this is the documented rule plus the measured lock,
  not a separate trial measurement.
  The reading that two live machines need a merged disk is not what the lock shows:
  the parent's own machine must stay off.
- Identity inherited by the clone.
  The clone had the same computer name,
  domain SID,
  machine identifier and SSH host keys as the parent.
  `Rename-Computer` plus `Restart-Computer -Force` answered as a new name after 11 s.
  SID,
  machine identifier and SSH host keys still need `sysprep /generalize`
  or replacement for both to live on one network;
  that was not tried.

### List on Windows under Hyper-V

```powershell
# file: list-windows-vms.ps1
Get-VM | Where-Object { $_.Name -like 'mvm-*' } | Select-Object Name,State
```

- The trial's verified cleanup filter used exact own names and own folder,
  not a broad wildcard.
- `Get-VM` also showed the owner's own machine and another run's machine;
  neither was touched.
- No VM Notes marker or state folder was measured for Windows.
  A proposal was to store `mvm:{...}` in Notes and join state files by VMId;
  never list the owner's own machine.
- `Get-VM` after cleanup showed the owner's own machine only.

### End a Windows machine under Hyper-V

```powershell
# file: destroy-windows-vm.ps1
Stop-VM -Name <name> -Force
Remove-VM -Name <name> -Force
Remove-Item -LiteralPath 'C:\ProgramData\<instance-folder>' -Recurse -Force
```

- A clone was removed in 0.4 s after its PowerShell Direct answer.
- Clean guest shutdown took 7.2 s.
- Verify with `Get-VM -Name <name>` and `Test-Path` on the folder,
  and remove the state file.
- The report also names `Stop-VM -TurnOff` or a guest `shutdown /s` as alternatives.

### Picture of the screen on Windows under Hyper-V

```powershell
# file: hyperv-thumbnail.ps1
# Get-Msvm_VirtualSystemManagementService GetVirtualSystemThumbnailImage
# with TargetSystem, WidthPixels and HeightPixels
```

- The WMI `Msvm_VirtualSystemManagementService.GetVirtualSystemThumbnailImage` call worked during Setup and after boot.
- It returned RGB565 at 1024x768,
  1,572,868 bytes including a 4-byte prefix,
  saved as PNG through `System.Drawing.Bitmap(1024,768,Format16bppRgb565)`.
- Captures were made at Setup 14%,
  Setup 42%,
  desktop,
  and the UEFI boot summary.
- The Hyper-V PowerShell module on `x13-win` had no screenshot cmdlet.
- The report does not print the full script text.

### Network off on Windows under Hyper-V

```powershell
# file: hyperv-network.ps1
Disconnect-VMNetworkAdapter -VMName <name>
Connect-VMNetworkAdapter -VMName <name> -SwitchName 'Default Switch'
```

- After disconnect:
  `SwitchName` was empty,
  host ping returned `False`,
  and PowerShell Direct still answered with `with network off: psdirect-still-works`.
- Reconnect restored `psdirect-ok`.

### End after a time without the calling computer on Windows under Hyper-V

A one-shot scheduled task on `x13-win` ran as SYSTEM at a deadline
and ran a destroy script.
The report does not print the script text;
it names `New-ScheduledTaskTrigger -Once -At <deadline>` and prints this result:

```text
04:13:41.536 ttl fired for <name>
04:13:43.217 removed vm object <name>
04:13:43.224 removed folder ...\<name>
04:13:45.661 unregistered task
04:13:45.676 done; vm present: False folder present: False
```

- It fired after the SSH command had ended.
- The scheduled task was removed with the VM.

### Failures and not tried on Windows under Hyper-V

- SSH through `x13-win` failed.
  `ssh -J x13-win` printed `channel 0: open failed: connect failed: open failed`,
  `stdio forwarding failed`,
  `Connection closed by UNKNOWN port <port>`.
  On `x13-win`,
  `ssh.exe -W <guest>:<ssh-port>` failed the same way while loopback forwarding worked.
  A PowerShell `TcpClient` connected to the guest.
- PowerShell relay stalled.
  A PowerShell ProxyCommand relay reached the guest banner and KEXINIT,
  then stalled at `expecting SSH2_MSG_KEX_ECDH_REPLY`.
  SSH as the way in never succeeded.
- Not tried.
  Copying or booting a baked libvirt Windows image under Hyper-V;
  `Copy-VMFile`;
  a guest-side screenshot capture;
  `Disconnect-VMNetworkAdapter` on a Linux guest;
  sysprep `/generalize`;
  a Windows Sandbox beside a Hyper-V guest;
  a `run-commit` checkout script for Windows.
- `run-commit` needs a dev-tools Windows template
  and a Windows port of the POSIX checkout script;
  SSH-based `run-commit` would need the host outbound firewall rule.

## Two Linux machines on one Hyper-V base

Tried on `x13-win` on 2026-12-25 between 21:04 and 21:30,
with an Ubuntu 24.04 cloud image as the base,
machines of two processors and 2 GB,
and nothing of the owner touched.

### Children of one base

The base got the read-only attribute and was never started.
Two children made with `New-VHD -Differencing -ParentPath` ran at the same time,
each kept its own data over a restart,
and neither saw the other's.
Removing one left the other running,
and a third was made beside it.
The SHA-256 of the base was the same before and after.

- **A machine directly on the base** is refused:
  `Attachment '…noble.vhdx' is read only.` No machine and no folder was left.
- **Deleting the base while a child runs** is refused:
  `because it is being used by another process.`
- **Two creates at the same moment** both worked,
  in 5.5 seconds each.

### Times

- Made in 2.8 to 5.1 seconds,
  first SSH answer 7.7 to 8.1 seconds after the start,
  removed with its files in 0.4 to 0.5 seconds.
- A second machine that runs changes none of these beyond that range.

### Identity

- `New-VM` returns the identifier at once and has no parameter for notes;
  `Set-VM -Notes` writes them afterwards.
- Identifier,
  notes and folder stay the same when the machine gets another name.
- The SSH client was ended while `New-VM` ran.
  At once afterwards the folder and the disk stood there without a machine;
  three seconds later the machine stood there whole,
  with empty notes.
  Ending the connection had not ended the PowerShell process.

### Picture and console without a network

- The thumbnail of `Msvm_VirtualSystemManagementService` showed the text console up to the login prompt.
  Its answer holds four bytes before the picture,
  which is 16 bits for each point.
- After `Disconnect-VMNetworkAdapter` SSH was gone and the picture still came.
- `New-VM` without `-SwitchName` makes an adapter that is connected to nothing.
- With `Set-VMComPort -Number 1 -Path '\\.\pipe\<name>'` the host reads the guest's serial console,
  without a network and without anything prepared in the image.
  A login through it was not tried.

### End by a scheduled task

A task that runs once,
hidden,
as `SYSTEM`,
ended exactly the machine with the identifier it was given,
removed its folder,
and left the other machine running.

- The settings `-AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -StartWhenAvailable` were given,
  and the first one read back as `False`.
  Whether the task runs on battery is therefore open.
- Not seen:
  running on battery,
  and catching up after sleep.

## Linux on the Mac

On `m1`,
SSH starts a `Background` launchd session.
The Mac is arm64 macOS 27.2.1 build `26B131` with `kern.hv_support` 1.
A console session existed;
there was no automatic login and the login keychain was not reachable from SSH.
`/Volumes/MacData` was mounted APFS.
`pmset -g` showed `SleepDisabled 1` and AC sleep 0,
while the battery setting still allowed sleep.
Swift was present for the helper;
UTM 5.0.9 and vfkit 0.6.1 were installed.

Two paths were tried:
a direct `vfkit` boot from a background SSH session,
and UTM 5.0.9 using Apple's Virtualization framework.
UTM's own scripting needs a GUI session and a permission click;
a hand-built `.utm` bundle opened with `open -g -a` avoided both.
`utmctl` worked from a launch agent in the GUI session.

### Create a Linux machine on the Mac

UTM path:
the guest was an Ubuntu 24.04 arm64 cloud image,
converted to raw with UTM's own `qemu-img.framework` through a small C dlopen helper (`qemu-img version 10.0.12`,
exit 0),
a cloud-init NoCloud ISO was made with `hdiutil makehybrid -iso -joliet -default-volume-name cidata`
and its volume label patched to `cidata`,
and an EFI variable store was made with an ad-hoc signed Swift helper
calling `VZEFIVariableStore(creatingVariableStoreAt:)`
(printed `created`,
wrote 131,072 bytes).

```xml
<!-- file: config.plist -->
<!-- fields written by hand: -->
<!-- Backend = Apple, OperatingSystem = Linux, UEFIBoot = true -->
<!-- CPUCount = 2, MemorySize = 2048 -->
<!-- one raw Ubuntu drive, one read-only seed drive -->
<!-- Mode = Shared network, Serial = Ptty, Display = [] -->
```

```sh
# file: open-utm-bundle.sh
open -g -a /Applications/UTM.app /Volumes/MacData/<probe-folder>/<name>.utm
```

```sh
# file: start-utm-vm.sh
/opt/homebrew/bin/utmctl version
/opt/homebrew/bin/utmctl list
/opt/homebrew/bin/utmctl start <uuid>
/opt/homebrew/bin/utmctl status <uuid>
```

- `open -g -a` registered the bundle;
  `utmctl list` showed the VM as `stopped`.
- `utmctl version` printed `5.0.9`.
- `utmctl start <uuid>` exited 0.
- `utmctl status <uuid>` printed `started`.
- No VM window appeared for this headless Linux VM.
- `utmctl` from plain SSH fails with `Error from event: The operation couldn’t be completed. (OSStatus error -1743.)`
  and `NOTE: utmctl does not work from SSH sessions or before logging in.`
- `launchctl managername` in SSH printed `Background`.
  A launch agent in `gui/<uid>` loaded with
  `launchctl bootstrap gui/<uid> <plist>` ran in Aqua with no permission prompt.
  Its plist had to be in `~/Library/LaunchAgents/`;
  bootstrapping from MacData failed with `Bootstrap failed: 5: Input/output error`.
  It could not write stdout to MacData:
  launchd ended `78: EX_CONFIG`,
  and a shell redirect ended exit 1;
  a home-directory temp file worked.
- `osascript` scripting raised TCC prompts for Automation and removable volumes;
  no prompt was answered or edited.
- UTM's Apple backend has no `utmctl create`;
  the hand-built bundle path was the no-click route.
- A direct `vfkit` trial started from the background SSH session booted the kernel and systemd without a window,
  but `ready.service` failed and the guest fell to emergency mode;
  SSH was refused or unreachable.
  Adding virtio-fs shares and the ignition file did not fix `ready.service`.
  Likely the copied disk expects its manager's own host-side contract;
  that is an inference,
  not root-caused.

### Answer a Linux machine on the Mac

```sh
# file: ssh-to-utm-vm.sh
ssh -i <key> <guest-user>@<guest-address> "echo READY; exit 7"
```

- Printed `READY`;
  the SSH command exited 7.
- A second connection printed `second-connection`;
  `uname -m` printed `aarch64`.
- The guest address came from `utmctl ip-address <uuid>`;
  that command printed `started, <guest-address>`.
  (On 2026-12-26 it printed the address alone,
  so the state word came from the command beside it in this probe;
  `mvm` reads the address alone.)
- The direct `vfkit` trial never reached SSH.

### Run a command with both streams and its status on Linux on the Mac

The measured command is the SSH `echo READY; exit 7` command.
- Exit status 7 came back.
- Separate stderr was not exercised in the trial;
  SSH gives separate streams by its own contract.
- The report does not print a separate duration.

### Stream output on Linux on the Mac

SSH streams its channels;
the trial did not time first bytes or print a streaming script.
No UTM stream is available on the Apple backend,
because `utmctl exec` is unsupported there.

### Copy files both ways on Linux on the Mac

```sh
# file: ssh-file-round-trip.sh
ssh -i <key> <guest-user>@<guest-address> "cat > <guest-file>"
ssh -i <key> <guest-user>@<guest-address> "cat <guest-file>"
ssh -i <key> <guest-user>@<guest-address> "sha256sum <guest-file>"
shasum -a 256 <local-file>
```

- The report prints `ssh ...` for the transfer;
  this is the recorded shape.
- 1 MiB of random bytes was pushed through SSH stdin and pulled through SSH stdout.
- Guest `sha256sum` and host `shasum -a 256` matched for the pushed and pulled files.
- `utmctl file pull <uuid> /etc/hostname` failed with `Operation not supported by the backend.` (OSStatus -2700).
- UTM shared directories exist for Apple by source,
  but scripting cannot set a directory URL and no test was run.

### Copy a machine on Linux on the Mac

```sh
# file: clone-utm-vm.sh
/usr/bin/time -p utmctl clone <uuid> --name <clone>
utmctl delete <clone-uuid>
```

- `utmctl clone` took `real 3.62` s.
- The clone appeared in `utmctl list` as `stopped <clone>`.
- It landed in UTM's container on the internal disk,
  not on MacData;
  `du -sh` reported 1.8G.
  The source was on MacData,
  so this was a cross-volume copy,
  not an APFS clone.
- The clone config had a new UUID and a new MAC.
  One report says it also showed a new `GenericPlatform.machineIdentifier`;
  the source reading and the macOS trial say UTM's clone does not regenerate the Apple platform machine identifier.
  Treat the Apple machine identifier as not regenerated and set it yourself.
- `cp -c` on a stopped copy of the owner's own machine disk took 0.021 s;
  APFS copy-on-write cloning is available on `/Volumes/MacData`.
  A clone must be of a stopped VM and on the same APFS volume.
- `utmctl delete <clone-uuid>` exited 0 and removed the clone bundle.
- UTM refuses deleting a running VM by source.

### List on Linux on the Mac

```sh
# file: list-utm-vms.sh
/usr/bin/time -p utmctl list
```

- Printed `UUID Status Name` rows with `stopped` and `started`.
- It lists only registered VMs that loaded;
  it is not a filesystem scan.
- `utmctl list` needs the GUI launch agent;
  from plain SSH it fails with `OSStatus error -1743`.
- No leftovers scan exists in UTM.
  An own state-root scan was proposed,
  not implemented.

### End a Linux machine on the Mac

```sh
# file: stop-and-delete-utm-vm.sh
/opt/homebrew/bin/utmctl stop <uuid>
/opt/homebrew/bin/utmctl delete <uuid>
```

- `utmctl stop <uuid>` exited 0;
  `utmctl status <uuid>` then printed `stopped`.
- `utmctl delete <uuid>` exited 0 and removed the MacData bundle and the registry entry.
- The report gives no separate stop duration.
- For the macOS guest through the own helper,
  `vm.requestStop()` did not finish inside 30 s;
  the helper printed `STOPPING` then `FORCED_STOP`;
  `sudo shutdown -h now` in the guest stopped cleanly (`STOPPED`).

### Picture of the screen on Linux on the Mac

Not tried.
UTM's `capture screen` needs an open window and the hung scripting;
`utmctl` has no screenshot subcommand.
For the headless Linux VM there was no window.
Guest `screencapture` on macOS failed with `could not create image from display`.

### Network off on Linux on the Mac

Not run.
By source,
an Apple configuration with an empty `Network` array removes every network device;
then `utmctl ip-address` returns `[]`,
and SSH is gone;
only the PTY serial port remains.
No serial agent for network-off guests was tried.

### End after a time without the calling computer on Linux on the Mac

Not tried.
No native expiry exists.
A Mac-side launchd watchdog or helper timer that stops VMs whose lease expired was proposed;
it needs owner authorization and was not built or measured.

### Failures and not tried on Linux on the Mac

- UTM scripting needs the screen.
  `osascript -e 'tell application "UTM" to get name of every virtual machine'` raised a permission prompt;
  the first attempt died with `execution error: UTM got an error: AppleEvent timed out. (-1712)`.
  After the owner's click,
  UTM still blocked in `TCCAccessRequestIndirect`,
  and `utmctl list` hung for 75 s.
  UTM's scripting creation,
  `install`,
  `--provision-*`,
  window minimize and UTM screenshot were not executed.
- UTM exec and file on Apple backend.
  `utmctl exec <uuid> --cmd /bin/echo hi` and `utmctl file pull <uuid> /etc/hostname`
  failed with `Operation not supported by the backend.` Deciding source:
  `UTMScriptingVirtualMachineImpl.swift:445-450` guards for `UTMQemuVirtualMachine`.
- macOS host state.
  `m1` has no automatic login and the login keychain was not reachable from SSH;
  macOS guests need a GUI or unlocked login keychain from macOS 15 onward.
- Not tried.
  Installing Tart,
  Lume,
  Apple `container`,
  VirtualBuddy or Anka;
  downloading a macOS restore image in the UTM trial;
  booting a macOS guest through UTM;
  guest display rendering;
  `network: none`;
  locking the screen;
  restarting the Mac;
  unmounting MacData;
  running two macOS guests;
  Xcode inside a guest;
  any host setting,
  TCC or permission change.

## UTM by command with the permission given

Tried on `m1` on 2026-12-25 between 21:33 and 21:44 with UTM 5.0.9,
after the owner had allowed `sshd-keygen-wrapper` to control UTM.
The bundle lay on the external drive,
the machine had two processors and 2 GB.

### Who may control UTM

#### Over SSH

`utmctl list`,
`osascript`,
and a compiled program of ours that calls them,
all answered.

#### From a launch agent of the signed-in user

`/opt/homebrew/bin/utmctl` and `/usr/bin/osascript` answered when the agent names them itself.
A compiled program of ours that calls `utmctl` from there raised a new question at the screen,
and UTM took no command until it was closed and opened again.
The owner had allowed that,
and no machine ran.

### Linux machine

- Create by UTM's script:
  1.2 seconds,
  in UTM's container on the internal disk.
- Bundle made by hand on the external drive:
  `config.plist` version 4,
  raw disk,
  seed as an ISO made with `hdiutil makehybrid`,
  and a variable store made with `VZEFIVariableStore`.
  `open -g -a /Applications/UTM.app <bundle>` puts it into UTM's list in 0.1 seconds.
- Start:
  `utmctl start <uuid>`,
  no window;
  `utmctl ip-address` answered after 7.9 seconds and SSH after 8.8.
- Command and file:
  exit code 7 with both streams apart,
  and 128 KiB in and out with equal hashes,
  all through SSH.
- Copy while the first ran:
  `cp -c -R` in 0.03 seconds and 16 KiB,
  then a new identifier,
  name and hardware address in `config.plist`.
  The first copy got no address,
  because cloud-init had written the first machine's hardware address into `/etc/netplan/50-cloud-init.yaml`.
  Without the `match` and `set-name` lines there,
  the next copy answered after 8.4 seconds beside the first.
- Stop and delete:
  `utmctl stop` in half a second,
  `utmctl delete` in 0.9 seconds,
  with the bundle on the external drive and the entry in the list.

### By the source only

`exec`,
`file` and a picture without a window do not exist for machines on Apple's framework.
UTM's own copy goes to the internal disk.
UTM has nothing that ends a machine at a time.

### A base made by `mvm` from start to end, 2026-12-26T03:25:07-05:00

`main` at `d9c8481c40f`,
in a folder of its own on the external drive.
The first `create` was killed with `SIGKILL` while its base ran in UTM;
its note,
its folder and the running machine stayed behind.
The next `create` ended that machine by the identifier in the note,
made the base anew and answered with a machine:

- 148.8 s for all of it together,
  with the download of Ubuntu's image;
- a command 1.7 s,
  exit code 7 came back as 7;
- a file of 3 MB there in 1.1 s and back in 1.1 s,
  equal;
- a second machine from the finished base 35.2 s;
- `destroy` 4.7 and 5.9 s;
  afterwards `list` and `leftovers` named nothing
  and no launch agent of `mvm` was left.

## macOS on the Mac

The macOS guest was made without a click by a small ad-hoc-signed Swift helper
calling Virtualization.framework directly,
because UTM's own scripting hung.
The guest was macOS 27.3.1 build `26C91`,
arm64.
It was installed from Apple's restore image into a hand-built UTM-format bundle on `/Volumes/MacData`.

### Create and answer a macOS machine on the Mac

Download by SSH with `nohup` and resumable `curl`:

```sh
# file: download-restore-image.sh
nohup /usr/bin/curl --fail --location --continue-at - --retry 20 --output <restore-image>.ipsw <restore-image-url>
```

- The restorable image was 25,731,481,818 bytes (24 GiB);
  download took 1151 s and was resumable with `--continue-at -`.
- Downloading through a launch agent failed with `curl: (23) Failure writing output to destination`
  because of the removable-volume permission denial.
- `VZMacOSRestoreImage.fetchLatestSupported` from an unsigned binary failed with
  `VZErrorDomain Code=10001 "Installation service returned an unexpected error."`
  and `The restore image catalog failed to load.`
  After ad-hoc signing with `com.apple.security.virtualization` it printed `BUILD 26C91`,
  `VERSION 27.3.1`,
  `CPU_MIN 2`,
  `MEM_MIN 4294967296`,
  `HW_MODEL_BYTES 132`.
- The helper command:

```sh
# file: macvm.sh
<helper> create <bundle> <name> <restore-image>.ipsw 4 6144 60
```

- The helper used `VZMacOSRestoreImage.load(from:)` for the hardware model,
  `VZMacMachineIdentifier()`,
  `VZMacAuxiliaryStorage(creatingStorageAt:hardwareModel:options:)`
  (33,579,164 bytes),
  a sparse disk made with `ftruncate` to 64,424,509,440 bytes (60 GiB),
  a random locally administered MAC,
  and a UTM `config.plist` copied in shape
  (`Backend Apple`,
  `ConfigurationVersion 4`,
  `CPUCount 4`,
  `MemorySize 6144`,
  `Display 1920x1200`,
  `Mode Shared`,
  `Icon mac`).
- Install with `VZMacOSInstaller(virtualMachine:restoringFromImageAt:)` printed `INSTALL_START` and `INSTALL_DONE`;
  it took about 8 minutes,
  and the bundle grew to 25 to 27 GiB.
- First boot used `VZMacGuestProvisioningOptions` with the guest account,
  a generated password stored in a 0600 file,
  `logsInAutomatically = true`,
  `enablesRemoteLogin = true`,
  passed through `VZMacOSVirtualMachineStartOptions.setGuestProvisioning`;
  it printed `PROVISIONING_SET` and `STARTED`.
- The guest console owner was the guest account (auto-login worked).
- Password SSH worked through `SSH_ASKPASS`,
  then an Ed25519 key was installed in the guest;
  key-only auth printed `KEY_AUTH_OK`.
- SSH check:

```sh
# file: ssh-to-macos-guest.sh
ssh <guest-user>@<guest-address> "echo READY; exit 7"
```

  printed `READY`;
  exit status was 7.
- A new connection printed `SECOND_CONNECTION`;
  `reconnect_exit=0`.
- UTM's own scripting creation,
  `install`,
  `--provision-*` and registration of the bundle were not executed;
  `open -g -a` logged `Could not open() the item: [1: Operation not permitted]`.

### Run a command with both streams and its status on macOS on the Mac

The measured command is the SSH `echo READY; exit 7` command.
- Exit status 7 came back.
- Separate stderr was not explicitly exercised;
  SSH gives separate streams by contract.
- No duration is printed for the command.

### Stream output on macOS on the Mac

SSH streams its channels;
the trial did not time first bytes or print a streaming script.
UTM's Apple backend has no streamed exec.

### Copy files both ways on macOS on the Mac

```sh
# file: ssh-file-round-trip-macos.sh
ssh <guest-user>@<guest-address> "cat > <guest-file>"
ssh <guest-user>@<guest-address> "cat <guest-file>"
```

- The report prints `ssh ...` for the transfer;
  this is the recorded shape.
- 1 MiB from `/dev/urandom` was pushed over SSH stdin and pulled over SSH stdout.
- Host,
  guest and pulled SHA-256 digests matched (`HASHES_EQUAL`);
  the digest values are not printed here.
- Binary transfer over SSH avoided a PTY.

### Copy a machine on macOS on the Mac

```sh
# file: clone-macos-guest.sh
cp -c -R <base>.utm <clone>.utm
```

- `cp -c -R` took `real 0.02s`.
- A new identity was written by the helper's `reid`:
  new UTM UUID,
  new MAC address,
  new `VZMacMachineIdentifier`,
  and a changed name;
  hardware model,
  auxiliary storage and disk were copied.
- The base and clone machine-identifier data hashes differed.
- The clone started (`STARTED`),
  received a new DHCP lease,
  printed `CLONE_SSH_OK`,
  `arm64`,
  `27.3.1`,
  and a second connection printed `clone_guest_exit=7`.
- The base was stopped before cloning:
  `vm.requestStop()` did not finish inside 30 s,
  the helper printed `STOPPING` then `FORCED_STOP`,
  and `sudo shutdown -h now` in the guest stopped cleanly (`STOPPED`).
- Do not use `utmctl clone` for macOS:
  it writes to the app container on the internal disk
  and keeps the macOS machine identifier.
- What must change for a macOS clone:
  the macOS platform machine identifier,
  plus UTM UUID and MAC to avoid duplicate identity.
  Disk,
  auxiliary storage and hardware model can be cloned with `cp -c`.

### List on macOS on the Mac

Not measured through the helper.
UTM's own `utmctl list` was unavailable while UTM's scripting hung.
Proposal only:
own state root on MacData plus recorded process and start time;
do not parse UTM's registry alone,
because a direct `defaults read com.utmapp.UTM` over SSH showed no entry
after the failed `open`.

### End a macOS machine on the Mac

- Stop by guest `sudo shutdown -h now` or SSH,
  then forced stop after a timeout in the helper.
- `vm.requestStop()` alone did not complete inside 30 s.
- Wait for process exit and folder removal,
  verify both,
  and report a failure line and nonzero status if not confirmed.
- Never kill unrelated Virtualization processes.

### Picture of the screen on macOS on the Mac

- Guest `screencapture -x` over SSH printed `could not create image from display`,
  exit 1.
- The same command from a launch agent in guest `gui/501` also printed `could not create image from display`.
  An auto-login console user existed.
- Likely no rendered display without a host `VZVirtualMachineView`;
  a third-party note says a macOS guest renders black without an attached view,
  and this was not reproduced.
- UTM's own screenshot was unreachable:
  `utmctl` has no screenshot subcommand,
  and `capture screen` needs an open window and the hung scripting.
- A meaningful screenshot needs the VM shown in a UTM window or a host view/VNC,
  or Screen Recording plus a rendered display;
  otherwise refuse and explain.

### Network off on macOS on the Mac

Not tested.
Apple configuration with an empty `Network` array removes every network device;
on macOS that leaves no SSH or UTM control channel
(PTY serial only,
and the bundle had no serial configured).
Refuse `network: none` for macOS unless a serial or vsock agent is added.

### End after a time without the calling computer on macOS on the Mac

Not tried.
No native expiry exists.
A Mac-side launchd watchdog or helper timer under owner authorization was proposed;
it was not built or measured.

### Failures and not tried on macOS on the Mac

- UTM permission queue.
  A second `osascript` request made UTM block in `TCCAccessRequestIndirect`;
  `sample` showed two threads blocked in `CFUserNotificationReceiveResponse`
  and two `UserNotificationCenter` windows on screen.
  `utmctl list` hung.
  No prompt was answered,
  edited or dismissed by the trial.
- UTM registration.
  `open -g -a /Applications/UTM.app <bundle>` logged `Could not open() the item: [1: Operation not permitted]`
  and UTM did not register the macOS bundle.
- Not tried.
  UTM scripting creation,
  install,
  `--provision-*`,
  window minimize or hide,
  UTM screenshot,
  UTM registration of the macOS bundle,
  `utmctl clone`/`delete` of the macOS guest,
  network off,
  guest display rendering,
  the Apple licence file on the machine,
  any host setting or TCC change.
- Xcode inside a guest was not tried.
- More than two macOS guests cannot run at once,
  by both Apple's licence and the Virtualization framework limit;
  two were never run together here.

### One macOS machine through `mvm`, 2026-12-26T00:09:51-05:00

`mvm --backend utm --host m1 create mac-trial --image macos --memory 4 --vcpus 2`
built and signed the helper on the Mac below `/Volumes/MacData/mvm/macos-helper`,
copied the kept base with `cp -c -R`,
gave the copy its own identity,
started it with the helper,
found its lease in the Mac's DHCP leases,
installed the machine's own key,
and answered after 20 s.
An earlier attempt refused before making anything because the memory check saw
6.6 GiB programs could have and 4 GiB is more than half,
as the design says.
`exec mac-trial -- 'echo READY; uname -m; exit 7'` printed `READY`,
`arm64`,
and returned status 7 in 2 s.
`push` of a text file took 3 s,
`pull` back took 2 s,
and `cmp` found the two files equal.
The first SSH call printed OpenSSH's host-key warning with the guest address;
`LogLevel=ERROR` was added to the macOS guest's ssh options afterwards.
`destroy mac-trial` attempted `sudo shutdown -h now` in the guest,
then asked the helper to stop it,
which reached the forced stop,
removed the attempt folder and the note,
and answered after 11 s.
Afterwards `/Volumes/MacData/mvm` held only the kept Linux base folder,
the helper folder (`macos-helper`,
its binary and its source),
an empty `notes.json`,
and no helper process ran.
The stand-in tests carry the same create,
run,
file round trip,
end,
delete-after,
and clean-up of a cut-off create,
and check the base's files keep their bytes and modification times.

[differencing-disks]: <https://learn.microsoft.com/en-us/previous-versions/tn-archive/cc720381(v=ws.10)>

## Windows for Arm on the Mac

Windows 11 Pro for Arm ran under the QEMU that UTM 5.0.9 brings,
with Apple's hardware acceleration (`-accel hvf`),
started over SSH without UTM's window.
The installer came from Microsoft's download server,
and its SHA-256 was the one Microsoft lists for it.
It was installed with Microsoft's public setup key and not activated.

### Create and answer with Windows for Arm

- UTM's `qemu-aarch64-softmmu` is a library,
  not a program.
  A small starter in C loads it and calls `qemu_init`,
  `qemu_main_loop` and `qemu_cleanup`;
  it is signed on the Mac itself with `com.apple.security.hypervisor`.
  UTM's `qemu-img` needs the same.
- Firmware and guest tools are UTM's own.
- The finished base answers over SSH 13 seconds after its start.
  Its disk takes 16 GB (64 GB for the guest).
- The guest tools were installed by hand in the running guest,
  because the setup script looked for them under another file name.
  A build without a click from beginning to end was not shown.

### Run commands and copy files with Windows for Arm

- QEMU forwards a port of the Mac's loopback address to the guest's SSH.
- With PowerShell as the shell of OpenSSH an exit code 7 arrived as 1.
  With `cmd.exe` as `DefaultShell` it arrived as 7,
  with both streams apart.
- Lines printed a second apart arrived a second apart.
- A file copied there and back with `scp` was equal.

### Copy a machine with Windows for Arm

- `cp -c -R` of the stopped machine took 0.033 seconds;
  with a new UTM identity,
  network address,
  disk serial and port the copy answered after 19 seconds.
- Windows inside keeps the identity and the name of the original.

### Picture, network off and end with Windows for Arm

- `screendump` on QEMU's monitor socket gives a picture without any window.
- Without a network card the guest starts,
  and picture,
  keys and power-off go through the monitor.
  Commands and files would need the guest agent,
  which was not tried.
- `shutdown.exe /s /t 0` inside ended QEMU after 5 seconds.

### Failures and not tried with Windows for Arm

- `utmctl` refuses to work from SSH (`OSStatus error -1743`),
  and at the screen it waited behind an unanswered permission dialog.
- Not tried:
  starting the base through UTM's window,
  two machines at once,
  activation,
  Windows Update,
  TPM and Secure Boot.

### Through `mvm`, 2026-12-26

An earlier create failed after 191 s with `Windows guest on host m1 did not answer by SSH within 120000 ms`;
QEMU had started with HVF GICv3 and `STARTED`,
but QEMU's monitor showed the guest CPU looping at `PC=0x200` with zero disk reads.
A `screendump` gave only QEMU's `Display output is not active.` picture
because `-display none` leaves no display surface,
not because the guest had drawn it.
The base's key was the trial's key,
so the key was not the cause.
The cause was the firmware file:
`/Applications/UTM.app/Contents/Resources/qemu/edk2-aarch64-code.fd` carries the APFS `compressed` flag,
while UTM's container cache copy is uncompressed.
QEMU's pflash mapping read zeros from the compressed app-bundle file;
the same QEMU arguments with an uncompressed copy of that file booted the guest and answered SSH in 20 s.
The starter now copies that firmware file into each attempt folder before start,
and reads the copy;
the source file's SHA-256 stayed `ee769c4b` on both copies.

The successful real run on host m1:

- `create --image windows --vcpus 2 --memory 4 win-fixed` answered in 31.4 s,
  including rebuilding the starter,
  and wrote no base bytes.
- `list` answered in 1.6 s and named `win-fixed` running under `utm` on `m1`.
- `exec` with `Write-Output 'out'; [Console]::Error.WriteLine('err'); exit 7` returned status 7,
  stdout `out` and stderr `err` in 2.5 s.
- `exec` with the words `Write-Output` and `it's a b $x ü` returned status 0
  and the text unchanged in 2.1 s.
- `push` to `C:\mvm\pushed.txt` answered in 2.3 s;
  `pull` back answered in 2.2 s;
  `sha256sum` of both files matched.
- `destroy win-fixed` shut the guest down,
  ended the starter,
  removed the attempt folder and note,
  and answered in 8.6 s;
  `list` then printed `no VMs found`.
- `create --image windows --vcpus 2 --memory 4 --delete-after 2m win-timed`
  answered in 30.3 s with a starter deadline of 09:10:20 UTC;
  at 09:12:25 UTC its attempt folder was gone and no starter or QEMU process ran,
  with no mvm process watching it;
  the next `list` cleared its stale note.

Afterwards `/Volumes/MacData/mvm` held no Windows attempt folder,
no starter or QEMU process ran,
and `notes.json` was empty.

### Red proofs and final Mac run, 2026-12-26

The exact-output runner from main (branch fix/zfs-e2e-the-suite-outlives-a-lost-connection,
merged in 557806c9ce7) now backs `runMacGuestSsh` too,
so Windows guest output keeps its last newline.

Four red proofs ran on rented machines of their own,
each at its own pushed commit:

- Without the firmware copy (cbedd40c21c):
  the firmware test failed with
  `making the windows bundle of win-firmware on host mac-host failed with status 1: the Windows guest start needs an uncompressed firmware copy, but /root/temp/agent/www-XB3Qae/host-root/UTM-firmware.fd (APFS compressed in UTM's app bundle) is missing in /root/temp/agent/www-XB3Qae/host-root/windows-win-firmware-e2b8438f-2fa2-4dfe-96d2-267feeb1f02b`.
- Without the deadline argument for delete-after (56541a43182):
  the deadline test failed with
  `AssertionError: expected [ 'run', …(2) ] to have a length of 4 but got 3` at `utm-windows.unit.test.ts:387`.
- Without the cut-off create cleanup (57691ee2a29):
  the cut-off test failed with
  `HostNoAnswerError: host mac-host did not answer within 3000 ms` in `baseIdentity` during create.
- Picture failure without the catch (ad42d3064a6):
  the picture test failed with
  `AssertionError: expected 'HostNoAnswerError: host mac-host did …' to include 'the connection was refused before SSH…'` at `utm-windows.unit.test.ts:577`,
  actual `HostNoAnswerError: host mac-host did not answer within 1 ms; it may be asleep, off the network, or have its lid closed`.

Final Mac run with the final maker script,
after 1df12fa7eb5:

- `create --image windows --vcpus 2 --memory 4 win-final`:
  36.9 s.
- `exec win-final -- cmd /c echo cmd-out`:
  5.0 s,
  printed `cmd-out`.
- `exec win-final -- Write-Output "ps-out ü"`:
  6.0 s,
  printed `ps-out ü`.
- `push win-final /home/user/temp/agent/win-push.txt C:\mvm\final.txt`:
  5.9 s.
- `pull win-final C:\mvm\final.txt /home/user/temp/agent/win-final.txt`:
  4.7 s;
  `sha256sum` of both files matched.
- `destroy win-final`:
  13.6 s;
  `list` then printed `no VMs found`.
- Afterwards `/Volumes/MacData/mvm/notes.json` was `[]`,
  no starter,
  QEMU or helper process ran,
  and the folder held only `base`,
  `macos-helper`,
  `windows-starter` and `notes.json`.

## Latest verification, 2026-12-26

- Cut-off create red proof,
  commit 719339b8bf4,
  on a rented machine with the Windows stand-in host bounds at 30000 ms:
  `[FAIL] Error: cleans what a cut-off create left, including a live starter, before making the next one of the same name ... AssertionError: expected true to equal false @utm-windows.unit.test.ts:438 expect(await pathStands(oldFolder,),).toBe(false,)`.
  The repair restored in ffdbc179b93 makes it pass.
- Answer word refusal:
  `folderStands` and `recordedProcessAlive` now throw naming the question,
  status and word when the host answers neither allowed word;
  the Windows test `refuses a host answer word that is neither allowed word` covers it.
- Final rented-machine run at 4f65e52c271:
  `//package/mvm/cli:build` BUILD=0,
  `lint.types` TYPES=0,
  `lint` LINT=0 (0 warnings,
  0 errors),
  `buildAndTest` on all `src/backend/utm/*.unit.test.ts` TESTS=0 (utm-base 11,
  utm-macos-keys-and-delete-after 7,
  utm-macos 4,
  utm 25,
  utm-windows 10).
- Final Mac run after the maker-record ordering change,
  commit 4f65e52c271:
  create win-last 29.5 s,
  exec `Write-Output "last-out ü"` 2.1 s printing the text,
  destroy 7.7 s,
  list printed `no VMs found`;
  notes empty,
  no starter/QEMU/helper process,
  only base,
  macos-helper,
  windows-starter and notes.json under `/Volumes/MacData/mvm`.

## After the per-attempt note files, 2026-12-26

- The cut-off create control writes per-attempt note files (`notes/<attempt>.json`) instead of `notes.json`.
- Red proof at 98c750b4ae6:
  `[FAIL] AssertionError: expected true to equal false @utm-windows.unit.test.ts:442 expect(await pathStands(oldFolder,),).toBe(false,)`;
  restored in 178898e581d.
- Rented-machine run at 178898e581d:
  build BUILD=0,
  lint.types TYPES=0,
  lint LINT=0 (0 warnings,
  0 errors),
  tests on backend/utm and backend/hosts TESTS=0 (utm-windows 10,
  utm-macos 4,
  utm 26,
  utm-base 11,
  plus the seven host test files).
- Mac run at 178898e581d:
  create win-notes 32.1 s,
  exec `Write-Output "notes-out ü"` 2.1 s printing the text,
  destroy 6.4 s,
  list `no VMs found`.
  Afterwards /Volumes/MacData/mvm held base,
  macos-helper,
  an empty notes folder,
  windows-starter;
  no process of ours ran.

## Real run of the Hyper-V backend on 2026-12-26

**Written by Claude**,
unapproved and non-final.
Run from the worktree through `node package/mvm/cli/src/cli.ts` on `x13-win` with two vCPUs and 2 GiB per machine,
using the read-only base already on the host.
A first create at the default 8 GiB was destroyed at once and remade at 2 GiB;
the times below are the 2 GiB run.

- create `hvr1`:
  27.96 s,
  including clean-up of an earlier cut-off note;
  the next create `hvr2` beside it:
  39.50 s;
  list showing both:
  2.28 s.
- exec with exit status 7 and both streams apart:
  4.85 s;
  stdout held `stdout-line` only and stderr held `stderr-line` only.
- push of 131072 random bytes:
  3.63 s;
  pull back:
  3.98 s;
  SHA-256 of local and pulled bytes were equal.
- destroy `hvr1`:
  4.71 s and 5.10 s on two runs;
  destroy `hvr2`:
  6.75 s;
  destroy of the cut-off machine:
  3.21 s;
  list after each showed no machine.
- A create cut off during its maker left a machine still standing;
  the next create of that name refused with the machine identifier,
  because the cut-off script printed a machine it had found and the caller counted any found machine as left.
  The script now prints `MACHINE` only when the machine still stands after removal.
  Rerun after the change:
  a create cut off with its note present and the machine stopped was cleared by the next create,
  which answered in 29.38 s
  and reported its own machine name;
  destroy took 6.84 s.
- `--delete-after` registered its task and the task fired while this computer's kept connection was closed;
  no `mvm-*` task and no machine of the run stood at the end.
  The earlier two creates with `--delete-after` (35 s and 50 s) failed their
  SSH readiness wait with status 255 after 120 s because a create took 28 to 40 s,
  the host task removed the machine at its deadline,
  and the create kept asking for 120 s without seeing the deadline or the gone machine.
  The deadline now counts from the create start,
  and a create whose deadline passed or whose machine is gone ends with the time taken and nothing left.
  Rerun:
  a create with 20 s ended in 33.15 s with
  `the time given ran out ... the start had taken 32.2 s so far, and nothing is left`;
  no machine,
  folder or task remained.
  A create with 240 s answered in 23.0 s and the host removed it by itself 227.3 s later,
  with no machine,
  folder or task left.
  The deadline task no longer writes `notes.json` at all:
  `mvm` owns that file.
  In the last run the timed machine's `destroy.ps1` named neither `notes.json`
  nor `mvmNotes`;
  after the host removed the machine,
  folder and task,
  its ready note still stood until the next `list`,
  which cleared it and left `notes.json` empty.
  The same run created a machine in 20.59 s,
  ran a command in it in 2.66 s (it reported its own machine name),
  listed it,
  destroyed it in 4.07 s,
  and created a timed machine in 22.12 s;
  the timed machine was gone 32.25 s after its deadline,
  and after the next `list` the host held only the base,
  `notes.json` and another run's `winapp` folder.
  A listing or the next create of that name clears a ready note whose machine the host no longer lists.
  Reading the task settings through `Format-List` wrapped property names,
  so the settings read now prints the three values as plain lines.
- The relay program now prints its port and host process number,
  listens on an operating-system-chosen loopback port,
  serves each connection on its own task with a 1.5 s guest connect limit,
  and is ended by the process number it printed when the call ends.
  The relay left on port 40000 by an earlier run of this work was stopped by
  its process number after its decoded command line showed `RELAY_LISTENING`
  and its listener was on 127.0.0.1:40000;
  no other process was stopped.
- The seed asks the Default Switch for DHCP and the host reads the address by
  the machine's own hardware address into `guest-ip.txt`;
  two machines made together from two names whose characters sum alike answered in 22.85 s and 33.47 s,
  both reported their own machine name,
  and their addresses differed.
- At the end the host had no machine in `C:\ProgramData\mvm`,
  no `mvm-*` scheduled task,
  and the run's files and relays were gone;
  the base,
  `notes.json` and another run's `winapp` folder stood.

## One real run of the Windows Sandbox backend through mvm

**Written by Claude**,
2026-12-26,
unapproved and non-final.
The measurements below are from one real invocation on x13-win through the
branch feat/mvm-cli-windows-sandbox-on-the-windows-computer.
Before the start the host reported 21.8 GiB of memory programs could have and no mvm-* temporary scheduled task.

### winapp on the host

winapp 0.9.0 (x64 release zip,
SHA-256 matching the Microsoft release) and its four runtime DLLs stand in C:\ProgramData\mvm\winapp.
winapp needs outgoing connections for its own program file,
C:\ProgramData\mvm\winapp\winapp.exe,
so a firewall that asks must allow that one program to use the network;
no port,
folder or other setting is needed.

### Create, copy, run and end

The sandbox was created under the identity 62b44978-73c6-4be8-a42d-56db06de3300
through a temporary scheduled task named mvm-sbx-<attempt> in the signed-in
session, non-elevated; every winapp target call named that identity with
--expect-sandbox, and the task script minimized any Windows Sandbox window.

- mvm --backend windows-sandbox --host x13-win create sb-1:
  exit 0 in 27.778 s,
  note ready with the identity above,
  wsb list --raw showing that sandbox.
- push of a host .cmd file:
  exit 0 in 15.323 s.
- exec sb-1 -- cmd.exe /c mvm-real-both.cmd:
  exit 7 in 7.915 s,
  stdout mvm-real-stdout-line,
  stderr mvm-real-stderr-line.
- push of a 65536-byte binary:
  exit 0 in 9.087 s.
- pull of that binary:
  exit 0 in 9.348 s;
  both SHA-256 values equal.
- destroy sb-1:
  exit 0 in 23.658 s;
  wsb list --raw was empty,
  no WindowsSandbox process stood,
  and no mvm-* scheduled task remained.

A first binary push with the file encoded inside the PowerShell command failed
in 3.8 s with the kept SSH connection to host x13-win broke before the command answered:
the base64 text of 65536 bytes exceeded the Windows command-line limit.
The upload was moved onto standard input;
the times above are after
that fix.

### What stayed on the host

After the run,
C:\ProgramData\mvm held winapp (the program and its DLLs),
the existing notes.json and a folder of another run;
the temporary attempt folder and the sandbox were gone,
and no mvm-* scheduled task remained.
The winapp installation stays for the later tasks.

## Screenshot and network none on the Mac, 2026-12-26

**Written by Claude**,
unapproved and non-final.
Run through `node package/mvm/cli/src/cli.ts` on the Mac with the worktree's own source,
one machine at a time;
all attempts were destroyed and nothing of ours remained under `/Volumes/MacData/mvm`.

### What each kind can do

- Windows for Arm:
  `mvm --backend utm screenshot <name> <file>` asks QEMU's monitor socket in the attempt folder for `screendump`,
  receives a P6 PPM without any window,
  has the Mac's `sips -s format png` turn it into PNG beside it,
  checks the PNG's signature and end chunk,
  and removes both files from the Mac afterwards;
  it refuses a missing socket,
  QEMU's `Display output is not active.` or a sips failure (quoting what sips said) without writing a file,
  and saves an all-black frame like any other.
  On the real run,
  QEMU wrote a 1024x768 P6 PPM (2359312 bytes,
  header `P6\n1024 768\n255\n`),
  `sips -s format png` exited 0 with a 703766-byte PNG,
  `sips -g pixelWidth -g pixelHeight` reported 1024 x 768 matching the PPM header,
  and the retrieved picture (viewed) showed the Windows desktop with taskbar and icons.
  Asked for `-f png` before the file name,
  QEMU's monitor answered `invalid char '/' in expression` (help lists `screendump filename [-f format]` and says only png and ppm are supported);
  UTM's QEMU is built without PNG support,
  hence the sips step.
  The earlier create of `wscreen1` took 34.0 s,
  its screenshot 1.27 s (1014032 bytes before this change),
  and its destroy 10.9 s.
  `--network none` is not made yet:
  adding UTM's own virtio-serial guest-agent device (`virtserialport` name `org.qemu.guest_agent.0`) broke the start of a fresh copy of the kept Windows base,
  which came up in Automatic Repair ("Diagnosing your PC") on two runs,
  while the unchanged starter booted the desktop in 34 s;
  QEMU's monitor carries only screen,
  keys and power-off,
  not commands or files.
- Linux:
  a copy runs on UTM's Apple backend (`Backend Apple` in its `config.plist`,
  no QEMU process and no QEMU monitor socket),
  `utmctl exec` and `utmctl file push` answer `Operation not supported by the backend.`,
  and the bundle's `Serial` is only a PTY.
  `--network none` and `screenshot` are refused with that reason;
  mvm does not make them yet for this kind.
  The real create of `lprobe` took 32.9 s (including key generation),
  its refusal wrote no file,
  and its destroy took 2.9 s.
- macOS:
  Virtualization.framework exposes the screen only through a `VZVirtualMachineView` window (`VZVirtualMachineView.h`),
  the helper opens no window and the framework has no pixel readback call;
  the trial's guest `screencapture` also failed.
  `--network none` is not made yet:
  Virtualization.framework offers a virtio socket device (`VZVirtioSocketDevice`) that something in the guest would have to answer,
  and no such helper runs in macOS;
  `screenshot` is not taken yet:
  mvm's helper opens no window and the framework shows a screen in a `VZVirtualMachineView` (`VZVirtualMachineView.h`),
  with no pixel readback call;
  the trial's guest `screencapture` also failed;
  the refusal wrote no file.

### Hold left by a dead maker and macOS timing, 2026-12-26

- A cut-off macOS create left `hold.json` on the Mac for pid 281246 of this computer,
  which was gone.
  The next Linux `create` (`lhold`) took the hold over without waiting:
  create 33.1 s,
  `destroy` 3.2 s,
  `list` printed `no VMs found`,
  and `/Volumes/MacData/mvm/hold.json` was gone afterwards.
  `host-hold.ts` already reclaims a hold whose holder is dead.
- A macOS create with the default 4 GiB memory took 31.0 s (`mslow`),
  and its `destroy` took 12.4 s;
  the kept record of 2026-12-26 00:09:51 was 20 s.
  The earlier 2 GiB attempt hit the command's own 120 s timeout and was not reproduced at the default size.
## The Windows base under Hyper-V on the real computer, 2026-12-26

**Written by Claude**,
unapproved and non-final.
The Windows host is named by its SSH alias in the hosts file;
no name,
address
or account of it is written here.
Its own machine and disks were not touched;
one `mvm-*` machine at a time stood and none was left.

### What the thumbnail of the stall showed

The stall was seen twice and photographed with `Msvm_VirtualSystemManagementService.GetVirtualSystemThumbnailImage`
(1024x768 RGB565,
1,572,868 bytes including the 4-byte prefix,
converted to a PNG on the host and copied to the maker).

- First picture:
  Windows Setup at 10% complete with the dialog `Are you sure you want to quit? [Yes] [No]` open.
  Cause:
  the maker pressed Enter every 400 ms for 20 s;
  after the disc boot prompt had passed,
  an Enter activated Setup's Cancel button,
  and the last Enter of an odd count left the dialog open.
  `Start-Sleep 400 ms` loop stopped at 20 s in the trial;
  the loop now presses Enter twice a second,
  at most 60 s,
  and stops as soon as the install disk grows past 64 MiB,
  so no Enter lands on Setup's progress screen.
- **Second picture** (same thumbnail call):
  the Microsoft Hyper-V UEFI `Virtual Machine Boot Summary`,
  every entry `The boot loader failed` or `did not load an operating system`.
  Cause:
  a 10 s press loop ended before the UEFI disc boot prompt appeared (it appeared some time after 10 s on the
  loaded host);
  the boot prompt was missed.
  The 60 s,
  disk-stopped loop covers
  that window.
- Thumbnail call details:
  `TargetSystem` must be the machine's `Msvm_VirtualSystemSettingData` (found through `Associators of` /
  `Msvm_SettingsDefineState`,
  `VirtualSystemType` realized),
  the output property is `ImageData`,
  and rows are copied one by one (2048 bytes per row at 1024 wide) into a `Format16bppRgb565` bitmap.

A stall picture is kept on the host as `C:\ProgramData\mvm\base\mvm-windows-stall-<moment>.png` and locally under
mvm's data folder in `stall-pictures/`,
and a line names the disk size and seconds waited.

### Repairs the real computer forced

- Hash time bound:
  hashing the finished 11.4 GB base disk took longer than
  the default 15 s host command bound (`did not answer within 15000 ms`,
  10:02:10).
  `hashBaseOnHost` and `markReadOnlyOnHost` now take a `deadlineMs`;
  the maker gives the hash 1,800,000 ms,
  read-only 120,000 ms.
- Wait script over the command line:
  the wait script grew to 9,856 characters of base64 (UTF-16LE) and the host shell refused it with
  `The command line is too long.` The maker uploads it as `mvm-windows-wait-<moment>.ps1` into the base folder,
  runs it with `powershell -File` and hands the password on standard input as before;
  the finish step removes it.
- Hanging PowerShell Direct attempts:
  `New-PSSession -VMId` on a machine
  that is not ready can block for minutes inside the wait loop,
  so the stall watch never ran.
  Each attempt now runs in a background job with `Wait-Job -Timeout 8` and is stopped if it does not answer.
- Disc release:
  when the install disk is at least 1 GiB the wait script
  empties both DVD drives and sets the boot order to the hard disk first,
  so Setup's restart cannot wait at a disc prompt;
  a stall past that size restarts the machine from its disk.
  The PowerShell call uses the machine object (`Get-VMDvdDrive -VM`,
  `Set-VMDvdDrive -VMDvdDrive -Path $null`,
  `Set-VMFirmware -VM`) because those cmdlets have no `-VMId`.
- The hold file:
  `C:\ProgramData\mvm\hold.json` after 10:15 held `{"attempt":"cea68e4f-…","createdAt":1798279505624,"pid":552872,…}`,
  the hold of this run's own base maker killed at 10:15.
  The shared host-hold code treats a holder whose process is gone as stale and replaces the file on the
  next acquire (observed:
  one second wait at 10:35:59);
  it is our own leftover,
  handled by the existing code,
  and no change was made to it.

### Runs measured

- 09:58:40 to 10:01:36:
  install started 09:59:00 (17 s ISO digest check and answer ISO upload before it);
  Windows Setup answered PowerShell Direct `DIRECT_READY MVM-WIN-BASE` 2 min 36 s later;
  the base disk stood at 11,446,255,616 bytes and the temporary machine,
  folder and answer ISO were removed,
  then hashing timed out at 15 s as above (the half-made base was cleared by the next call).
- 10:05:04 to 10:11:56:
  a second install wrote 9,466,544,128 bytes and stopped at the Cancel dialog described above;
  stopped by the run at 10:15.
- 11:02 to 11:15:
  after the PressKey loop was shortened to 10 s the missed boot prompt produced the UEFI boot summary picture;
  with the 60 s disk-stopped loop the install booted and wrote 11.1 GB of disk,
  but the hanging `New-PSSession` inside the wait script kept the stall watch from
  answering before the run's clock ended.
  `The base disk` reached 11,110,711,296 bytes in that last attempt.
  No run after these repairs reached a standing record (hash,
  read-only,
  record,
  making record gone) on the real computer;
  three such runs in a row remain open.
- Host state after cleanup at 11:15:
  only the owner's machine (Off) and the Linux base with its record and the kept evaluation ISO (6,014,152,704 bytes)
  in the base folder;
  no `mvm-*` machine,
  task,
  answer ISO or wait script.
  The ISO was copied once to the host from mvm's local image cache (scp,
  487 s) after a host-side download reached about 0.65 MB/s.

### The Windows base made offline with DISM, three times in a row, 2026-12-26

**Written by Claude**,
unapproved and non-final.
The maker no longer boots Windows Setup or presses a boot key.
It first checks that the SSH session is Administrator and can mount the
kept evaluation ISO read-only and read `sources\install.wim` with DISM.
It then mounts the ISO read-only with no drive letter and reaches its UDF volume by volume-GUID path,
creates a dynamic 40 GB VHDX and mounts it,
makes GPT partitions for EFI,
reserved and Windows,
formats and gives the EFI and Windows partitions access paths under
`C:\ProgramData\mvm\base\mvm-windows-work-<moment>` with no drive letter,
applies image index 1 with `Expand-WindowsImage`,
writes the boot files with `bcdboot <windows>\Windows /s <efi> /f UEFI`,
and copies the answer file to `Windows\Panther\unattend.xml`
(only the `specialize` and `oobeSystem` passes remain).
The PowerShell `finally` removes the access paths and dismounts the VHDX and the ISO,
and a failed build deletes its work folder;
the maker's `finally` calls the same marker-driven cleanup on any early end.
A killed maker is cleared by the next making from the paths its `making.json` names and nothing else.
The build and cleanup scripts are uploaded as `.ps1` files and run with
`powershell -File` because the encoded command line was too long;
the wait script's bounded PowerShell Direct session now lives inside its
`Start-Job` (a deserialized session from a job cannot take `Invoke-Command`),
and the thumbnail reads the WMI `ImageData` property.

Measured on the real computer,
all three runs made the base from the kept ISO
and ended with a standing record,
`windows-credentials.json`,
read-only disk,
record and no `making.json`:

- Run 1,
  14:32:12 to 14:35:52 (219.9 s):
  ISO and answer upload and rights probe 16.9 s;
  build 140.3 s (prepare 0.2 s,
  mount-iso 1.3 s,
  new-vhd 1.2 s,
  partitions 6.8 s,
  apply-image 127.5 s,
  bcdboot 0.3 s,
  answer-file 0 s);
  start machine 4.4 s;
  first start answered PowerShell Direct `MVM-WIN-BASE` 37.7 s after start;
  shutdown 6.6 s;
  finish,
  credentials,
  read-only,
  hash and record 12.8 s.
  Before it,
  the maker cleared the killed run's `making.json` paths and its running `mvm-windows-base-machine` in 2.4 s.
- Run 2,
  14:36:09 to 14:39:48 (219.0 s):
  ISO and answer upload and rights probe 16.8 s;
  build 140.0 s (prepare 0.2 s,
  mount-iso 1.3 s,
  new-vhd 1.2 s,
  partitions 6.8 s,
  apply-image 127.1 s,
  bcdboot 0.3 s,
  answer-file 0 s);
  start 4.4 s;
  first start answer 37.9 s;
  shutdown 6.1 s;
  finish,
  credentials,
  read-only,
  hash and record 13.0 s.
- Run 3,
  14:40:00 to 14:43:40 (220.4 s):
  ISO and answer upload and rights probe 16.8 s;
  build 141.4 s (prepare 0.2 s,
  mount-iso 1.3 s,
  new-vhd 1.2 s,
  partitions 6.8 s,
  apply-image 128.4 s,
  bcdboot 0.3 s,
  answer-file 0 s);
  start 4.4 s;
  first start answer 37.5 s;
  shutdown 6.1 s;
  finish,
  credentials,
  read-only,
  hash and record 13.6 s.

Between runs only the base disk and record mvm had just made were removed,
each print saying so;
the ISO stayed at 6,014,152,704 bytes.
Leftovers from the early failed runs before the `-File` and
`writeHostBinary` fixes remain as empty `mvm-windows-work-*` folders not
named by any `making.json` and were not touched.
An AppArmor rule on this computer still refuses `ssh -E` a log in `/run/user/1000/mvm-host-ssh`;
the real runs used a short `XDG_RUNTIME_DIR` under the run's scratch folder,
as the troubleshooting page records.

## Windows machines under Hyper-V on the real computer, 2026-12-26

**Written by Claude**,
unapproved and non-final.
Branch `feat/mvm-cli-a-windows-machine-from-the-hyper-v-base`.
The Windows computer is named by its SSH alias only;
no address,
host name or account name is written here.
One `mvm-*` machine stood at a time;
none,
no disk and no note of mvm were left,
and the kept base disk's SHA-256 stayed `d29c4cc2a76ae5a56a2a4182224a4be7d1f4c43c758c7a8f9fe17b37e863d06a`
(the same hash as its record) with its read-only attribute set before and after.

### What the real computer showed

The first create failed after 208.3 s:
Windows names the computer in capitals
(`MVM-WIN-REAL-1`),
and the wait for the renamed computer compared it with `mvm-win-real-1` case-sensitively.
Repair:
the comparison is case-insensitive.
The stand-in now prints the computer name in capitals too,
and its unit test is red without the repair
(`expected 'MVM-WIN-1' to equal 'mvm-win-1'` in the wait's name match).

The first command printed a PowerShell progress banner on standard error:
`#< CLIXML <Objs ... Preparing modules for first use ...`.
Repair:
`$ProgressPreference = 'SilentlyContinue'` is sent before the first statement of the host script,
the guest script and the command body.
The stand-in adds the banner to standard error when the first line does not silence progress,
so the test that expects empty standard error is red without the repair.

A 2 MiB push did not finish in its 300 s bound,
and a host PowerShell process stayed running after the client ended.
Cause:
the push sent the file base64 in 24000-character chunks over individual `Invoke-Command` round trips,
one call per chunk (about 175 round trips for 2 MiB),
and the pull read it back the same way.
Repair:
the push uploads the file to the machine's folder on the host once
and copies it into the guest with `Copy-Item -ToSession` in one call;
the pull copies the guest file to the host with `Copy-Item -FromSession`
in one call and then prints it base64 in host-side slices.
Both uploaded and downloaded host files are removed by an `await using` cleanup.
The stand-in's fake guest scripts read and write the same host-file paths;
a missing guest file still prints `GUEST_MISSING`,
and the test now requires that the error text carries no progress banner.

### Steps measured on the real computer

All commands ran through `node package/mvm/cli/src/cli.ts --backend hyper-v ...` with a short `XDG_RUNTIME_DIR`:
the AppArmor rule on this computer still refuses `ssh -E` a log in `/run/user/1000/mvm-host-ssh`.

- `create win-real-1 --image windows --vcpus 2 --memory 4`:
  34.4 s from an existing base
  (PowerShell Direct answered `MVM-WIN-BASE` at 15.6 s,
  the renamed computer `MVM-WIN-REAL-1` at 31.7 s).
- `exec win-real-1 -- "Write-Output 'real-out'; exit 0"`:
  8.5 s,
  status 0,
  stdout `real-out`,
  empty stderr.
- `exec win-real-1 -- "Write-Output 'before-fail'; [Console]::Error.WriteLine('real-err'); exit 7"`:
  6.1 s,
  status 7,
  stdout `before-fail`,
  stderr `real-err`.
- `exec win-real-1 -- "cmd /c echo cmd-out"`:
  6.1 s,
  status 0,
  stdout `cmd-out`,
  empty stderr.
- `push win-real-1 <2 MiB file> C:\ProgramData\mvm\transfer.bin`:
  8.3 s;
  `pull win-real-1 C:\ProgramData\mvm\transfer.bin <local>`:
  6.8 s;
  both files' SHA-256 was the same,
  `5a2fcd3833048142fff94158316f14a16dca0396683b2165a58f1f673910201f`,
  2,097,152 bytes.
- `list`:
  1.3 s,
  named `win-real-1 running hyper-v on its host`.
- `create win-real-2 --image windows --vcpus 2 --memory 4`:
  39.2 s beside the first;
  `exec` asking `$env:COMPUTERNAME` answered `MVM-WIN-REAL-1` (7.9 s) and `MVM-WIN-REAL-2` (10.4 s);
  `list` named both (1.5 s).
- `destroy win-real-1`:
  56.6 s;
  `destroy win-real-2`:
  3.8 s;
  `list` then printed `no VMs found` (0.4 s).
  The host then held only the owner's own machine,
  the base folder,
  `notes`,
  and the other author's `winapp` folder;
  no `mvm-*` scheduled task stood.
- Cut-off create:
  `create win-cut` was ended with SIGTERM after 8.0 s
  while the maker was running (a host PowerShell process and a making note were left,
  machine `mvm-win-cut` Off);
  the next `create win-cut` took 55.6 s,
  first ending what the note left (`beginHostMachine` logged it at 5.6 s),
  and left one ready note and `mvm-win-cut Running`.
  `destroy win-cut` took 3.8 s and `list` printed `no VMs found`.

### Controls added to the stand-in

- The stand-in reports the guest computer name in capitals,
  as Windows does.
- The stand-in puts the PowerShell progress banner on standard error when the host script,
  guest script or command body does not set `$ProgressPreference = 'SilentlyContinue'` before its first statement.
- The stand-in's push and pull scripts read and write the host-file paths the new scripts name;
  the test requires `Copy-Item -ToSession` and `-FromSession`
  and the absence of the chunk round-trip loop.

### Final base and machine run 2026-12-26T16:07Z

- The three old base files were removed (disk,
  `.json`,
  `windows-credentials.json`);
  the ISO and the Linux base stayed.
- One `create win-base-final --image windows --vcpus 2 --memory 4` took 257.6 s:
  the base part (download,
  first start,
  rename) 221.8 s,
  the machine part 33.8 s (Direct as `MVM-WIN-BASE` at 16.0 s,
  renamed at 33.8 s).
- `exec` `Write-Output 'final-out'` exited 0 in 9.3 s with `final-out` on stdout and empty stderr.
- `destroy` took 3.9 s;
  `list` printed `no VMs found`.
- The new base is `windows-server-2025-eval-20261226T160738Z.vhdx`,
  7,218,397,184 bytes,
  SHA-256 `e35a58aef86dffcbf51797d4da838261fa7af359b0aa47aa039d57581d140fc3`,
  ReadOnly,
  with its `.json` record and `windows-credentials.json`.
- The host then held only the owner's own machine,
  the base folder (`ubuntu-*` base,
  ISO,
  new Windows base),
  `notes` and `winapp`;
  no `mvm-*` task,
  no `mvm-win-*` note,
  no PowerShell process of mvm.
- Why the first `destroy win-real-1` took 56.6 s while the second and later ones took about 4 s:
  `destroy.ts` runs `Stop-VM -Force` without `-TurnOff`,
  so Hyper-V asks Windows to shut down cleanly.
  The first machine was destroyed while still in its first-start setup phase
  (it had only just started),
  which took about 53 s to shut down;
  every later machine had finished starting and shut down in about 4 s.
  This is read from the logs and the script,
  not measured with a separate shutdown probe.
- Cut-off cleanup process answer:
  host scripts now start with `makerIdentityFirstActScript` writing `maker.json`
  (pid and start time) into the attempt folder,
  and `endMakerProcessScript` stops only the process with that pid and start time.
  In the cut-off run the next `create win-cut` finished that cleanup in 5.6 s;
  the stopped process itself was not listed before and after.

### Screen pictures and machines without a network, 2026-12-26

All commands ran through `node package/mvm/cli/src/cli.ts --backend hyper-v ...` with a short `XDG_RUNTIME_DIR`:

What used the network before `--network none` worked:
on a Windows machine,
create attached the Default Switch adapter;
its PowerShell Direct wait,
rename and restart used Hyper-V's VMBus;
exec ran through PowerShell Direct;
and push and pull copied through PowerShell Direct from a temporary file
in the attempt folder written over SSH to the host.
On a Linux machine,
create waited for DHCP on the Default Switch and the guest address,
and exec and copy went through the host relay and SSH to that address;
the kept base has neither hv_sock nor the integration services' file copy.

- `create win-screen-no-net-wn --image windows --network none --vcpus 4 --memory 4`:
  32 s from the existing base;
  `Get-VMNetworkAdapter` named no adapter on the machine,
  and `Get-VM` showed it `Running`.
- `exec win-screen-no-net-wn -- 'Write-Output hi'`:
  8.7 s,
  exit 0,
  stdout `hi`,
  empty stderr,
  through PowerShell Direct with no network adapter.
- `push win-screen-no-net-wn <local file> C:\Temp\wn.bin`:
  6.1 s;
  `pull win-screen-no-net-wn C:\Temp\wn.bin <local file>`:
  5.5 s;
  both files were equal byte for byte.
- `screenshot win-screen-no-net-wn <local png>`:
  3.0 s,
  PNG 1024 x 768 8-bit RGB,
  11,800 bytes,
  written on the Windows computer earlier from Hyper-V's raw 16-bit thumbnail.
  On 2026-12-26 the session measured Windows PowerShell 5.1 on x13-win writing
  six RGB565 pixels through `System.Drawing` into a PNG whose pixels are those
  the old decoder computed (0x1234 became 16,
  69,
  165),
  so the script itself writes the PNG there now and mvm only brings it over and checks its signature
  and end chunk.
- `create win-screen-no-net-l2 --vcpus 2 --memory 2`:
  21.2 s;
  `screenshot win-screen-no-net-l2 <local png>`:
  3.0 s,
  PNG 1024 x 768 8-bit RGB,
  44,779 bytes;
  `destroy`:
  3.1 s.
- `screenshot win-screen-no-net-wn <local png>` while that machine was stopped with `Stop-VM -TurnOff`:
  exit 1,
  the answer said `machine win-screen-no-net-wn on host x13-win is not running`
  and named Hyper-V state `Off`,
  and no file was written.
- `create --network none` for a Linux machine:
  exit 1 before anything was made,
  naming the `hv_sock` socket,
  the integration services' file-copy service,
  and the Default Switch adapter SSH needs.
- Inside a Linux machine made without `--network none` (18 s from the base):
  `lsmod` listed `hv_utils` and `hv_vmbus` but no `hv_sock`,
  `command -v hvc` found nothing,
  `command -v hv_fcopy_daemon` found nothing,
  and `/dev/vsock` did not exist.
- `create win-screen-no-net-fd --image windows`:
  47.5 s from the existing base;
  `destroy win-screen-no-net-fd` right after its create returned:
  3.2 s,
  where the same destroy of a machine still in its first start took 56.6 s
  before the switch to `Stop-VM -TurnOff` recorded in the earlier measure above.
- On 2026-12-26 with the PNG now written on the host by Windows PowerShell's `System.Drawing`:
  `create win-screen-no-net-pic --image windows --network none --vcpus 4 --memory 4` took 32 s with no adapter;
  `screenshot` took 3 s and brought a 1024 x 768 RGBA PNG of 9,056 bytes
  whose signature and IEND end chunk were whole;
  the picture showed a Windows logon window titled `C:\Windows\system32\LogonUI.exe`
  with `Press Ctrl-Alt-Del to unlock` on a dark background;
  `destroy` took 3 s and left no machine or note.
- After all own machines were destroyed,
  the host held no `mvm-*` machine,
  no note in `notes`,
  no `mvm-*` scheduled task,
  no PowerShell process whose command line named mvm's scripts,
  and its root folders were `base`,
  `notes` and winapp's folder.

## Linux `run-commit` under Hyper-V, 2026-12-26

**Written by Claude**,
unapproved and non-final.
Measured from this worktree on 2026-12-26 against `x13-win`,
with `MVM_HOSTS_FILE` naming a copy of the owner's hosts file,
`MVM_HYPER_V_DATA_DIR` pointing into the run's own scratch for the machine keys,
and `XDG_RUNTIME_DIR` a short path of the run's own.

- `run-commit --prefix hyper-v-run-commit -- 'uname -a; git log -1 --format=%h; ls package | head'`:
  the worktree preflight and anonymous remote read took 4.0 s;
  `create` made a differencing child on the read-only Ubuntu base and registered
  the scheduled deadline task `mvm-deadline-<machine id>` one day ahead
  13.7 s after the run started (9.8 s after the create call);
  the machine answered SSH 25.1 s after the run started (21.2 s after the create call);
  the guest then spent 3 min 37 s fetching the pushed commit,
  and `git checkout` ended with
  `fatal: cannot create directory at 'package/git-policy/cli.container-tests/fixtures/split-lifted-path-claims/cases/readings-path-sidecar-elsewhere/files': No space left on device`.
  The run ended with status 125,
  destroyed the machine in 3.0 s and removed its note and deadline task.
  The base's free space could not hold this repository's 904.8 MiB worktree
  (58124 files) beside the shallow fetch pack in the guest's root filesystem.
- A first attempt that named no `MVM_HYPER_V_DATA_DIR` failed before making a machine:
  `ssh-keygen` could not save its key under `~/.local/share/mvm/hyper-v`
  (`Saving key ... failed: Permission denied`),
  and the port's failure path read the notes of the host and removed nothing.
- With the default `XDG_RUNTIME_DIR`,
  a plain `list` failed with `reading the notes on host x13-win failed with status 1`;
  pointing `XDG_RUNTIME_DIR` at a short disposable path let `list` answer `no VMs found` and the create commands run.
- `run-commit --prefix hyper-v-run-commit -- 'sleep 300'` interrupted by `SIGINT`
  20 s after it started (on the machine of its own):
  the create was still waiting for SSH when the signal arrived at 16.2 s;
  it recorded `received SIGINT while making Hyper-V machine ..., cleaning up...`,
  waited for SSH at 25.3 s,
  destroyed the machine at 28.3 s and ended with status 130.
  No machine,
  note or deadline task of that name remained.

### Fixed disk size and real runs of 2026-12-26 20:11 to 20:28

**Written by Claude**,
unapproved and non-final.
Measured from this worktree on 2026-12-26 against `x13-win`,
with `MVM_HOSTS_FILE` naming a copy of the owner's hosts file,
`MVM_HYPER_V_DATA_DIR` pointing into the run's own scratch for the machine keys,
and `XDG_RUNTIME_DIR` a short path of the run's own.

- First machine made with the new child disk size (New-VHD with -Differencing,
  -ParentPath and -SizeBytes from the shared DEFAULT_LINUX_DISK_GIB):
  `create hyper-v-run-commit-df --vcpus 2 --memory 2` answered SSH in 18.7 s;
  `exec hyper-v-run-commit-df -- df -h /` printed
  `/dev/sda1 48G 1.6G 46G 4% /`, so cloud-init grew the root filesystem by
  itself and the seed needs no growpart setting;
  `destroy` ended it in 3 s.
- `run-commit --prefix hyper-v-run-commit -- 'uname -a; git log -1 --format=%h; ls package | head'`:
  run start 20:12:31.255,
  create call 20:12:33.382 (2.1 s of local preflight),
  deadline task 20:12:43.095,
  SSH ready 20:12:53.864 (22.6 s after the start,
  20.5 s after the create call),
  command finished 20:15:07.209 (133.3 s after SSH was ready),
  destroy began there and the machine was gone 20:15:10.120 (2.9 s),
  exit 0;
  stdout printed the Linux uname,
  commit `f4dd1ea4`,
  and `ls package`.
- `run-commit --prefix hyper-v-run-commit --pull /root/run-commit-pull-check.txt -- ...`:
  run start 20:21:59.351,
  create call 20:22:03.403,
  deadline task 20:22:13.164,
  SSH ready 20:22:23.446 (24.1 s after the start,
  20.0 s after the create call),
  command started 20:24:24 and printed `wall=1798316665.859`,
  the run report said setup 144.66 s,
  command 0.00 s,
  longest setup part:
  checkout 120.57 s,
  destroy began 20:24:30.359 and the machine was gone 20:24:33.369;
  `run-commit-pull-check.txt` came back with the 11 bytes `pull-check\n`,
  equal byte for byte to what the guest wrote.
  The earlier run of the same pull failed before this fix:
  `reading /root/run-commit-pull-check.txt ... failed with status 1:
  bash: line 1: /root/run-commit-pull-check.txt: Permission denied`,
  because the guest's login shell applied the input redirect before `sudo`;
  the pull now names the file to `sudo --non-interactive -- cat -- <path>`.
- `run-commit --prefix hyper-v-run-commit -- 'sleep 300'` with `SIGINT` in the middle of the command:
  run start 20:25:27.175,
  create call 20:25:29.394,
  deadline task 20:25:39.493,
  SSH ready 20:25:50.007 (22.8 s after the start,
  20.6 s after the create call),
  SIGINT arrived 20:28:08.482 (after the checkout and inside the command),
  destroy began at once and the machine was gone 20:28:12.216 (3.7 s),
  exit 130;
  no machine,
  note or deadline task of it remained.
- Linter,
  type check and the Hyper-V tests (including the new
  `-SizeBytes` test and all 5 `run-commit` port cases) ran green on one rented Beam machine kept for the loop:
  `Found 0 warnings and 0 errors`;
  `[PASS] hyper-v.unit.test.ts: 9 tests` and `[PASS] run-commit.unit.test.ts: 5 tests`.
  With `-SizeBytes` and `cat --` reverted on that machine,
  the new disk test and the pull test failed:
  `expected '# mvm-hyper-v-create\nNew-Item -ItemT…' to include '-SizeBytes 50GB'`
  and `AssertionError: expected false to equal true`.
- Why the fetch and checkout took about 120 s:
  on a machine of the same base,
  a plain `git clone --depth 1 --branch feat/mvm-cli-run-commit-on-the-windows-computer` took 2 min 2.7 s:
  it received 59407 objects,
  a 272.15 MiB pack,
  at about 2.5 to 3 MiB/s,
  then resolved 8267 deltas and updated 58138 files.
  The wait is the download over the Windows computer's Default Switch
  (about 3 MiB/s),
  not unpacking;
  the unpack and checkout follow in seconds.
- After the real runs,
  the whole mvm suite ran once on the same rented Beam machine
  (`//package/mvm/cli:test.unit`,
  369 s):
  483 test files passed and 4 failed.
  One was ours,
  `src/run-commit.unit.test.ts`'s refusal sentence,
  which still expected the old list without `hyper-v`;
  that expectation was changed to name `hyper-v` in commit `ac4fc4f6a83`
  (not re-run after it).
  The other three fail on that rented machine without this branch's changes:
  `gcloud-cachyos-plain` (`bash: line 14: zstd: command not found`),
  `destroy-says-which-step-stopped` (`ENOENT` in its fixture) and
  `move-images-into-the-cache-folder` (`expected [] to have a length of 1`).
- After all runs the host showed only the owner's machine,
  no `mvm-*` scheduled task and the root folders `base`,
  `notes` and `winapp`;
  `mvm --backend hyper-v list` answered `no VMs found`,
  and the rented Beam machine `hyper-v-run-commit` was destroyed.

## Linux `run-commit` on the Mac, 2026-12-26

**Written by Claude**,
unapproved and non-final.
Measured on host `m1` through `node package/mvm/cli/src/cli.ts` with a
`MVM_HOSTS_FILE` copy naming `m1` and a short `XDG_RUNTIME_DIR` under the run's scratch folder;
one machine stood at a time.

- Root filesystem check on a fresh Linux machine before the change:
  `df -h /` showed `/dev/vda1` 2.4G with 1.8G used and 638M available,
  while the checkout needs 904.8 MiB in about 58,000 files beside the fetched pack;
  `lsblk` showed `vda` 3.5G with `vda1` 2.5G.
  The shared default is 50 GiB (`DEFAULT_LINUX_DISK_GIB`).
  The copy maker now grows only the copy's `Data/disk.raw` to the shared default
  and the guest runs `growpart /dev/vda 1` and `resize2fs /dev/vda1` after SSH answers;
  the base disk stayed 3,758,096,384 bytes.
- A first attempt with `wc -c` and with the whole attempt folder handed to
  `hdiutil` made a 50 GiB seed ISO and timed out;
  the maker now reads the disk size with the Mac's `stat -f %z` and seeds from `$folder/seed`.
  The leftover machine and folder of that attempt were ended with `mvm destroy diskcheck2` and verified gone.
- Real run 1 (`uname -m; git log -1 --format=%h; ls package | head`):
  started 20:31:41.038Z,
  preflight plan 20:31:56.174Z,
  create announced 20:31:56.187Z and timed-end agents scheduled 20:32:08.959Z,
  ran 20:32:09.149Z,
  setup 117.60 s (checkout 104.64 s),
  command 0.00 s,
  destroying 20:33:55.743Z,
  ended 20:33:59.139Z with status 0;
  printed `aarch64`,
  `80b7b684`,
  and the first package names.
- Real run 2 (`--pull mvm-pull-check.txt`):
  started 20:34:25.827Z,
  plan 20:34:35.194Z,
  create announced 20:34:35.201Z and agents scheduled 20:34:47.256Z,
  ran 20:34:47.452Z,
  setup 110.46 s (checkout 98.21 s),
  command 0.00 s,
  destroying 20:36:28.101Z,
  ended 20:36:30.874Z with status 0;
  the pulled file held `hello pull` and a newline,
  bytes `68 65 6c 6c 6f 20 70 75 6c 6c 0a`.
- Real run 3 (`echo RUN_STARTED; sleep 300`,
  interrupted):
  started 20:41:29.337Z,
  plan 20:41:32.053Z,
  create announced 20:41:32.059Z and agents scheduled 20:41:43.834Z,
  ran 20:41:44.014Z,
  signal `SIGINT` 20:43:23.692Z,
  destroying 20:43:23.695Z,
  ended 20:43:27.322Z with status 130;
  standard output held `RUN_STARTED`.
  An earlier attempt sent the signal to its subshell rather than the node process;
  the machine it left was ended with `mvm destroy` and verified gone.
- After each run `/Volumes/MacData/mvm` held only `base`,
  `macos-helper`,
  `windows-starter` and an empty `notes` folder,
  no `mvm` launch agent plist stood in the Mac home,
  UTM listed no `mvm-run-commit-*` machine,
  and the base disk stayed 3,758,096,384 bytes.
- Red proof commit `e4050bce156` (test syntax fixed in `520efb30dc6` and the following commit) ran
  `//package/mvm/cli:build` and `utm.unit.test.ts` on a rented Beam machine:
  the seed test failed with `expected 'set -e\nfolder=\'/Volumes/MacData/mvm…' to include 'mkdir -p "$folder/seed"'`
  and the disk test failed with `expected 9 to equal 53687091200`.
  Commit `2cf681d5737` restored the repair.

## `auto` with the Windows computer and the Mac as hosts, 2026-12-26

**Written by Claude**,
unapproved and non-final.
Run through a small script outside the package that injected stand-ins for local,
Beam and Google Cloud that all refused for capacity,
and the real host places and host backends.
The hosts file was a copy naming only the host in use,
the provider records and host keys were kept in a disposable folder,
and one machine stood at a time.
No address,
account or owner machine name is written here.

- Linux under Hyper-V through `auto` overflow:
  create took 22,934 ms and named `host ... (hyper-v)` and the reason `every cloud and this workstation were full`;
  `uname -a` inside it exited 0 and printed `Linux mvm-auto-trial-1 6.8.0-155-generic ... x86_64`;
  `list` named `auto-trial-1` on provider `hyper-v`;
  `destroy` took 3,953 ms and removed its provider record;
  after it the Windows computer listed no `mvm-*` VM and no `mvm-*` scheduled task,
  and its mvm folder held only `base` and `notes` beside another author's folder.
- Nonexistent alias in the hosts file:
  with an empty hosts file a full refusal took 19 ms;
  with the file naming `absent-host` a full refusal took 3,273 ms,
  3,254 ms longer,
  and its refusal line said
  `host absent-host was passed over ... it could not be asked: reading the notes on host absent-host failed with status 255`.
- Name collision with a machine made by `--backend hyper-v`:
  that create took about 18 s and answered SSH;
  asking `auto` for the same name in overflow took 330 ms and refused
  with `host ... was passed over ... it already lists mvm-auto-trial-own`;
  `exec uname -a` on the first machine still exited 0 afterwards,
  and its `destroy` removed it and left the Windows computer with no `mvm-*` VM,
  task or machine folder.
- Windows screen job through `auto`:
  `auto create auto-win-trial-1 --image windows --screen on --needs-vm own-kernel`
  asked the Hyper-V host first and took 43,627 ms;
  it named `host ... (hyper-v)` and the reason `the job needs a Windows screen, which only this host offers`;
  `exec auto-win-trial-1 -- 'cmd /c ver'` exited 0 and printed `Microsoft Windows [Version 10.0.26100.1742]`;
  `screenshot auto-win-trial-1` through `auto` saved a PNG whose viewed picture showed the
  Windows logon window `C:\Windows\system32\LogonUI.exe` with `Press Ctrl-Alt-Del to unlock`,
  not a black frame;
  `list` named `auto-win-trial-1` on provider `hyper-v`;
  `destroy auto-win-trial-1` took 4,130 ms and removed its provider record;
  afterwards the Windows computer listed no `mvm-auto-win-trial-1` VM,
  no scheduled task matching that name and no folder matching it in `C:\ProgramData\mvm`.
- macOS under UTM through `auto`:
  a first create with the default local data folder refused writing its `ssh-keygen` key with `Permission denied`;
  with a disposable data folder the create took 18,890 ms,
  named `host ... (utm)` and `the job needs macOS, which only this host offers`,
  and reported a 2-processor,
  4 GiB copy of the macOS base;
  `exec uname -a` exited 0 and printed `Darwin ... RELEASE_ARM64_VMAPPLE arm64`;
  `list` named `auto-trial-mac-1` on provider `utm`;
  `destroy` took 26,492 ms;
  the Mac then held `base`,
  `macos-helper`,
  `notes` and `windows-starter`,
  its `notes` folder was empty,
  UTM listed no `mvm-auto-trial-*` machine,
  and the disposable key folder was empty.

## Dev tools in the Linux base on the Mac

**Written by Claude**,
2026-12-27,
unapproved and non-final.
Measured on host `m1` through the worktree's `node package/mvm/cli/src/cli.ts`,
with a disposable `MVM_UTM_DATA_DIR` under the run's scratch folder and a short `XDG_RUNTIME_DIR`;
one machine stood at a time,
and the old baseline used a separate host root
`/Volumes/MacData/mvm-mac-dev-tools-old` so the kept base stayed untouched.

### The base and the real run

The kept Linux base was made anew by the first run after commit `9921d378319`:
its `base.json` holds `recipeDigest: e3017640963d9b9bea1c887da0a6832e` and `madeAt: 2026-12-27T01:45:17.557Z`.
The run's command `uname -m; command -v node; node --version; git --version; cargo --version; echo MVM-OK`
printed `aarch64`,
`/usr/local/bin/node`,
`v26.15.1`,
`git version 2.56.1`,
`cargo 1.103.0-nightly`,
`cargo-shadow 0.1.5-alpha.68`,
and `MVM-OK`;
the run report was setup 388.24 s,
command 0.10 s,
longest setup part `asking, booting and first connection 243.92 s`,
with base making included in that run's create.
The run's copy was destroyed and UTM listed only the kept `mvm-base` stopped.

### Time of a whole run-commit, two bases ready before each run

Each run used the same command `uname -m; git log -1 --format=%h; ls package | head`,
which names no pinned tool and so installs none during setup.
The old base had no dev tools and was made by the old main code in the separate host root before the runs;
the new base is the kept one with `madeAt: 2026-12-27T01:45:17.557Z`.

- new,
  2026-12-27T02:19:56Z:
  setup 129.25 s,
  longest setup part checkout 117.87 s,
  command 0.00 s,
  exit 0.
- new,
  2026-12-27T02:28:20Z:
  setup 118.27 s,
  checkout 105.97 s,
  command 0.01 s,
  exit 0.
- old,
  2026-12-27T02:33:42Z:
  setup 164.79 s,
  checkout 151.47 s,
  command 0.00 s,
  exit 0.
- old,
  2026-12-27T02:37:41Z:
  setup 131.57 s,
  checkout 119.02 s,
  command 0.00 s,
  exit 0.

The order was new,
new,
old,
old,
not the requested old,
new,
old,
new;
the spread between two runs of one kind (new 118 to 129 s,
old 132 to 165 s) is larger than the 3 to 36 s gap between the second new and second old run,
so these four numbers do not rank the two bases.
No base making was part of any of these four numbers.
Afterwards the separate old host root and its UTM row were removed;
only the kept base stood under `/Volumes/MacData/mvm`.

### Green check and red proofs, 2026-12-27

On a rented Beam machine from commit `4bd5f18c0ea`:
`//package/mvm/cli:build` BUILD=0,
`//package/mvm/cli:lint.types` TYPES=0,
oxlint 0 warnings and 0 errors,
OXLINT=0,
`//:buildAndTest` on the changed test files passed:
dev-tools-recipe 19 tests,
dev-tools-recipe-pins 3,
utm-base-freshness 8,
utm.unit 29,
utm-base 13,
run-commit.unit 5.

Four controls were shown red by patching the source inside the rented machine,
then rebuilding and rerunning the one test file;
each patch was restored after:

- `row.name !== UTM_BASE_DISPLAY_NAME` changed to `startsWith`:
  `deleteBaseRows removes only the exact mvm-base row` failed with
  `expected [ 'UUID-OWNER' ] to deeply equal [ 'UUID-COPY', 'UUID-OWNER' ]`.
- the `deleted.status !== 0` throw disabled:
  `deleteBaseRows refuses with UTM's answer when a delete fails` failed with
  `expected 'undefined' to include 'deleting the stale base row UUID-BASE…'`.
- the `fresh !== undefined` branch of `chooseUtmBase` disabled:
  `prefers a fresh base of this recipe over an older one` failed with
  `expected { base: { …(2) }, kind: 'stale' } to deeply equal { base: { …(2) }, kind: 'fresh' }`.
- `truncate -s` in the base build script changed to `echo no-truncate`:
  `links the qemu-img helper to UTM frameworks` failed with
  `expected 'set -e\nmkdir -p \'/Volumes/MacData/m…' to include 'truncate -s "$wanted_bytes" "$disk"'`.

### Separate recipes, base removal race and bake wait line, 2026-12-27

On a rented Beam machine from commit `bc9425c5c97`:
`//package/mvm/cli:build` BUILD=0,
`//package/mvm/cli:lint.types` TYPES=0,
oxlint 0 warnings and 0 errors,
OXLINT=0,
utm-base-freshness 9 tests,
utm-base 16 tests and utm 30 tests all passed.
No real Mac run was made because no script sent to the Mac changed:
only local hold handling,
base selection and removal changed.

Old-base removal now takes bases past a day and older bases of the kept recipe,
leaving a younger base of another recipe until its day ends.
Removal runs under the Mac's hold once the candidate list is nonempty,
and a call with nothing to remove takes no hold wait.
A machine checks its chosen base folder again under the same hold before the copy,
choosing a standing base again when it left.
A call that starts while a bake note stands waits up to four minutes on the hold
and prints a line naming the base bake and the about four minutes.

Four controls failed red when patched inside the rented machine,
then rebuilt and rerun:

- removal condition changed to `return true`:
  `removes bases of the kept recipe and bases past a day, keeping a younger base of another recipe` failed with
  `expected false to equal true` on the younger other-recipe base folder.
- hold wrapper around removal bypassed:
  `waits for the Mac hold before removing old bases, leaving them when the hold stays taken` failed with
  `expected 'REMOVED' to include 'held by another maker'`.
- `standingBaseForCopy` call in create replaced by the first base:
  `chooses a standing base again when its chosen base leaves before the copy` failed with
  `ENOENT: no such file or directory, lstat '.../host-root/base/mvm-base.utm'`.
- waiting line removed:
  `waits for another living process building here, says why and how long, and never ends it` failed with
  `expected '' to include 'waiting for the Mac's hold for up to four minutes: a base bake holds it'`.

## Linux Hyper-V base with dev tools, 2026-12-27

**Written by Claude**,
unapproved and non-final.
Measured on `x13-win` through `mvm --backend hyper-v` from this worktree.

- A fresh base made with commit `6cc04403e67` is `ubuntu-24.04-amd64-20261227T014804Z-ba9b700d17ab.vhdx`,
  its `.json` record carries the same digest `ba9b700d17ab19ffa9237c827d03f353`,
  and the old base went when no child disk named it.
- Inside the base,
  `cat /opt/mvm-dev-tools/manifest` starts with that digest;
  `git --version`,
  `node --version`,
  `pants` and the other manifest tools answered from a `run-commit` checkout folder.
- `run-commit --prefix hv --vcpus 2 --memory 2 -- 'uname -a; git log -1 --format=%h; ls package | head'`
  on the new base:
  setup 181.81 s,
  checkout 160.45 s,
  tools 0 s,
  machine create 21.36 s,
  command 0.01 s.
  The old plain-base run of the same command on 2026-12-26 had setup 144.66 s,
  checkout 120.57 s,
  tools about 24 s;
  the base now skips the recipe install,
  and the checkout time varies with the host's network.
- A `run-commit` whose command named `pants` installed the workspace dependencies (`pants --version` selected the workspace preparation),
  which took 3 min 26 s in the guest;
  the new base does not change that rule,
  which every backend shares.
  A command that names neither a package nor a pinned tool starts no workspace install.

### Follow-up, 2026-12-27 02:17

- Checks on a rented Beam machine `windows-dev-tools`:
  `//package/mvm/cli:build` printed `BUILD=0`,
  `//package/mvm/cli:lint.types` printed `TYPES=0`,
  `launcher exec -- oxlint <changed files>` printed `Found 0 warnings and 0 errors` and `OXLINT=0`,
  and the three unit test files printed `[PASS] base-image.unit.test.ts: 8 tests`,
  `[PASS] base-image-dev-tools.unit.test.ts: 5 tests`,
  `[PASS] hyper-v.unit.test.ts: 9 tests`.
- With the new controls removed on a rented machine and the package rebuilt,
  `base-image.unit.test.ts` failed with `expected true to equal false` at line 730 (old base removal)
  and `expected false to equal true` at line 833 (old base kept while a child stands),
  and `base-image-dev-tools.unit.test.ts` failed on the digest file name,
  the one-day renewal,
  the seed `poweroff` and the `-SizeBytes 50GB` script line.
- The fresh base `ubuntu-24.04-amd64-20261227T014804Z-ba9b700d17ab.vhdx`
  has a record with the same digest `ba9b700d17ab19ffa9237c827d03f353`;
  the old base was removed by the bake's own old-base step.
- Inside that base,
  from `/root/mvm-run-commit/repository`,
  `node`,
  `pnpm`,
  `pants`,
  `monochromatic-lint`,
  `cargo-nextest`,
  `cargo-shadow`,
  `cargo`,
  `rustc`,
  `rustup`,
  `git`,
  `git-lfs`,
  `podman`
  and `ssh` answered with the versions the manifest names.
- The second new-base run of the same command as the old run took:
  setup 220.48 s,
  checkout 199.00 s,
  tools 0 s.
  Checkout time varied from 160.45 s to 199.00 s across the two new runs;
  the tools step was 0 s in both because the base's manifest matched `ba9b700d17ab19ffa9237c827d03f353`.

### Fresh plain source and bake failure report, 2026-12-27 03:07

- A bake on `x13-win` made a new plain base
  `ubuntu-24.04-amd64-20261227T023406Z.vhdx` from Canonical's current cloud image
  (publisher digest matched the cached image),
  then baked the dev-tools base `ubuntu-24.04-amd64-20261227T025047Z-ba9b700d17ab.vhdx` from that plain base in 467 s.
  It removed the old tool base `...014804Z-ba9b700d17ab.vhdx`
  and kept the newest plain base.
- After that bake,
  `run-commit` on `x13-win` printed the Linux uname,
  commit `2ebcd36a` and `digest=ba9b700d17ab19ffa9237c827d03f353`;
  setup 166.23 s,
  checkout 143.76 s,
  command 0.01 s,
  machine gone in 3 s.
- Host state after the run:
  only `Win11-GPUP`,
  the newest plain base,
  the newest tool base,
  and the existing Windows base files;
  no `mvm-*` scheduled task and no test machine.
- Checks on rented `windows-dev-tools`:
  `BUILD=0`,
  `TYPES=0`,
  `OXLINT=0` with `Found 0 warnings and 0 errors`,
  `[PASS] base-image.unit.test.ts: 9 tests`,
  `[PASS] base-image-dev-tools.unit.test.ts: 6 tests`,
  `[PASS] hyper-v.unit.test.ts: 9 tests`.
- Controls cover a plain base being made when the publisher's digest differs or none stands,
  sparing the newest plain base,
  removing older plain and old tool bases,
  keeping a base of another recipe younger than a day,
  preferring a tool base of this recipe over a younger plain base,
  and the guest's EFI status file and watch/parse result.

## `run-commit` in a Windows machine, 2026-12-27

**Written by Claude**,
unapproved and non-final.
Measured on `x13-win` through `mvm --backend hyper-v` from this worktree on 2026-12-27.
One machine stood at a time:
one throwaway machine with mvm's prefix,
made with `--image windows --vcpus 2 --memory 4`,
used for every probe below,
and destroyed at 04:29:13 UTC.
Before the machine:
`mvm --backend hyper-v list` answered `no VMs found`,
and the host's `mvm` folder held `base`,
`notes` and `winapp` with an empty `notes`.
After the destroy:
`list` answered `no VMs found`,
`leftovers` named only `winapp`,
and the host's `mvm` folder and Windows base files were unchanged
(`windows-server-2025-eval-20261226T160738Z.vhdx` 7,218,397,184 bytes,
its `.json` 191 bytes,
`windows-server-2025-eval.iso` 6,014,152,704 bytes,
`windows-credentials.json` 39 bytes).
No owner machine was listed,
read or touched.
The registry value `LongPathsEnabled` was set to 1 inside the throwaway guest only,
and no restart,
sign-out or host setting was made.

### Machine and command times

- `create` at 03:59:16 UTC took 52.3 s wall:
  `making Windows Hyper-V machine` at 03:59:19.998,
  PowerShell Direct answered as the base name at 03:59:37.691,
  and answered as the renamed computer at 04:00:09.141.
- Short `exec` calls took 5.3 to 11.2 s,
  each through PowerShell Direct from the host.
- `push` of one small file took under the tool's 10 s round,
  and `pull` of a 17-byte file took 6.6 s and matched byte for byte (`hello from windows`,
  no newline).
- `destroy` at 04:29:13 took 3.9 s.
- A command that downloaded and expanded Git and Node ran past the 15 s host bound
  and the `mvm exec` call ended `host x13-win did not answer within 15000 ms`
  after 1 m 25 s of wall time.
  The guest work stopped partway:
  10 s later PortableGit was present and the Node zip was not.
  `DEFAULT_COMMAND_TIMEOUT_MS = 15_000` is in `package/mvm/cli/src/backend/hosts/ssh-command.ts`,
  and `runWindowsMachineHostScript` in `package/mvm/cli/src/backend/hyper-v/windows-machine-host-script.ts`
  passes no `deadlineMs` for `exec`.
  The probe calls after that raised the bound with `MVM_HOST_COMMAND_TIMEOUT_MS`.

### What the kept Windows base brings

One `exec` at 04:00:30 UTC listed,
for each name on the probe list,
`FOUND` with its path or `MISSING`:

- Missing:
  `git`,
  `git-lfs`,
  `node`,
  `npm`,
  `pnpm`,
  `npx`,
  `python`,
  `python3`,
  `py`,
  `rustc`,
  `cargo`,
  `cl`,
  `gcc`,
  `clang`,
  `make`,
  `cmake`,
  `pants`,
  `pwsh`,
  `sh`,
  `bash`,
  `7z`.
- Present:
  `wsl` (`C:\Windows\system32\wsl.exe`),
  `ssh`,
  `tar`,
  `curl`.
- PowerShell reported `5.1.26100.1591`,
  the OS `Microsoft Windows Server 2025 Standard Evaluation`,
  and the architecture `AMD64`.
- `C:\Program Files\Git\cmd\git.exe` and `C:\Program Files\nodejs\node.exe` were absent.

Other probes in the same machine:

- `HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem` `LongPathsEnabled` was `0`.
- `whoami /priv` listed `SeCreateSymbolicLinkPrivilege` as `Disabled` for the token,
  and `New-Item -ItemType SymbolicLink` in `C:\mvm-work` succeeded anyway,
  with `LinkType` `SymbolicLink`.
- A 480-character path failed in PowerShell with `Could not find a part of the path`.
- `Set-Content` wrote `hi` as bytes `104,105,13,10` (CRLF).
- `C:` held 8,218,521,600 bytes used and 34,591,686,656 free;
  total physical memory was 4,293,853,184 bytes.
- `Invoke-WebRequest -Method Head https://github.com` answered `200`.
- `Get-MpComputerStatus` `RealTimeProtectionEnabled` was `True`.

### Tools fetched inside the guest

- PortableGit 2.56.1.windows.2
  (`PortableGit-2.56.1.2-64-bit.7z.exe`,
  69,576,064 bytes) and Node v26.15.1 (`node-v26.15.1-win-x64.zip`)
  were fetched from their public releases inside the guest.
- The first Node download ended `curl: (56) Failure when receiving data from the peer` after 15.2 s;
  with `--retry 5 --retry-all-errors` the same download took 18,078 ms,
  and `Expand-Archive` took 8,809 ms.
- PortableGit's download and expansion both finished inside the untimed span of the first call
  (started 04:01:41 UTC,
  ended by the 15 s bound at 1 m 25 s,
  work found done at 04:03:22);
  their split times were not measured.
- `git --version` answered `git version 2.56.1.windows.2`,
  `git lfs version` answered `git-lfs/3.8.1 (GitHub; windows amd64; go 1.27.3; ...)`,
  and Node answered `v26.15.1`.
- With no system configuration asked by name,
  `git config --system --get core.autocrlf` answered `true`,
  `core.symlinks` answered `false`,
  and `core.longpaths` answered nothing with status 1.
- `usr\bin\sh.exe` and `bin\bash.exe` were present in the Git tree.

### The whole way once by hand

All in the same machine,
inside `C:\mvm-work`.

- `git init --quiet` took 103 ms.
- `git fetch --quiet --depth=1 origin 838a6eaa0ab00e2a06e4f5a0076f7b7a911a507f`
  (the pushed `origin/main` commit of the repository,
  over the public HTTPS URL) took 141,802 ms with exit 0 in the first measured call.
- `git checkout --quiet --force --detach` of that commit then took 9,902 ms and ended 128
  with `error: unable to create file ...: Filename too long` on many paths
  and `fatal: cannot create directory at '...': Filename too long`.
  The pack held 59,758 objects and 281,407 KiB.
- A second fetch call after the errors printed `From https://github.com/Aquaticats/Monochromatic`
  and took 2 m 9.687 s;
  its final exit status was not readable because PowerShell's error action
  and `Select-Object -First` ended the call 1,
  and the following `git rev-parse --verify <commit>^{commit}` answered the hash.
- A checkout of the same commit with `-c core.longpaths=true` took 172,192 ms with exit 0;
  `git rev-parse HEAD` answered the commit.
- `git status --porcelain` had 0 lines,
  and `README.md` held 0 carriage-return bytes out of its first 4,001,
  because the repository's `.gitattributes` sets `* text=auto eol=lf`.
- The longest tracked path inside the repository measured on this computer is 264 characters,
  313 with a checkout prefix;
  from this tree 27 tracked paths would exceed 260 characters inside a checkout root,
  and the longest file path seen in the Windows checkout was 287 characters.
- `node --test package/ide/app/bin/test-name-part.test.ts` in the checkout took 356 ms and printed:
  `tests 2`,
  `pass 2`,
  `fail 0`.
  That test imports only `node:assert/strict`,
  `node:test` and a relative `.ts` file,
  so it needs no dependency install.
- Node with unset `core.longpaths` and `LongPathsEnabled=0` read a 287-character tracked path
  (`fs.statSync` answered 1674 bytes).
  Windows PowerShell 5.1 `Test-Path` on the same path answered `False`
  before and after setting `LongPathsEnabled` to 1 in the same session,
  without a restart.
- With `core.symlinks=false` the index's symbolic-link entry
  `package/async-prompt/cli/src/keeping_results_for_a_prompt/uses/knowing_the_operating_system`
  checked out as a regular file of 34 bytes holding the target path.
  After removing it and running `git -c core.symlinks=true checkout --quiet --force -- <path>`,
  the entry was a real link with `LinkType` `SymbolicLink`,
  exit 0.
  A whole-tree checkout with `-c core.symlinks=true` in one call did not finish
  within the 6 m 40 s the outer command allowed:
  the git process was gone afterwards with 4 changed entries in `git status`
  and `HEAD` unchanged,
  so that tree state was not used for the measurements above.

### What the shared guest script keeps and what Windows needs

Read from:
`package/mvm/cli/src/backend/run-commit/commit-checkout.ts`,
`run-commit-phase-scripts.ts`,
`run-commit-core.ts`,
`package/mvm/cli/src/backend/hyper-v/run-commit-port.ts`,
`package/mvm/cli/src/backend/host-run-commit/port.ts`.

- The Linux script reaches the machine as `sh -c <script>` (`run-commit-guest-phases.ts`).
  Neither `sh` nor `sudo` exists in the base;
  Git's `sh.exe` exists only after Git is installed.
- The script's Linux-only pieces are:
  `set -eu` POSIX quoting,
  `flock --nonblock`,
  `chown --recursive`,
  `mount --bind` of a fresh `/tmp` (a kept-template provider only),
  `/proc/uptime` metrics,
  the `xargs --null ... sh -c` line clearing ignored files,
  and reading the command status from a file.
- The Hyper-V port keeps no template:
  `createTemplate`,
  `listTemplates` and `removeTemplate` do nothing
  (`host-run-commit/port.ts`),
  so the lock,
  the fresh temporary folder,
  the ignored-file clearing and the template metrics never have a later run to protect on Hyper-V.
- The Windows `exec` path (`machine-command.ts`,
  `windows-machine-host.ts`) captures both streams and the exit code and prints them after the command ends;
  it does not stream output while the command runs,
  and has no separate `connection-lost` outcome.
- Windows `streamCommand` on hyper-v would call `sh -c`,
  which the base lacks,
  and the `sudo --non-interactive --` prefix of `hyper-v/run-commit-port.ts` would be the first word.

### The shell a person's command runs in

How `exec` builds the command (read from:
`windows-machine-scripts.ts`,
`windowsMachineCommandBody`):
one word after `--` is the whole line passed to `powershell.exe -NoProfile -NonInteractive -EncodedCommand`;
several words become `& 'word' 'word' ...` with each word PowerShell single-quoted;
a line matching `cmd(.exe)? ...` becomes `& 'cmd.exe' '/c' '<rest>'`;
the process exits with `$LASTEXITCODE` when set,
and 1 when the body throws.

Each case ran once in the throwaway machine;
values are what the guest printed.

- **PowerShell,
  one word** (5.8 s):
  `-- 'Write-Output "spaces: two words"; Write-Output "percent: 50%"; Write-Output "dollar-literal: `$HOME";
  Write-Output "dollar-value-length: $($env:COMPUTERNAME.Length -gt 0)";
  exit 7'` printed `spaces:
  two words`, `percent:
  50%`, `dollar-literal: $HOME`, `dollar-value-length:
  True`,
  and `mvm` exited 7. PowerShell parsed the line: `$NAME` expanded, a backtick escaped the dollar sign,
  and `%` stayed literal.
- **PowerShell,
  several words to a native program** (7.1 s):
  `-- node.exe -e 'console.log(JSON.stringify(process.argv.slice(1)))' 'two words' '50%' '$HOME' "it's" 'a"b' 'semi;colon'`
  printed `["two words","50%","$HOME","it's","ab semi;colon"]`.
  A second call (5.3 s) with words `a"b`,
  `x;y`,
  `it's`,
  `semi;colon` printed `["ab x;y it's semi;colon"]`.
  The same Node command on this computer answered `["/usr/bin/node","a\"b","x;y","it's","semi;colon"]`.
  So spaces,
  `$`,
  `%`,
  `;` and a single quote arrived unchanged,
  while an embedded double quote in one word was dropped and the rest of the arguments
  came as one word (Windows PowerShell 5.1's native argument passing).
- **PowerShell,
  native exit status** (5.4 s):
  `-- node.exe -e 'process.exit(7)'` gave `mvm` exit 7.
- **`cmd /c`,
  one word** (5.9 s):
  `-- 'cmd /c echo cmd_percent_%COMPUTERNAME% & echo cmd_quoted_"a b" & exit /b 7'`
  printed `cmd_percent_<the guest's computer name>`,
  `cmd_quoted_"a b"`,
  and `mvm` exited 7.
- **Git's `sh`,
  script file,
  several words** (5.7 s),
  after `push` of the script:
  `-- 'C:\mvm-work\git\bin\sh.exe' 'C:\mvm-work\probe.sh' 'two words' '50%' '$HOME' "it's"` printed `argc=4`,
  `arg=two words`,
  `arg=50%`,
  `arg=$HOME`,
  `arg=its`,
  plus the script's own `percent=50%`,
  `single=it's`,
  `spaces=two words`,
  `dollar-literal=$HOME`,
  and `mvm` exited 7.
  The apostrophe in `it's` was lost before `sh.exe` saw it.
- **Git's `sh -c`,
  word as PowerShell code** (5.5 s):
  `-- '& C:\mvm-work\git\bin\sh.exe -c "printf ...; exit 7"'`
  printed the readings without newlines (`spaces=anbnpercent=50%n...`) and exited 7:
  PowerShell 5.1 dropped the double quotes before `sh` read its format string.
- **Git's `sh -c`,
  several words** (5.5 s) ended with only `spaces=an` and exit 0 for the same reason.
- A missing transient failure:
  one `exec` call ended after 3.8 s with
  `New-PSSession : ... The Hyper-V socket target process has ended` and status 1;
  the same call 13 s later answered normally.
  Its cause was not investigated.
- `pwsh` was absent,
  so PowerShell 7's argument passing was not tried.

### What has to be baked in, and what a run does without it

- Without tools in the base:
  a run fetches and expands Git and Node inside the guest before its checkout
  (18.1 s + 8.8 s for Node;
  PortableGit inside an untimed span up to 85 s),
  sets `core.longpaths=true` and `core.symlinks=true` itself if links must be real,
  and fails its checkout on 27 paths if it does not.
- With Git,
  Git LFS,
  Node and `pnpm` in the base,
  the measured fetched-checkout steps still took 141.8 s (fetch) and 172.2 s (checkout) on 2 vCPUs,
  so tools alone do not bring the command's start under one or two minutes.
- Not measured:
  the time with those tools baked in,
  the effect of a Defender exclusion or a warm repository cache in the base,
  a run with `pnpm install` on Windows,
  and PowerShell 7 with double quotes in words.

## Windows Hyper-V `exec` streams, has no command limit and hands words over, 2026-12-27

**Written by Claude**,
unapproved and non-final.
Measured on `x13-win` through `mvm --backend hyper-v` from this worktree on 2026-12-27.
One throwaway Windows machine made through mvm with `--image windows --vcpus 2 --memory 4`
stood while the probes ran and was destroyed at 05:23:24 UTC.
Before the machine,
`mvm --backend hyper-v list --host x13-win` answered `no VMs found`,
and the host's `mvm` folder held `base`,
`notes` and `winapp`.
After the destroy,
the same list answered `no VMs found`,
`leftovers` named only `winapp`,
and the host's `mvm` folder held the same three entries.
No machine of the owner,
no setting and no other folder was touched.

### What was wrong and why the 15 s bound arrived late

- `windowsMachineExec` called `runWindowsMachineHostScript` without `deadlineMs`,
  so `runOnHost` used `DEFAULT_COMMAND_TIMEOUT_MS` (15 000 ms) from `package/mvm/cli/src/backend/hosts/ssh-command.ts`
  as the bound of the whole command.
- The 1 min 25 s wall time of the earlier failure had the 15 s bound as one term.
  The call's ssh client had opened the kept connection with `ControlPersist=60`;
  when the bound sent `SIGKILL` to the ssh client,
  the master process kept the call's output pipes open up to 60 s,
  and `runCommandKeepingItsOutput` waited for those pipes to close before the error could return.
  The host calls before the exec script (marker read,
  base write,
  script upload) and the cleanup after it added the rest.
  On this run a signal that killed the ssh client left the same wait open past
  60 s until the local stream ends were destroyed;
  after the fix the same interrupt returned in 4.6 s.
- Both streams were captured into memory and came back only after the command ended.
  On this run both streams travel as base64 progress lines from the guest through
  PowerShell Direct and the host PowerShell to the kept SSH session,
  and mvm decodes each chunk into the caller's stream as it arrives.
- Several words after `--` went through PowerShell 5.1's native argument builder,
  which does not escape a double quote or a backslash before the closing quote
  and drops an empty argument.
  A word with a double quote merged with the next word,
  and an empty word was not seen by the program.
- A transient `New-PSSession` failure saying `The Hyper-V socket target process has ended` happened before the command
  started.
  mvm now tries the whole attempt once more only when no `S <pid>` line arrived,
  so a command that had started is never run twice.

### Measured on the real machine

- A 90 s command,
  one line every 10 s:
  a PowerShell line printed line 1 at 05:04:42 UTC and line 9 at 05:06:02 UTC,
  slept another 10 s and printed `done` at 05:06:12 UTC.
  Each line arrived at this computer in the same second it was printed
  (times:
  05:04:42,
  05:04:52,
  05:05:02,
  05:05:12,
  05:05:22,
  05:05:32,
  05:05:42,
  05:05:52,
  05:06:02 and 05:06:12 for `done`).
  The call exited 0 and was not cut off at 15 s.
- Words handed over unchanged:
  a tiny native probe compiled inside the machine from pushed C# source printed its `argv` as base64.
  Running it with words `two words`,
  `50%`,
  `$HOME`,
  `it's`,
  `a"b`,
  `trail\` and an empty word gave 7 arguments whose decoded values were exactly those words,
  including the embedded double quote,
  the trailing backslash and the empty word.
  The probe files stood under a folder named `mvm-` in the guest.
- Exit status:
  `mvm exec` with one PowerShell word `exit 7` exited 7,
  and with several words `cmd.exe /c 'exit 7'` exited 7.
- Standard input:
  `mvm exec --stdin` with two piped lines printed `got=hello stdin line|second|`.
- Bytes,
  UTF-8 and a long line:
  one word wrote a 20 000-character line ending in `ü`,
  a short `ü` line and stderr `err ü`.
  The captured stdout held 20 014 bytes,
  20 000 `x` characters and `ü`,
  and stderr was `err ü\r\n`.
- Ctrl-C:
  a line wrote `started` to a guest file,
  printed a tick each second and wrote `ended` after 120 ticks.
  A SIGINT sent to the mvm process at 05:21:50 UTC made mvm exit 130;
  reading the guest file afterwards gave `started`,
  never `ended`,
  so the command ended in the machine.
- One connect attempt per test:
  one session-open failure before start was retried once and the command ran once;
  a failure after the `S <pid>` line reported that the result was unknown and the stand-in saw one run.
- The stand-in host:
  the controls for stream arrival,
  no command deadline,
  word quoting,
  one retry only before start,
  unknown result after start,
  startup bound and interrupt cleanup all run against the shared ssh stand-in
  in `src/backend/hyper-v/windows-machine.unit.test.ts`.

## Desktop macOS player tests in a fresh machine under UTM on the Mac

**Written by Claude**,
2027-01-01,
unapproved and non-final.
The owner accepted none of this section.
It answers whether the `macos-arm64` job of `.github/workflows/music-player-tests-on-windows-and-mac.yml`
runs in a fresh macOS machine that `mvm --backend utm` makes on the Mac.
**The answer is yes**,
with 3 GiB of memory and Apple's Command Line Tools,
after also installing CMake on the guest.
That is well below the 6 processors and 16 GB of the last good build.

`<mac-host>` stands for the Mac's SSH alias,
left out of this page.
`mvm --backend utm list` before the trial printed `no VMs found`.
The kept base was macOS 27.3.1 (build 26C91) on arm64,
with 4 processors,
3 GiB of memory and a 55 GiB root disk,
of which 29 GiB was free before setup.
Every claim below rests on a real invocation in one machine,
except where a stand-in or source line is named.

### Memory the Mac granted

`mvm --backend utm --host <mac-host> create <name> --image macos --memory 6 --vcpus 4 --delete-after 3h`
was refused in 6.2 s,
6 GiB being more than half of the 7.7 GiB programs could have:

> `mvm: host <mac-host> has 7.7 GiB of memory programs could have;`
> `a machine asking for 6.0 GiB would take more than half of it, so it is not made`

The same command with `--memory 4` was refused in 5.9 s with the same line naming `4.0 GiB`.
The same command with `--memory 3` made the machine in 20.5 s
and set its `--delete-after` deadline three hours ahead.
No command waited on a dialog.

Right after create,
before any install or test,
the 3 GiB guest already reported:

- `PhysMem: 2921M used (660M wired, 550M compressor), 139M unused.`
- `sysctl vm.swapusage`:
  `total = 1024.00M  used = 320.38M  free = 703.62M`.

So the baseline alone used about 2.9 GiB of 3 GiB and 320 MiB of swap.

### What a fresh macOS machine had

- `sw_vers`:
  `ProductName: macOS`,
  `ProductVersion: 27.3.1`,
  `BuildVersion: 26C91`.
- `uname -m`:
  `arm64`;
  `hw.ncpu`:
  4;
  `hw.memsize`:
  `3221225472` (3 GiB).
- `xcode-select --print-path` exited 2 with `xcode-select: error: Unable to get active developer directory.`
- `xcrun --show-sdk-version` exited 1 with the same missing developer directory.
- `cc`,
  `git`,
  `make` and `python3` exist as `/usr/bin` stubs but answered
  `xcode-select: note: No developer tools were found, requesting install.`
- `/usr/bin/hdiutil` exists;
  its `--version` printed usage because that is not a verb.
- `/usr/bin/curl` answered `curl 8.14.1` with LibreSSL.
- `node` was missing:
  `zsh:1: command not found: node`.
- `df -h /`:
  55 GiB size,
  29 GiB available.

### What had to be installed

- Apple Command Line Tools inside the guest,
  with no Apple account.
  After `touch /tmp/.com.apple.dt.CommandLineTools.installondemand.in-progress`,
  `softwareupdate --list` printed `Label: Command Line Tools for Xcode 27.3-27.3` with `Size: 525423KiB`.
  `sudo softwareupdate --install "Command Line Tools for Xcode 27.3-27.3" --agree-to-license` took 2m37.3 s.
  After it,
  `xcode-select --print-path` printed `/Library/Developer/CommandLineTools`,
  `xcrun --show-sdk-version` printed `27.3`,
  `cc --version` printed `Apple clang version 21.0.0 (clang-2100.5.3.3)`,
  and `git --version` printed `git version 2.54.0 (Apple Git-157)`.
  Free space on `/` was then 25 GiB.
- Node 26.15.1,
  because the fresh machine had none.
  The pinned archive from `chromapm.lock.json` was downloaded and its SHA-256 matched the lock in 25.5 s (56 MB).
  The job's own `pants-setup` `node` step then installed the same pinned Node
  into its runner temporary folder in 25.4 s.
- rustup 1.29.4,
  because the fresh machine had none:
  the official `aarch64-apple-darwin` `rustup-init` was downloaded in 18.1 s (11 MB).
  The job's `install-toolchain` step then installed
  `nightly-2026-12-31` (`rustc 1.103.0-nightly (528ecff3e 2026-12-30)`) for `aarch64-apple-darwin` in 17.8 s.
- Pants 2.34.0 through the job's `pants-setup` `pants` step in 22.1 s.
- cargo-nextest 0.9.155 through the job's `install-macos-nextest` step in 7.0 s.
- CMake 4.5.2,
  because the fresh machine had none.
  The official universal macOS tarball (89 MB) was unpacked in 6.9 s.
  It was missing only when the packages step built `opusic-sys` (below).
- The whole of Xcode was not installed and was not needed:
  with the Command Line Tools alone,
  the compiler,
  SDK and every job step worked.

### Repository and job steps

A shallow clone of `main` from GitHub at `7a67e324290f` took 1m29.2 s.
The job's steps then ran in this order:

- `pants-setup` `versions`:
  23.7 s,
  printing `node 26.15.1, pnpm 12.31.0`.
- `pants-setup` `node`:
  25.4 s,
  checking the lock's SHA-256.
- `pants-setup` `pants`:
  22.1 s,
  checking the lock's SHA-256.
- `music-player-desktop-action.ts install-toolchain`:
  17.8 s.
- `music-player-desktop-action.ts install-macos-nextest`:
  7.0 s.
- Desktop app tests in `package/music-player/desktop-app`:
  `cargo nextest run --locked --target "$TARGET" --no-fail-fast`,
  with `TARGET=aarch64-apple-darwin`,
  `SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types`,
  `MACOSX_DEPLOYMENT_TARGET=11.0`,
  `SLINT_EMIT_DEBUG_INFO=1`,
  `CARGO_INCREMENTAL=0`,
  `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_TERM_COLOR=always`:
  9m25.3 s wall.
  Cargo reported `Finished test profile [unoptimized] target(s) in 4m 31s`.
  Nextest reported `Summary [274.429s] 2604 tests run: 2604 passed (1 slow), 17 skipped`,
  so no app test failed.
- Package tests,
  `music-player-desktop-action.ts test-app-packages`:
  the first run took 3m21.8 s and 23 of 24 packages passed.
  `monochromatic-audio-decode (package/audio-decode/core-rust)` failed with
  `error: failed to run custom build command for opusic-sys v0.7.9`
  and the build script's first cause `failed to execute command: No such file or directory (os error 2)`
  with `is cmake not installed?`.
  That is the machine (the fresh guest had no CMake),
  not the program.
  After CMake 4.5.2 was installed,
  the second run took 3m36.3 s,
  all 24 packages passed,
  and nextest summed to 1139 passed and 13 skipped,
  printing `every package the desktop app is built from passed its tests on aarch64-apple-darwin`.
  The second run reused the target directory built by the first.
- Clippy,
  `rustup component add clippy` then `cargo clippy --locked --target "$TARGET" --all-targets -- -D warnings`:
  1m4.2 s,
  exit 0 with no warning.
- `test ! -e "$HOME/Library/Application Support/dev.monochromatic.musicplayer"`:
  exit 0 after the tests and Clippy.

### Memory, swap and disk

The sampler recorded five-second samples through the run.

- Peak memory used was `PhysMem: 3027M used` at 01:22:39 UTC,
  out of 3072M,
  during the package tests.
  The desktop app test step reached 3010M used at 01:15:04 UTC.
- Peak swap used was `used = 2925M` with `total = 3072.00M` at 01:15:25 UTC,
  during the desktop app compile.
  macOS grew swap from 1024M to 3072M during the run.
- Free space on `/` was 14 GiB after all builds and Clippy.
- The guest was started without a window;
  no test failed for lack of a window session.

### End and what was not run

`mvm --backend utm --host <mac-host> destroy <name>` answered after 17.5 s,
before its three-hour deadline,
and `mvm --backend utm --host <mac-host> list` then printed `no VMs found`.
The measured steps above sum to 24m51s,
and the visit from the first refused create at 00:59:44 UTC to the destroy after 01:29:37 UTC took about 31 minutes.

Not run or not checked:

- The `actions/cache` restore,
  prune and save steps,
  because there is no GitHub Actions runner here and a fresh machine has no cache.
- The Windows job of the workflow.
- The package tests from a cold target directory with CMake already installed:
  the first cold run stopped at the second package for missing CMake,
  and the passing run reused its artifacts.
- A machine with more than 3 GiB:
  4 GiB and 6 GiB were refused by the Mac.
- Waiting for the three-hour `--delete-after` deadline,
  because the machine was destroyed manually first.
- Any workflow change,
  music player code change or GitHub setting.
