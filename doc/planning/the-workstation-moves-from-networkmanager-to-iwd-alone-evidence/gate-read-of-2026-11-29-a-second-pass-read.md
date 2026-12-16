# Gate read of the design that moves the workstation from NetworkManager to iwd alone: a second-pass read, unapproved and not final

Written 2026-11-29,
by a second model reading another model's work.
This is a second-pass read,
unapproved and not final.
It is not independent of the design's author in the project's sense,
and it does not declare anything complete.
The owner decides.

Design read:
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md`
(1737 lines,
commit `9b99fd68a0be34ffe7b10e1618e58d70ba6b63e2` of 2026-11-29T21:42:32-05:00;
every line number below is that file's).
I read the working tree;
when I finished,
`git diff --quiet 9b99fd68a0be34ffe7b10e1618e58d70ba6b63e2 -- <the design>` reported no difference and the file still had 1737 lines,
so the citations are against that commit.

## In one paragraph

As written,
a yes would put the one wireless link behind a recovery mechanism that breaks at its own third `systemctl` call,
and whose second form (after the packages leave) cannot reinstall what it needs while the network is down.
Both are shown by reading,
not by running,
and both are cheap to fix and to test in a disposable guest.
Around that sit several unasked decisions (the guard is armed on every boot and reverts for good,
the owner's connectivity file is deleted,
the recommended address form changes what the router sees on day one),
a mover that writes the passphrase without iwd's escaping,
and a first rehearsal that cannot show several of the things it says it shows.
Seventeen findings:
2 block a yes,
9 should be fixed before the owner is asked,
6 are minor.
No private address,
hardware address,
host name,
network name,
key,
account or VPN server name appears in the design.

## What I read and what I ran

Read whole:
the design (all 1737 lines);
the owner-answers record's section "The network stack,
the library fix,
owed troubleshooting records and Pi" (lines 1257 to 1385) and its section on the IPv6 repair unit (lines 580 to 718);
the NetworkManager solicitation record (read whole;
it was 1764 lines at my first count and 1843 when I finished,
because another session appended its "Installed on this machine" section and the link list while I read;
I re-opened every record line I cite,
and the ones I sampled at the end still say what I quote);
the design round's report (388 lines).

Primary sources opened (scratch clones under `/home/user/temp/agent/gate-read-of-the-iwd-alone-design-2026-11-29/src/`):
iwd at `d003d0e593323b3de427f01284ede81ba61e9dcc` (`git describe` says `3.12`);
ell at `002b32d7c091993c5036956bf92d2444aca1c799` (`0.83`);
NetworkManager at tag `1.58.1` (`7406dfbcc35beed79bf2734e3e7376ead320bd99`,
the commit the design names);
IVPN's `ivpn/desktop-app` at its head (`8e8bee5287a7`,
2026-11-26) and at the installed tag `v3.15.15`;
systemd `src/shared/install.c` at `v262.2` (installed systemd is `262.2-1`),
fetched with `gh api`;
`drivers/net/wireless/virtual/mac80211_hwsim_main.c` at the commit the design cites (`c03c1a14507d`),
fetched with `gh api`.
All 37 anchors the design publishes (22 iwd,
13 ell,
2 kernel) were compared line by line with those trees:
each cited line is the line the design says.
Where the design draws a conclusion from a line,
I read around it;
the places where the conclusion does not follow are findings below.

Installed manuals read:
`iwd.config(5)`,
`iwd.network(5)`,
`iwctl(1)`,
`hwsim(1)`,
`NetworkManager.conf(5)`,
`nmcli(1)`.
(`systemd.network(5)` was not needed:
the design uses no systemd-networkd.)

Machine reads,
all read-only:
`pacman --query --info` for networkmanager,
wpa_supplicant,
plasma-nm,
networkmanager-qt,
networkmanager-openvpn,
networkmanager-vpn-plugin-openvpn,
libnma-gtk4,
libnma-common,
libnm,
ivpn and four optional consumers;
`pacman --query` for versions;
`ls` of `/var/cache/pacman/pkg`;
unit files read with `cat` (iwd,
NetworkManager,
its waiter and dispatcher,
systemd-resolved,
ivpn-service,
opensnitchd,
the IVPN repair unit and timer,
the four units behind `network-online.target`);
`/etc/apparmor.d/iwd`,
`/etc/opensnitchd/default-config.json`,
`/etc/opensnitchd/system-fw.json`,
`/etc/NetworkManager/NetworkManager.conf`,
`/etc/NetworkManager/conf.d/20-connectivity.conf`,
`/usr/lib/NetworkManager/conf.d/*`,
`/usr/lib/udev/rules.d/85-nm-unmanaged.rules`,
`/usr/share/dbus-1/system-services/` (names),
`/usr/share/libalpm/hooks` and the systemd hook script;
`/sys/class/net` (interface names only),
the Wi-Fi device's driver link,
`/proc/sys/net/ipv6/conf/*/use_tempaddr`,
`forwarding` and `accept_ra` (values only);
the first lines of `/etc/resolv.conf` (four lines:
the generated-by comment,
a search line,
the stub listener line and the options line;
I did not copy the search domain),
and `ls -ld` of `/etc/iwd` and `/var/lib/iwd` (neither exists today,
so the mover's `install -d` and the unit's `ConfigurationDirectory=` and `StateDirectory=` create them).
I did not read anything under `/var/lib/iwd`,
any NetworkManager connection file,
any journal,
or `/run/systemd/resolve/resolv.conf` (it holds the router's DNS addresses).

Static checks in scratch,
nothing installed or started:
`systemd-analyze verify` on the design's three unit files (they parse;
the only warnings are that the two programs they run are not installed yet,
and that my extraction caught the closing code fence);
`sh -n` and `shellcheck` on the design's three programs (clean,
apart from a missing shebang line that my extraction dropped);
a regex scan of the design and the NetworkManager record for IPv4,
IPv6,
hardware addresses and host-like words (line numbers only,
nothing copied).

One probe I tried and discard:
an offline `systemctl --user --no-ask-password --root=<scratch>` mask of a regular-file unit.
It returned "Invalid argument" for the control as well (a name with no file),
so it could not show anything,
and Finding 1 rests on the source reading,
not on that run.

No `systemctl` call touched the system manager,
no `sudo`,
no `nmcli`,
no `iwctl`,
no `journalctl`,
no unit,
package,
profile or network change,
no synthetic load,
no commit.
Git was run as plain `git` for the clones only.
The review is the only file I meant to keep.
Everything else I made is scratch under `/home/user/temp/agent/gate-read-of-the-iwd-alone-design-2026-11-29/`,
for the starter to delete:
`src/` (118 MiB:
clones of iwd,
ell,
NetworkManager at 1.58.1 and `ivpn/desktop-app` at v3.15.15,
plus fetched `install.c`,
`mac80211_hwsim_main.c` and a few small files),
`design-files/` (the design's unit files,
scripts and `main.conf` extracted for the static checks),
`iwd-anchors.txt`,
`ell-anchors.txt`,
`enabled-units.txt`,
and `mask-test/` (the failed probe's tree).

## Findings

### Blocks a yes

#### Finding 1: the way back fails at its own `systemctl mask iwd-wait-online.service`, leaving no network stack at all

Text:
the guard script runs under `set -eu` (line 963).
After a failed check it runs `systemctl disable --now iwd.service`,
`systemctl mask iwd.service`,
`systemctl mask iwd-wait-online.service`,
and only then unmasks and starts NetworkManager (lines 1031 to 1038).
The switch installs the waiter's unit as a regular file at `/etc/systemd/system/iwd-wait-online.service` (lines 1166 to 1167).

Source:
`systemctl mask` is `unit_file_mask`,
which calls `create_symlink(&lp, "/dev/null", <config dir>/<name>, force=flags & UNIT_FILE_FORCE, ...)` (systemd v262.2,
`src/shared/install.c` lines 2353 to 2394).
`create_symlink` tries `symlink()`;
on `EEXIST` it calls `readlink`,
translates `EINVAL` (a regular file is there) to `EEXIST`,
and without force returns that error (lines 573 to 627).
`install_changes_add` returns the negative error it was given (lines 299 to 322),
so `unit_file_mask` returns it and `systemctl` exits non-zero with "File '...' already exists".
The script has no `--force`.

Consequence,
in order:
`iwd.service` is already stopped and masked;
the third line fails and `set -e` ends the script;
NetworkManager is still masked and never started;
the stamp was already written (line 1022);
on every later boot the first test of the script finds `iwd.service` masked and exits 0 with "a way back already happened;
nothing to do" (lines 967 to 970).
The machine then has no network stack,
and the guard reports that it is done.
The same line is in the hand-run undo (line 1367),
where nothing stops on failure,
so there it only leaves the waiter unmasked.
The machine has no wired interface (`/sys/class/net` lists `lo`,
`wgivpn` and `wlan0`),
so nothing else can carry a session.

How sure I am:
the source path is short and I read all of it;
I did not get a working run (see the failed probe above).
What fixes it:
do not mask the design's own units (`systemctl disable` them,
or leave them enabled,
they are harmless without iwd);
start NetworkManager before anything fallible and make each later step non-fatal;
and run the restore branch once in a disposable guest (Finding 4).

#### Finding 2: after the second moment the way back cannot reinstall NetworkManager from the files it keeps, and the network is down by definition

Text:
the way back runs `pacman --upgrade --noconfirm /var/cache/iwd-alone-way-back/*.pkg.tar.zst` when NetworkManager is gone (lines 1024 to 1029).
The copies are five files (lines 1335 to 1342,
1229 to 1232,
1486 to 1492).
Stage two removes `networkmanager` and `wpa_supplicant` (line 1349),
after stage one removed `libnma-gtk4` and `libnma-common` (lines 1345 to 1346).
The text says "After stage two the way back still fires and still works" (line 1352).

Machine:
`pacman --query --info networkmanager` lists `wpa_supplicant` under Depends On (a hard dependency,
not optional).
`pacman --query --info networkmanager-openvpn` lists `libnma-gtk4`,
which depends on `libnma-common`.
None of those three is among the five copied files;
all three are in `/var/cache/pacman/pkg` today (3.17 MiB),
which is exactly the cache the design chose not to trust.
`pacman(8)` says `--upgrade` will "install the required dependencies from sync repositories";
with the link down that can only work if the cache still holds exactly those versions,
and a cache is what the design chose not to trust.
One transaction holds all five files,
so the openvpn plugin's two missing dependencies fail the whole set,
NetworkManager included,
although NetworkManager itself needs only `wpa_supplicant` among the missing.

Consequence:
in the one situation the way back exists for,
after the packages are gone,
it fails before it stops iwd (line 1027 comes before line 1032),
so nothing changes and the machine stays offline.
Question four's claim that a week "proves the return path while the packages are still installed" (line 1499) is also not shown by a healthy boot,
which only shows that the guard does nothing (Finding 4).
What fixes it:
copy exactly what restoring the link needs (`networkmanager` and `wpa_supplicant`;
the applet and the openvpn packages are not needed to get a network),
measure that set with a dry transaction,
and test the reinstall with the network cut.

### Should be fixed before the owner is asked

#### Finding 3: the guard is armed on every boot and reverts for good; its IPv6 leg rests on a number its own record contradicts, and on a mechanism iwd does not have

Armed on every boot,
not once.
The design says the stamp "keeps every later boot from repeating it" (lines 1067,
1263).
The stamp is under `/run/iwd-alone/` (line 972),
which is gone at each boot (the design says so itself at line 1392).
The only thing that stops later passes is iwd being masked (lines 967 to 970).
So every boot is judged,
and any boot where the Wi-Fi link has no IPv4 default route about two minutes in (30 s timer plus the 90 s bound,
lines 1066,
986, 993) masks iwd and starts NetworkManager for good:
a power cut where the router comes back after the machine,
the access point out of range,
rfkill on,
a new network.
Putting iwd alone back then means re-running the whole command list (lines 1388 to 1392).
How long the guard stays armed,
and that its revert is one-way,
are decisions the text makes and does not ask.

The IPv6 leg.
The guard waits until 600 s after its start for an IPv6 default route and reverts if none (lines 1004 to 1012).
The design justifies 600 s as "just past" the longest silence of the router,
594 s (lines 1306 to 1316).
I recomputed the design's own gap file:
57 gaps,
minimum 32,
median 377,
maximum 594,
so the arithmetic is right for that boot.
But the NetworkManager record it cites says the 111 gaps over the longer window "run from 203 s to 728 s" (record lines 68 to 70),
so 594 s is not the longest this router has been seen to stay silent.
More important,
the number measures the wrong thing for iwd.
Under iwd the route comes from a solicitation that the router answered in 7 ms and 5 ms in the record's probe (record lines 704 to 717),
not from the router's unsolicited spacing.
And ell stops listening:
after ten seconds without an advertisement `netconfig_ra_timeout_cb` calls `netconfig_failed(AF_INET6)` (ell `netconfig.c` lines 736 to 742,
184 to 197),
which calls `l_icmp6_client_stop` (ell `icmp6.c` lines 638 to 649) and destroys the packet socket.
Solicitations go out at about 0 s,
4 s and about 12 s (ell `icmp6.c` lines 522 to 555),
so at most two or three tries fit before IPv6 is given up for that connection,
and iwd treats an IPv6 failure silently (iwd `netconfig.c` lines 675 to 687 notify only for IPv4).
The design states the ten seconds twice (lines 255 to 257,
1317 to 1319) but does not carry the consequence to the guard:
no advertisement in the first seconds means no IPv6 until the next connection,
and waiting 600 s changes nothing.
The guard would then,
about ten minutes after boot,
stop the Wi-Fi daemon and start another on a machine whose IPv4 works,
dropping the link under every running session,
because of a loss of two multicast packets or an IPv4-only day.
The report's reason for 600 s over 10 s (report lines 300 to 302) is that a router slower than this one would trip a 10 s bound;
but a router slower than ten seconds is also one iwd never configures.

What would change this:
make the IPv6 check a journal line,
not a trigger,
or ask the owner whether IPv4-only is a failure;
arm the guard for a stated number of boots or until the owner disarms it;
say in the text that the stamp is per boot.

#### Finding 4: nothing exercises the guard's restore branch, and the command list does not stop when a step fails

The restore branch (lines 1021 to 1039) is the one piece every other step depends on,
and it is not run by any rehearsal on the machine that runs it.
The first rehearsal says it proves "the way-back unit's three checks and its restore path when a check is made to fail" (lines 765 to 766),
but the script reads `/sys/class/net`,
calls `systemctl` and `pacman` on the host,
and the design says nowhere how it is pointed at a namespace without acting on the real services.
Run against the host as written it would mask the host's `iwd.service` and start the host's NetworkManager.
The report says no container or guest was used because "nothing in this design needed one" (design lines 1673 to 1675,
report 328 to 331).
This restore branch is exactly what a disposable guest can run (a systemd guest with NetworkManager and iwd installed and no radio),
including the `systemctl mask` behaviour of Finding 1 and the offline reinstall of Finding 2.

The command list (lines 1158 to 1194) is a plain sequence "run as root by the session,
in this order" with no stop on failure.
The safety of the order depends on step 2 (the secret mover) succeeding before step 4 masks NetworkManager.
If step 2 exits non-zero and the session carries on,
NetworkManager is masked,
iwd has no network file,
the first boot cannot connect,
and Finding 1 applies.
What fixes it:
say "stop at the first failing step" in the text and run each step under a check;
test the restore branch with the network cut in a guest before the owner is asked.

#### Finding 5: the secret mover writes the passphrase without iwd's escaping, prints the network name, and carries only two values

Escaping.
`move-secret` writes `printf 'Passphrase=%s\n'` (line 1130).
`iwd.network(5)` (FILE FORMAT):
values are written as is except five characters that "may be backslash-escaped:
space,
\t,
\r,
\n and backslash itself.
The latter three must be escaped.
A space character must be escaped if it is the first character".
ell's reader returns NULL for a backslash followed by anything but `s`,
`n`,
`t`,
`r` or `\` (ell `settings.c` lines 175 to 215),
and iwd then finds no passphrase and returns `-ENOKEY` (iwd `network.c` lines 655 to 657).
So a passphrase with a backslash,
or a first-position space,
is written wrong or unreadable and the mover prints success.
iwd also accepts only 8 to 63 printable ASCII characters (iwd `crypto.c` lines 524 to 546) and refuses others as "invalid Passphrase format" (`network.c` lines 659 to 662),
a limit that matters for a WPA3 password that NetworkManager stored.
The page documents the file name rule carefully and not the value rule.
The mover's file name rule itself is right (`storage.c` lines 279 to 298;
I compared the hex form and the lower-case rule).

What it prints.
The last line prints `$target`,
which holds the network name (line 1134),
against the page's own "prints neither value" and "no value was printed" (lines 1090,
1134),
and line 1386 tells the owner to use the printed name later.
The name then sits in an agent session's transcript.

What it carries.
Only the name and the passphrase.
The design says it read six connection keys with `nmcli --get-values` (lines 1623 to 1625) and does not name them.
iwd has per-network settings the mover never writes (`[Settings] Hidden=true`,
static `[IPv4]` addressing;
`iwd.network(5)`),
and the page does not say whether this connection uses any.
I did not read the connection and could not.

Where the secret may not be.
A sibling record in this repository (`doc/runbook/cloudflare-gateway-secure-dns.md`,
lines 27 to 31) says that on the owner's KDE desktop the Wi-Fi key was stored agent-owned in the keyring and `nmcli` could not read it non-interactively.
That record is for another host,
so it proves nothing here,
but a one-line probe of the connection's key-storage flag,
which prints no secret,
is the cheap check and the design does not run it.
The mover's own empty-value exit (lines 1112 to 1115) is the right failure;
Finding 4 is about what the session does after it.

Smaller:
the temporary file `/var/lib/iwd/.move-secret.XXXXXX` stays behind,
holding the passphrase,
if `mv` fails (lines 1126 to 1132),
and there is no trap.

#### Finding 6: the recommended `AddressRandomization=network` changes what the router sees on the first boot, adds a driver-dependent failure to the same boot, and Question three says neither

The design recommends `network` (lines 496 to 498,
888 to 891,
1451 to 1475).
Today the link uses the card's permanent address (the NetworkManager record says so at its line 1395).
With `network` iwd generates a different address from a hash of the network name and the permanent address (iwd `wiphy.c` lines 832 to 846;
`iwd.config(5)`),
changes it with the link powered down (`netdev.c` lines 3792 to 3842),
and the DHCP client and the router see that address from the first connection.
So on day one the router sees a new device:
a new IPv4 lease,
and any reservation,
access list or port forward keyed on the old address stops matching.
Question three lists "a DHCP reservation keyed on the address breaks" only under `once` (line 1463) and not under the option it recommends.
The owner knows whether such a rule exists;
the design does not ask.

The second cost is a failure mode.
iwd's own comment says a failed address change "would result in a failed connection" (`netdev.c` lines 3783 to 3786).
This machine's driver is `ath12k` (`/sys/class/net/wlan0/device/driver`),
a Wi-Fi 7 device;
the simulated radios of the first rehearsal prove nothing about it,
and I found no record of iwd 3.12 with this card and a changed address in the repository.
Question six rests on the principle that "switching the daemon and the profile in the same boot puts two unknown changes on one return path" (lines 1547 to 1549);
the same principle applies here:
a daemon and an address change on one return path,
with a return path that does not yet work (Finding 1).
What fixes it:
ask the owner about router-side rules,
and put `AddressRandomization=disabled` in the first boot's file,
adding `network` once the link has held;
or state why this one is different.

#### Finding 7: the owner's connectivity file is deleted without being asked and without a copy, and the way back does not return to it

The owner's file `/etc/NetworkManager/conf.d/20-connectivity.conf` says in its own comment that the owner asked for checks to go to Cloudflare on 2026-11-18.
The switch deletes it (lines 450 to 452,
1137 to 1142,
1187 to 1188,
1236).
No question covers it,
and no copy is kept.
Question five promises the way back "returns to it unchanged" (line 1507) and that "a guard that fires unattended should restore the connection the owner actually has" (lines 1523 to 1525);
after the deletion a restored NetworkManager reads the package's file (`/usr/lib/NetworkManager/conf.d/20-connectivity.conf`,
which points at the distribution's own check address),
the setting the owner moved away from.
The cost of keeping the file (a `mv` aside) is nothing,
and the file does harm nowhere while NetworkManager is masked.

#### Finding 8: the first rehearsal cannot show several of the things the page says it shows, and misstates how its radios are made

Radios are created in place.
The text says "a wiphy is created in the initial namespace and moved,
not created in place" (lines 742 to 745) and builds on it the `iw phy ... set netns` step,
"the radios exist in the host's namespace for the moment" (lines 776 to 777) and the NetworkManager unmanaged line (lines 709 to 716,
746 to 750).
The kernel file the design cites says otherwise for the path it uses:
`mac80211_hwsim_new_radio` does `if (info) net = genl_info_net(info); else net = &init_net; wiphy_net_set(hw->wiphy, net);` (mac80211_hwsim_main.c lines 5715 to 5718,
at the cited commit),
and lines 51 and 7553 (the cited ones) are the module-parameter path that uses the initial namespace.
A radio made by netlink from inside the namespace appears in that namespace.
iwd's `hwsim` has `--create` and `--nointerface` (`tools/hwsim.c` lines 3154 to 3158,
1893 to 1936),
which makes radios with no interface,
so no device exists for NetworkManager to see.
The page never names `--nointerface`.
The unmanaged line is then at best unnecessary and at worst keyed on a name that is only known after the fact and covers only the station,
not the access point's radio.
`NetworkManager.conf(5)` says only that certain settings are reloaded at run time by SIGHUP or the D-Bus Reload call (lines 39 to 40);
the page lists neither a reload nor a restart among the host changes (lines 718 to 754),
so whether the line takes effect in time is not shown.

The resolver calls cannot be shown.
The page says the rehearsal proves "the resolver calls" (line 763).
iwd's systemd method returns early with only a log line when `org.freedesktop.resolve1` is not on its bus (`resolve.c` lines 180 to 181,
332 to 340:
`is_ready` is set only when the name appears).
The rehearsal's bus is a private one (lines 704 to 708) with no resolver on it,
so no call is made.
The page does not say a stand-in for `systemd-resolved` is run there.

The topology cannot show reachability as written.
Both radios,
the access point and iwd as a station sit in one namespace under one daemon (lines 690 to 704).
iwd's access point hands out its own local address as the gateway when none is configured (`src/iwd.ap.rst` lines 168 to 172),
so the station's gateway is the same host's own address;
what can be shown is the lease,
the address and a route entry,
not that anything crosses the radio link.
Whether the kernel accepts such a route I did not test.
iwd's own harness separates the two sides into different namespaces for exactly this (`autotests/testAP/validation.py` lines 20 to 39;
`util/testutil.py` lines 232 to 240 pings between two namespaces),
and its same-namespace DHCP test turns the IP checks off (`autotests/testAP/dhcp_test.py`,
`ip_checks=False`).
The page names no layer-2 path from the "router behind a veth pair on the access point's side" (lines 693 to 698) to the radio:
without a bridge or a router bound to the access point's own interface,
its advertisements do not reach the station,
and the page names neither.

What the radios cannot reach.
iwd's access point is WPA-PSK only (`src/iwd.ap.rst` lines 93 to 103),
so the rehearsal associates with WPA2 and the SAE path the real WPA3 network takes (`network.c` lines 623 to 679,
the point-writing and file rewrite) is unexercised.
iwd is started by hand,
not through `iwd.service`,
so the unit's `ProtectSystem=strict`,
`DevicePolicy=closed`,
`CapabilityBoundingSet`,
`LimitNPROC=1` and state-directory handling (unit file on this machine) are not exercised either.
The real DHCP server's options,
the real router's flags,
the real card and its firmware,
suspend and resume,
and the boot-time ordering of units are all outside it (the page lists the first three at lines 768 to 772).

What it does give,
and the page leaves unused:
the run is under the real profile,
in complain mode,
so it would produce complain-mode audit lines for every access the profile lacks (see Finding 16),
which is the evidence Question six asks for.

#### Finding 9: the design predates the libndp fix and does not mention it

The owner chose "Install the library fix" and the package was installed at 2026-11-29T22:08:09-05:00 (NetworkManager record lines 1731 to 1809;
owner-answers record lines 1316 to 1333;
`pacman` now reports libndp `1.9-1.2`).
It takes effect when NetworkManager next starts.
The design (written 21:21 to 21:42) never mentions it;
it still presents the router's silent gaps as the live defect that the switch ends (lines 633 to 636,
1306 to 1316).
Two consequences.
The first boot with the fix is the only way to see what NetworkManager does now;
the record's own "Open" says to read it (record lines 1801 to 1805).
If the switch is at that same boot,
the baseline is never seen and the way back's NetworkManager is an unknown too.
And the 600 s bound was derived from a defect that may be gone.
What fixes it:
say in the design that the switch follows one boot on NetworkManager with the fix,
and re-derive the bounds after reading that boot.

#### Finding 10: the questions leave out decisions the text makes, and one ranking is inverted

Not asked and settled in the text:
that the guard is armed on every boot and reverts for good (Finding 3);
that the owner's connectivity file is deleted (Finding 7);
that the first rehearsal is run,
with its module load and unload and root (lines 718 to 754;
the page's "Open" list at lines 1680 to 1688 holds it and no question does);
which boot the switch happens at and that it is a boot,
not live (lines 843 to 875;
the report calls it a choice at lines 291 to 296);
that the waiter counts IPv4 only and gives up after 90 s (lines 127 to 136),
with the 90 s admitted to be the author's factor of five (lines 1302 to 1304);
that `/etc/resolv.conf` becomes a link (lines 117 to 119,
1177).
The page says "each is a question in 'The questions left for the owner'" about every dependency pick (line 80);
the address configuration,
`iwctl` and supplicant picks (lines 82 to 98,
138 to 161) are not.

Inverted ranking.
Lines 833 to 835 say the second rehearsal (none,
with the way back as the test) "ranks over the third because it catches a wrong passphrase,
a wrong `[Security]` group and a broken netconfig path before they cost a boot,
which the third catches only by the machine coming back on NetworkManager after its bound."
Those are the properties of the rented machine (the third),
not of "none".
The text as written gives a reason for the opposite order,
and the report repeats the contradiction:
its list puts none above the rented machine and its reason line says the rented machine ranks over none (report lines 164 to 168 and 176 to 178).
Not a real choice:
options that are listed "only to be dismissed" (Question two's third option,
line 1441;
Question seven's third,
lines 1564 to 1567;
Question one's `none`,
which gives no DNS).

#### Finding 11: "Nothing here starts iwd" is not true while `iwd.service` is bus-activatable

The page says the unit file's presence is inert while the unit is disabled (lines 746 to 750) and that nothing starts iwd before the reboot (lines 865 to 866,
1156).
`/usr/share/dbus-1/system-services/net.connman.iwd.service` is installed here and says `SystemdService=iwd.service`.
Any client that asks the system bus for `net.connman.iwd` starts the unit,
for example `iwctl` run by hand or by an agent to look.
Once `/etc/iwd/main.conf` (with `EnableNetworkConfiguration=true`) and the network file are in place,
that start would,
by my reading of the unit and of iwd's autoconnect (read,
not run),
put iwd's netconfig and an association attempt on the one radio while NetworkManager and `wpa_supplicant` still own it,
which is the link every session uses.
The design's own rehearsal arm sets `DBUS_SYSTEM_BUS_ADDRESS` only for the namespaced daemon (lines 704 to 708);
a stray `iwctl` outside that shell reaches the real bus.
What fixes it:
write `main.conf` and the network file as the last step before the reboot,
keep a runtime mask of the unit until then,
and tell sessions not to call `iwctl` in the interval.

### Minor

#### Finding 12: the route preference claim is inverted for IPv4

Line 274:
iwd's default routes at metric 300 "are preferred over any metric-less route another program might install".
`iwd.config(5)` says "The route with lower priority offset is preferred".
An IPv4 route with no metric has metric 0 and wins over 300;
only an IPv6 route with no metric (1024) loses to it.
I did not measure what routes the VPN client leaves on the machine,
so I cannot say the effect is real here.

#### Finding 13: the libvirt claim cites a rule file that does not name libvirt bridges

Lines 647 to 650 say NetworkManager leaves libvirt bridges alone "through the package's `/usr/lib/udev/rules.d/85-nm-unmanaged.rules`".
That file marks `vboxnet*`,
`vmnet*`,
`vnic*`,
non-`eth` `veth` devices and USB gadgets and nothing else.
The conclusion (nothing to conflict once NetworkManager is gone,
iwd touching only wireless devices) stands;
the cited reason is not in the file.

#### Finding 14: optional users of NetworkManager and its Qt library are missing from "Who else reacts"

`pacman` lists optional consumers the page's reverse-dependency tree does not show:
`firefox` and `firefox-developer-edition` for `networkmanager` ("Location detection via available WiFi networks");
`ksystemstats` ("network usage monitor"),
`plasma-workspace` and `plasma5support` ("IP based geolocation") and `kdeplasma-addons` ("POTD wallpaper") for `networkmanager-qt`.
They degrade rather than fail,
and `networkmanager-qt` leaves in the first stage of the second moment.
The owner should read them in the list before saying yes to "no network control".
What I searched for other programs that name NetworkManager,
and what it found:
the literal bus name `org.freedesktop.NetworkManager` in `/usr/lib/systemd/{system,user}` and `/etc/systemd/{system,user}` appears only in NetworkManager's own units and `nm-priv-helper.service`;
the wider names (`NetworkManager`,
`nm-dispatcher`,
`nm-online`) add only comments in the three `wpa_supplicant*@.service` files and one ordering line,
`After=... NetworkManager.service connman.service`,
in `xfs_scrub_all.service` (vendor unit;
an `After=` on a masked unit does nothing);
`/usr/share/dbus-1/system-services/` holds `org.freedesktop.nm_dispatcher.service` and `org.freedesktop.nm_priv_helper.service` and no `org.freedesktop.NetworkManager.service`;
`find` for files under the dispatcher folders of `/etc/NetworkManager` and `/usr/lib/NetworkManager` finds none;
the repository,
searched with `--hidden` (so `.agents` and `.github` are included;
`.git`,
`.claude/worktrees`,
`node_modules`,
`target` and `dist` excluded) for the bus name,
`nm-dispatcher`,
`dispatcher.d`,
`nm-online` and `nmcli`,
hits only records,
a runbook,
an audit evidence file and three music-player sources whose matches are unrelated words.
I did not search the contents of every file on the machine,
only those places.

#### Finding 15: iwd does not re-send a link's DNS when systemd-resolved restarts; NetworkManager does

iwd sets `is_ready` when the resolver's name appears and clears it when it goes (`resolve.c` lines 332 to 340) and sends nothing on reappearance.
NetworkManager re-sends on a new owner (`src/core/dns/nm-dns-systemd-resolved.c` lines 928 to 952).
So a restart of `systemd-resolved` (its unit has `Restart=always`) leaves the Wi-Fi link without its servers until the next connection.
`iwd.service` is not ordered after the resolver,
but the resolver is `Before=sysinit.target` (unit file),
so a boot-time race is not the issue.
The guard's checks do not look at DNS (the page says so at lines 820 to 821);
this is a loss of a property NetworkManager has and the page does not list among the losses.

#### Finding 16: the profile "allows the pieces iwd needs" is not the whole picture, and iwd writes four settings, not two

Lines 517 to 526 and 93,
764 say iwd needs two `/proc` writes,
`accept_ra` and `optimistic_dad`,
and that the profile allows what iwd needs.
ell's netconfig also writes `addr_gen_mode` and reads and may write `disable_ipv6` (ell `netconfig.c` lines 1956 to 1967),
and on stopping restores `disable_ipv6` and `optimistic_dad` (lines 2165 to 2177).
`/etc/apparmor.d/iwd` lines 38 to 47 list `arp_*`,
`drop_*`,
`ndisc_*`,
`accept_ra` and `optimistic_dad` only.
It has no `dbus` rule either.
Harmless in complain mode,
which the page recommends keeping (Question six);
it matters to the page's account of what enforcing would take.

#### Finding 17: wording and count errors, none of which changes a decision

- Line 218 to 219:
  "Nothing in the path touches a raw socket".
  The DHCPv4 broadcast and the solicitation use `AF_PACKET` sockets (ell `dhcp-transport.c` lines 236 to 262 and 455 to 467,
  `icmp6.c` line 124).
  The conclusion holds (the refusal is in the hook for `PF_INET` and `PF_INET6` sends,
  record lines 165 to 186) but "raw" invites the reader to confuse it with the raw ICMPv6 socket that fails.
  All inet sends in ell's configuration path do set a family (`dhcp-transport.c` line 326,
  `dhcp.c` lines 359 and 483,
  `dhcp6-transport.c` lines 93 and 131);
  I checked each.
- Lines 366 to 369:
  "the pre-shared key cannot be derived back from the passphrase" is the wrong way round;
  iwd's own comment is "PSK can be generated from the passphrase but not the other way" (`network.c` line 654).
- Line 1308:
  "57 lines ... The 57 gaps":
  57 gaps need 58 lines (the report says 58).
- Line 429:
  "the rehearsal's first arm masks NetworkManager while the real link stays on".
  No such arm exists in "The rehearsal" (lines 667 to 840),
  and masking does not stop a running daemon.
  `org.freedesktop.NetworkManager` has no bus-activation file on this machine,
  so a masked NetworkManager already gives the Steam failure shape from the first boot,
  not only after the packages go.
- Lines 467 to 468 and 657 to 662:
  `incus.service` is "disabled and inactive",
  but `incus.socket` is enabled here,
  so the first client of that socket starts the service,
  which `Requires=network-online.target`.
- After a way back,
  NetworkManager's default is to keep the interface's current address;
  iwd's derived address would stay until the next boot.
  I did not check this default in the NetworkManager source;
  it is a doubt,
  not a finding.

## Walking the switch, step by step

Times are bounds taken from the design's scripts and units unless a source says otherwise;
nothing here was run.

- Steps 0 and 1 (lines 1159 to 1171):
  files are written.
  No change to the link.
  If `main.conf` and the network file exist,
  any bus call to iwd starts it on the live radio (Finding 11).
- Step 2,
  the mover (line 1174):
  no change to the link.
  A silent wrong passphrase (Finding 5) is the one way this step succeeds and the first boot cannot connect.
  A failed step with the session carrying on (Finding 4) is the other.
- Step 3,
  the link at `/etc/resolv.conf` (line 1177):
  live,
  before the reboot.
  The file today is a regular file that points at the same stub,
  and the stub file exists now.
  `NetworkManager.conf(5)` says a symlink is left alone by NetworkManager in its default mode,
  so I expect no outage;
  I did not measure.
- Step 4,
  masks and enables (lines 1180 to 1185):
  `mask` does not stop a running unit,
  so NetworkManager keeps the link until shutdown;
  `enable` starts nothing.
- Step 5 (line 1188):
  deletes the owner's file;
  no live effect;
  not undoable by the guard (Finding 7).
- Step 6 (lines 1191 to 1193):
  reloads the manager and reads status;
  no effect on the link.
- Reboot:
  the link is down from shutdown until iwd associates and gets a lease.
  The design gives no figure for that and none can be taken from the rehearsal (simulated radios).
  If it works,
  the waiter ends within its 90 s bound and the four units behind the target start.
- If iwd cannot connect (wrong passphrase,
  refused address change,
  hidden network,
  DHCP failing four times,
  which iwd treats as an IPv4 failure that ends the association,
  `netconfig.c` lines 675 to 687):
  the guard starts about 30 s after boot,
  waits up to 90 s,
  and then runs the restore branch.
  That is two to two and a half minutes of no network,
  and then Finding 1:
  the restore branch stops at the third `systemctl` line,
  leaving no network for good,
  with the guard marking itself done on every later boot.
  Nothing else reaches the machine:
  it has no wired interface,
  and the guard is the only mechanism.
- If iwd connects but IPv6 does not arrive in iwd's first ten seconds:
  IPv4 works for about ten and a half minutes;
  then the guard stops iwd and starts NetworkManager,
  dropping the link under running sessions,
  and Finding 1 applies to it as well (Finding 3).
- The way back from a state where iwd never connected:
  it needs the carrier and route tests to fail (they do),
  a stamp absent (it is,
  after boot),
  and then it fails at `mask iwd-wait-online.service` before NetworkManager is unmasked (Finding 1).
  If the guard did reach `pacman` in the second-moment state,
  Finding 2 applies.
- The second moment (lines 1334 to 1350):
  removing packages does not touch a link iwd runs.
  It is when the way back becomes impossible (Finding 2).

## What each claim about iwd alone rests on

Carried by the cited lines (I compared each line and read around it):
the key and default of `EnableNetworkConfiguration` (netconfig.c lines 760 to 767,
`iwd.config(5)`);
DHCP attempts and the ell client (netconfig.c lines 55 and 731 to 732,
ell `netconfig.c` lines 1998 to 2001);
packet-socket solicitation,
sent at once,
interval starting at 4 s (ell `icmp6.c` lines 124,
223,
522 to 555;
iwd `netconfig.c` line 738);
kernel router handling off (ell `netconfig.c` line 1379);
EUI-64 from the interface's current hardware address (ell `netconfig.c` lines 744 to 768,
1981);
the managed flag starting DHCPv6 (ell `netconfig.c` lines 1242 to 1253);
route priority carried to every route (ell `netconfig.c` lines 213,
275, 1172) and the default 300 (iwd `netconfig.c` lines 771 to 774,
`iwd.config(5)`);
the resolver handoff as D-Bus calls,
three method values,
`systemd` the default (iwd `resolve.c` lines 183 to 187,
241,
304 to 315,
622 to 625,
604 to 612);
the per-network address from SHA-256 over name and permanent address (iwd `wiphy.c` lines 832 to 846),
the range setting (lines 792 to 816);
the file name rule and the three suffixes (iwd `storage.c` lines 279 to 298,
`common.c` lines 36 to 49);
the state directory and mode (the installed unit:
`StateDirectory=iwd`,
`StateDirectoryMode=0700`);
the write by temporary file and rename (iwd `storage.c` lines 145 to 183),
mode 0600 by `mkostemps`.

Resting on reasoning alone,
or on the author's choice,
or not shown:
that a hardware address "is hidden in both places" under `network`:
the source shows the association address and the interface read for the identifier,
but nothing in the design shows that nothing else carries the permanent address (scan requests,
the link-local address that the kernel regenerates;
ell toggles `addr_gen_mode` for that,
`netconfig.c` lines 1956 to 1958,
which the page does not mention);
the 18.2 s and the 90 s (measured once;
the factor is the author's,
as the page admits);
the 600 s bound (Finding 3);
that the profile's complain mode lets iwd's real sends through (the NetworkManager record's probe imitates the send's shape and did not run iwd;
the record says so at lines 625 to 633);
that the machine's real DHCP server and router behave like the rehearsal's;
that `systemd-resolved` receives the calls on the real boot (no race at boot,
shown by the unit ordering;
no re-send after a restart,
Finding 15);
Steam's behaviour (read from a tracker and a log,
not run);
that IVPN's rule building races less under iwd (the page says "the window nearly closes",
lines 633 to 636):
plausible,
unmeasured,
and it assumes the first advertisement arrives (Finding 3).

## The rehearsals

First (simulated radios in a namespace,
under the real profile).
It shows:
iwd 3.12 and ell 0.83 under this kernel and this profile in complain mode,
the DHCPv4 exchange with iwd's own server,
a solicitation and an advertisement from `dnsmasq` if a path exists (Finding 8),
the address iwd forms,
the routes with priority 300,
the four `/proc` writes (and the complain-mode audit lines for the rest).
It does not show (beyond the page's own list of four things at lines 768 to 772):
the resolver calls (no resolver on the private bus);
anything crossing a radio link,
in a one-namespace layout;
SAE,
since the access point is WPA2-only;
the unit's sandbox,
the bus activation path,
boot ordering,
the timer and the waiter at boot;
the real driver (`ath12k`),
its firmware,
the address change on it,
suspend and resume;
the real restore branch of the guard.
It also asks the host for more than it needs (Finding 8:
no move,
no unmanaged line,
no window if the radios are created in place).

Second (rented machine).
The page ranks it last and says what it cannot reproduce;
I agree with that list.
Its reason for ranking against "none" is inverted (Finding 10).

Third (none,
the way back as the test).
The page says it "proves the real thing" on the real card (lines 811 to 815).
It proves the real thing only if the way back works,
and the way back is the part nothing has run (Findings 1,
2 and 4).

Left unexercised by all three:
the guard's restore branch,
the reinstall from the kept files,
the real driver with a changed address,
SAE,
the first `iwd` boot's ordering against the VPN client's rule building and the repair unit's timer.

## Who else reacts

Checked and found consistent with the page:
IVPN:
no hit for `networkmanager`,
`nmcli`,
`wpa_*`,
`iwctl` or `net.connman` under `daemon/` at the head and at the installed tag `v3.15.15`,
nor in the whole tree for the first three;
the six cited places (netlink listener lines 96 to 99,
change detector lines 42 to 71,
resolvectl calls,
the split-tunnel script lines 156 and 162,
the two-second re-run,
the Wi-Fi scan) are the same at the installed tag.
The page read the head,
not the installed 3.15.15;
that does not matter for these lines.
(The `resolvectl` lines the page names,
`dns_linux_resolvectl.go` lines 114 to 116,
are comments;
the calls are at lines 67 to 138 of the same file.)
IVPN's resolver mode is chosen by `resolvectl` being present (`dns_linux.go` lines 67 to 90),
not by who wrote `/etc/resolv.conf`.
OpenSnitch:
`DefaultAction` is `allow` and `InterceptUnknown` is false in `default-config.json`;
`system-fw.json` accepts DHCPv4 and DHCPv6 replies and all ICMPv6,
drops other DHCP broadcasts,
and names no program.
The page makes one claim about rules it could not read ("No rule needs to be added for iwd",
line 611);
the file-level table supports the traffic part and the per-program rules were not read,
as the page says.
The ordering unit for the firewall (`opensnitchd.service`:
`Before=network-pre.target`) is the same hook `iwd.service` uses (`After=network-pre.target`),
as NetworkManager's was;
the page does not state it and it holds.
The IPv6 repair unit:
it parses `ip -6 route show default` for the device name and nothing else (`package/firewall/ivpn-ipv6-rule-repair/src/machine.ts` lines 250 to 285);
an iwd route has the same fields;
the unit's premise is that a default route arrives eventually (Finding 3).
libvirt,
podman:
nothing to conflict;
the page's libvirt citation is wrong (Finding 13).
incus:
see Finding 17 (the socket).
Not on the page:
the optional consumers (Finding 14),
the D-Bus activation file of iwd (Finding 11),
the saved NetworkManager connection beyond two values (Finding 5).

## Every file the design would write

- `/etc/iwd/main.conf` (lines 881 to 898):
  correct by `iwd.config(5)`:
  `EnableNetworkConfiguration` and `AddressRandomization` in `[General]`;
  `NameResolvingService`,
  `EnableIPv6` in `[Network]`;
  every value is in the manual's list.
  The content is the page's,
  with the choice in Finding 6.
- `/usr/local/lib/iwd-alone/wait-online` and `iwd-wait-online.service` (lines 902 to 954):
  syntax is right (unit verified statically;
  script `sh -n` and shellcheck clean).
  Behaviour:
  stops at a carrier and an IPv4 default route;
  gives up at 90 s with a failing exit,
  which does not fail the target.
  Claims nothing about DNS.
- `/usr/local/lib/iwd-alone/way-back`,
  `iwd-alone-way-back.service` and `.timer` (lines 958 to 1073):
  syntax is right;
  behaviour wrong at the third `systemctl` line (Finding 1),
  armed on every boot (Finding 3),
  cannot reinstall in the second state (Finding 2).
  `TasksMax=32` for a run that includes `pacman` and its hooks was not measured.
- `/etc/resolv.conf` as a link (line 1079):
  sound by `NetworkManager.conf(5)` (symlink left alone).
- `/usr/local/lib/iwd-alone/move-secret` (lines 1086 to 1135):
  the type match is right (`nmcli` prints the raw `802-11-wireless` in terse mode:
  `src/nmcli/connections.c` lines 270 to 290),
  the file name rule is right;
  the value is written unescaped (Finding 5);
  the name is printed;
  the temp file is left behind on failure.
- The removal of `/etc/NetworkManager/conf.d/20-connectivity.conf` (lines 1140 to 1142):
  Finding 7.
- Missing from "Every file,
  with its whole content",
  though the design would write or run them:
  the rehearsal's own files (the access point's `.ap` file,
  the router's `dnsmasq` configuration,
  the private bus's configuration and policy,
  the namespace setup,
  the NetworkManager line),
  which the brief asked for with their whole content and which the page describes only in prose (lines 683 to 754);
  the copy list and the reinstall set of the second moment,
  which must differ from the five files (Finding 2);
  a stop-on-failure wrapper for the command list (Finding 4).

## The questions for the owner

Real choices with a stated mechanism,
what is stored and what is given up:
one (resolver),
four (when the packages go),
five (the second copy of the passphrase),
seven (the two libraries).
Real,
with a gap:
two (the waiter's semantics and bound are inside the first option and not a choice),
three (Finding 6),
six (the profile's coverage is understated,
Finding 16).
Decisions settled in the text,
not asked,
are in Finding 10.
No question decouples the address form's two effects (the radio address and the IPv6 identifier):
`network` and `once` and `disabled` all give up a stable-privacy identifier,
which the page states at lines 489 to 492 and Question three does not list as something every option gives up.
Where a question bundles:
Question four joins "after the first boot has held" with "a week" and with "five copied files" (the last is wrong,
Finding 2).

## Private details

The design contains no IPv4 address,
IPv6 address,
hardware address,
host name,
network name,
key,
account name or VPN server name.
Scan results,
line numbers only:
no IPv4 literal other than one line (105) that holds the loopback stub address of the resolver,
which is not private;
no hardware address literal;
one line (410) that matches an IPv6 pattern because it holds a clock time;
line 409 holds a path under a home folder (`~/.local/share/Steam/logs/...`),
generic;
the interface name `wlan0` appears at several places (for example lines 1201 and 1204);
it is a device name,
not a network name.
The page keeps the connection's and the network's names out,
as it says (lines 1623 to 1625).
The NetworkManager record I also scanned:
only clock times match the IPv6 pattern.
What I did not scan:
the report (not in the repository).

## What is sound

- Every one of the 37 published anchors is the line the page describes.
- The page is honest about what it did not read (OpenSnitch rules,
  libvirt and incus definitions,
  connection files,
  journals of earlier boots) and about its own factor of five.
- The statistics of the advertisement gaps are right for that boot (57 gaps;
  32,
  377,
  594).
- `main.conf` is valid by the manual,
  and `iwd`'s defaults for network configuration,
  resolver method and route offset are as stated.
- The four units behind `network-online.target`,
  and that `incus.service` has `Requires=network-online.target`,
  are as stated;
  the waiter's ordering is the same as NetworkManager's was (the installed `NetworkManager-wait-online.service`:
  `WantedBy` and `Before` the target,
  bounded at 60 s).
- `/etc/resolv.conf` as a link to the stub is left alone by NetworkManager in its default mode,
  in both directions.
- The machine has no wired interface and no NetworkManager dispatcher script;
  there is no hidden Ethernet or hook to lose.
- `iwd`'s sends in the address path set an address family or use packet sockets;
  the AppArmor refusal that started this has no counterpart there (checked in ell).
- The mover's file-name rule,
  hex form and suffix match iwd's code;
  the unit files parse.
- The page's reading of NetworkManager's address-generation default is what the cited lines say:
  `src/libnm-core-impl/nm-setting-ip6-config.c` lines 1096 to 1108 (1.58.1) give the RFC 7217 form for "stable-privacy" and say "default" falls back to "stable-privacy" when no global default is set (this machine's NetworkManager files set none).
  One nuance,
  lines 1109 to 1113:
  a keyfile profile that lacks the key reads as "default-or-eui64",
  which falls back to EUI-64.
  The page reports `default` from `nmcli`,
  and the NetworkManager record independently observed (its lines 1395 to 1396) that neither global address is formed from the hardware address,
  so the two agree.
- The state directory lines the page cites from `src/iwd.service.in` (lines 25 and 26:
  `StateDirectory=iwd`,
  `StateDirectoryMode=0700`) are there,
  and match the installed unit.
- `/etc/NetworkManager/system-connections/` is left in place by the design,
  which is the right way to keep a way back for the connection's other settings.
- No private data in the design.

## What I did not check, and why

- NetworkManager's connection:
  its key-storage flag,
  whether the network is hidden,
  any locked access point,
  any static address or DNS,
  any cloned address.
  I may not read the files and may not run `nmcli`;
  the six keys the page read are not named.
- The timings the page took from the system manager (`ActiveEnterTimestampMonotonic`:
  22.49 s,
  40.69 s,
  40.69 s):
  I may not ask the system manager,
  so I did not re-measure them.
- The journal of this boot,
  the audit log,
  OpenSnitch's rules,
  libvirt's and incus's definitions:
  root-only or forbidden.
- Steam's behaviour without NetworkManager (issues 4979 and 13692):
  the trackers were not fetched.
- iwd 3.12 on this card (`ath12k`) with WPA3,
  a changed address,
  power-save defaults and suspend and resume:
  no source or measurement;
  I did not read the driver.
- Whether `pacman --upgrade` of the five files would pull the three missing packages from the cache offline:
  I relied on pacman's documented dependency resolution and the installed dependency lists,
  and did not run a transaction.
- Whether the kernel accepts a default route whose gateway is the same host's own address (the one-namespace rehearsal):
  I did not create a namespace.
- NetworkManager's default for keeping the interface's address after another daemon changed it.
- The rendered page,
  its lint,
  and its Markdown style.
- IVPN's runtime order with iwd at boot,
  and the rented-machine rehearsal's cost figures.
- Whether the design's `iwd` enablement links behave as described on a real boot:
  nothing was started.
