# Windows OpenSSH server on a custom port: connections time out because no firewall rule covers the port

## Symptom

From another machine on the same local network:

- The Windows machine resolves and answers address resolution (ARP).
- `ssh` to it ends with `Connection timed out`.
- `Get-Service sshd` shows `Running`.
- `Get-NetTCPConnection -LocalPort 22 -State Listen` finds nothing.
- `Get-NetFirewallRule -Name *OpenSSH*` prints nothing.

## Root cause

The server listened on a port other than the default (the `Port` line of
`%ProgramData%\ssh\sshd_config`),
and no inbound firewall rule allowed that port.

Microsoft's [OpenSSH install guide](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_install_firstuse)
says the rule it creates,
`OpenSSH-Server-In-TCP`,
allows inbound traffic on port 22.
That sentence sits inside a tab of the page,
so a text-fragment link does not scroll to it.

Why that machine had no OpenSSH rule at all is not known:
the server ran from `C:\Program Files\OpenSSH\`,
and how it was installed was not checked.

## Verification

Observed on 2026-12-21,
with the client on CachyOS;
the server's OpenSSH version was not recorded.

Before the rule,
`ssh -p <port>` timed out.
After the rule,
with nothing else changed,
the server presented its host key,
and after the public key was authorized,
a command ran over SSH.

```powershell
# Windows, administrator PowerShell: find the port sshd listens on
$s = Get-CimInstance Win32_Service -Filter "Name='sshd'"
Get-NetTCPConnection -State Listen | Where-Object OwningProcess -eq $s.ProcessId
Select-String -Path "$env:ProgramData\ssh\sshd_config" -Pattern '^\s*(Port|ListenAddress)'
```

## Verified workaround

```powershell
# Windows, administrator PowerShell: replace <port>
New-NetFirewallRule -Name 'OpenSSH-Server-In-TCP-custom-port' -DisplayName 'OpenSSH Server (sshd) custom port' `
  -Direction Inbound -Protocol TCP -LocalPort <port> -Action Allow -Profile Private -RemoteAddress LocalSubnet
```

Tradeoffs:
it works only from the same subnet and while the network is marked Private,
and every device on that subnet can reach the port.

Key login for an administrator account also needs the public key in
`%ProgramData%\ssh\administrators_authorized_keys`,
restricted to administrators and `SYSTEM`,
as [Microsoft's key management guide](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_keymanagement)
describes.

## What does not work

- Enabling IVPN's LAN traffic options:
  they were already enabled,
  so the VPN's firewall was not the block.
- Connecting to port 22:
  nothing listened there.

## Upstream filing decision

Nothing to file:
an unopened custom port is local configuration,
not a defect in OpenSSH or Windows.
No duplicate or trust-list search was run,
since there is no draft.
