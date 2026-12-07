# Gate read of the polkit rule and its placement commands (2026-12-07)

This is a same-vendor gate read (Claude Sonnet reading Claude-authored work),
and it is unapproved and non-final.

FINDINGS:
0 High,
5 Medium,
15 Low

Verdict:
no,
not as the page gives them.
The three files and the README are fit to put to the owner,
and their hashes equal the page's.
The page's placement commands and its check are not fit as printed,
and "The placement as it should be put to the owner" has the changes.
I ran no `pkcheck`,
so polkit's runtime answers are read from polkit 128 source and the manuals,
not run.

## High

None.

Three candidates for High were weighed and graded lower.
Each gives the reason.

- **Slow helper refuses the owner's own power buttons.**
  This is Low 1.
  The owner saw this case in the option text and chose "Refuse only the twelve".
  The text is in `doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager-evidence/gate-read-of-2026-11-30-a-fourth-read-a-second-pass-read.md:557-572`:
  "killed after ten seconds ... a loaded machine ... is where that is likeliest".
  The owner's answer is recorded at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4509-4516`.
- **Requester gone before the helper reads it.**
  This is Low 2.
  The same option text covers it as "fail to read a process's control group".
  polkit itself refuses before any rule runs when the process is already gone.
- **Overwriting a file in `/etc/apparmor.d/local/`.**
  This is Medium 4.
  It would be High if `/etc/apparmor.d/local/polkitd` existed when the owner runs the command.
  On 2026-12-07 `ls /etc/apparmor.d/local/polkitd` answered "No such file or directory".

## Medium

1. **The second half of the owner's check fails on this machine as printed.**
   - **Where:**
     page lines 1502-1509.
     The page expects 0 or 1 and names no other answer.
   - **Why it fails:**
     `leader=$(awk 'NR == 1 ...' .../session-$session.scope/cgroup.procs)` picks the first pid in the session scope.
     - Here `/sys/fs/cgroup/user.slice/user-1000.slice/session-2.scope/cgroup.procs` lists `2599 4949`.
     - Pid 2599 is `login` with real uid 0.
       Pid 4949 is `startplasma-wayland` with uid 1000.
     - `pkcheck --process "$leader,$leaderstart,$(id -u)"` then names uid 1000 for a root process.
   - **What polkit 128 does:**
     - `polkit_backend_session_monitor_get_user_for_subject` sets `matches = (subject_uid == current_uid)`
       (`src/polkitbackend/polkitbackendsessionmonitor-systemd.c:279-296`).
       The current uid is the real uid read from `/proc/<pid>/status` by `polkit_unix_process_get_racy_uid__`
       (`src/polkit/polkitunixprocess.c`,
       function body at lines 1811-1900).
     - A non-root caller whose subject uid does not match gets "Only trusted callers (e.g.
       uid 0 or an action owner) can use CheckAuthorization() for subjects belonging to other identities"
       (`src/polkitbackend/polkitbackendinteractiveauthority.c:1119-1141`).
     - `man pkcheck` gives exit 127 for "an error occurred while checking for authorization".
   - **Evidence status:**
     the exit 127 is read from source and the manual,
     not run.
     The rented machine's command form is identical (`.../the-scripts-that-ran-the-arms/guest-77-owner-check.sh:27`),
     but its console pid was uid 1000 (`shapes-rule-shipped.log.txt:78`,
     `pid=5410 uid=1000`).
     So the rehearsal never met a root-owned first pid.
   - **Consequence:**
     this half is the only test that the owner's own buttons survive,
     and on this machine it cannot return the 0 or 1 the page tells the owner to read.
   - **Fix:**
     pick the first pid in the scope whose owner is the account.
     I tested the selection read-only here and it chose 4949 (`startplasma-wayland`,
     session-2.scope).
     It is in the placement section.

2. **The commands are bash,
   and the owner's terminal runs `fish`.**
   - **Where:**
     page lines 1220-1223,
     1244-1246,
     1269-1270 (`"${HOME}/..."`) and 1480-1508 (`pid=$(`,
     `for ... do ... done`,
     `session=$(`).
   - **Evidence:**
     `fish --no-execute` on the printed lines
     (fish 4.9.3) fails with "Variables cannot be bracketed" and "Unsupported use of '='".
     `bash -n` passes them all.
     The `fish` processes here sit in the owner's terminal app unit.
   - **Consequence:**
     a paste into fish parses to an error and runs nothing.
     A line-by-line paste leaves a half-done step,
     for example `/usr/local/libexec` made and nothing in it.
   - **Fix:**
     run the blocks inside `bash` and write `"$HOME"`.
     I did not translate anything to fish.

3. **The way-back line `aa-remove-unknown` is too broad for this machine.**
   - **Where:**
     page line 1317.
   - **What it does:**
     `/usr/bin/aa-remove-unknown` removes every loaded profile that has no file under the profile directories,
     except names matching `libvirt-<hex>` (lines 83-93).
   - **Why it is not needed here:**
     the page's reason at lines 1327-1330 holds for the rented machine,
     where the profile file was deleted.
     Here `/etc/apparmor.d/polkitd` is the distribution's and stays,
     so line 1316 (`--replace`) is the whole undo.
   - **What it could change:**
     profiles generated outside `/etc/apparmor.d`,
     such as the Incus ones (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:206`).
     Which are loaded cannot be read without root.
   - **Fix:**
     drop the line.
     If wanted,
     run `sudo aa-remove-unknown -n`,
     the dry run it offers,
     only to look.

4. **`/etc/apparmor.d/local/polkitd` is overwritten by the install and deleted by the way back.**
   - **Where:**
     page lines 1244 (`install` straight over the path) and 1315 (`rm -f`).
   - **Why it matters:**
     this machine's practice is to keep a backup before changing a local file
     (the `git.before-*` copies in `/etc/apparmor.d/local/`;
     the doc at lines 1205-1210).
     Rule `AAW` makes later widenings of `local/polkitd` likely.
   - **Fix:**
     add a test that the file is absent before the install.
     In the way back,
     remove the file only if it is byte-identical to the shipped one.

5. **Step 1's last command is probably refused by sudo's own profile.**
   - **Where:**
     page line 1223,
     `sudo --non-interactive /usr/local/libexec/an-agent-run-asked-polkit 1`.
   - **Evidence:**
     - `/etc/apparmor.d/sudo:30-35` and `abstractions/app-launcher-root:11-13` grant exec of `@{bin}/**`,
       `@{sbin}/**`,
       `/usr/local/{s,}bin/**`,
       `@{lib}/**` (`/{,usr/}lib{,exec,32,64}/**`),
       `/opt/*/**` and shells.
       Nothing covers `/usr/local/libexec`.
     - There is no `local/sudo`.
     - `/etc/apparmor/modes` says `default enforce`.
   - **Consequence:**
     if the profile enforces,
     the owner sees "Permission denied" where the page promises `leave`,
     and may blame a working helper.
   - **Fix:**
     run the helper without `sudo`.
     My by-hand run as uid 1000 printed `leave` for pid 1.
   - **What would settle the profile's mode:**
     root `aa-status`,
     or the audit log after the attempt.
     Both are root-only here.

## Low

1. **A slow helper refuses the owner's own power buttons (fourth read F8,
   still carried).**
   - **Mechanism:**
     polkit kills a helper at 10 seconds (`src/polkitbackend/polkitbackendduktapeauthority.c:1114-1115`;
     `man polkit`).
     `polkit.spawn` throws (`polkitbackendcommon.c:380-389`,
     `duktape:1124-1131`).
     Rule lines 117-119 then answer NO for the twelve ids,
     for uid 1000 only.
   - **No bypass for the owner's own check:**
     polkitd handles no other check while a helper runs.
   - **Not measured:**
     how long a spawn takes under this machine's recorded memory pressure.
     The page's decision section (4506-4516) and lines 1433-1447 omit the "loaded machine" clause the owner saw.
   - **What would settle it:**
     the helper's latency under the pressure recorded in `doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`.
     The measurement should follow rule `SLW`;
     I made no load.
   - **Grade:**
     if a spawn exceeds ten seconds there,
     this becomes High.

2. **The process-gone case has no page sentence.**
   - **Before the rule runs:**
     a process gone when polkit builds the subject is refused by polkit with no rule involved (`duktape-128.c:512-526`,
     "Process %d terminated";
     the failure path ends at 1055-1057 with NOT_AUTHORIZED).
   - **After that point:**
     a process that exits before the helper reads gives `unreadable`.
     By hand,
     `/bin/sh` on pid 99999999 printed `unreadable` with status 0.
     The rule then answers NO for the twelve and NOT_HANDLED for the rest.
   - **Whether it occurs:**
     whether a fire-and-forget client such as `dbus-send` without `--print-reply` opens the window is read,
     not run.
     The rehearsal's `dbus-send` arms used `--print-reply`.
   - **Closest sentence:**
     helper text at page lines 903-906.

3. **"For every requester" is wrong in the rule's comments,
   its log message and the page.**
   - **Where:**
     rule lines 22-25,
     94-96 and 98-100;
     page lines 1089,
     1347 and 1514.
   - **What is true:**
     rule lines 108-110 exclude every uid except 1000.
     My sandbox run of the rule text answers NOT_HANDLED for uid 0 and uid 1001 in every helper-verdict case.
   - **Direction:**
     this is the safe direction,
     so only the wording is wrong.

4. **The comment at rule lines 129-131 describes the wrong timeout path.**
   - **What it says:**
     a helper killed at ten seconds "arrives as an empty answer and no thrown error".
   - **What is true:**
     polkit 128 throws "Timed out after 10 seconds" (sources cited in Low 1).
     So does the page's own measured text at line 1099-1102.
   - **Effect on the branch:**
     the branch at rule lines 128-133 stays as a harmless fallback for other odd output.

5. **The page contradicts itself on the first half's expected answers.**
   - **Where:**
     lines 1294-1296 and 1359-1362 say six answers of 1 are right "in both states".
     Lines 2627-2630 and `owner-check.log.txt` say that with the helper gone `manage-units` and `halt` answer 2.
   - **Confirmed by:**
     my sandbox run,
     where a missing helper leaves `manage-units` and `halt` as NOT_HANDLED.
   - **Use:**
     the first half therefore also tells the two states apart.

6. **`pgrep --newest --full 'sleep 300'` picks a process by name.**
   - **Where:**
     page line 1480.
     This is the pattern `AGENTS.md` rule `PWT` warns against.
   - **Why it fails here:**
     other sessions' `sleep` processes exist on this machine.
   - **Fix:**
     print `$$` from the scope and use that number.

7. **The second half picks the first seat0 session of the account,
   not the active one.**
   - **Where:**
     page line 1504.
   - **This machine:**
     `/run/systemd/sessions/2` (tty1,
     `ACTIVE=1`) and `/run/systemd/sessions/4` (tty2,
     `ACTIVE=0`) are both seat0.
     The pick is right only because 2 sorts before 4.
   - **Effect:**
     an inactive session answers 2,
     not 0,
     because `login1.reboot` has `allow_inactive=auth_admin_keep` (`org.freedesktop.login1.policy:205-207`).

8. **The page says `apparmor_parser --replace` "prints nothing" (line 1252).**
   - `/etc/apparmor/parser.conf:37-38` turns on `show-cache` and `debug-cache`,
     so it prints cache diagnostics.
     Only the exit status is the test.

9. **Three gaps in the commands.**
   - **Leftover directory:**
     the way back leaves an empty `/usr/local/libexec` (page line 1318).
   - **No hash check:**
     the install has no check against the page's three hashes (823-829).
     They do match the files on main today.
   - **Short flags:**
     the commands use `-d -m -o -g`,
     where rule `LFF` wants long forms.

10. **The page asserts the rule's failure line reaches the journal (third read F4 residue).**
    - **Where:**
      page lines 1766-1769 say "the rule does" show the failure in polkitd's journal.
    - **Contradiction:**
      lines 1402-1432 say no machine has shown it landing.
    - **Source:**
      `js_polkit_log` is `fprintf(stderr)` (`duktape-128.c`,
      near line 1070).

11. **Reach statements are stale or narrower than the match.**
    - **Stale:**
      page line 1704 says `launch-batch-*` units are not matched.
      The driver's batch units now start with `--slice=agent-work.slice`
      (`package/pi-shared/subagent-driver/src/batch-run-as-a-unit.ts:197-198`),
      so they match.
    - **Wider than stated:**
      `*/app.slice/pi-*` also matches the project's own user unit `pi-plugins-refresh.service` once it is installed.
      It asks no listed action today.
    - **Wider than stated:**
      `claude-code-bash` covers anything a command leaves running there,
      not only commands typed through a session (page line 1727).

12. **The `@{sh_path}` explanation is still loose (fourth read M2 residue).**
    - **Where:**
      page lines 1157-1163 call it "the account's shell" and say "three paths".
    - **What the tunables say:**
      `/etc/apparmor.d/tunables/multiarch.d/path/core:14-15` give three names (`sh bash dash`),
      and `@{bin}` is `/{,usr/}bin`.
      This machine has `sh` (a link to `bash`) and `bash`,
      not `dash`.

13. **Rule file names live in one global namespace.**
    - **Mechanism:**
      polkit 128 evaluates every rules file in one duktape context (`duktape-128.c:244, 636`).
      Top-level names such as `HELPER` and `matchesOneOf` could collide with another file.
    - **What is known:**
      the vendor files here define no top-level names,
      checked by grep.
      The owner's `/etc/polkit-1/rules.d` is unreadable to me.

14. **The page and the README disagree on who places the files.**
    - **Where:**
      page lines 16-19 and 1206-1209 say the coordinating session installs,
      with `sudo --non-interactive`.
      The README (lines 3-5) says the owner does.
    - **Consequence:**
      if the owner's `sudo` asks for a password,
      each `--non-interactive` command fails (page 1336-1340 says this is unknown).
    - **Also:**
      lines 1302-1308 say no agent writes the troubleshooting note.
      The repo-side note needs no root,
      so the coordinating session can write it after the owner reports.

15. **The contents of `/etc/polkit-1/rules.d` are still unknown (second read F17,
    carried).**
    - It is `drwxr-xr-x`-less (`root:polkitd 0750`) and unreadable to me.
    - The page's open item is at lines 1119-1127.
      A root `ls` settles it,
      and the placement section asks for it.

## What holds

### Files and page

- **Page and files agree.**
  The page's three code blocks (865-884,
  924-1058,
  1132-1134) equal the files,
  and `git status` is clean for the folder.
- **Hashes reproduce.**
  `sha256sum` gives `eaf3b053...`,
  `78b190a4...` and `bd5868de...`,
  as page lines 823-829 state.
- **README is accurate.**
  Its section names and decision-record path exist,
  and it says the owner places the files.

### The helper, line by line

(`package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh`,
run by hand on this machine's `/bin/sh`,
which is `bash`.)

- **Lines 1-5** are the shebang and comment,
  and they match the page.
- **Line 6** starts as `unreadable`.
- **Lines 7-10** flip to `leave` on the first line read,
  so `unreadable` means no line was read.
- **Lines 11-17** test only the `0::` line.
  Line 1 of `/proc/<pid>/cgroup` here is `1:net_cls:/`.
- **Line 14** matches four shapes as `run`:
  `*/agent.slice/*`,
  `*/app.slice/pi-*`,
  `*/app.slice/claude-code-bash` and `*/app.slice/claude-code-bash/*`.
- **Line 18** is `2>/dev/null < "/proc/$1/cgroup"`.
  A failed redirect does not end the shell.
- **Lines 19-20** print the verdict and exit 0.
- **Probes,
  all status 0:**
  - My own shell (in `claude-code-bash`):
    `run`.
  - `plasmashell` (pid 5019) and pid 1:
    `leave`.
  - A missing pid,
    an empty argument,
    `undefined` and `-1`:
    `unreadable`.

### The rule, line by line

(`.../polkit/10-an-agent-run-is-refused.rules`,
run in a node sandbox with a stub `polkit`.)

- **Line 10** is the helper path.
- **Line 14** matches 15 ids.
- **Line 18** is the four `set-reboot-*` prefix.
- **Lines 26-39** are the twelve.
- **Lines 42-49** are the six login actions.
- **Line 52** is the six `systemd1.` actions.
- **Lines 56-68** are eleven service prefixes.
- **Line 71** is `pkexec`.
- **Lines 73-92** are the matching functions.
- **Lines 97-105** answer NO for the twelve and NOT_HANDLED otherwise,
  with a log line.
- **Lines 107-135** are the rule:
  - 108-110:
    any uid but 1000 passes through.
  - 111-113:
    an unlisted action passes through and never spawns the helper.
  - 115-119:
    the spawn is in a `try`,
    and a throw goes to the no-verdict answer.
  - 120:
    trailing white space is trimmed.
  - 121-124:
    `run` answers NO.
  - 125-127:
    `unreadable` goes to the no-verdict answer.
  - 128-133:
    any other text goes to the no-verdict answer.
  - 134:
    `leave` answers NOT_HANDLED.
- **Coverage reproduces.**
  Over today's 466 ids in `/usr/share/polkit-1/actions` the rule's own test refuses 118 (the page says 469 ids;
  118 is the same).
- **The helper-verdict table reproduces.**
  In my sandbox run,
  `run` answers NO for uid 1000 on reboot,
  `manage-units` and `halt`,
  and NOT_HANDLED for uid 0,
  uid 1001 and an unlisted udisks action.
  `leave` answers NOT_HANDLED everywhere.
  `unreadable`,
  empty,
  a throw and garbage answer NO for the twelve only (reboot shown) and NOT_HANDLED for `manage-units` and `halt`.

### What the rule could refuse that it must not

- **The owner's own request from their own session:
  not refused.**
  - Rule lines 108-113 pass uid 1000 and listed ids to the helper.
    Helper line 14 matches only run-shaped groups.
  - The owner's processes sit elsewhere here:
    the terminal app's own `app.slice/app-...odytty...service`,
    `session.slice/plasma-plasmashell.service`,
    `session.slice/plasma-ksmserver.service` and `session-N.scope`.
    None matches,
    so the helper prints `leave` and rule line 134 answers NOT_HANDLED.
  - The owner's own `50-mount-860.rules`
    (`doc/runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md:2981`) sorts after `10-`.
    It still answers the owner's `systemctl start/stop` because `leave` falls through to it.
  - Refused by design and accepted by the owner (page 1726-1730;
    decision record):
    - A command typed through a Claude Code session,
      or in a scope under `agent.slice`.
    - Any uid-1000 request for the twelve ids while the helper has no verdict.
- **A system service's own request:
  not refused.**
  Rule lines 108-110 return NOT_HANDLED for every uid but 1000.
- **The owner's power controls:
  not refused while the helper works.**
  - Plasma's requester is in `session.slice`,
    so `leave`.
  - polkit maps a process outside any session scope to the uid's display session
    (`DISPLAY=2` in `/run/systemd/users/1000`;
    `sessionmonitor-systemd.c:360-440`).
  - They are refused only in the no-verdict state,
    for the twelve ids,
    for uid 1000.
    That is the owner's recorded choice (decision record line 4513).
- **A package manager's update:
  not refused.**
  - `pacman` and hooks run as uid 0,
    so rule line 108 passes them.
  - `sudo` does not go through polkit.
  - No PackageKit,
    pamac or Discover policy is installed here,
    so none of their ids is in the list.
  - `pkexec` (rule line 71) from the owner's terminal gets `leave` and normal admin authentication.
    From a run's group it is refused,
    as intended.

### What the helper does when it fails

- **Cannot read a control group:**
  the helper prints `unreadable` (status 0).
  Rule lines 125-127 answer NO for the twelve (uid 1000 only) and NOT_HANDLED for the other 106 listed ids.
  polkit then continues with its later rules and its defaults,
  as before.
  Unlisted actions never reach the helper.
- **Process gone:**
  see Low 2.
- **Timeout:**
  see Low 1.
- **Helper missing or denied:**
  the spawn throws and takes the same branch.
- **Page sentences that name this:**
  lines 1088-1096,
  1342-1366 and 1433-1447,
  plus the helper text at 903-906 and the decision record at line 4513.
- **Not in the page:**
  the process-gone case (Low 2).

### The profile and the placement

- **The profile exists and enforces.**
  `polkitd (enforce)` reads from `/proc/5141/attr/current`.
- **The profile already allows the reads the helper needs.**
  It has `@{PROC}/@{pids}/cgroup r` (`/etc/apparmor.d/polkitd:106`),
  `/etc/polkit-1/rules.d/@{int2}-*.rules r` (line 74,
  which `10-an-agent-run-is-refused.rules` matches) and `include if exists <local/polkitd>` (line 118).
- **Its only exec grants are the two `pkla-*` programs (lines 63-64).**
- **Nothing is in the way today.**
  - `/etc/apparmor.d/local/polkitd` and `/usr/local/libexec` are both absent.
  - `@{sh_path}` is defined at `tunables/multiarch.d/path/core:14-15`.
  - `/proc` has no `hidepid`.
  - The `polkit.service` unit sets no `ProtectProc`.
  - `polkitd` and its group exist (uid and gid 102).
- **The reload path is this machine's own practice.**
  - `parser.conf` has `write-cache` and `cache-loc /etc/apparmor/earlypolicy/`.
  - A new local file plus `sudo apparmor_parser --replace` worked for `ffmpeg`
    (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md:4236-4250`).
  - The cache directory's mtime (Dec 6 04:20) equals `local/qbittorrent`'s.
- **The `.new` plus `mv` pattern is sound.**
  polkitd reloads only for names ending in `.rules` (`src/polkitbackend/polkitbackendcommon.c`,
  `g_str_has_suffix (name, ".rules")`).
- **The check cannot raise a dialog.**
  `pkcheck` without `--allow-user-interaction` does not block on authentication,
  and a non-authorized answer exits 2 (`man pkcheck`).

### Findings of the four gate reads of 2026-11-30 on main today

**Still carried:**
- Second read F15,
  the check not runnable as printed:
  Medium 1,
  Medium 2,
  Low 6 and Low 7.
- Second read F14 and first read F8,
  the way back:
  Medium 3,
  Medium 4 and Low 9.
- Fourth read F8,
  never run under load:
  Low 1.
- Second read F17,
  unknown `rules.d`:
  Low 15.
- Third read F4 residue:
  Low 10.
- Fourth read M2 residue:
  Low 12.
- First read F16,
  partly:
  the check names exit 0 and 1 but not 127.
- Outside the three files:
  the evidence folder still holds four `.mjs` files (fourth read M4).

**Closed in the files:**
- First read F1 (path-component match),
  F3 (the `unreadable` verdict) and F9 (action list tested before the helper).
- Second read F1 (sibling forms),
  F4 (`rix`),
  F9 and F16.
- Third read F1 (the check restored),
  F10 and F11.

**Closed in text but unshown on this profile:**
first read F2 and second read F4.
Step 2 below settles it.

## The placement as it should be put to the owner

Run every block inside `bash`:
type `bash` first,
because the owner's terminal shell is `fish`.
Use `sudo --validate` once instead of `--non-interactive`.
Every command below is the page's,
with the changes named.
All were parse-checked with `bash -n` only and none was run.

**Step 0.
Read-only guards.**

```bash
cd -- "$HOME/Monochromatic" && git status --short -- package/pi-shared/subagent-driver/polkit
sha256sum package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules
cat "/proc/$(pgrep --exact polkitd)/attr/current"
sudo --validate
sudo ls -l /etc/polkit-1/rules.d
sudo ls -ld /etc/apparmor.d/local/polkitd /usr/local/libexec
```

- **Expect:**
  - No `git status` output.
  - The three hashes `eaf3b053...`,
    `78b190a4...` and `bd5868de...`.
  - `polkitd (enforce)`.
  - No rule file that sorts before `10-an-agent-run-is-refused.rules` (a name from `00` to `09`,
    or `10-a...` and earlier).
  - "No such file" for the last two paths.
- **Stop** on any difference.
- **Way back:**
  none,
  these only read.

**Step 1.
The helper.**

```bash
sudo install --directory --mode=0755 /usr/local/libexec
sudo install --mode=0755 --owner=root --group=root "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh" /usr/local/libexec/an-agent-run-asked-polkit.new
sudo mv --no-target-directory /usr/local/libexec/an-agent-run-asked-polkit.new /usr/local/libexec/an-agent-run-asked-polkit
/usr/local/libexec/an-agent-run-asked-polkit 1
```

- **What changes:**
  one new directory,
  one root-owned helper.
  Nothing else is touched.
- **Expect:**
  `leave`.
  The last line has no `sudo` (Medium 5).
- **Stop** unless it prints `leave`.
- **Way back:**
  `sudo rm --force /usr/local/libexec/an-agent-run-asked-polkit /usr/local/libexec/an-agent-run-asked-polkit.new` then `sudo rmdir /usr/local/libexec`.

**Step 2.
The two lines,
the reload,
the check under the profile.**

```bash
sudo test ! -e /etc/apparmor.d/local/polkitd || { echo "local/polkitd already exists: stop"; false; }
sudo install --mode=0644 --owner=root --group=root "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd" /etc/apparmor.d/local/polkitd
sudo apparmor_parser --replace /etc/apparmor.d/polkitd; echo "parser exit $?"
sudo aa-exec -p polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1
```

- **What changes:**
  one new file,
  polkitd's loaded profile,
  and the early-policy cache entry that `parser.conf` writes.
  If the profile fails to compile,
  the parser keeps the old one loaded.
- **Expect:**
  `parser exit 0` (cache diagnostics may print),
  then exactly `leave`.
- **Stop** on any other result.
  In particular,
  if `aa-exec` prints `Permission denied`,
  run this step's way back and do not place the rule.
- **What this check does not show:**
  `aa-exec` runs from root under the profile,
  not under the unit's own sandbox.
  Only Step 4 shows that.
- **Way back:**
  ```bash
  sudo cmp "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd" /etc/apparmor.d/local/polkitd && sudo rm /etc/apparmor.d/local/polkitd
  sudo apparmor_parser --replace /etc/apparmor.d/polkitd; echo "parser exit $?"
  ```
  If `cmp` finds a difference,
  edit out only the two grants instead.
  There is no `aa-remove-unknown` here,
  because the profile file stays on this machine.

**Step 3.
The rule.
Go straight to Step 4.**

```bash
sudo install --mode=0640 --owner=root --group=polkitd "$HOME/Monochromatic/package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules" /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new
sudo mv --no-target-directory /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
```

- **What changes:**
  the rule goes live at once,
  with no reload command.
- **Risk until Step 4 answers:**
  if the helper does not run under polkitd's own sandbox,
  the owner's Restart,
  Power Off,
  Suspend and Hibernate buttons are refused until the way back.
- **Way back,
  and the first command to run if anything is wrong:**
  ```bash
  sudo rm --force /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules.new
  ```
  It takes effect within about a second (page 1321-1323).

**Step 4.
The check.**
`pkcheck` without `--allow-user-interaction` cannot raise a dialog and changes nothing.

First terminal,
in `bash`:

```bash
systemd-run --user --scope --slice=agent-work.slice -- bash -c 'echo "scope pid $$"; exec sleep 300'
```

Second terminal,
in `bash`,
with the printed number in `pid`:

```bash
pid=12345
start=$(sed 's/^.*) //' "/proc/$pid/stat" | awk '{print $20}')
for action in org.freedesktop.systemd1.manage-units org.freedesktop.login1.reboot org.freedesktop.login1.power-off org.freedesktop.login1.suspend org.freedesktop.login1.hibernate org.freedesktop.login1.halt; do
  pkcheck --action-id "$action" --process "$pid,$start,$(id -u)"
  echo "$action $?"
done
```

- **Expect:**
  `1` six times.
- **`2 1 1 1 1 2` (manage-units 2,
  halt 2,
  the four power verbs 1):**
  the helper is broken (page 2627-2630).
  Run the Step 3 way back.
- **`0` or `2` on the power verbs:**
  the rule is not loaded or the helper did not run.
  Treat it as inert and read the polkitd journal.

Then the console half:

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

- **Tested here:**
  I tested the selection read-only,
  with the `pkcheck` line replaced by an echo.
- **Expect:**
  `0`.
- **`1`:**
  the owner's own buttons are refused.
  Run the Step 3 way back now.
- **`2` or `127`:**
  not a verdict.
  Do not read it as "working".
  Run the Step 3 way back until it is explained.
- **After the next normal boot:**
  run Step 4 again.
  The early-policy cache should carry the two lines,
  but boot persistence is unshown.
  Do not reboot only for this (rule `RBT`).

**Step 5.
After the owner reports.**
The coordinating session logs the widening in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`
(rule `AAW`).
It needs the two lines,
what they let the confined authority run,
and the reload time.
No root is needed for that.

**Full way back,
in order:**
1. The Step 3 way back.
2. The Step 2 way back.
3. The Step 1 way back.
4. Re-run the first half of Step 4.
   It should read `0` for the four power verbs and `2` for `manage-units` and `halt` (page 2423-2438).

## Not checked

- **No polkit request was made.**
  Everything about polkit's runtime answers,
  including the exit 127 in Medium 1,
  is read from polkit 128 source and `man pkcheck`/`man polkit`.
  I fetched the source with `gh api` at tag 128 into the scratch folder.
  I did not diff Arch's `128-1.1` build against upstream.
- **The rule has never run under this distribution's polkitd profile.**
  The page says so at lines 2328-2335.
  The first test under polkitd's own sandbox is Step 4,
  after the rule is live.
  That sandbox is `/usr/lib/systemd/system/polkit.service`,
  with `SystemCallFilter=@system-service`,
  `NoNewPrivileges=yes`,
  `MemoryDenyWriteExecute=yes` and `ProtectSystem=strict`.
- **The unexplained answer under a confining profile (page 2369-2388) is unresolved.**
  On the rented machine,
  polkit answered "as if no rule stood" under a profile it could not satisfy.
  If that happens here,
  the first half would show 0 or 2 where 1 is expected.
- **sudo's password state is unknown** (page 1336-1340),
  and so is the mode of the `sudo` profile.
- **The desktop's own request path is read,
  not run:**
  `plasma-shutdown`,
  the session menu's queries,
  and the fire-and-forget window in Low 2.
- **Spawn latency under host pressure was not measured** (Low 1).
  I made no load.
- **What `/etc/polkit-1/rules.d` holds is unknown,**
  including the text of the owner's `50-mount-860.rules`.
- **Boot persistence of the early-policy cache is unshown.**
- **Where a `spawn-claude` window's shell sits in cgroups.**
  I did not find the launcher's source quickly.
- **Evidence logs were read only in part:**
  `owner-check.log.txt`,
  line 78 of `shapes-rule-shipped.log.txt`,
  and a grep of `setup.log.txt`.
  The rest were not re-read.
- **Bounds note,
  stated plainly:**
  - I ran `systemctl --user list-unit-files | grep -c 'pi-'` once,
    and `sudo --help` once,
    both against the prompt's list.
  - The first was read-only against the user manager and its count (27) is unused.
    The second printed help text only.
  - Neither used privilege or changed state.
  - I also ran the helper by hand and the rule text in a node sandbox.
    Those are probes,
    not tests.
  - Scratch is `~/temp/agent/gate-read-of-the-polkit-rule-and-its-placement-commands-2026-12-07/`.
