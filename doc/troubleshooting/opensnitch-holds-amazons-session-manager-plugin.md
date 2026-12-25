# OpenSnitch 1.9.0 holds Amazon's `session-manager-plugin`, and `ssh` through it ends with "timed out during banner exchange"

## Symptom

`mvm --backend aws exec` makes its machine and then ends with `ssh`'s
"timed out during banner exchange".
The machine itself is well.
On this computer the connections of `session-manager-plugin` to port 443 stay in `SYN-SENT`.

## Root cause

`aws ssm start-session` starts a second program,
`session-manager-plugin`,
which makes the connection to `ssmmessages.<region>.amazonaws.com`.
OpenSnitch asks before a program without a rule connects,
and a prompt that nobody answers becomes a refusal.
`ssh` waits for the other side's first line all that while and then gives up,
so its message names neither the firewall nor the program.

`/var/log/opensnitchd.log` says it:

```text
# /var/log/opensnitchd.log, 2026-12-25
Added new rule: deny if process.path is '…/sessionmanagerplugin/bin/session-manager-plugin'
```

It stood there eight times within five minutes,
once for each try,
at night,
with nobody at the screen.

## Verification

- OpenSnitch 1.9.0,
  `session-manager-plugin` 1.2.936.0 from Amazon's own package for Ubuntu.
- Everything before this step had worked on the real account in the same run:
  roles,
  group,
  template,
  machine,
  its end by schedule.
- Not yet seen when this was written:
  a session passing under the rule.

## Verified workarounds

- [An allow rule][rule] installed as `/etc/opensnitchd/rules/000-allow-session-manager-plugin-to-amazon.json`,
  root-owned,
  mode `600`.
  It lets this program reach `*.amazonaws.com` on port 443,
  from an agent's scratch folder for it,
  from the toolchain folder of `chromapm` and from where Amazon's packages put it.
  Tradeoff:
  a program of that name at one of those places may reach anybody's service at Amazon.
  To remove it,
  delete that one file with `sudo`.

## What does not work

- Allowing `/usr/bin/aws` alone:
  the connection is made by the plugin.
- A longer `ConnectTimeout` of `ssh`:
  the refusal comes from here,
  not from a slow machine.

## Upstream filing decision

Nothing to file.
OpenSnitch asked as it is configured to.

[rule]: opensnitch-session-manager-plugin-to-amazon-rule.json
