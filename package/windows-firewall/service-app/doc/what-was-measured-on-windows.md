# What was measured on Windows and how to measure it again

Numbers and behaviors of Windows that `wfwc` relies on,
each shown on a throwaway Windows Server 2025 machine on 2026-12-22 and 2026-12-23.

## A machine to try it on

The firewall of a PC in use is no place for trials.
[`mvm`](../../../mvm/cli/README.md) starts a throwaway Windows in about ten seconds:

```sh
# repository root; mvm stands for node package/mvm/cli/src/cli.ts
mvm --backend libvirt create --memory 4 --image windows <name>
mvm --backend libvirt push <name> <file here> 'C:\<file there>'
mvm --backend libvirt exec <name> '<PowerShell>'
mvm --backend libvirt destroy <name>
```

The image `windows-desktop` has a signed-in desktop,
with the window of `wfwc` and the permission window of Windows,
and `mvm screenshot` takes a picture of it.

- The firewall is off at first:
  `Set-NetFirewallProfile -All -Enabled True`.
- Programs may go out,
  as on every PC:
  `Set-NetFirewallProfile -All -DefaultOutboundAction Block` stops them.
- Windows takes the network for a public one,
  and an opened port is for a home network:
  `Set-NetConnectionProfile -NetworkCategory Private`.
- A visitor from outside comes through QEMU,
  with `hostfwd_add tcp:127.0.0.1:<port>-10.0.2.15:<port>` in the monitor of the guest.

### A guest without a network card

Without one a program fails before Windows asks its firewall,
so nothing is refused and `wfwc` has nothing to show.
Windows brings a pretend card,
which this script adds.
The first five seconds afterwards still fail with "Host unreachable".
Then every attempt is refused and reported as on a real network,
and an allowed program gets out and waits for an answer that never comes.

```powershell
# run in the guest as an administrator
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class PretendCard {
  [StructLayout(LayoutKind.Sequential)] public struct Info { public int Size; public Guid Class; public uint Instance; public IntPtr Reserved; }
  [DllImport("setupapi.dll", SetLastError = true)] static extern IntPtr SetupDiCreateDeviceInfoList(ref Guid c, IntPtr w);
  [DllImport("setupapi.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool SetupDiCreateDeviceInfoW(IntPtr s, string n, ref Guid c, string d, IntPtr w, int f, ref Info i);
  [DllImport("setupapi.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool SetupDiSetDeviceRegistryPropertyW(IntPtr s, ref Info i, int p, byte[] b, int l);
  [DllImport("setupapi.dll", SetLastError = true)] static extern bool SetupDiCallClassInstaller(int f, IntPtr s, ref Info i);
  [DllImport("newdev.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool UpdateDriverForPlugAndPlayDevicesW(IntPtr w, string h, string inf, int f, out bool r);
  static void Must(bool ok, string what) { if (!ok) throw new Exception(what + ": " + new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error()).Message); }
  public static void Add() {
    Guid net = new Guid("4d36e972-e325-11ce-bfc1-08002be10318");
    IntPtr set = SetupDiCreateDeviceInfoList(ref net, IntPtr.Zero);
    Info info = new Info(); info.Size = Marshal.SizeOf(typeof(Info));
    Must(SetupDiCreateDeviceInfoW(set, "Net", ref net, null, IntPtr.Zero, 1, ref info), "create");
    byte[] id = System.Text.Encoding.Unicode.GetBytes("*msloop\0\0");
    Must(SetupDiSetDeviceRegistryPropertyW(set, ref info, 1, id, id.Length), "id");
    Must(SetupDiCallClassInstaller(0x19, set, ref info), "register");
    bool restart;
    Must(UpdateDriverForPlugAndPlayDevicesW(IntPtr.Zero, "*msloop", Environment.ExpandEnvironmentVariables("%WINDIR%\\INF\\netloop.inf"), 1, out restart), "driver");
  }
}
'@
[PretendCard]::Add()
$t = Get-Date
do { Start-Sleep -Milliseconds 300; $card = Get-NetAdapter -IncludeHidden -ErrorAction SilentlyContinue | Where-Object InterfaceDescription -match 'KM-TEST' } until ($card -or ((Get-Date) - $t).TotalSeconds -gt 30)
New-NetIPAddress -InterfaceIndex $card.ifIndex -IPAddress 192.168.1.20 -PrefixLength 24 -DefaultGateway 192.168.1.1 | Out-Null
New-NetNeighbor -InterfaceIndex $card.ifIndex -IPAddress 192.168.1.1 -LinkLayerAddress 02-00-00-00-00-01 -State Permanent | Out-Null
```

### What not to change

Changing the rights on `C:\` to get past a refusal hides a fault.
Three trials did,
and the service then refused to start on an ordinary PC,
where two rights that Windows itself sets on `C:\` looked like a danger.

## Speed

With about 2000 rules in Windows Firewall:

- Reading all rules takes 61 ms and adding one about 3 ms.
- Removing one through the interface takes 100 ms,
  while `netsh advfirewall firewall delete rule name=<name>` removes 266 of one name in 0.6 s.
  So all rules of one decision share a name.
- Blocking a folder with 266 programs takes 1.2 s,
  and undoing it 1.7 s.
- Searching `C:\Windows` for programs takes about 0.5 s.
- A new or deleted rule counts for the next connection:
  72 of 72 tries.

The service:

- With 49 folders holding 2009 programs it uses 0.25 percent of one processor core while idle.
- It answers 0.7 to 0.8 s after its start,
  in five starts with 1302 refusals of that day in the log of Windows,
  and lists every program among the 1000 newest at once.
  Two things keep it that fast:
  comparing two paths makes no copies of them,
  and a refusal is held against all decisions together and not against one after the other.
- The Windows speed test `package/windows-firewall/service-app/tests/how_fast_the_wfwc_service_answers.rs`
  starts a copied `wfwc-svc run` from a trusted folder under Program Files
  until it answers its first `ReadState` question,
  and holds it to 18.0255 times the processor cycles of an empty Rust program.
  Five measurements on GitHub's `windows-latest` runner (run `51879793218`) gave ratios
  12.017,
  11.770,
  11.533,
  11.737 and 11.581,
  with control spreads 1.004,
  1.018,
  1.020,
  1.015 and 1.013.
  The bound is one and a half times the highest ratio,
  12.017.
- A program of 500 MB seen for the first time takes about 12 s to check.
  Others are answered within 0.12 s meanwhile.

The window that asks:

- It opens in under 0.1 s and uses 19 MB.
- Windows reports a refused connection between 1005 and 1364 ms after the attempt,
  in twelve tries,
  so the window appears a little more than a second after a program was stopped.

Taking over an older `wfwc` with 49 folders and 2013 rules:

- The numbers for the offer take under a second,
  taking over 80 to 95 s,
  and going back 10 to 25 s.
- A program the older version blocked never got out meanwhile,
  in 1933 tries during three take-overs and three ways back.

### What the service uses while nothing happens

With `C:\Windows\System32`,
a small folder,
`explorer.exe` and a program with a version in its path decided on,
the service used 60 percent of one processor core over seven minutes until 2026-12-23,
because each change of any file started a search of the whole folder.
Since then only the changed place is looked at,
and it uses 0.2 percent.
On the Windows 11 PC described next it had been 23 percent.
When 300 programs arrive in such a folder within a minute,
all have their rules two seconds after the last one,
and the service uses 5 seconds of processor time for them,
where it used 54 before.
To measure it again,
compare `TotalProcessorTime` of `wfwc-svc` at two moments,
and write a line into a file below `System32` every five seconds in between.

In five such trials the event log once said that a question window had stood for its five-minute limit,
although a window closes itself after 30 seconds.
Nobody has found out why;
turning the screen off is not the reason.

## On a Windows 11 PC in use

The finished `wfwc` took the place of the first one on such a PC on 2026-12-23,
with 49 folders,
6 single programs and 1970 rules.
All of them were kept,
except three rules that are tied to services of Windows and stayed as they were.
It took less than three minutes.
No alarm of Microsoft Defender named `wfwc`.

Three things were there that no test machine had:

- A VPN pings the PC every few seconds,
  and Windows refuses each ping in the name of `System`.
- Under `WindowsApps` lie empty files such as `winget.exe` that stand for apps from the Store.
  They cannot be opened.
- Decisions about programs and folders that were uninstalled or moved long ago.

The build that searches only what changed took the place of that one on the same PC on 2026-12-24.
It took 2 seconds and kept all 67 decisions and all 1994 rules.
Before,
the service had used 30473 s of processor time in 74143 s,
41 percent of one core.
After,
it used 8.6 s in 420 s,
2 percent,
with 28 to 30 MB of memory.
In four of those seven minutes it used less than 0.25 s each;
the rest is the first search after the start and the full check every five minutes,
which took 3.4 s for 58 folders.

## What Windows does

- `BootId` under
  `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters`
  grows by one with each start and does not change when the clock is moved.
  "Until the PC restarts" is recognised by it.
- A refusal names the program by its real path,
  also when it was started through a link.
- A rule whose program is `System` works and Windows stores `System` as its program.
  With an outgoing allow rule for `System`,
  `nbtstat -a NOBODY` made 0 refusals of System in 5 s,
  and after deleting the rule it made 18 in 5 s.
  Refusals of System are listed without a path and never open a pop-up question.
  Measured on a throwaway Windows Server 2025 machine on 2026-12-23.
- Microsoft Defender raised no alarm about the three programs in any trial.

## What nobody has tried

- A shutdown with fast startup,
  which Windows does not treat as a full restart.
- A real finger on a touch screen.
- Signing out of Windows while an older `wfwc` is being taken over.
- A service that needs longer than 20 s to start.
