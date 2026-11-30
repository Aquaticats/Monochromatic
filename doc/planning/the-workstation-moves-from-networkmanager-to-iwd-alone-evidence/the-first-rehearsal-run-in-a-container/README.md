# The first rehearsal: not runnable as it stands, and what stands in the way

Status:
agent-written,
unapproved and non-final;
the owner declares completion.

**Do not run this.**
The fourth gate read of 2026-11-30 went through the second script line by line and found nine defects that
stop it before its first check,
and one of those is the topology and not a line:
a frame is delivered only between radios of the same network namespace's group
(`mac80211_hwsim_main.c`,
`mac80211_hwsim_tx_frame_no_nl`:
`if (data->netgroup != data2->netgroup) continue;`),
and a radio takes the group of the namespace that asked for it,
so the access point's radio and the station's radio,
each made in its own namespace,
never hear each other.
The design page says the same in "First rehearsal",
and neither script is corrected:
this round may not load a kernel module on this machine,
so a corrected script could not be shown running either,
and a correction nobody could run is not what a reader needs.

## What stands in the way, in one line each

1. `iwd --version` names a program the package does not ship:
   `pacman --query --list iwd` lists `/usr/bin/iwctl`,
   `/usr/bin/iwmon`,
   `/usr/bin/hwsim` and `/usr/lib/iwd/iwd`,
   and no `/usr/bin/iwd`,
   so `set -eu` ends the script there.
2. `--nointeractive` is not one of iwd's options,
   and its parser returns failure for anything that is not one.
3. The script never writes `/etc/iwd/main.conf`,
   so `EnableNetworkConfiguration` stays off and the DHCP client,
   the router solicitation and the resolver handoff,
   which are the rehearsal's whole subject,
   never happen.
4. The access point is never started:
   an `.ap` file is read only by `net.connman.iwd.AccessPoint.StartProfile`,
   which the script never calls,
   and the device is never put in `ap` mode.
5. Two `iwd` cannot hold one bus name,
   and the script gives both namespaces one bus.
6. The two radios are made one per namespace,
   which is the netgroup defect above;
   the fix is to make both in one namespace and move one into each side with
   `iw phy <name> set netns name <namespace>`,
   which is what iwd's own runner does.
7. The four `/proc/sys/net/ipv6/conf/` reads and `resolvectl status` run in the container's own namespace and
   not in the station's,
   and the resolver is outside the namespace whose link it would describe.
8. `iw` is not in the container's package list,
   and the move of a radio between namespaces needs it.
9. The package versions are the mirror's and not this machine's,
   while the script's own comment says they are this machine's.

The driver has three defects of its own,
which the same read listed:
its `rmmod` reminder is printed on the last path only and it traps no signal,
it writes `the-run.txt` into the tracked folder,
and the container it starts is a scope of its own that outlives a killed driver.
None of them is corrected here either.

This folder holds the first rehearsal of `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md`
as the one command the owner's answer of 2026-11-30 makes it:
the session that owns the page runs it,
and the session runs the two commands that need root itself
("You run it.
 sudo is passwordless here.",
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The move of the workstation's Wi-Fi to iwd alone").

## What to run, and in which order

```sh
# 1. the session's own, before: one module load, and this machine gains a device named hwsim0
sudo modprobe mac80211_hwsim radios=0

# 2. the rehearsal, one command, from the top of this checkout
sh doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-first-rehearsal-run-in-a-container/the-first-rehearsal.sh

# 3. the session's own, after: the module, the device and anything a destroy by id missed
sudo rmmod mac80211_hwsim
```

The script does not run steps 1 and 3.
It refuses to start when `/sys/module/mac80211_hwsim` is absent and names step 1,
it prints whether this machine's own interface list holds `hwsim0` at the start and again at the end,
and it prints step 3 as the last thing it says.

Run it through a cgroup of its own,
as this repository's rules ask:

```sh
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=1024 -p IOWeight=1 -p RuntimeMaxSec=1800 \
  -- sh doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-first-rehearsal-run-in-a-container/the-first-rehearsal.sh
```

## The files here

- `the-first-rehearsal.sh`:
  the one command.
   It checks the host,
  starts one container of this repository's base image with a real systemd and this repository's own limits,
  installs the packages at this machine's versions,
  copies the second script in,
  runs it,
  keeps its whole output in `the-run.txt` beside it,
  and prints the host's own `hwsim` state and the `rmmod` command when it ends.
- `the-rehearsal-inside-the-container.sh`:
  what runs as root inside that container.
   It is a fixture of the rehearsal and not a file of the design:
  nothing here is installed on any machine.

## What it builds

- two network namespaces,
  `ap` and `station`,
  which is the topology iwd's own access-point tests use;
- one simulated radio in each,
  created through `mac80211_hwsim`'s generic netlink interface by iwd's own `/usr/bin/hwsim --create`,
  which creates the radio in the namespace of the process that asks for it;
- iwd's access-point mode in `ap`,
  configured by a `.ap` file with a documentation-range IPv4 subnet;
- `dnsmasq` in `ap` on the access point's own interface,
  sending router advertisements for a documentation-range IPv6 prefix and answering DHCPv6,
  with its DHCPv4 server off because the access point has one;
- iwd as a station in `station`,
  with a network file for the access point.

The passphrase in the second script is made up for the rehearsal.
It is not this machine's,
and the page says the rehearsal cannot show this machine's own SAE network,
because iwd's access point is WPA-PSK only.

## What it checks

- the addresses the station's device gets,
  the IPv4 default route through it,
  and the IPv6 default route the advertisement produces;
- four `/proc/sys/net/ipv6/conf/<device>/` settings ell writes
  (`accept_ra`,
  `disable_ipv6`,
  `addr_gen_mode`,
  `optimistic_dad`);
- what the container's own `systemd-resolved` holds for the device,
  read with `resolvectl status`,
  which is the handoff the design's `NameResolvingService=systemd` names;
- a ping across the simulated radio,
  IPv4 and IPv6;
- and the address the device carries before anything changes it,
  which is what the access point and the router see.

## What it cannot check, and the page says so too

- this machine's own card,
  driver and firmware,
  and this machine's own access point and router;
- a real passphrase,
  and the SAE path this machine's network uses;
- `iwd.service`'s own sandbox,
  because iwd is started by hand here;
- the boot-time ordering of the units;
- AppArmor:
  a program started in a container of this image attaches this machine's `iwd` profile in complain mode,
  which was measured for an earlier draft,
  so the audit lines a run here would write are about the container's own accesses and not about this machine's boot.

## It has never been run, and it is not runnable

No round may load a kernel module on this machine,
so neither script has run,
and no sentence in the design page rests on its output.
What is known from elsewhere:
`hwsim --create` creates a radio in the asking process's namespace
(`mac80211_hwsim_main.c`,
`mac80211_hwsim_new_radio`:
`if (info) net = genl_info_net(info); else net = &init_net;`,
`HWSIM_CMD_NEW_RADIO` with `GENL_UNS_ADMIN_PERM` and the family's `.netnsok = true`),
which is still what makes the radio appear where it is asked for.
What that does **not** give is a layer-2 path between two namespaces:
the frames are matched by group,
and each namespace has its own,
so the move above is what the topology needs and what the script lacks.

Running it today gets as far as its fourth step and no result,
and it costs the module load and its window for nothing.
What the design page says about it is in "First rehearsal",
which opens by saying the same.
