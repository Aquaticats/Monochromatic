# Placing the polkit rule that refuses an agent run's requests to the system service manager

Unapproved and non-final:
written by the coordinating session on 2026-12-07 from the corrected steps of
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/gate-read-of-2026-12-07-the-rule-and-its-placement-commands-on-this-machine.md`
(section "The placement as it should be put to the owner");
run by the coordinating session on the owner's word on 2026-12-07 from 16:10:32 to 16:11:33 (-05:00):
every step printed what it expects below,
and the rule stays placed;
the widening is logged in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.
Step 4 is run again after the next normal boot.

## What this proves

Three root-owned files are placed on this machine:
the helper that reads a requester's control group,
two AppArmor lines that let polkitd run it,
and the polkit rule.
After them,
a request a Pi round or a Claude Code command makes to the system service manager
(restart,
power off,
suspend,
hibernate,
halt,
a unit's start or stop,
and the other listed actions),
is refused at once instead of putting a password dialog on the desktop,
while the same request from the desktop session itself still reaches polkit's normal answer.
Step 4 shows both halves.

The design,
the decisions and four earlier gate reads are on
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`.

One accepted limit,
stated where it is met:
when the helper gives no answer within ten seconds,
polkit treats the request as unknown and the rule refuses the twelve listed actions for this account,
the desktop's own **Restart**,
**Shut Down**,
**Sleep** and **Hibernate** among them,
until a later request finds the helper answering.
The owner accepted that in the option "Refuse only the twelve";
how long the helper takes on this machine under heavy load is not measured.

## Why this is a handover and not an agent's act

The coordinating session runs no `sudo` by the owner's rule,
and the owner's answer of 2026-12-07 lifted it only for the ZFS route's host-setup commands
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"Two answers of 2026-12-07").
Bridges tried:
none can place a root-owned file without `sudo`,
and no Pi round may use it
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
the bullet "A change to this host").

## The steps at a glance

Every block runs inside `bash`:
type `bash` and press **Enter** first,
because this machine's terminal shell is `fish`.

1.  Step 0 prints three hashes,
    `polkitd (enforce)` and two "No such file" lines.
2.  Step 1 ends with the line `leave`.
3.  Step 2 prints `parser exit 0`,
    then `leave`.
4.  Step 3 prints nothing.
5.  Step 4's first half prints `1` six times;
    its second half prints `console reboot 0`.

Anything else:
stop,
and run the way back of the step you are on,
then of every step before it.

## Setup

Status:
TODO

1.  Open a terminal (**Konsole**,
    or the terminal you use) on this machine,
    logged in as the account whose home holds `~/Monochromatic`.
2.  Type `bash` and press **Enter**.
    Expected:
    the prompt changes to bash's prompt.
3.  Type `sudo --validate` and press **Enter**,
    and give the password if asked.
    Expected:
    the prompt returns with no message.

The checkout must be at `"$HOME/Monochromatic"` on `main`
(`git -C "$HOME/Monochromatic" pull` brings it up to date).

## Steps

Status:
TODO

### Step 0: read-only guards

```bash
cd -- "$HOME/Monochromatic" && git status --short -- package/pi-shared/subagent-driver/polkit
sha256sum package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh \
  package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd \
  package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules
cat "/proc/$(pgrep --exact polkitd)/attr/current"
sudo ls -l /etc/polkit-1/rules.d
sudo ls -ld /etc/apparmor.d/local/polkitd /usr/local/libexec
```

Expected:
no `git status` line;
three hashes beginning `eaf3b053`,
`78b190a4` and `bd5868de`
(the full values are on the design page,
"The rule,
the helper and the two profile lines,
as the project carries them");
`polkitd (enforce)`;
no rule file whose name sorts before `10-an-agent-run-is-refused.rules`;
`No such file or directory` for both of the last two paths.
These only read,
so there is no way back.

### Step 1: the helper

```bash
sudo install --directory --mode=0755 /usr/local/libexec
sudo install --mode=0755 --owner=root --group=root \
  "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh" \
  /usr/local/libexec/an-agent-run-asked-polkit.new
sudo mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
/usr/local/libexec/an-agent-run-asked-polkit 1
```

Expected:
the last line prints `leave`.
The last command has no `sudo`,
because `sudo`'s own AppArmor profile may refuse a program under `/usr/local/libexec`.

### Step 2: the two AppArmor lines, the reload, the helper under the profile

```bash
sudo test ! -e /etc/apparmor.d/local/polkitd || { echo "local/polkitd already exists: stop"; false; }
sudo install --mode=0644 --owner=root --group=root \
  "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd" /etc/apparmor.d/local/polkitd
sudo apparmor_parser --replace /etc/apparmor.d/polkitd; echo "parser exit $?"
sudo aa-exec -p polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1
```

Expected:
`parser exit 0` (cache lines may print before it),
then exactly `leave`.
If `aa-exec` prints `Permission denied`,
run this step's way back and stop.

### Step 3: the rule

Go straight to Step 4 after it:
the rule is live at once.

```bash
sudo install --mode=0640 --owner=root --group=polkitd \
  "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules" \
  /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new
sudo mv --no-target-directory /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new \
  /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
```

Expected:
no output.

### Step 4: the check

`pkcheck` without `--allow-user-interaction` cannot raise a dialog and changes nothing.

In a second terminal,
inside `bash`:

```bash
systemd-run --user --scope --slice=agent-work.slice -- bash -c 'echo "scope pid $$"; exec sleep 300'
```

Expected:
`scope pid` and a number,
and the terminal waits.

Back in the first terminal,
with that number in place of `12345`:

```bash
pid=12345
start=$(sed 's/^.*) //' "/proc/$pid/stat" | awk '{print $20}')
for action in org.freedesktop.systemd1.manage-units org.freedesktop.login1.reboot org.freedesktop.login1.power-off \
  org.freedesktop.login1.suspend org.freedesktop.login1.hibernate org.freedesktop.login1.halt; do
  pkcheck --action-id "$action" --process "$pid,$start,$(id -u)"
  echo "$action $?"
done
```

Then the desktop session's half:

```bash
uid=$(id -u)
for f in /run/systemd/sessions/[0-9]*; do
  scope=$(awk -F= -v uid="$uid" '$1=="UID"&&$2==uid{u=1} $1=="ACTIVE"&&$2==1{a=1} $1=="SEAT"&&$2=="seat0"{t=1} $1=="SCOPE"{sc=$2} END{if(u&&a&&t)print sc}' "$f")
  [ -n "$scope" ] && break
done
for p in $(cat "/sys/fs/cgroup/user.slice/user-$uid.slice/$scope/cgroup.procs"); do
  [ "$(stat --format=%u "/proc/$p")" = "$uid" ] && { leader=$p; break; }
done
leaderstart=$(sed 's/^.*) //' "/proc/$leader/stat" | awk '{print $20}')
pkcheck --action-id org.freedesktop.login1.reboot --process "$leader,$leaderstart,$uid"; echo "console reboot $?"
```

Press **Ctrl+C** in the second terminal when done.

## What to check

Status:
TODO

- The six lines of the first half each end in ` 1`.
- `org.freedesktop.systemd1.manage-units 2` and `org.freedesktop.login1.halt 2` with the four power lines at ` 1`:
  the helper is broken;
  run the way back of Step 3.
- A power line ending in ` 0` or ` 2`:
  the rule is not loaded or the helper did not run;
  run the way back of Step 3.
- The last line reads exactly `console reboot 0`.
  `console reboot 1` means the desktop's own buttons are refused:
  run the way back of Step 3 now.
  `console reboot 2` or `console reboot 127` is no verdict:
  run the way back of Step 3 until it is explained.
- After the next normal boot,
  run Step 4 again;
  do not reboot only for this.

Then tell the coordinating session the outputs;
it logs the widening in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`.

## Restore

Status:
TODO

In this order,
each inside `bash`;
each step's way back is also the way back from that step alone.

1.  The rule (Step 3),
    which takes effect within about a second:

    ```bash
    sudo rm --force /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new
    ```

2.  The two AppArmor lines (Step 2),
    removed only when the file is the one Step 2 placed:

    ```bash
    sudo cmp "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd" /etc/apparmor.d/local/polkitd && sudo rm /etc/apparmor.d/local/polkitd
    sudo apparmor_parser --replace /etc/apparmor.d/polkitd; echo "parser exit $?"
    ```

    If `cmp` reports a difference,
    remove only the two lines the shipped file holds,
    by hand,
    and reload.

3.  The helper (Step 1):

    ```bash
    sudo rm --force /usr/local/libexec/an-agent-run-asked-polkit /usr/local/libexec/an-agent-run-asked-polkit.new
    sudo rmdir /usr/local/libexec
    ```

4.  Run the first half of Step 4 again:
    the four power lines then end in ` 0` and `manage-units` and `halt` in ` 2`.
