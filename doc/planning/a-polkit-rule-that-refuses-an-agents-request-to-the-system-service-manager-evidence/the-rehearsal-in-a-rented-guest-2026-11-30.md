# The rehearsal of 2026-11-30 in a rented guest

Status:
a record of what one round ran,
unapproved and non-final.
The owner declares completion.

It answers the second gate read's four blocking findings by measuring what the page had only read,
on a session polkit takes as local and active.
The page it revises is `../a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`.

## What machine, and what it ran

One `b3-8-flex` instance in the one OVHcloud project,
made and destroyed by this round,
under the standing yes of `doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`
("A standing yes for billed runs,
2026-11-28").
Two machines were used in all:
the first was powered off by a request the rehearsal deliberately made,
and was destroyed and replaced;
the second was destroyed when the rehearsal ended.

Versions,
against this machine's:

- polkit:
  this machine `128-1.1`,
  the guest `127-2ubuntu1` (`pkaction --version` answers 127);
- systemd:
  this machine `262.2-1`,
  the guest `259` (`259.5-0ubuntu3.4`);
- distribution:
  CachyOS here,
  Ubuntu 26.04 LTS there;
- kernel there:
  `7.0.0-28-generic`.

Nothing on this machine was asked of polkit,
the system service manager or the login manager.
The host side read `/proc`,
the installed policy files,
the guard's sources,
unit files and `git`.

## The session, and how it was made

The account's own console login,
made the way `logind.conf(5)`,
`loginctl(1)` and `pam_systemd(8)` describe it:
a drop-in for `getty@tty1.service` autologs the account in
(`ExecStart=-/sbin/agetty --autologin <the account> --noclear %I $TERM`),
so `login` and `pam_systemd` make a real session on the virtual console with no password typed,
and a second getty does the same for a second account on `tty2`.

`loginctl show-session` then read:

```text
Id=61
User=1000
Seat=seat0
TTY=tty1
Remote=no
Type=tty
Class=user
Active=yes
State=active
```

and `/run/systemd/users/1000` held `DISPLAY=61`,
which is the field polkit's own session fallback reads.
The second boot's session read the same shape,
as id 2.
Every probe ran in a unit started by the account's own user manager,
`systemd-run --user --unit=pi-... --slice=app.slice`,
so its control group was `/user.slice/user-1000.slice/user@1000.service/app.slice/pi-....service`,
which is the shape of a run's unit,
and the setup log's `session.log` records the sessions of every arm.

## The arms

Each arm is one configuration,
and each was read from `pkcheck`'s exit status,
from what happened to the machine,
and from the ordinary work a run does.

- `probe-control-2.log`:
  no rule at all,
  the baseline.
- `probe-page-2.log`:
  the page's earlier rule and helper,
  hashed `9d5a27a4...` and `4a64950e...`,
  which are the hashes the earlier round's log gives.
- `probe-mended-2.log`:
  the rule and helper this page now carries,
  hashed `c20e6c37...` and `aad829f1...`.
- `routes.log`:
  one line before and one after each power route,
  each carrying the guest's boot id,
  so a route that powered the machine off leaves a start with no result.
- `probe-closed-bus.log`:
  the same unit with `--property=InaccessiblePaths=/run/dbus/system_bus_socket`.
- `mask-read.log.txt` and the unit journal:
  what `/run/dbus` holds inside that unit at the guest's systemd 259.
- `helper-verdicts.log`:
  both helpers,
  by hand,
  for a pid with no control group and for a directory.
- `apparmor-grammar.log`:
  `r` against `rix` on an interpreted script's own path,
  on the guest's AppArmor.
- `three-state.log.txt` and `probe-second-tree-*`:
  the second account,
  inside the owner's tree and in its own.
- `own-reboot-2.log`:
  the second account's own tree asking for a reboot through the login manager.

Two things the guest could not show,
and how they are handled in the page:

- its polkitd's `polkit.log` lines did not reach the journal the rehearsal could read,
  so every answer was read from `pkcheck` and from the machine's own fate,
  and a rule that refuses one id (turning exit 2 into exit 1) is the control that the rule is executed at all;
- `InaccessiblePaths=` did not hide the system bus socket at systemd 259,
  where the earlier round measured it hidden at this machine's 262,
  so the closed-bus option's evidence on this machine is that earlier probe and not this rehearsal.

## What the arms answered

- with no rule:
  `login1.reboot`,
  `power-off`,
  `suspend`,
  `hibernate` and `set-reboot-parameter` authorized (exit 0),
  `halt`,
  `policykit.exec` and `systemd1.manage-units` a challenge (exit 2),
  a request for a transient system unit standing a prompt for 25 seconds when it had a terminal,
  and the machine down by seven routes;
- with the page's earlier rule:
  `login1.reboot` still authorized,
  with `polkit.result=no` printed beside it,
  the same for `power-off`,
  `suspend`,
  `hibernate` and `set-reboot-parameter`,
  the two `-ignore-inhibit` forms a challenge,
  the system manager's actions refused,
  and the machine down by the typed name,
  the absolute path,
  the bus,
  a manager-started unit and a typed power-off;
- with the rule this page carries:
  all 26 ids refused,
  the rest of the account's checks unchanged,
  the power routes refused,
  `shutdown -r now` not taking the machine down,
  one `systemd-run --user` with no `--slice` still escaping and powering the machine off,
  and a `dbus-send --system` `Reboot` from a process in the console session's own scope powering it off as well;
- the second account:
  authorized inside the owner's control-group tree,
  refused in its own tree;
- the closed bus:
  `ssh -G` exit 255 and Git over ssh failing,
  the uid map `1000 1000 1`,
  `curl` still answering 200;
- AppArmor:
  `r` on the script's own path denies the exec with `requested_mask="x"`,
  and `rix` allows it;
- the helpers:
  the mended one answers `unreadable` where the earlier one answered `leave`.

Every file in this folder whose name ended `.log` was renamed `.log.txt`,
because this repository's `.gitignore` holds `*.log`
and an ignored file is not a record.
The contents are the guest's own.

## The scripts

`../the-scripts-that-ran-the-rehearsal/` holds the guest-side scripts,
the two rule texts with their hashes,
the host-side driver `za.sh`,
the two batch scripts that ran the arms,
and the script that checked the rule's coverage over every installed action id.
Every account name and machine name in them was replaced with a plain description before they were committed;
a package's own version string was left as it is.
