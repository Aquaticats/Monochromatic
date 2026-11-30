# The first rehearsal, as one command: what it runs, what it checks, and that it has never been run

Status:
agent-written,
unapproved and non-final;
the owner declares completion.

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

## It has never been run

The round that wrote this folder may not load a kernel module on this machine,
so neither script has run,
and no sentence in the design page rests on its output.
What is known from elsewhere:
`hwsim --create` creates a radio in the asking process's namespace
(`mac80211_hwsim_main.c`,
`mac80211_hwsim_new_radio`:
`if (info) net = genl_info_net(info); else net = &init_net;`,
`HWSIM_CMD_NEW_RADIO` with `GENL_UNS_ADMIN_PERM` and the family's `.netnsok = true`),
which is what the first step of the rehearsal was designed around and what this folder's first run would
confirm or refuse.
