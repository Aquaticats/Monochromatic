# Second gate read of the iwd-alone design: a second-pass read, unapproved and not final

Written at 2026-11-30T03:59:23-05:00,
by a model reading another model's work,
as the second gate read of one design page before it is put to the repository's owner.
This is a second-pass read,
unapproved and not final.
It is not independent of the design's author in the project's sense,
and it declares nothing complete.
The owner decides.

Design read:
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md`
(3668 lines;
last changed by commit `a6cbab514bc13ec308119fd50dfe5f360b7fad35` of 2026-11-30T03:10:24-05:00;
when I finished,
the page and its evidence folder were equal to the working tree at HEAD `db36bb70a1d084148580266108faaa4ecd5ea17e`).
Every page line number in this review is that file's,
unless a path is given.
The evidence folder is `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/`.

## In one paragraph

The page mended both blockers of the first read for the paths it ran:
the way back script is byte-identical to the one that ran
(sha256 `ce81a83bb6bdf1251b1781cec91dd20586f4ff94473f6c92db9cb67474fd1fa7`),
it now masks only what systemd lets it mask,
and it reinstalls NetworkManager offline from two kept files
(I ran both in a container of my own).
What the evidence does not show run is the switch's own command list,
and that list has the same defect class that made the first blocker.
Run as printed after a way back has fired
(which is what the page tells the owner to do,
and what the recommended plan's third-rehearsal arm does),
it masks NetworkManager and then stops at `systemctl enable iwd.service`,
because the way back left `iwd.service` masked,
leaving NetworkManager masked,
iwd masked and no guard:
one reboot from no network on a machine with no wired interface.
Beyond that sit a hand undo that stops iwd before it finds NetworkManager missing,
an offline reinstall that survives only until an orphan clean-up,
a guard that does not recognise an interrupted way back at the moment a real boot runs it,
a rehearsal that differs from the machine in ways that bear on its results,
a ranking and several question options whose reasons do not carry,
and three new source anchors that do not match the tree they name.
No private address,
hardware address,
network name,
host name,
VPN account,
server name or key is in the page or its evidence folder.
The design should not go to the owner as it stands.

## Counts

- Blocks a yes:
  1 (Finding 1).
- Should be fixed before the owner is asked:
  12 (Findings 2 to 13).
- Minor:
  8 (Findings 14 to 21).

## What I read and ran

Read whole:
the page (all 3668 lines);
the first gate read (all 1178 lines);
the evidence README (511 lines) and every script and the C reader in its folder;
the diff of the revision
(`git diff 126958ce93^1 126958ce93 -- <page>`,
2338 insertions and 407 deletions;
I read the final page whole and used the diff to find what is new and what was removed;
the removed lines hold no caveat that the new text dropped).

Sources opened,
read-only,
in the first reader's clones under `/home/user/temp/agent/gate-read-of-the-iwd-alone-design-2026-11-29/src/`,
after checking their HEADs:
iwd `d003d0e593323b3de427f01284ede81ba61e9dcc` (`3.12`),
ell `002b32d7c091993c5036956bf92d2444aca1c799` (`0.83`),
NetworkManager `7406dfbcc35beed79bf2734e3e7376ead320bd99` (`1.58.1`),
systemd `src/shared/install.c` at v262.2 and `mac80211_hwsim_main.c` at the commit the page cites,
both as fetched by the first reader.
I compared the text at every one of the page's source anchors (a script over the page's reference list):
all match except three,
Finding 10.

Machine reads,
all read-only:
`ls -l /etc/systemd/system`,
`systemctl list-unit-files` and `systemctl cat` of the NetworkManager and iwd units,
`pacman --query` and `pacman --query --info` for networkmanager,
wpa_supplicant,
libndp and their dependencies,
`ls -l /var/cache/pacman/pkg`,
`/etc/pacman.conf` (signature lines),
`/etc/apparmor.d/iwd`,
`/usr/lib/udev/rules.d/85-nm-unmanaged.rules`,
`/usr/lib/systemd/network/80-iwd.link`,
`/usr/share/dbus-1/system-services/net.connman.iwd.service`,
`uptime --since`.
I read no connection file,
nothing under `/var/lib/iwd`,
no journal,
and I ran no `nmcli`,
`iwctl`,
`sudo`,
`systemctl` verb that changes anything,
or build or test of the repository.

One disposable container,
from the image `docker.io/cachyos/cachyos-v4:latest` already on this machine,
started as the task says
(`podman run --detach --rm --cpus 2 --memory 4g --pids-limit 512 --blkio-weight 10 --systemd=always ...`),
with the evidence's own recipe for a systemd guest
(`--user=0 --cap-add=NET_ADMIN --cap-add=SYS_ADMIN`,
a read-only machine-id file,
the classic `dbus-daemon` in place of `dbus-broker`).
Packages installed in it:
`iwd 3.12-2.1`,
`ell 0.83-1.1`,
`networkmanager 1.58.1-3`,
`wpa_supplicant 2:2.12-2.1`,
`libndp 1.9-1.2`,
`libnm 1.58.1-3`:
the versions this machine has.
Unlike the evidence's runs,
I enabled NetworkManager first,
so the container held the three enablement links this machine holds
(`multi-user.target.wants/NetworkManager.service`,
`dbus-org.freedesktop.nm-dispatcher.service`,
`network-online.target.wants/NetworkManager-wait-online.service`;
`ls -l /etc/systemd/system` on the machine shows the same three),
and I made a real NetworkManager connection with made-up values and ran the design's mover against the real `nmcli`.
Every file I installed was extracted from the page's own fenced blocks.
My scratch logs are under `tests/` in the scratch folder named in "Scratch folders I made";
the commands and the decisive output are quoted in the findings.

Two probes beyond the runs above touch more than the container's own files,
and I say so:
the container reached the public package mirrors through podman's rootless network
(no network setting on this machine was touched),
and,
to see whether this machine's `iwd` AppArmor profile attaches to an iwd run in a container,
I placed a copy of `sleep` at `/usr/lib/iwd/iwd` inside the container,
ran it for a second,
and restored the real binary.
The profile attached (`iwd (complain)`),
so a few complain-mode lines for that exec may sit in this machine's audit log.
I changed no policy.

Two container fixtures I needed and the design does not:
`umount /etc/resolv.conf` before the list's `ln -sfn` (podman bind-mounts that file),
and a dummy interface named `wlp9` carrying a `phy80211` marker in a tmpfs over `/sys/class/net`
(the container's one real interface is itself named `wlan0`).

## Findings

### Blocks a yes

#### Finding 1: the command list cannot be run again after a way back, and it makes its cut before its net

Page:
"Every command in order" (lines 1911 to 1996;
step 4 at 1956 to 1962);
the re-run is prescribed at lines 1218 to 1232 (third rehearsal,
second arm),
2441 to 2450 ("If the owner wants iwd alone again after a way back has fired,
the commands in ... are the ones to run once more"),
and 2773 to 2774 (question nine:
"the count is reset by re-running the switch's commands").
The recommended plan needs the second arm before the second moment (lines 2314 to 2316).

What is wrong:
after the way back fires,
`iwd.service` is persistently masked
(`systemctl mask iwd.service`,
way back line 1715;
the run leaves `/etc/systemd/system/iwd.service -> /dev/null`).
The list masks NetworkManager at lines 1957 to 1959
and then runs `systemctl enable iwd.service` at line 1960.
systemd refuses to enable a masked unit
(`install_info_may_process` returns `-ERFKILL`,
systemd v262.2 `src/shared/install.c` lines 1176 to 1180),
and `set -eu` (line 1928) ends the list there.
What it leaves:
NetworkManager masked but still running (so the machine is online until the next boot),
iwd masked,
the waiter and the timer disabled.
A reboot from there starts neither daemon and no guard.
The machine has no wired interface.

The same hazard exists on a fresh run
(reasoned from the list's order;
not run):
from the first NetworkManager mask (line 1957) until the timer is enabled (line 1962),
a failure or a power cut leaves NetworkManager masked and either iwd not enabled
or iwd enabled with no `main.conf` (written at line 1967) and no guard.
The page's own sentence says the step most able to do damage is the one that masks NetworkManager
(lines 1927 to 1928);
the list puts it before the three enables that can fail.

The rehearsal differs from the list on exactly this point:
the evidence's `state-setup.sh` line 34 runs `systemctl unmask iwd.service` before it enables iwd;
the list has no such line.
The README's state D ("the switch interrupted before its masks":
iwd enabled,
NetworkManager unmasked) cannot be left by an interrupted run of the list as printed,
because the list masks first and enables after.

Evidence,
run in the container (machine-faithful link kinds),
`tests/t2a` and `tests/t2b`:
the real way back ran from the switched state with no link and ended as the page says;
then the page's list,
as printed,
was run again:

```text
Created symlink '/etc/systemd/system/NetworkManager.service' -> '/dev/null'.
Created symlink '/etc/systemd/system/NetworkManager-wait-online.service' -> '/dev/null'.
Created symlink '/etc/systemd/system/NetworkManager-dispatcher.service' -> '/dev/null'.
Failed to enable unit: Unit /etc/systemd/system/iwd.service is masked
list rc=1
--- iwd: masked / inactive; NetworkManager: masked / active; NM-wait-online: masked; NM-dispatcher: masked;
    iwd-wait-online: disabled; timer: disabled
```

(The arrows are ASCII here;
systemd prints a Unicode arrow.)
I also confirmed that `systemctl enable` is refused for a runtime mask
(`Failed to enable unit: Unit /run/systemd/system/iwd.service is masked`,
`tests/t9`),
which is why the page's runtime mask must stay after the enables.

What would mend it:
put `systemctl unmask iwd.service` (persistent) before the enables;
enable iwd,
its waiter and the timer,
and write `main.conf`,
before the NetworkManager masks,
so that the masks are the last persistent change;
and add a container run that does switch,
way back,
switch again,
because a list that the page tells the owner to run twice needs a test that runs it twice.

### Should be fixed before the owner is asked

#### Finding 2: the hand undo, run after the second moment, stops iwd and then finds no NetworkManager

Page:
"Undoing the move by hand later" (lines 2395 to 2431;
the claim at 2397 to 2399:
"the way back's own steps are the ones to run";
the code block at 2401 to 2431).

What is wrong:
the way back's first step is the reinstall from the kept copies (way back lines 1666 to 1676).
The hand undo has no such step.
After the second moment `NetworkManager.service` does not exist,
so `systemctl enable` fails,
`systemctl disable --now iwd.service` stops the only running daemon,
`systemctl start NetworkManager.service` fails,
and the later lines mask iwd and disable the guard's timer.
This is the only documented route once the guard's window of five boots is closed,
and the window closes before the second moment (a week later).
I did not rate it a blocker for this reason:
Finding 1 sits on the recommended plan and fails every time it is run,
while this is a contingency that begins only after the second moment and after the window has closed.

What would mend it:
make the reinstall the first line of the block (with the same two files),
or give the way back an argument that skips its judgement
so the owner can run `/usr/local/lib/iwd-alone/way-back` itself
(today a hand run while the link is healthy exits at "iwd alone brought ... its IPv4 default route" and does nothing).

#### Finding 3: the offline reinstall breaks at an orphan clean-up; a library-fix sentence has no basis

Page:
"The second moment" (lines 2311 to 2392;
the claim at 2353 to 2355 that "every other name in `Depends On` stays installed with `libnm`");
"What it does not change" (lines 2300 to 2305:
"a reinstall from it therefore brings the fixed library in as its own dependency").

What is wrong:
the claim is true at the moment of removal and false afterwards.
On this machine `pacman --query --info` shows `libndp`,
`libnewt` and `libteam` as "Installed as a dependency" with "Required By:
networkmanager" and nothing else.
After stage two they are orphans,
and a `pacman -Qdtq` clean-up would remove them.
I do not know whether the owner runs one,
and the page does not say the copies must survive one.
The reinstall would then need them from the sync repositories.
The machine's cache holds `libnewt-0.52.25-2.1` and `libteam-1.32-3.1` at the installed versions,
but holds `libndp` only at `1.9-1.1`:
the fixed `1.9-1.2` that is installed since 2026-11-29T22:08:09-05:00 is not cached.
The sentence at 2303 has no mechanism behind it:
`pacman --upgrade` does not install a dependency that is already installed,
and the file for the fixed library is not among the copies.

Evidence,
`tests/t5a` to `tests/t5c`,
container with the machine's cache condition for libndp:
right after stage two the two-file offline reinstall works
(`installing wpa_supplicant... installing networkmanager...`);
after removing the three orphans,
with `libndp-1.9-1.2` absent from the cache,
it fails and installs nothing:

```text
error: failed retrieving file 'libndp-1.9-1.2-x86_64_v4.pkg.tar.zst' from <a public mirror> : Could not resolve host
after: error: package 'networkmanager' was not found ...
```

What would mend it:
mark the three as explicit at the second moment
(`pacman --database --asexplicit libndp libnewt libteam`),
or add their files to the copies
(measured in the container:
20552,
106920 and 118933 bytes;
`libndp-1.9-1.2` has to be downloaded first because the cache lacks it),
add a dry offline `pacman --upgrade --print` of the copies to the list that ends the second moment,
and delete the sentence at 2303.

#### Finding 4: an interrupted way back goes unrecognised at boot, and the waiter starts the disabled iwd

Page:
the state tests in the script (lines 1591 to 1606) and "How it works" items 1 and 2 (lines 2096 to 2103);
README states D,
E and F (lines 222 to 316).

What is wrong:
the script decides "NetworkManager carries the link" by `systemctl is-active` plus
any IPv4 default route at the instant it runs.
The timer runs it 30 s after boot (line 1756);
the page's own measurement has NetworkManager active at 22.49 s and online at 40.69 s (lines 2205 to 2213),
so at 30 s there is usually no route yet.
The evidence started the guard by hand in states D,
E and F with the route already in place (`state-d` lines 5 to 7,
`state-f` lines 5 to 7:
`fake_link` gives the dummy a default route before the run).
Three consequences:

- State F (the way back interrupted after NetworkManager started),
  at the next boot:
  NetworkManager has no route at 30 s,
  so the script takes the judging branch;
  when the route arrives within 90 s the script reports success and exits,
  finishing nothing.
  Run,
  `tests/t3b`:

  ```text
  --- iwd: disabled / inactive; NetworkManager: enabled / active; ... iwd-wait-online: enabled; timer: enabled
  way-back: wlp9 has no IPv6 default route; recorded, not acted on
  way-back: iwd alone brought wlp9 its IPv4 default route
  boots-judged: 1; marker: absent        (iwd still disabled, not masked; waiter and timer still enabled)
  ```

  The page says "the next run finishes it" (README lines 254 to 288).
  The run finishes it only when no route comes in 90 s.
- The still-enabled waiter,
  `iwd-wait-online.service`,
  has `Wants=iwd.service` (line 1539).
  Starting only the waiter starts the disabled,
  unmasked iwd (`tests/t4`:
  iwd went to `failed` in the container because there is no radio;
  it was started).
  So after an interrupted way back both daemons start at the next boot,
  which the script's own comment (lines 1594 to 1595) says is the fight it exists to prevent.
- The "iwd still enabled,
  so the switch was interrupted before its masks" branch (lines 1602 to 1606) misreads a half-reverted machine
  (reasoned from the unit files and the machine's links;
  not run).
  `systemctl mask` never removes the machine's original enablement links,
  so after the way back's `unmask` line (1680) NetworkManager is enabled again by the old links
  while iwd is still enabled:
  at the next boot that is the "switch not yet masked" state,
  and,
  when NetworkManager has a route by then,
  the guard leaves both daemons alone for ever.

What would mend it:
decide the state from unit-file state,
not from a route at an arbitrary second:
NetworkManager masked means the switch is complete and the judging branch applies;
NetworkManager unmasked with iwd disabled means a way back was under way,
finish it;
NetworkManager unmasked with iwd enabled means the switch never finished,
and the guard should disable iwd and its waiter rather than leave both.
Run the interrupted states with the route arriving late,
as `tests/t3b` does,
not with the route in place.

#### Finding 5: the list's own read-back aborts the list before it reads anything back

Page:
step 7 (lines 1974 to 1990);
`set -eu` at line 1928;
the claim at lines 1381 to 1390 and 1923 that each step "reads its own result back before the next one starts".

What is wrong:
`systemctl --no-pager --full status iwd.service NetworkManager.service iwd-wait-online.service iwd-alone-way-back.timer`
(line 1976) exits 3 when any listed unit is inactive.
At that point iwd is runtime-masked and inactive,
the waiter and the timer are inactive.
Under `set -e` the list ends there;
the `is-enabled` loops and the link tests (lines 1979 to 1990) never run.
The evidence does not show the list run as printed:
its `switch_masks` function is a different set of commands.

Evidence,
`tests/t1` and `tests/t1b`,
the page's list as printed,
real `nmcli`,
NetworkManager enabled and running:
the mover wrote the file,
the masks and enables were created,
the status text printed,
and then:

```text
list rc=3
iwd (masked, inactive) alone: rc=3      active first then inactive: rc=3      inactive first then active: rc=3
```

Every checked read-back passed when I ran the rest by hand,
so the end state is right;
the defect is that a session that reads `rc=3` cannot tell this from a real failure,
and the checks the page leans on are skipped.

What would mend it:
end the `status` line with `|| true` (it is informational),
or drop it;
the loops and link tests are the gate.

#### Finding 6: the rehearsal differs from the machine in ways that bear on its results

Page:
"The rehearsal of the way back,
run in a container on 2026-11-30" (lines 1249 to 1294);
README "The containers,
and the two places they differ from this machine" (line 24 onward).

What differs,
and why it matters:

- iwd never ran in any state (README lines 132 and 394 state it for A and H;
  the page's own list of what the runs do not show,
  lines 1290 to 1294,
  does not).
  The first real fallback is `systemctl stop iwd.service` on an iwd that holds addresses,
  routes and resolver settings for the link;
  no run exercised that.
- State H is not the machine's state.
  `state-h` line 12 installs a regular file at `/etc/systemd/system/NetworkManager.service`,
  and `switch_masks` then tries to mask it:
  refused (the first blocker's error),
  with the output sent to `/dev/null` (`state-setup.sh` line 36).
  NetworkManager was never masked in State H
  (the README's own before-line for it reads "NetworkManager:
  disabled / failed",
  where the other states read "masked"),
  and the unit is a regular file,
  not the machine's link to `/usr/lib/systemd/system`.
  The branch it does exercise (NetworkManager fails to start,
  iwd put back) is real;
  what it shows about the machine is less than the README says.
- States A and B had the machine's three enablement links removed before the masks.
  `switch_masks` runs `systemctl disable --now NetworkManager.service` first.
  I re-ran State B with the links present (`tests/t2a`):
  same ending.
  No difference found.
- The route and the start time (Finding 4).
- The timer never fired and boot ordering never ran
  (a container's boot clock is the host's,
  so `OnBootSec=30s` cannot be tested there;
  the README says boot ordering is not shown).
- The package file is not the machine's.
  README lines 218 to 219 say the copies are "the same two this page's design copies"
  and give `wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst` as 3087219 bytes;
  the machine's cache file of that name is 3015783 bytes.
  The `networkmanager` file matches (4231256 bytes).
  A rebuilt package with the same version string;
  it does not change the logic,
  but "the same" is not literally true.
- A fixture the README names:
  `/sys/class/net` is a tmpfs and the carrier is a file.

What would mend it:
state in the page's summary that iwd never ran;
rebuild State H with the machine's kinds of file
(NetworkManager's own unit from `/usr/lib`,
masked by `systemctl mask`,
then the start made to fail by a drop-in);
and rerun D,
E and F with the route absent at the start.

#### Finding 7: the evidence record is not what the page and README say it is

Page lines 2376 to 2378 and 3520 to 3522 say the runs' "whole output" is in the evidence folder,
and README line 92 says "Each log is in this folder,
named for its state".
The folder holds no `.log` file at all
(`ls` finds none);
the README holds excerpts with `...` where lines are cut.
Also not kept:
the unit files,
`main.conf`,
`wait-online` and `move-secret` that were installed in the container
(only the way back script is kept,
which is why its sha256 could be checked and is right).
The page says "seven states" at lines 21,
3044,
3520 and 3577
and "Eight states were run" at line 1266
(the README and the commit message say eight).
README lines 399 to 410 report a counter file that was absent in one run and present in another of the same state
with no explanation;
the page does not mention it.

What would mend it:
keep the logs,
or say the README is excerpts and drop "whole output";
keep the installed files (or a script that extracts them from the page,
as the README offers for the way back);
make the count one number.

#### Finding 8: the network's name is still printed into the session, and the mover has no trap

Page:
the mover's last line (line 1887:
"'ls -l /var/lib/iwd' shows the name of the file"),
step 7's `ls -l /var/lib/iwd/*.psk` (line 1990),
the hand undo's `ls /var/lib/iwd/*.psk` (line 2425),
"Finding 5" (lines 3054 to 3092:
"prints no value and no name").

What is wrong:
the first read's complaint was that the name "sits in an agent session's transcript".
The mover no longer prints it,
and the list that runs the mover does,
because iwd's file is named for the network
(verbatim for an ordinary name;
the same listing run by hand in `tests/t1b` printed `/var/lib/iwd/probe-network.psk`).
The answer restates the finding without mending it.
Also from the first finding:
the temporary file holding the passphrase stays behind if `mv` fails
(lines 1870 to 1884);
the fix is a literal name removed at the next run,
not a trap,
and the page does not say so.

What would mend it:
replace the two listings with a check that prints no name
(`find /var/lib/iwd -maxdepth 1 -name '*.psk' -printf '%m %u\n'`),
and add `trap 'rm -f /var/lib/iwd/.move-secret.tmp' EXIT` to the mover.

#### Finding 9: the ranking of the three rehearsals still contradicts its own reasons

Page:
"The ranking" (lines 1296 to 1321;
the list at 1298 to 1300,
the reasons at 1308 to 1316).

The page says its "first,
second,
third" are the rehearsals' names and not a renumbering,
but the list sits under the heading "The ranking",
where it reads as an order:
first,
second (a rented machine),
third (no rehearsal).
If it means names,
the order is never stated.
The reasons say the first ranks over the third and the third ranks over the second,
which is the order first,
third,
second.
This is the inversion the first read named (its Finding 10);
the page's answer (lines 3205 to 3238) says the reason is now "in the right direction",
and the list line was not changed.

What would mend it:
state the order once,
as first,
third,
second.

#### Finding 10: three new source anchors do not match their tree, and the recipe rests on the wrong path

Page:
"First rehearsal" (lines 1049 to 1076);
references `iwd-hwsim-createradio` (`#1960`),
`iwd-hwsim-novif` (`#1956`),
`iwd-hwsim-destroy-on-close` (`#1909`);
claim at lines 3606 to 3612 ("each anchor's line was compared with the same clone").

What is wrong,
iwd 3.12 `tools/hwsim.c` at `d003d0e5`:

- line 1960 is `l_dbus_interface_method(interface, "CreateRadio", 0,`,
  the registration of the tool's D-Bus method,
  not the command-line create path;
- line 1956 is a closing brace;
  `HWSIM_ATTR_NO_VIF` is at lines 1936 (D-Bus path) and 3043 (command-line path);
- line 1909 is `strlen(name) + 1, name);`;
  `HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` is at line 1905.

The page's mechanism is also wrong for the command it uses.
`HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` is set only in the D-Bus `radio_manager_create` (line 1905).
`hwsim --create` (the `ACTION_CREATE` case,
lines 3024 to 3058) sends `HWSIM_CMD_NEW_RADIO` without it and exits;
the radio stays until `hwsim --destroy <id>` or the module is removed.
So "each `hwsim` process is kept alive for the length of the rehearsal" (line 1074) is built on the wrong path,
and the radios outlive the command until someone runs `hwsim --destroy <id>`
or the module is removed (line 1138),
which the text's "nothing on the host sees a simulated device at any point" (line 1140) does not cover.
(In the design's favour:
`mac80211_hwsim_main.c` line 7135 gives `HWSIM_CMD_NEW_RADIO` the flag `GENL_UNS_ADMIN_PERM`
(lines 7119 and 7141 are the register and delete commands' flags),
and line 7161 sets `.netnsok = true`,
so the page's open question,
whether a container's own namespace may create a radio,
is answered by source:
it may,
once the module is loaded on the host.)

What would mend it:
correct the three anchors,
use `hwsim --create` and record the radio ids for `hwsim --destroy`,
or run `hwsim` as the D-Bus server the page's text describes,
and answer the open question from the flag.

#### Finding 11: question nine's first option "gives up nothing" and its example contradicts the way back

Page:
Question nine (lines 2767 to 2800;
"Gives up nothing" at 2773,
the example at 2775 to 2780).

What is wrong:
the option stops the guard after the fifth boot.
What that gives up is the only unattended way back for every later boot,
on a machine with no wired interface,
and Finding 2 shows the manual route after the second moment does not work.
The example says a boot "spends one of the five and reverts;
four boots later nothing is judged any more".
A revert masks iwd and disables the timer
(way back lines 1715 to 1717;
`tests/t2a` shows both),
so after a revert nothing is judged at all;
the sentence describes no machine.
The line "the count is reset by re-running the switch's commands" rests on Finding 1.

What would mend it:
state what the window gives up
(from the sixth boot an iwd that fails is not mended by anything),
and write the example for a machine that stayed on iwd.

#### Finding 12: question three bundles two decisions, and one adjacent-pair reason does not support its order

Page:
Question three (lines 2548 to 2608).

What is wrong:
the four options mix two separable decisions:
the steady-state address (`network`,
`disabled`,
`once`) and when it starts (the first boot,
or one boot after the link has held).
Options one and two differ only in timing;
the owner cannot say "`disabled` first and then `once`".
The ranking at lines 2594 to 2601 gives,
for `network` from the first boot over `disabled`,
a cost of the higher option (a new device and an untested address change on the riskiest boot)
and a cost of the lower (the hardware address is exposed),
and does not say why the exposure outweighs the risk,
so the reason for that pair does not support the order.

What would mend it:
ask the steady-state value first,
then ask timing only for the value that needs it,
and give the reason for the pair.

#### Finding 13: the text says the network file and `main.conf` are written last, and the list does not

Page:
"What could start iwd between the commands and the reboot" (lines 1392 to 1426;
bullets at 1405 to 1410:
"the mover's run and the masks come first;
`/etc/iwd/main.conf` and the network's file are written **last**").

What is wrong:
the two bullets contradict each other
(the mover writes the network file),
and the list runs the mover at step 2 (line 1950),
`main.conf` at step 5 (line 1967) and the runtime mask at step 6 (line 1972).
From step 2 to step 6 a client that asks the bus for `net.connman.iwd` starts iwd on the live radio:
without `main.conf` (no addresses) until step 5,
with it from step 5 to step 6.
This is the first read's Finding 11,
mended in words and not in the list.
The `enable` lines must stay before the runtime mask (`tests/t9`),
but the mover and `main.conf` can follow it.

What would mend it:
move the runtime mask to just after the three `enable` lines,
before the mover and `main.conf`,
and correct the bullets.

### Minor

#### Finding 14: wording and count slips

- Lines 388 and 389:
  "The third:"
  twice.
- Lines 580 to 584:
  a sentence that joins "refuses anything else as an invalid format"
  to "iwd writes it itself after a successful connection" with no break.
- Line 2519:
  "a five-line script" (the waiter is about thirty lines).
- Lines 21,
  3044,
  3520 and 3577 say seven states and line 1266 says eight.
- Line 3082:
  "answered `sa` for the key management" (the real answer is `sae`,
  as lines 1166 and 3508 say;
  I ran the real `nmcli`:
  `sae`).
- Lines 1686 to 1687 and 2138:
  "the one order that hands the radio over without a step in which neither daemon is running":
  stopping iwd and then starting NetworkManager has a step with neither daemon;
  the fallback in step 3 of the script is what covers it.

What would mend it:
correct each line as stated,
write one number for the states (eight),
and replace the "one order" sentence with the plain description of the order.

#### Finding 15: question five names the wrong source for the connection file's name

Line 2669 says the session reads the file's literal path "from `nmcli --get-values 802-11-wireless.ssid`".
NetworkManager's file is named for the connection,
not the network:
in the container the connection `probe-connection` with network `probe-network` is stored as
`probe-connection.nmconnection`.
The mover itself keeps the two apart (lines 1796 to 1799).
What would mend it:
read the connection's name as the mover does
(`nmcli --escape no --terse --fields TYPE,NAME connection show`) and add the `.nmconnection` suffix.

#### Finding 16: the questions lean on page-only terms and most second and third options carry no example

Questions one to twelve use "stub",
"lease table",
"EUI-64",
"stable-privacy",
"masked daemon",
"the second moment",
"the way back" and "the guard" with no definition inside the question,
though the page's glossary (lines 65 to 155) defines some.
Examples are missing for most second and third options
(questions four,
six,
seven,
nine,
ten,
eleven and twelve in particular).
Question one's third option,
`none`,
is still the option the first read called "listed only to be dismissed";
the page's answer (lines 3205 to 3238) names the two it removed and is silent on this one.
Question four says "a week of carrying two masked daemons";
`wpa_supplicant` is not masked by the design.

What would mend it:
define each term in the question that uses it,
give every option one example,
drop `none` or say why it stays,
and write "a masked NetworkManager" in question four.

#### Finding 17: the optional-consumer list omits one

`pacman --query --info plasma-nm` lists `Optional For: plasma-desktop`.
The page (lines 984 to 1030) lists the optional consumers of `networkmanager` and `networkmanager-qt`
and not of `plasma-nm`,
which the second moment removes.
What would mend it:
add `plasma-desktop` with what it loses.

#### Finding 18: the second `main.conf` is applied by a live restart with no stated way out

Lines 1470 and 2025:
`systemctl restart iwd.service` with an address change.
The page says the change may fail ("would result in a failed connection",
lines 517 to 520),
and that the guard runs at boot.
A failure here drops the link under the running session,
and the only stated recovery is the next boot.
Say the revert:
reinstall the first file and restart iwd.

#### Finding 19: the rejoin remedy is incomplete

Line 835:
"`iwctl station wlan0 disconnect` then `iwctl station wlan0 connect`".
`iwctl(1)` (3.12) gives `station DEVICE connect SSID`;
the bare form is a usage error.
What would mend it:
write `connect <network name>`,
or say the name is the owner's to supply.

#### Finding 20: the NetworkManager start bound is unreachable for a hung start

Way back lines 1690 to 1698 and unit lines 1744 to 1746
(reasoned from the unit settings;
not run).
`systemctl start NetworkManager.service` blocks until the daemon claims its bus name
(the NetworkManager unit allows 600 s),
and the guard's own unit is killed at `TimeoutStartSec=300`.
The 90 s test and the "put iwd back" branch cover a start that fails quickly (State H),
not one that hangs.
The result of a kill there is State F or E.
What would mend it:
start NetworkManager with `systemctl start --no-block` and poll `is-active` under the 90 s bound,
or set the guard unit's timeout above NetworkManager's.

#### Finding 21: two remarks in the evidence README do not match their sources

- README line 447 says `--force` not helping is "a detail neither the finding nor systemd's source promised".
  `create_symlink` (systemd v262.2 `install.c` lines 611 to 626)
  returns `-EEXIST` for a non-symlink before it tests `force`;
  the source does say it.
- README lines 218 to 219 call the two copied files "the same two this page's design copies";
  the `wpa_supplicant` file differs in size from the machine's (Finding 6).

What would mend it:
delete the first remark or cite the source lines,
and say the copies carry the same version string and not the same bytes.

## The way back, state by state

Commands and options exist as given:
`systemctl mask --runtime`,
`disable --now`,
`is-enabled`,
`pacman --upgrade --noconfirm`,
`pacman --remove`,
`nmcli --escape no --terse --fields TYPE,NAME`,
`--get-values`,
`--show-secrets` (all run in the container against real programs),
`install -D -m`,
`ln -sfn`,
`hwsim --create --name` (`hwsim --help` in the container),
`modprobe mac80211_hwsim radios=0` (the `radios` parameter is at the kernel file's lines 51 to 53).
`iwctl station wlan0 connect` as printed at line 835 is incomplete (Finding 19).

Without the Wi-Fi link:
the way back needs no network except the package step,
which is offline from the two copies;
that worked in my run right after stage two and fails after an orphan clean-up (Finding 3).

The switch's list,
in its printed order,
interrupted at each point
(reasoned from the list;
the end state of the re-run is run,
Finding 1):

- Steps 0 to 3 (lines 1931 to 1955):
  files are inert,
  the network's file may exist,
  a temporary file may remain;
  the machine is on NetworkManager;
  the next boot is unchanged.
- After the first NetworkManager mask and before `enable iwd.service` (lines 1957 to 1960):
  NetworkManager masked,
  iwd not enabled,
  no guard.
  A reboot gives no daemon and nothing to mend it.
- After `enable iwd.service` and before the timer (lines 1960 to 1962):
  iwd starts with no `main.conf`
  (so with no address configuration) and no guard:
  no network and nothing to mend it.
- After the timer and before `main.conf` (lines 1962 to 1967):
  iwd comes up without addresses;
  the guard waits 90 s,
  finds no route,
  and puts NetworkManager back (the State B shape,
  which ran).
- After `main.conf` (line 1967):
  the switch is complete.
- Re-run after a way back:
  Finding 1.

The way back's own steps,
interrupted at each point
(reasoned from the script;
the first two outcomes and State F run):

- Before the packages step:
  nothing changed.
- Package step fails:
  exit 3,
  iwd untouched,
  the boot is counted,
  the next boot tries again (README state G;
  my Finding 3 shows the case in which it keeps failing).
- After the unmask and before `disable iwd.service` (lines 1680 to 1688):
  NetworkManager is unmasked and enabled again by its old links,
  iwd is enabled:
  both daemons start at the next boot,
  and the guard can read it as the unfinished switch (Finding 4).
- After `stop iwd.service` and before `start NetworkManager.service` (lines 1689 to 1690):
  a gap with neither daemon
  (a remote session ends here);
  the next boot starts both
  (the waiter pulls iwd in,
  Finding 4).
- After NetworkManager started and before the mask line (State F):
  Finding 4.
- After `mask iwd.service` and before the timer is disabled (lines 1715 to 1717):
  harmless:
  the guard exits "iwd.service is masked" at each boot.
- NetworkManager fails to start (State H):
  iwd is enabled again and NetworkManager disabled (the `Also=` lines in NetworkManager's unit
  take its waiter and dispatcher with it;
  I checked this in the container because I suspected the waiter would be left enabled and would pull
  NetworkManager in at the next boot,
  and it is not left enabled).
  Not rehearsed with iwd running (Finding 6).

## What the revision introduced

I checked each new claim against its source.
Verified as stated:

- every source anchor except three (Finding 10);
  the text at each is the line the page describes;
- `mac80211_hwsim_main.c` lines 5714 to 5718,
  51 and 7553;
- ell `settings.c` `unescape_value` (lines 175 to 215):
  the mover's doubling of backslashes and its `\s` for a first space match it;
  the parser skips leading blanks of a value
  (`parse_keyvalue`,
  `l_ascii_isblank`) and does not strip trailing ones,
  so a trailing space is kept and needs no escape;
- iwd `crypto.c` lines 524 to 546 and `network.c` lines 654 to 662
  (8 to 63 printable ASCII,
  no passphrase means `-ENOKEY`);
- the real `nmcli` shapes the mover relies on:
  connection type `802-11-wireless`,
  `psk-flags` prints `0`,
  `key-mgmt` prints `sae`,
  `hidden` prints `no`,
  both methods print `auto`,
  `--show-secrets` prints the passphrase
  (all with made-up values in the container);
- the containerised iwd runs under the host's profile:
  a process exec-ed from `/usr/lib/iwd/iwd` inside the rootless container showed `iwd (complain)` in
  `/proc/<pid>/attr/current`
  (`tests/t7b`),
  so the first rehearsal's promise of audit lines is plausible;
- `/usr/lib/systemd/network/80-iwd.link` exists (`NamePolicy=keep kernel`);
- `net.connman.iwd.service` names `SystemdService=iwd.service`;
- `networkmanager`'s `Required By` and `Optional For`,
  `libnm`'s `Required By`,
  and `wpa_supplicant`'s `Required By` match the page's lists;
- `pacman.conf` has `LocalFileSigLevel = Optional`,
  so the unsigned copies install (my run);
- the way back script in the page and the one that ran are byte-identical.

Not as stated:
my Findings 3 (the sentence at line 2303),
8 (the name printed),
9,
10,
and 14 to 16.

Settled in the text without being asked
(the first read's Finding 10 asked for this again):

- that a fired way back is permanent
  (it masks iwd,
  disables the guard,
  and a retry needs the whole list;
  lines 1715 to 1717 and 2442 to 2448);
  the page's question nine asks about the number of boots,
  not about this (my Question K);
- that the switch is a boot and not a live change
  (lines 1350 to 1380);
  the page's question eleven asks which boot,
  and its options do not include "now,
  live",
  which the page says is possible (lines 1371 to 1380);
- that an unattended boot may run `pacman --upgrade` and install two packages
  (way back lines 1666 to 1676):
  the page's question four asks about the copies
  and not about the unattended install;
- the thirty-second timer (line 1756) and the two 90 s bounds in the way back (lines 1690 to 1698),
  which question ten covers only in part.

Not settled without the owner:
"iwd handles Wi-Fi and addresses" and "Control is iwctl",
which the page quotes from the owner's option text (lines 157 to 195):
I read that quotation and it is the owner's.

## Privacy scan

Method:
a script over the page and every file under its evidence folder,
for an IPv4 address outside loopback,
multicast and the documentation ranges,
an IPv6 address outside loopback,
multicast and the documentation range
(clock times excluded),
a hardware address,
a 44-character base64 key,
a run of forty or more hexadecimal digits,
a VPN account shape,
a VPN server name,
this machine's host name (read with `hostname`,
never printed),
an e-mail address,
and `/home/`,
`.local`,
`.lan`,
`.home`,
`.internal`.
Matches,
by file and line,
never the value:

- Page line 151:
  an IPv6-shaped token that is the generic `fe80::` link-local prefix,
  not an address.
- Page lines 35,
  36,
  40 and 3616 to 3668:
  commit ids (public);
  evidence README line 15:
  a sha256 of the way back script;
  first read lines 14,
  18,
  60,
  61 and 62:
  commit ids.
- Page line 623 and first read line 1080:
  a home-relative Steam log path,
  generic.
- First read lines 59 and 166:
  scratch paths under the generic home name used in this repository.
- First read line 221:
  `wgivpn`,
  the client's own device name,
  not private.
- README lines 195 to 197:
  public package-mirror host names in a quoted error.
- README and scripts:
  the made-up probe network name,
  connection name and passphrase,
  labelled as made-up where they are defined
  (README lines 452 to 466;
  `the-stand-in-nmcli.sh`;
  `the-passphrase-read-back-run.sh`).

No private address,
hardware address,
network name,
host name,
VPN account,
server name or key was found.
A pattern cannot find a network name.
I read the page whole,
the evidence README and every script in the evidence folder whole,
and the first read whole,
and saw no network name there apart from the made-up probe names.
Not scanned:
the page's rendered form,
and any text outside the page and the evidence folder.

## The seventeen first findings, and whether each answer stands

The project forbids tables in Markdown,
so this is a list,
one line per finding,
in the first read's order.
"Stands" means the answer the page gives is true and the fix mends what the finding cited.

- First finding 1 (mask refused on a regular file):
  stands.
  Source (`install.c` lines 611 to 626) and my run agree
  (`mask`,
  `mask --force` refused with `File '...' already exists`;
  `disable` and `mask --runtime` work);
  the way back script now uses `disable`.
  The same defect class returns in the command list (my Finding 1).
- First finding 2 (offline reinstall):
  stands,
  with a gap.
  The two-file reinstall works offline today (my run);
  it does not survive an orphan clean-up of the three NetworkManager-only dependencies (my Finding 3),
  and the hand undo has no reinstall at all (my Finding 2).
- First finding 3 (every boot judged;
  IPv6 leg):
  stands.
  The count is under `/var/lib/iwd-alone`,
  the window is five boots,
  IPv6 is recorded and never acted on,
  and the ten-second deadline is in ell as cited (`netconfig.c` lines 184 to 197,
  736 to 742,
  2104;
  iwd `netconfig.c` lines 675 to 687).
  The guard's recognition of other states is a separate defect (my Finding 4).
- First finding 4 (restore branch unrun;
  list does not stop):
  stands in part.
  The restore branch is now run in eight hand-built states,
and I re-ran the State B shape with the machine's enablement links present.
  The list now has `set -eu`,
  but the list itself was never run,
  does not complete as printed,
  and cannot be re-run (my Findings 1 and 5).
- First finding 5 (mover escaping,
  name printed,
  two values):
  stands in part.
  Escaping,
  the 8 to 63 printable check,
  `psk-flags`,
  the hidden flag and the static-address refusal are right
  (source,
  and my run of the mover against the real `nmcli`);
  the name is still printed by the list and the hand undo,
  and there is no trap (my Finding 8).
- First finding 6 (`network` on the first boot):
  stands.
  The first boot writes `disabled`;
  both costs are now in the text and in question three;
  the live second step has no stated way out (my Finding 18).
- First finding 7 (owner's connectivity file):
  stands.
  The list does not touch the file;
  question eight asks.
- First finding 8 (first rehearsal's claims):
  stands in part.
  The kernel fact is right (`mac80211_hwsim_main.c` lines 5714 to 5718),
  and source answers the page's open question (`GENL_UNS_ADMIN_PERM`);
  the topology is redesigned and unrun;
  three new anchors are wrong and the radios' lifetime is misdescribed (my Finding 10).
- First finding 9 (library fix not mentioned):
  stands in part.
  The section exists and the baseline boot is real
  (the machine booted at 2026-11-29T05:18:55,
  before the 22:08 install);
  one sentence about the reinstall is unsupported (my Finding 3).
- First finding 10 (questions leave decisions out;
  ranking inverted):
  stands in part.
  Questions eight to twelve are real;
  the ranking inversion was relabelled,
  not mended (my Finding 9);
  question one's `none` is still there (my Finding 16).
- First finding 11 (bus activation):
  stands in part.
  The runtime mask works and its place after the enables is forced (my test);
  the text and the list disagree about what is written last (my Finding 13).
- First finding 12 (route preference inverted for IPv4):
  stands.
  `iwd.config.rst` lines 269 to 270 say "lower priority offset is preferred";
  the text now says what the offset decides.
- First finding 13 (libvirt citation):
  stands.
  I read the rules file whole:
  `vboxnet*`,
  `vmnet*`,
  `vnic*`,
  non-`eth` `veth` and USB gadgets only.
- First finding 14 (optional consumers):
  stands,
  with one more consumer (my Finding 17).
- First finding 15 (resolver restart):
  stands.
  iwd `resolve.c` lines 332 to 340 set and clear a flag and send nothing;
  NetworkManager `nm-dns-systemd-resolved.c` `name_owner_changed` sends again.
- First finding 16 (profile coverage):
  stands.
  `/etc/apparmor.d/iwd` lines 38 to 47 list five settings and the file holds no `dbus` rule.
- First finding 17 (wording and counts):
  stands.
  Each of the five is mended;
  new slips are in my Finding 14.

## The questions as I would put them

Each stem is written so a person who has not read the page can answer it.
Terms:
iwd is the Wi-Fi program that would replace NetworkManager;
the guard is the unit that,
at boot,
puts NetworkManager back if iwd has not brought the network up;
the second moment is the later step that removes NetworkManager's packages.

### Question A: how iwd hands name servers to the resolver

Stem:
iwd learns the network's name servers when it joins.
The machine's resolver (`systemd-resolved`) is already running.
How should iwd give it the servers?

- Ask the resolver directly (recommended).
  How:
  iwd calls two methods on `systemd-resolved` for the Wi-Fi link.
  For good:
  `/etc/resolv.conf` becomes a link to `/run/systemd/resolve/stub-resolv.conf`.
  Gives up:
  nothing.
  Example:
  a lookup of any name goes to the local stub address,
  as it does today.
- Run the `resolvconf` program.
  How:
  iwd runs `/usr/sbin/resolvconf` (today a link to `resolvectl`) at every change.
  For good:
  a dependency on that link.
  Gives up:
  independence from a link a package update can move.
  Example:
  an update that repoints the link leaves the Wi-Fi link without servers until the next join.

Ranking:
asking directly > `resolvconf`,
because it needs no child process and no link that a package can move.
Not offered:
"no servers at all" is a cost,
not a choice.

### Question B: what stands behind `network-online.target`

Stem:
four services wait for `network-online.target`
(the systemd marker for "the network is up").
NetworkManager's own waiter sets it today;
iwd ships none.
What should set it?

- One new waiter unit (recommended).
  How:
  `iwd-wait-online.service` runs a small script that waits up to 90 s for a carrier and an IPv4 default route.
  For good:
  one unit file and one script.
  Gives up:
  nothing.
  Example:
  `incus.service`,
  which requires the marker,
  still cannot start before the link is up.
- A drop-in for each of the four services that removes their wait.
  How:
  four files clear `Wants=` and `After=`.
  For good:
  four drop-ins.
  Gives up:
  the ordering `incus.service` needs.
  Example:
  enabling incus later starts it before the link and its first start fails.

Ranking:
waiter > drop-ins,
because the waiter keeps the ordering all four ask for and the drop-ins give up incus's in order to save one file.

### Question C: which address the router and other devices see

Stem:
from the second boot on,
which hardware address should this machine show to the access point and to every device on the Wi-Fi network?

- A per-network address (`network`;
  recommended).
  How:
  iwd derives an address from the network's name and the card's own address;
  it is the same on every connection to that network.
  For good:
  one line in `/etc/iwd/main.conf`.
  Gives up:
  the router sees a new device once,
  with a new IPv4 lease,
  and a reservation or access list keyed on today's address stops matching.
  Example:
  a DHCP reservation for today's address stops working on the first connection.
- The card's own address (`disabled`).
  How:
  nothing is changed;
  the IPv6 address carries the card's address.
  For good:
  one line.
  Gives up:
  hiding the card's address;
  today's NetworkManager hides it in IPv6.
  Example:
  a hotel network can recognise the machine by that address on every visit.
- A new random address at each start (`once`).
  How:
  iwd picks a random address when it starts.
  For good:
  one line.
  Gives up:
  stability across reboots and reconnects.
  Example:
  a reservation made today never matches after the next reboot.

Ranking:
`network` > `disabled` > `once`,
because `network` hides the card's address everywhere and costs one new lease,
while `disabled` exposes the card's address to every network to avoid that one lease;
and `disabled` > `once`,
because `disabled` keeps every router rule working and `once` breaks them at each reboot.
What the page cannot read:
whether the router holds a reservation,
access list or port forward keyed on today's address.
The owner knows,
and should say.

### Question D: whether the first boot with iwd also changes the address

Stem:
if the owner chose a per-network address in Question C,
should it apply on the first boot with iwd,
or one boot later?

- One boot later (recommended).
  How:
  the first boot's file says `disabled`;
  after the link has held,
  a second file says `network` and iwd is restarted.
  For good:
  two versions of one file;
  the second stays.
  Gives up:
  one extra step,
  and a restart that changes the address on a running link.
  Example:
  the router's lease is unchanged on the switch's own boot and changes on the next connection.
- On the first boot.
  How:
  the same final file from the start.
  For good:
  one file.
  Gives up:
  today's router-side behaviour on the day the daemon changes,
  and it adds an address change that has no record on this card (`ath12k`) to the same boot.
  Example:
  the first connection under iwd arrives as a new device;
  if the change fails,
  the connection fails.

Ranking:
later > first boot,
because the switch's boot then changes one thing,
and the address change lands on a boot that has already come up once.
If "later" is picked,
state the revert for the live restart:
install the first file again and restart iwd.

### Question E: when NetworkManager's packages are removed

Stem:
the switch masks NetworkManager but leaves its packages installed.
When should the packages be removed
(this is the second moment)?

- One week after the first boot that held (recommended).
  How:
  the two package files needed to bring a link back
  (and the three small libraries only NetworkManager needs,
  if they are to be kept) are copied to `/var/cache/iwd-alone-way-back/`,
  then the packages are removed.
  For good:
  about 7 MiB of copies.
  Gives up:
  a week of carrying a masked daemon.
  Example:
  an iwd failure in that week is mended by a way back that reinstalls nothing.
- In the same boot as the switch.
  How:
  both steps together.
  For good:
  the same copies.
  Gives up:
  the chance to see a failed first boot with the packages still installed.
  Example:
  a first boot that fails needs an offline reinstall from the copies at once.
- Never.
  How:
  the packages stay.
  For good:
  nothing.
  Gives up:
  the "no NetworkManager" the owner chose.
  Example:
  `pacman --query networkmanager` still answers.

Ranking:
a week > same boot > never,
because a week makes the copies a fallback rather than the only path,
the same boot keeps a way back that is harder,
and never leaves the chosen direction unmet.

### Question F: whether the Wi-Fi passphrase stays in NetworkManager's file

Stem:
the switch writes the passphrase into iwd's file.
NetworkManager's own connection file still holds it too.
Keep that file?

- Keep it (recommended).
  How:
  `/etc/NetworkManager/system-connections/<connection name>.nmconnection` stays.
  For good:
  a second root-only copy.
  Gives up:
  the single copy.
  Example:
  after a way back the Wi-Fi returns with the same power-save and IPv6 settings.
- Delete it at the second moment.
  How:
  one `rm` of that file.
  For good:
  one copy.
  Gives up:
  the faithful way back,
  which would then need a fresh connection.
  Example:
  a way back at 3 a.m. brings NetworkManager up with no saved network.

Ranking:
keep > delete,
because an unattended way back should restore the connection the owner has,
and a second root-only copy adds no new exposure.

### Question G: whether iwd's AppArmor profile is enforced

Stem:
iwd's AppArmor profile is loaded in complain mode,
which logs what it would refuse and refuses nothing.
Enforce it?

- Leave it in complain mode (recommended for now).
  How:
  no change.
  For good:
  nothing.
  Gives up:
  mediation of iwd,
  which today's state already gives up.
  Example:
  a read of a file outside iwd's folders is logged and allowed.
- Enforce it after the first rehearsal.
  How:
  change one flag,
  reload the profile,
  add each missing rule to `/etc/apparmor.d/local/iwd`.
  For good:
  a local rules file and one changed line.
  Gives up:
  a working boot if a needed rule is missing while nobody is there.
  Example:
  a missing `addr_gen_mode` rule makes iwd's address setup fail at boot.

Ranking:
complain > enforce,
because the daemon and the profile would change in one boot on one return path.

### Question H: whether the two libraries that Steam needs stay

Stem:
`libnm` and `lib32-libnm` are NetworkManager's libraries,
and Steam links against them.
Keep them after NetworkManager is removed?

- Keep them (recommended).
  How:
  the packages stay.
  For good:
  two small libraries.
  Gives up:
  the complete absence of NetworkManager's code.
  Example:
  Steam starts as it does today.
- Remove them after removing Steam and Proton.
  How:
  `pacman` refuses until those two leave.
  For good:
  nothing.
  Gives up:
  Steam and Proton.
  Example:
  no game launches until something provides the library.

Ranking:
keep > remove,
because keeping costs nothing and removing costs Steam.

### Question I: the owner's connectivity setting

Stem:
`/etc/NetworkManager/conf.d/20-connectivity.conf` is the owner's own file;
it points NetworkManager's connectivity check at Cloudflare's empty response.
What should the switch do with it?

- Keep it where it is (recommended).
  How:
  nothing moves;
  it is read again when NetworkManager next starts.
  For good:
  nothing.
  Gives up:
  nothing.
  Example:
  a way back restores the owner's chosen check.
- Move it aside.
  How:
  copy to the guard's folder and remove the original;
  the way back puts it back.
  For good:
  a second copy while it is moved.
  Gives up:
  nothing.
  Example:
  a listing of that folder shows nothing for a masked daemon.
- Delete it at the second moment.
  How:
  remove it.
  For good:
  the file is gone.
  Gives up:
  the owner's choice.
  Example:
  a restored NetworkManager checks the distribution's address.

Ranking:
keep > move aside > delete,
because keeping returns everything with no step,
moving aside returns it with one step,
and deleting loses a setting the way back cannot restore.

### Question J: how many boots the guard watches

Stem:
the guard counts boots from the switch and judges each one until its count runs out.
How many boots should it judge?

- Five boots,
  then stop (recommended).
  How:
  a count in `/var/lib/iwd-alone/boots-judged`;
  the guard judges while the count is under five.
  For good:
  one small file.
  Gives up:
  the guard from the sixth boot on;
  an iwd that fails then is mended by nothing,
  and the machine has no wired interface.
  Example:
  after an update on some later boot,
  iwd fails to associate and nothing puts NetworkManager back.
- One boot.
  How:
  the same file,
  closing after the switch's own boot.
  For good:
  the same small file.
  Gives up:
  a second chance.
  Example:
  a passphrase typed wrong ends with NetworkManager back at once.
- Until the owner disarms it.
  How:
  no count.
  For good:
  nothing that expires.
  Gives up:
  the assurance that a boot months later cannot undo the move.
  Example:
  a router that is slow after a power cut puts NetworkManager back for good.

Ranking:
five > one > no count,
because five covers the switch and its first days,
one leaves no room for a cheap first-boot mistake,
and a permanent guard makes every later boot a judgement nobody asked for.

### Question K: what a fired guard leaves behind

Stem:
when the guard finds iwd has not brought the network up,
it puts NetworkManager back.
Should iwd then stay switched off until the owner turns it on again,
or be tried again at the next boot while the guard still has boots left?

- Stay off until the owner re-arms it (today's behaviour).
  How:
  the guard masks iwd and disables its own timer;
  re-arming needs the whole command list.
  For good:
  a mask on `iwd.service`.
  Gives up:
  a second try after a cause that cleared by itself.
  Example:
  a router that was off during one boot ends the experiment even though it is back at the next.
- Try iwd again at the next boot inside the window.
  How:
  the guard puts NetworkManager back for this boot only and leaves iwd enabled.
  For good:
  nothing beyond the count.
  Gives up:
  a quiet machine:
  both daemons are enabled,
  so the guard must stop one of them at every boot.
  Example:
  after the router returns,
  the next boot is on iwd again without anyone doing anything.

Ranking:
stay off > try again,
because a guard that fires should leave one daemon in charge,
and trying again keeps two enabled and needs the guard to choose at every boot.

### Question L: what counts as "the network is up"

Stem:
the waiter and the guard need one test for "the Wi-Fi link works".
Which test?

- An IPv4 default route through the Wi-Fi device (recommended).
  How:
  both run `ip -4 route show default dev <device>`.
  For good:
  nothing.
  Gives up:
  noticing an IPv6-only network or a broken resolver.
  Example:
  on a router that advertises no IPv6,
  the machine is up and the target is reached.
- An IPv4 or an IPv6 default route.
  How:
  the same with a second command for IPv6.
  For good:
  nothing.
  Gives up:
  a clear decision on the day,
  because no rehearsal can make an IPv6-only network.
  Example:
  an IPv6-only success is a state nothing here can reproduce.

Ranking:
IPv4 > either,
because iwd gives IPv6 ten seconds and then stops listening,
so waiting longer for IPv6 cannot help.

### Question M: how long the waiter and the guard wait

Stem:
how long should each wait for the route before giving up?
(The factor of five behind the recommended figure is the author's choice,
not a measurement.)

- 90 s (recommended).
  How:
  five times the 18.2 s measured from NetworkManager's start to online.
  For good:
  one number in two scripts.
  Gives up:
  nothing a failed boot cannot absorb.
  Example:
  a slow DHCP server that answers at 60 s is still waited for.
- 60 s.
  How:
  the same with a smaller margin.
  For good:
  one number in two scripts.
  Gives up:
  slow routers.
  Example:
  a router that answers at 70 s puts NetworkManager back.
- 120 s.
  How:
  the same with a larger margin.
  For good:
  one number in two scripts.
  Gives up:
  a longer failed boot.
  Example:
  a wrong passphrase waits two minutes before the way back starts.

Ranking:
90 > 60 > 120,
because 90 keeps the measured figure inside a margin that costs only a failed boot's length,
60 reverts on a slow router,
and 120 adds a minute to every failure without a measurement that asks for it.

### Question N: which boot the switch happens at

Stem:
the switch takes effect at a reboot,
and the owner may first want one boot on NetworkManager with the newly installed library fix to see how it behaves.
When should the switch happen?

- The first boot after the owner's yes,
  after one baseline boot (recommended).
  How:
  the baseline boot's journal is read,
  then the list runs,
  then the machine reboots into iwd.
  For good:
  nothing by itself.
  Gives up:
  one boot's time.
  Example:
  the baseline shows whether NetworkManager still logs "failure sending router solicitation".
- A boot the owner names later.
  How:
  the same list,
  run before a boot that suits the owner.
  For good:
  nothing by itself.
  Gives up:
  fresh readings,
  and the switch stays pending until a boot is named.
  Example:
  the switch waits for a quiet weekend.
- The same evening,
  without the baseline.
  How:
  the list runs and the machine reboots once.
  For good:
  nothing by itself.
  Gives up:
  the one view of NetworkManager with the fix.
  Example:
  the way back's NetworkManager is an unknown.
- Right now,
  live.
  How:
  stop NetworkManager as iwd starts.
  For good:
  nothing by itself.
  Gives up:
  the link for an association and a DHCP exchange,
  and the guard's test of the next boot.
  Example:
  every session on the link ends.

Ranking:
baseline > later > same evening > live,
because the baseline costs one boot and answers an open question,
a later boot costs time only,
the same evening leaves the way back's daemon unmeasured,
and live tests a path no later boot uses.

### Question O: whether the first rehearsal is run

Stem:
the first rehearsal runs iwd against two simulated radios in a container,
under the real AppArmor profile,
before anything on the machine changes.
It needs one `modprobe` as root.
Run it?

- Run it (recommended).
  How:
  load `mac80211_hwsim` with no radios,
  create two radios inside a container,
  run iwd as a station and as an access point.
  For good:
  nothing;
  the module stays until `rmmod`.
  Gives up:
  a container's scratch,
  an hour of attention,
  and the `modprobe`.
  Example:
  it is where a wrong `[Security]` group or a `/proc` write the profile forbids shows up before a boot.
- Skip it.
  How:
  the switch's own boot is the first run.
  Gives up:
  the cheap find and the audit lines Question G needs.
  Example:
  the first boot is the first time a wrong file name matters.

Ranking:
run > skip,
because it is the only step that finds a broken network file before a boot.
(Fix the recipe first,
Finding 10.)

## What is sound

- The way back script in the page is byte-identical to the one that ran
  (sha256 `ce81a83bb6bdf1251b1781cec91dd20586f4ff94473f6c92db9cb67474fd1fa7`).
- Every source anchor except three is the line the page says;
  the three are all in `tools/hwsim.c` (Finding 10).
- The mask refusal (source `install.c` lines 611 to 626 and my runs);
  the way back now uses `disable` and a runtime mask where needed.
- The two-file offline reinstall (my run;
  README states C and G).
- The mover (my run against the real `nmcli`;
  escaping and validity against ell and iwd source).
- The runtime mask and bus-activation claim (the `net.connman.iwd.service` file;
  `mask --runtime` run;
  `enable` refused under a runtime mask,
  so the order the page uses for those two is forced).
- Eleven of the first read's answers stand
  (two of them with a gap),
  six stand in part,
  and none fails outright:
  see the list of seventeen.
- The honesty of the page's own "not run" and "open" lists;
  the container limits the README states (the bus,
  the pacman sandbox,
  the dummy radio).
- The page's account of what each loss costs (applet,
  Steam,
  connectivity check,
  resolver restart) is sourced.
- The page and its evidence folder contain no private data (section "Privacy scan").

## What I did not check, and why

- The first rehearsal as a whole (radios,
  namespaces,
  `dnsmasq`,
  the router topology):
  not run;
  it needs a host module load as root.
  I checked its kernel facts and its AppArmor attachment only.
- The timer firing 30 s after a real boot,
  boot ordering,
  and the way back on the real card:
  a container's boot clock is the host's,
  and I may not reboot or start units here.
- The way back with a running iwd:
  iwd cannot run in a container without a radio
  (it exits at start in mine).
- The measured journal figures at lines 2220 to 2236
  (107 lines,
  106 gaps,
  32 s,
  387 s,
  715 s):
  the line pattern is not stated and no decision rests on them now.
- NetworkManager's stored connection,
  hidden flag and cloned address:
  I may not read them or run `nmcli` on the machine.
  What the page reports comes from `nmcli`;
  I confirmed only the shapes,
  on a made-up connection.
- IVPN,
  OpenSnitch,
  libvirt and incus claims,
  Steam's behaviour:
  the first read checked them and the revision changed only citations;
  I did not re-fetch them.
- Whether `dnsmasq` will bind to iwd's access-point interface and send advertisements there:
  untested.
- Linting and the rendered Markdown of the page.
- The first reader's clones were used as the source trees;
  I verified their HEADs against the commits the page names.

## Scratch folders I made

- `/home/user/temp/agent/second-gate-read-of-the-iwd-alone-design-2026-11-30/`
  with `extract/` (the page's fenced blocks and the revision diff),
  `fixtures/` (the files I installed in the container,
  taken from the page,
  and my radio helper),
  `tests/` (my run logs),
  and `keep/` (this file).
- One container,
  `second-gate-read-iwd-alone-2026-11-30`,
  started with `--rm`
  and stopped when I finished.
- Nothing else was created,
  nothing under `/etc`,
  `/var` or `/usr`,
  and nothing in the repository.
