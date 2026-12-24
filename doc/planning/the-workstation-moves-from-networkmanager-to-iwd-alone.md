# The workstation moves from NetworkManager to iwd alone: the rehearsal, the switch, and the way back

Status at 2026-12-09T07:09:42-05:00:
incomplete and non-final;
the workstation is running on `iwd` alone with per-network MAC randomization enabled
and `/etc/apparmor.d/iwd` enforced,
while the second moment (removing NetworkManager's packages after the soak) remains open
until the owner decides whether to run it now or wait a week.
After the owner said "Do whatever we need."
at 2026-12-09T07:07:45-05:00:

- `/etc/iwd/main.conf` was replaced with `/root/iwd-alone/main.conf.by-network`
  (`AddressRandomization=network`) and `iwd.service` restarted;
  `wlan0` switched to a locally administered MAC and reconnected with IPv4 (`proto dhcp`,
  metric 305),
  IPv6 (`proto ra`,
  metric 305),
  and both IPv4 and IPv6 DNS servers,
  logging 0 `profile="iwd"` audit events while still in complain mode.
- `/etc/apparmor.d/iwd` had `flags=(complain)` removed (backup saved at `/root/iwd-alone/iwd.apparmor.complain.bak`),
  was reloaded via `apparmor_parser --replace /etc/apparmor.d/iwd` (cache written under `/etc/apparmor/earlypolicy/`),
  and `iwd.service` restarted cleanly under `iwd (enforce)` with 0 `profile="iwd"` denials,
  IPv4 and IPv6 default routes (`metric 306`),
  DNS resolution verified (`resolvectl query example.com` in 13.0 ms),
  `ivpn-service.service` active,
  and `ivpn-ipv6-rule-repair.timer` active.
- OpenSnitch note:
  `/var/log/opensnitchd.log` recorded an allow rule saved at `2026-12-09T07:05:02-05:00`
  (`allow-always-simple-usr-lib-iwd-iwd.json` for `/usr/lib/iwd/iwd`),
  correcting the earlier unverified prediction that no OpenSnitch rule would be needed for `iwd`.

Status at 2026-12-09T07:06:15-05:00:
incomplete and non-final;
the first boot on `iwd` alone succeeded and held,
while the per-network `main.conf` swap (one boot later),
AppArmor `iwd` profile enforcement,
and the second moment (removing NetworkManager's packages after a week) remain open
until the owner runs or approves them.
First-boot read-backs at 2026-12-09T07:05:37-05:00 through 07:06:15-05:00:
`iwd.service` is `active (running)` since 07:04:36 (`enabled`),
`NetworkManager.service` is `inactive` (`masked`),
`wpa_supplicant.service` is `inactive`,
`systemd-resolved.service` is `active`,
`ivpn-service.service` is `active`,
`iwd-wait-online.service` exited 0 at 07:04:36 (`network-online.target` active at 07:04:36),
and `iwd-alone-way-back.service` exited 0 at 07:04:54 with no `/var/lib/iwd-alone/reverted` file.
`/var/lib/iwd-alone/boots-judged` holds `1`,
and `/var/lib/iwd-alone/first-boot` recorded `2026-12-09T07:04:54-05:00`,
`device wlan0`,
`ipv4-default-route-after-s 36`,
`ipv4-default-route present`,
`ipv6-default-route none` (at the 36 s mark),
`iwd enabled`,
`networkmanager masked`.
By 07:05:37 (44 s `ConnectedTime`),
`iwctl station wlan0 show` reported `State connected` on `WPA3-Personal` (`802.11ax`,
channel 100) with both IPv4 (default route `proto dhcp metric 303`)
and IPv6 (default route `proto ra metric 303`) addresses and routes up,
and `resolvectl status wlan0` listed both IPv4 and IPv6 DNS servers with domain `lan` and `Default Route: yes`.
Across `/var/log/audit/audit.log.1` (06:55:59 to 07:04:42,
containing `SERVICE_START` for `iwd` and `iwd-wait-online` at 07:04:36)
and `/var/log/audit/audit.log` (07:04:42 onward),
`iwd` (confined under profile `iwd` in complain mode) logged 0 `apparmor="ALLOWED"` and 0 `apparmor="DENIED"` events.
The unit journal lines for `iwd.service`,
`iwd-wait-online.service`,
and `iwd-alone-way-back.service` had already rotated out of the 4G journal by 07:05:37.

Status at 2026-12-09T07:02:31-05:00:
incomplete and non-final;
the switch (list 1) is staged on this workstation for the next boot,
and the reboot,
the post-reboot read-backs,
the per-network `main.conf` swap,
and the second moment remain open until the owner runs or approves them.
After the owner said "Do it."
at 2026-12-09T07:01:14-05:00,
the session extracted the page's files into `/root/iwd-alone` (mode `0700`)
and ran `sh /root/iwd-alone/the-switch` as root,
which exited 0 at 2026-12-09T07:02:31-05:00.
Verified before and after the run:
the `iwd` AppArmor profile is in complain mode,
no rule under `/etc/opensnitchd/rules/` matches `iwd`,
`NetworkManager.service`,
`NetworkManager-wait-online.service`,
and `NetworkManager-dispatcher.service` are masked,
`iwd.service` is enabled for the next boot and runtime-masked for this boot,
`iwd-wait-online.service` and `iwd-alone-way-back.timer` are enabled,
`/etc/resolv.conf` links to `/run/systemd/resolve/stub-resolv.conf`,
`/etc/iwd/main.conf` and the Wi-Fi network file (root,
mode `0600`) are written,
and `NetworkManager.service` stayed active carrying `wlan0`.

Status at 2026-11-30T21:10:56-05:00:
agent-written,
unapproved and non-final;
the owner declares completion,
part by part,
and nothing on this machine changes until then.
This is the sixth draft.
The first was written 2026-11-29T21:21:52-05:00,
and a gate read of it on the same day
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-29-a-second-pass-read.md`)
found seventeen things to answer.
The second was written 2026-11-30T02:43:01-05:00,
and a second gate read of it on 2026-11-30
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`)
found twenty-one,
one of which blocked a yes.
The third was written 2026-11-30T10:05:00-05:00,
and a third gate read of it on the same day,
a second pass by a reader of the same vendor and never an independent review,
found twenty-four:
one that blocked the design,
fourteen to mend before the owner is asked,
and nine minor.
All four reads are answered here,
finding by finding,
in the four parts that carry their names,
and each of them is in this repository,
so a reader can open the finding the page answers.
What the third draft changed most,
which this one keeps:
the machine is now described as a set of states,
and a list of commands is walked from a state it can start in,
including the states an interruption leaves,
which is the page's proof for the lists whose output the third draft did not keep
("The states,
the lists and how each list ends");
the switch's list is reordered so that it can be run a second time
and so that a failure undoes itself,
and the way back recognises a state from unit-file state and a marker rather than from a route at an arbitrary second;
the offline reinstall keeps every package file it needs,
which the copy step works out rather than names,
and it was run with no network at all after an orphan clean-up;
the hand undo is the way back with one word,
so it reinstalls what the second moment removed;
and the cells of that walk ran in containers from each start state and each interruption point,
with their output kept from the fourth draft on.
What this draft,
the fourth,
changed most:
the switch's own undo reads the state the list started in,
so a failure on a machine iwd is carrying disables nothing and puts nothing back,
and two cells run that from both of those states with the real `nmcli` (see "The states,
the lists and how each list ends");
every question the page put to the owner is answered,
each with the section of the record that decides it,
and the lists and the guard were changed to match
("The answers,
and what each one decides");
`libnm` and `lib32-libnm` leave the machine with a stand-in package that holds no file and provides both names,
shown in a container before this design relies on it;
the first rehearsal is one command,
with the two commands that need root kept apart as the session's own;
and no baseline boot on NetworkManager comes first,
so the page says what is then never measured and what the guard's first boot records in its place.
Every run this draft makes keeps its whole output in the repository,
under names the ignore rules do not drop,
and every sentence that said an earlier run's output was kept is either corrected or withdrawn.
What this draft,
the fifth,
changed most,
and why each change is here:
a fourth gate read of 2026-11-30,
a second pass by a reader of the same vendor and never an independent review,
found the earlier blocking defect mended and a new one that blocks the second moment:
once NetworkManager's packages are gone,
the way back removed the stand-in package with the dependency check on,
which `pacman` refuses while `steam` and `proton-cachyos-slr` require `lib32-libnm`,
so neither the guard nor the hand undo could put NetworkManager back.
The way back now installs the copies first and removes the stand-in after them,
which a container shows beside the stand-in and a package that needs that name,
with the refusal of the page's earlier command kept as the control beside it.
Three answers of the owner of 2026-11-30 are carried here as the requirements they are:
the switch does not wait for a corrected first rehearsal,
the way back is never started on purpose,
and the copies stay fresh by a `pacman` hook that marks and a path unit that refreshes,
which also prepares the way back's whole package transaction with `pacman --print` at every refresh
and writes a line a person is told when it would be refused:
one desktop notification for each logged-in user,
and the same line at the end of every later `pacman` transaction
("What the commands ask of the system's service manager",
and "Question seventeen").
The rehearsal is no longer part of the switch,
and its container script is marked plainly as not runnable,
with the list of what stands in the way;
every remaining finding of the read is mended in the page's scripts,
and the runs that show the mends are new cells of the evidence folder.
What this draft,
the sixth,
changed most,
and why each change is here:
a fifth gate read of 2026-11-30,
a second pass by a reader of the same vendor and never an independent review,
judged the switch's list "RUN IT WITH THESE CHANGES" and found nothing that blocks the switch:
six things to mend before it,
eight before the second moment,
and nine minor,
and its one open question was settled by the record the same day.
The one that decides the switch is the list's own step 10:
it kept an existing `/etc/iwd/main.conf`,
so after a first boot that failed on that file the corrected file was never installed and the recovery the owner
chose did not work.
Step 10 now installs the staged file whenever iwd is not running,
and the container run that shows it,
with the fifth draft's own condition beside it as the control,
is `c5-switch-guard-state`.
The rest is the read's list,
each item answered in "The fifth gate read of 2026-11-30,
finding by finding":
the answer to a refusal is now one the owner meets without going to look for it,
a refusal is no longer wiped by the next run,
the copies folder is swapped in one rename instead of two,
the way back waits for a database lock and removes the one a crash left,
the hand undo removes the network file this design wrote and not every network's,
the second moment and the copy step run the files they name with `sh`,
a first boot that failed is recorded before anything overwrites it,
the page counts what its commands ask of the system's service manager,
and every list whose text changed runs once more in a container,
each from a state the page names as a start and with one step made to fail,
with its whole output kept in the evidence folder.
What this page is:
the design of the rehearsal,
the switch and the way back
for the direction the owner chose,
written so that a person who knows none of this can decide from it,
and so that a reader who knows only that this machine reaches the world over Wi-Fi can follow every part of it.
What the second draft changed,
kept here because the first read's answers rest on it:
the way back installs what the link needs before it takes anything away,
never masks this design's own units,
and was run to the end in a container from eight states;
the guard is armed for a stated number of boots
and records IPv6 instead of acting on it;
the passphrase mover escapes what iwd's file format requires
and was read back by iwd's own parser;
the first rehearsal's topology and its claims are corrected;
and the page says what the library fix installed on 2026-11-29 changes.
What was read:
iwd 3.12 at commit `d003d0e593323b3de427f01284ede81ba61e9dcc` and ell 0.83 at commit
`002b32d7c091993c5036956bf92d2444aca1c799`,
both cloned from their own trees
and cited by line through the same commits on `kernel.googlesource.com`,
every anchor loaded in a browser;
NetworkManager 1.58.1 at commit `7406dfbcc35beed79bf2734e3e7376ead320bd99`,
read only where a loss names its behaviour;
the installed manuals,
unit files,
AppArmor profiles and configuration of this machine;
the owner's answers of 2026-11-29;
the NetworkManager solicitation record;
the AppArmor enforcement record;
IVPN's desktop client at the head of `ivpn/desktop-app` on 2026-11-29;
and `package/firewall/ivpn-ipv6-rule-repair`.
What was measured:
this machine's installed versions and package dependencies,
what removing NetworkManager would pull,
the units behind `network-online.target` and when each was reached at this boot,
every process holding `libnm`,
the one NetworkManager connection's settings that matter here,
and the router's advertisement spacing from this boot's journal.
What is open:
the first rehearsal,
which is not runnable as it stands and asks something of the host when it is,
the AppArmor profile's enforcement,
and the removal of the packages,
which is a second moment after the first has held.

## The words this page uses

Each term below is explained at its first use too;
this list is here so that a reader can look one up without searching.

- **iwd**:
  the program that would replace NetworkManager here.
  It is a wireless daemon:
  it finds access points,
  joins one with the network's passphrase,
  and keeps the connection up.
  Once told to,
  it also configures the machine's addresses and name servers.
- **NetworkManager** (and **`nmcli`**,
  its command):
  the program that does all of that on this machine today,
  and also holds the machine's one saved Wi-Fi connection.
- **ell**:
  the C library iwd is built on.
  It holds the DHCP client,
  the router-advertisement client and the settings-file reader
  that the parts below quote.
  It ships as its own package and its version matters as much as iwd's.
- **supplicant**:
  the part of a wireless daemon that proves the machine knows the network's passphrase,
  before any address is asked for.
  `wpa_supplicant` is the one this machine runs today,
  as a separate program behind NetworkManager;
  iwd has its own inside it.
- **DHCP**:
  the exchange in which the machine asks the network for an address,
  and is told the address,
  the gateway and the name servers to use.
  DHCPv4 is the IPv4 form,
  DHCPv6 the IPv6 one.
- **router advertisement**:
  a message a router sends out on an IPv6 network to announce itself,
  its prefix and the name servers.
  A **router solicitation** is the machine asking for one instead of waiting.
- **default route**:
  the entry that says where a packet goes when it is for an address the machine has no other route for.
  "The link is up" here means a carrier on the wireless device and an IPv4 default route through it.
- **metric** and **route priority**:
  a number on a route;
  where two default routes exist,
  the one with the lower number is used.
- **network namespace**:
  a private copy of the machine's network stack
  (its devices,
  addresses and routes) that only the processes placed in it can see.
  The first rehearsal uses one so that its simulated radios never touch the real link.
- **`phy80211`**:
  a link in `/sys/class/net/<device>/` that exists for wireless devices only.
  The waiter and the way back find "the wireless device" by looking for it.
- **mask,
  disable,
  enable**:
  three things systemd does to a unit.
  *Enabling* makes a unit start at boot,
  by a symlink from a wants folder.
  *Masking* makes a unit impossible to start,
  by a symlink to `/dev/null` in `/etc/systemd/system`.
  *Disabling* removes the enablement.
   Masking a unit whose file already sits in `/etc/systemd/system` is refused,
  with and without `--force`;
  see "The gate read of 2026-11-29,
  finding by finding",
  finding 1.
- **oneshot unit**:
  a unit systemd runs to completion once,
  rather than keeping a program running.
- **timer unit** and **`OnBootSec`**:
  a unit that starts another one on a schedule;
  `OnBootSec=30s` means half a minute after every boot.
- **bus activation**:
  a service that the system bus starts the first time a program asks for its name,
  rather than at boot.
   `iwd.service` can be started that way,
  which finding 11 is about.
- **EUI-64**,
  **stable-privacy**:
  two ways of forming the last 64 bits of an IPv6 address.
  EUI-64 copies them out of the hardware address;
  stable-privacy makes them a hash,
  so the address cannot be traced back to the hardware.
- **link-local address**:
  the IPv6 address every interface forms for itself from a `fe80::` prefix,
  used to reach neighbours on the same link and never forwarded.
- **state directory**:
  the folder systemd creates for a unit's own files (`/var/lib/iwd` for iwd),
  with the owner and mode the unit file asks for.

## What the owner's yes covers

The owner asked "Would switching to iwd be better?"
and "Should we eliminate NetworkManager?",
was offered four ranked directions,
and chose `iwd alone`.
The option read,
as recorded:

```markdown
How:
iwd handles Wi-Fi and addresses;
no NetworkManager and no systemd-networkd.
Control is iwctl in a terminal;
no graphical front end for it is installed.
Gives up:
everything the systemd-networkd option gives up,
the address as in the option before this one,
and nothing then stands behind the target four services wait on for the network.
```

The same question said what a yes covers:
"A yes to a replacement picks the direction only:
nothing has run one,
so its rehearsal and its switch are designed and put to you before anything on the machine changes."
The option's own text says two things that are therefore decided too:
"iwd handles Wi-Fi and addresses" and "Control is iwctl in a terminal;
no graphical front end for it is installed".
So the picks in "Address configuration:
iwd's own" and "The control:
`iwctl`" are the owner's,
not this page's,
and the questions do not reopen them.
So the direction is decided,
the mechanism is this page,
every question the page put to the owner is now answered
("The answers,
and what each one decides"),
and nothing here has run on this machine,
except the readings of it the page names and the lists run in containers of this repository's base image.

## Every dependency, and the pick the record decides

iwd alone brings its own supplicant,
its own DHCP client and its own IPv6 client,
and that is why it needs no NetworkManager and no systemd-networkd.
Five dependencies are answered one after another in this part,
and the two libraries close it.
Each one's pick is stated in "The answers,
and what each one decides",
with the section of the record that decides it.

### Address configuration: iwd's own

NetworkManager configured IPv4 with its internal DHCP client,
IPv6 from router advertisements through libndp,
and installed the routes.
iwd does the same work itself:
`EnableNetworkConfiguration=true` makes it start ell's netconfig for a connected device,
which runs a DHCPv4 client,
sends router solicitations over a packet socket,
starts a DHCPv6 client when the router asks for one,
installs the addresses and the default routes,
and writes the two `/proc` settings it needs.
The pick:
iwd's own,
with `EnableIPv6` left at its default `true`
and `RoutePriorityOffset` left at its default of 300,
because both defaults are what the manuals call for and neither has been measured to want another value here.

### Name resolution: `NameResolvingService=systemd`

`systemd-resolved.service` is enabled and active on this machine now.
NetworkManager was told to use it
(`[main] dns=systemd-resolved` in `/usr/lib/NetworkManager/conf.d/dns.conf`) and wrote `/etc/resolv.conf` itself;
the file says `# Generated by NetworkManager` and points at the stub listener `127.0.0.53`.
iwd offers three values for `[Network].NameResolvingService`:
`systemd`,
`resolvconf` and `none`,
and `systemd` is what it uses when the setting is absent.
The pick:
`systemd`,
because it calls `SetLinkDNS` and `SetLinkDomains` on the resolver for one interface at a time,
needs no child process,
and does not depend on the `/usr/sbin/resolvconf` symlink that the `resolvconf` value would run
(a symlink to `resolvectl` here,
which the next package change could move).
Two things follow and both are in the switch:
`/etc/resolv.conf` stops being NetworkManager's,
and it becomes a symlink to `/run/systemd/resolve/stub-resolv.conf`.

### What stands behind `network-online.target`: a new waiter

`network-online.target` is reached today because `NetworkManager-wait-online.service` is
`WantedBy=network-online.target` and `Before=network-online.target`,
and four units order themselves after the target.
iwd ships no equivalent.
The pick:
one new oneshot unit,
`iwd-wait-online.service`,
wanted and ordered exactly as NetworkManager's was,
which waits for the Wi-Fi link and an IPv4 default route on it and gives up after a bound.
It does not wait for IPv6,
and that is deliberate:
NetworkManager's own waiter did not wait for it either,
which the record of an earlier boot shows by reporting the target reached with the link and an IPv4
address while the IPv6 default route was still minutes away.

### The control: `iwctl`

`iwctl` is in the iwd package,
along with `iwmon` and `hwsim`.
There is no graphical front end in the package,
and none is installed.
The pick:
`iwctl` in a terminal,
which is what the option's text says,
with no new package for a front end.

### The supplicant: none of its own

iwd's package depends on `ell`,
`glibc`,
`libreadline`,
`readline` and `libgcc`,
and it speaks to the kernel itself over netlink and packet sockets.
`wpa_supplicant` on this machine is required by `networkmanager` and by nothing else
(`pactree --reverse wpa_supplicant` prints `networkmanager`,
`networkmanager-qt`,
`plasma-nm`),
so it leaves with NetworkManager,
in the second moment of the switch rather than the first.

### The two libraries, and the package that stands in for them

`libnm` is required by `lib32-libnm`,
`libnma-common`,
`networkmanager`,
`networkmanager-openvpn`,
`networkmanager-vpn-plugin-openvpn` and `plasma-nm`;
`lib32-libnm` is required by `steam` and `proton-cachyos-slr`
(read with `pacman --query --info` on this machine).
The owner's answer of 2026-11-30 is that the two leave with NetworkManager:
"Remove libnm too.
If Steam requires it,
too bad;
feel free to break Steam.",
and then,
with the measurement of what a plain removal does,
"Libraries out,
stand-in in" (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"How `libnm` and `lib32-libnm` leave the workstation").
So the second moment removes them with `pacman --remove --nodeps --nodeps`,
which leaves `steam`,
`proton-cachyos-slr` and the two gaming meta packages installed,
and installs a small local package that holds no file and provides the names `libnm` and `lib32-libnm`,
so an update of a package that needs either name cannot fetch it back.
That package,
and the container run that shows it working,
are in "The second moment".
The stand-in is not among the offline copies and the two real libraries are,
because NetworkManager's daemon needs the library itself and not a package name:
the way back installs the copies first and removes the stand-in after them,
which is why the copy step keeps `libnm` and `lib32-libnm`.
The order is the opposite of the one the fourth draft had,
and it is measured rather than reasoned:
while the stand-in is the only provider of `lib32-libnm`,
`pacman --remove` with the dependency check on is refused for every installed package that needs that name,
so a way back that removed it first could neither go on nor put it back,
and neither the guard nor the hand undo would then return NetworkManager to a machine with no wired interface.
The container run that shows it,
with its control,
is "The way back's package transaction beside the stand-in",
in "The second moment".

Every dependency on those two names is on the name and not on a soname
(`pacman --query --info` lists `libnm` under `Depends On` of `libnma-common` and of `networkmanager`,
and `lib32-libnm` under `Depends On` of `steam` and `proton-cachyos-slr`),
which is why one package providing two names is enough.
The library files' own soname requirements,
such as `libnm.so=0-64`,
are satisfied by the removed packages and by nothing after them,
and no installed package asks for that form.

## What iwd alone does, from its manuals and source at the installed versions

The installed iwd is 3.12 and the installed ell is 0.83.
Each claim in this part cites a file and a line at the commit that shipped as that release,
and every anchor was loaded in a browser on 2026-11-29 and its line matched to the clone.

### Turning configuration on

`EnableNetworkConfiguration` is the switch for the whole of it:

```c
// iwd 3.12, src/netconfig.c, lines 760 to 767
bool netconfig_enabled(void)
{
	bool enabled;

	return l_settings_get_bool(iwd_get_config(), "General",
					"EnableNetworkConfiguration",
					&enabled) && enabled;
}
```

The key is in the `[General]` group,
and `iwd.config(5)` at the installed version says its default is `false`.

### DHCPv4

iwd takes ell's DHCPv4 client for the interface and sets a retry count of 4,
which it defines once
([`src/netconfig.c`, line 55][iwd-dhcp-attempts] and [lines 731 to 732][iwd-dhcp-client]):

```c
// iwd 3.12, src/netconfig.c, line 55
#define DHCP_ATTEMPTS 4

// iwd 3.12, src/netconfig.c, lines 731 to 732
	dhcp = l_netconfig_get_dhcp_client(netconfig->nc);
	l_dhcp_client_set_max_attempts(dhcp, DHCP_ATTEMPTS);
```

The client is ell's,
an ordinary DHCPv4 client that ell binds to the interface and starts
([`ell/netconfig.c`, lines 1998 to 2001][ell-dhcp-start]),
and it reports the lease back through the `L_NETCONFIG_EVENT_CONFIGURE` event.
It does not use a raw socket:
the client builds the IP and UDP headers itself and sends them through a packet socket
(`AF_PACKET`,
`ell/dhcp-transport.c`,
`dhcp_transport_send`,
which fills a `sockaddr_ll` and calls `sendmsg`),
and the solicitation opens the same kind of socket
([`ell/icmp6.c`, line 124][ell-rs-socket]:
`socket(AF_PACKET, SOCK_DGRAM | SOCK_CLOEXEC, ...)`).
The AppArmor refusal that stops NetworkManager's router solicitation is made in the hook for
`AF_INET` and `AF_INET6` sends,
so a packet socket is not the shape it refuses;
that is what the AppArmor record's probes showed for ell's own send.

### Router advertisements, the IPv6 address, and DHCPv6

ell opens one packet socket for ICMPv6 and filters for router advertisements and neighbour
messages ([`ell/icmp6.c`, line 124][ell-rs-socket]),
and builds the destination as a link-layer address
([`ell/icmp6.c`, line 223][ell-rs-dest]).
The first solicitation is sent at once rather than after a random delay,
because iwd asks for that
([`src/netconfig.c`, line 738][iwd-nodelay]):

```c
// iwd 3.12, src/netconfig.c, line 738
	l_icmp6_client_set_nodelay(icmp6, true);
```

The retransmission interval then starts at 4 s and fuzzes upward to at most an hour
([`ell/icmp6.c`, line 527][ell-rs-interval]).
ell turns the kernel's own router handling off for the interface
([`ell/netconfig.c`, line 1379][ell-accept-ra]):

```c
// ell 0.83, ell/netconfig.c, line 1379
	netconfig_proc_write_ipv6_uint_setting(nc, "accept_ra", 0);
```

Three consequences matter here.
The first:
the kernel forms no address of its own on this link,
so RFC 4941 temporary addresses and RFC 7217 stable-privacy identifiers do not happen.
The second:
the only global address is the one ell forms,
and ell forms it as EUI-64 from the interface's current hardware address
([`ell/netconfig.c`, line 760][ell-eui64]).
The third:
ell gives the IPv6 family ten seconds before it declares the family failed,
and an arriving advertisement cancels that timer
([`ell/netconfig.c`, line 2104][ell-ra-10s]).
That timeout is worth stating in full,
because everything this design says about IPv6 rests on it.
When it fires,
ell calls `netconfig_failed(AF_INET6)`
([`ell/netconfig.c`, lines 736 to 742][ell-ra-timeout]),
which stops the ICMPv6 client and destroys its socket
([`ell/netconfig.c`, lines 184 to 197][ell-v6-failure],
and [`ell/icmp6.c`, `l_icmp6_client_stop`, lines 638 to 649][ell-icmp6-stop]),
and iwd treats that failure quietly:
it tells its own event handler only when the IPv4 family fails
([`src/netconfig.c`, lines 675 to 687][iwd-v4-only-notify]).
So under iwd,
IPv6 for a connection is decided in the first seconds:
the solicitations go out at once and then about 4 s and 12 s after,
and an advertisement that arrives after the tenth second is not heard at all,
because the socket that would carry it is gone.
There is no retry until the next connection to that network.
If the first advertisement says the network is managed,
iwd starts the DHCPv6 client instead of forming its own address
([`ell/netconfig.c`, line 1243][ell-managed]),
and that client is an ordinary UDP one whose send sets the family
([`ell/dhcp6-transport.c`, line 93][ell-dhcp6-family]),
so neither of the two shapes that AppArmor refuses is on iwd's path.

### Routes and their priority

Every route ell builds carries iwd's offset as its priority,
from the IPv4 subnet and default routes
([`ell/netconfig.c`, lines 213 and 275][ell-route-priority]) to the IPv6 routes the advertisements ask for
([`ell/netconfig.c`, line 1172][ell-icmp6-route]).
iwd sets that offset from `[Network].RoutePriorityOffset`,
300 when the setting is absent
([`src/netconfig.c`, lines 772 to 773][iwd-route-offset]).
So iwd's default routes sit at metric 300,
and whether that wins depends on what the other route's metric is:
a route another program installs with no metric at all has metric 0 in the kernel,
which beats 300,
while an IPv6 route with no metric has 1024,
which loses to it
(`iwd.config(5)` at 3.12:
"The route with lower priority offset is preferred").
The offset therefore decides between two routes that both carry a metric,
and a device's routes are preferred over another device's only by that offset.
What is on this machine today was not measured for this page:
the VPN client installs routes of its own,
and whether any of them is metric-less is an open item below.

### The name-resolution handoff

The handoff runs when a family becomes configured,
and it is a call on the resolver,
not a file:

```c
// iwd 3.12, src/resolve.c, lines 183 to 187
	message = l_dbus_message_new_method_call(dbus_get_bus(),
					SYSTEMD_RESOLVED_SERVICE,
					SYSTEMD_RESOLVED_MANAGER_PATH,
					SYSTEMD_RESOLVED_MANAGER_INTERFACE,
					"SetLinkDNS");
```

`SetLinkDomains` follows the same shape for the domains
([`src/resolve.c`, line 241][iwd-resolve-domains]).
The target is `org.freedesktop.resolve1.Manager` on the system bus
([`src/resolve.c`, line 116][iwd-resolve-iface]),
the calls carry the interface index,
and `RevertLink` undoes them for that index when the device goes away.
The `resolvconf` method,
by contrast,
runs the binary through `popen` ([`src/resolve.c`, line 387][iwd-resolvconf-popen]),
and `none` records nothing.
The three values are listed in the manual
([`src/iwd.config.rst`, line 252][iwd-rst-nrs]),
and `systemd` is the one used when the key is absent
([`src/resolve.c`, line 625][iwd-resolve-default]).

### The address formed from the hardware address, and `AddressRandomization`

`ell` reads the interface's current hardware address when it starts configuring the device
([`ell/netconfig.c`, line 1981][ell-mac-read]):

```c
// ell 0.83, ell/netconfig.c, line 1981
	if (!l_net_get_mac_address(netconfig->ifindex, netconfig->mac))
```

and the global IPv6 address it forms is EUI-64 from that value
([`ell/netconfig.c`, line 760][ell-eui64]).
So the address the router and every peer sees carries the hardware address the interface has at
that moment.

`[General].AddressRandomization` changes which address that is,
and the manual at the installed version gives the three values
([`src/iwd.config.rst`, line 91][iwd-rst-addrrand]):
`disabled` is the default and leaves the permanent address in place,
`once` randomizes it when iwd or the hardware appears,
and `network` randomizes it for each connection to a network.
Under `network` the value is not random per connection:
iwd derives it from a SHA-256 over the network's name and the permanent address
([`src/wiphy.c`, line 832][iwd-addr-from-ssid],
and the two inputs at [line 838][iwd-addr-ssid-input]),
which is what makes it stable for a given network,
and `AddressRandomizationRange` decides whether three octets or all six move
([`src/wiphy.c`, line 794][iwd-addr-constrain]).
What the access point sees is that value:
the association uses it,
and the EUI-64 interface identifier ell forms comes from it,
so a randomized address hides the permanent one in both places,
and a `disabled` setting exposes it in both.
Two costs of `network` belong beside that gain,
and this page's earlier draft named neither.
The first is that the access point and the router see a **new device on the first connection**.
This machine's link carries the card's permanent address today
(`AddressRandomization` is not iwd's setting yet,
and NetworkManager was read for the interface identifier only),
so the first connection under `network` presents an address neither the router's lease table nor
any rule keyed on it has seen:
a new IPv4 lease,
and any reservation,
access list or port forward keyed on the old address stops matching.
The address is chosen from the network's name and the card's permanent address,
so it is the same on every later connection to that network,
but the first day is a day the router sees a stranger.
The second cost is a failure mode of the same first connection:
iwd changes the address by powering the interface down and up again,
and its own comment says a change that loses a race "would result in a failed connection"
([`src/netdev.c`, lines 3783 to 3786, and the change itself at 3792 to 3842][iwd-mac-change]).
This machine's card is a Wi-Fi 7 device (`ath12k`),
and nothing on record shows iwd 3.12 changing an address on it;
the first rehearsal's simulated radios prove nothing about it.
What this design does about both:
the owner chose the per-network address
("Question three,
decided:
the card presents a per-network address"),
and the first boot of the switch writes `AddressRandomization=disabled`,
with `network` written once the link has held
(see "The switch" and "Every file,
with its whole content").
So the day the daemon changes is not the day the router sees a new device,
and the day the router sees one is a boot later.

### A WPA3 network's stored file

The stored file is named after the network and its security type
([`src/storage.c`, line 279][iwd-file-path]).
A name made only of letters,
digits,
spaces,
underscores and minus signs appears verbatim;
anything else is written as `=` followed by the name's lower-case hex,
and the suffix is `.open`,
`.psk` or `.8021x`
([`src/common.c`, line 44][iwd-security-to-str] lists the three,
and `psk` is WPA2 and WPA3 personal).
The directory is the systemd state directory of the unit:

```ini
# iwd 3.12, src/iwd.service.in, lines 25 to 26
StateDirectory=iwd
StateDirectoryMode=0700
```

so the files live in `/var/lib/iwd`,
and `iwd.network(5)` at the installed version says the same in words
([`src/iwd.network.rst`, line 33][iwd-rst-statedir]).
The file is an ini-style settings file,
and for a WPA3 (SAE) network its `[Security]` group holds the passphrase in clear text:
`Passphrase` is required for SAE
([`src/iwd.network.rst`, line 205][iwd-rst-passphrase]),
and a pre-shared key can be derived from the passphrase but the passphrase cannot be recovered from the key
(iwd's own comment:
"PSK can be generated from the passphrase but not the other way",
[`src/network.c`, line 654][iwd-psk-direction]).
Two rules of that file decide whether a mover can write it at all,
and both are used below.
The value is written as it stands except for five characters that may be backslash-escaped,
of which the backslash,
the carriage return and the newline must be
(`iwd.network(5)` at 3.12,
FILE FORMAT);
a first space must be escaped too,
or it is read as the whitespace before the value.
ell's reader returns nothing at all for a backslash followed by anything else
([`ell/settings.c`, `unescape_value`, lines 175 to 215][ell-unescape]),
so one stray backslash makes the whole passphrase unreadable rather than wrong.
iwd then finds no passphrase and refuses the network
([`src/network.c`, lines 655 to 662][iwd-enokey]).
And iwd accepts a passphrase only from 8 to 63 printable ASCII characters,
and refuses anything else as an invalid format
(`crypto_passphrase_is_valid`,
[`src/crypto.c`, lines 524 to 546][iwd-passphrase-valid]).
Having accepted one,
iwd writes it itself after a successful connection,
with the passphrase it was given,
plus the SAE password-element points it derived for two elliptic-curve groups
([`src/network.c`, line 735][iwd-write-passphrase]).
The same path shows what the file is worth:
iwd carries the passphrase forward for a SAE network rather than a derived key
([`src/network.c`, line 631][iwd-is-sae]).
The write is a temporary file renamed over the target
([`src/storage.c`, line 182][iwd-rename]),
created with `mkostemps`,
so the file's mode is 0600 and its owner is root.

## Each loss the option named, what it comes to here, and what the design does

### The Plasma applet and the settings page

`pacman --remove --print --cascade networkmanager` names exactly three packages:

- `plasma-nm`;
- `networkmanager-qt`;
- `networkmanager`.

`plasma-nm` is the only network control installed,
it requires `libnm`,
and `plasmashell` holds `libnm` open now,
as does `steam`;
both were read from `/proc/<pid>/maps`.
With the three gone the tray applet and the Network Settings page disappear,
and the machine's network state is visible only through `iwctl` and `ip`.
`networkmanager-openvpn` and `networkmanager-vpn-plugin-openvpn` are installed and nothing requires them,
so they go in the second moment with `libnma-gtk4` and `libnma-common`,
which nothing else requires.
`libnm` and `lib32-libnm` go with them,
with a stand-in package that provides both names and holds no file
("The two libraries,
and the package that stands in for them").

### What Steam does without the library

Two things happen to Steam after the second moment,
and they are different in kind:
the one this page measured,
a library its client needs at load,
and the one it reads from Steam's own tracker,
the NetworkManager client Steam tries to create once it is running.

**The library first,
because it comes first.**
Steam's 32-bit client is loaded by the dynamic loader,
and that loader needs every library the file names before any of Steam's own code runs
(`readelf --dynamic ~/.local/share/Steam/ubuntu12_32/steamclient.so` prints,
among its `NEEDED` lines,
`Shared library: [libnm.so.0]`;
read on this machine 2026-11-30).
On this machine that file comes from `lib32-libnm`,
and from nothing else
(`pacman --query --list lib32-libnm` prints `lib32-libnm /usr/lib32/libnm.so.0` and its versioned twin),
and the Steam runtime folder holds no `libnm` of its own
a `find ~/.local/share/Steam -maxdepth 2 -name 'libnm*'` finds nothing).
So once `lib32-libnm` is gone,
Steam's client is expected not to load at all,
and not to start slowly.
The stand-in package satisfies `pacman` and not the loader:
it provides the two names and holds no file.
That is what the owner accepted on 2026-11-30
("Remove libnm too.
If Steam requires it,
too bad;
feel free to break Steam."),
and it is tried when the step is done:
the first start of Steam after the second moment is the trial,
and the page says here what it expects rather than afterwards.
The 64-bit client names no `libnm` (`readelf --dynamic ~/.local/share/Steam/linux64/steamclient.so` prints no such
line),
and no other file of Steam's is under a search for the name,
so what is expected to stop is the 32-bit side that starts the client.

**The NetworkManager client second,
and it is a slower start.**
Steam's own log on this machine shows the healthy line
(`~/.local/share/Steam/logs/client_networkmanager.txt`,
entry of 2026-11-29 05:38:43):
`Init: create NetworkManager client: success`.
Valve's tracker holds the failing shape in the open issue
'Slow startup when not running NetworkManager and "Remember password" is checked' (issue 4979,
opened 2017-05-18,
still open),
whose body reports a hang of 8 to 10 seconds with the saved credentials
and whose comments report delays of minutes.
The line the body quotes from Steam's own output is this one:

```text
WARNING **: Could not initialize NMClient /org/freedesktop/NetworkManager: The name org.freedesktop.NetworkManager was not provided by any .service files
```
Issue 13692 and the Fedora Asahi report 22 show the same shape in the Big Picture setup screen
and the "Waiting for network..." login state.
What the design does:
nothing measures this before the switch,
because the only arm that could was the one the earlier draft of this page described and no rehearsal has,
and masking NetworkManager while it runs would not have measured it either:
a mask stops a unit from starting and does not stop a running daemon
(`systemctl mask` writes a symlink to `/dev/null`;
the running process keeps its bus name until it exits).
The measurement is therefore the first boot under iwd alone
(see "The switch"),
and the two answers if the delay is the long shape are:
type the password at startup,
which the tracker's own body says avoids the hang,
or accept the delay.
The shape is present from the first moment,
not only after the packages go:
`org.freedesktop.NetworkManager` has no bus-activation file on this machine
(`ls /usr/share/dbus-1/system-services/` lists `org.freedesktop.nm_dispatcher.service`,
`org.freedesktop.nm_priv_helper.service` and no NetworkManager itself),
so a masked NetworkManager is already absent to Steam,
exactly as a removed one is.
That is why the first moment,
and not the second,
is when this part of Steam's shape starts.
Nothing in iwd can serve that D-Bus name,
and a stand-in on the system bus would be a program this machine runs for no other reason.
The library's absence starts at the second moment,
not the first:
`lib32-libnm` stays installed until then.

### NetworkManager's connectivity check

NetworkManager's check is configured here by the owner,
in `/etc/NetworkManager/conf.d/20-connectivity.conf`,
which shadows the package's file and points at Cloudflare's empty 204 response.
It is a diagnostic:
it tells NetworkManager whether a connection has a working path to the wider network,
and this machine's only consumer of that answer is NetworkManager's own state.
iwd has no connectivity check at all,
so with iwd alone there is no program that says a link is up but the path is not.
What the design does:
**it leaves the owner's file where it is.**
The earlier draft of this page deleted it,
with the reason that a setting for a program that is gone is a trap for the next reader,
and that reason does not survive contact with the way back:
the way back starts NetworkManager again,
and the owner's file is exactly the check NetworkManager should then run.
A file that configures a masked daemon traps nobody:
a reader who follows it finds `systemctl is-enabled NetworkManager.service` answering `masked`.
So nothing replaces the check,
nothing is deleted,
and the way back needs no step to put the file back.
That is decided,
and the record lists it as adopted unasked
("Question eight,
decided:
the owner's connectivity setting stays where it is");
the way back's step that would restore a moved-aside copy is there for a later design that moves it,
and does nothing here.
The OpenSnitch rule the file's comment names for `/usr/bin/NetworkManager` becomes unused in the same move.

### The four services behind `network-online.target`

Read from the units with `systemctl show` and `systemctl cat`:

- `archlinux-keyring-wkd-sync.service`,
  `Wants=network-online.target`,
  `After=network-online.target`;
- `cachyos-rate-mirrors.service`,
  the same two;
- `clamav-freshclam.service`,
  the same two,
  enabled,
  and the only one of the four running now;
- `incus.service`,
  which `Requires=network-online.target` and is disabled and inactive now.
  Its socket is not inactive:
  `incus.socket` is enabled and active
  (`systemctl show -p UnitFileState -p ActiveState incus.socket`),
  so the first client that uses that socket starts the service,
  and the service needs the target.
  That is the sharpest of the four,
  and it is why the waiter has to exist before incus is ever used.

So the target is not a formality:
`incus.service` cannot start unless it is reached,
and the other three would start before the link exists and do their work against nothing.
What the design does:
the new waiter stands in the place NetworkManager's held,
the target is reached exactly as before,
and the four units are not touched.

### The address formed from the hardware address

Today the connection lets NetworkManager choose the interface identifier,
and NetworkManager's default is stable-privacy:
`addr-gen-mode` left at `default` falls back to `stable-privacy` when the global default is unset,
which NetworkManager's own source says
(NetworkManager 1.58.1,
`src/libnm-core-impl/nm-setting-ip6-config.c`,
the property documentation at lines 1096 to 1108),
and this machine's one connection has `ipv6.addr-gen-mode` at `default`,
read with `nmcli --get-values`.
So today's global IPv6 address is an RFC 7217 identifier that changes with the prefix.
With iwd alone it becomes EUI-64 from the hardware address,
or from the randomized address that `AddressRandomization` puts in its place,
and a stable-privacy identifier is not reachable at all.
What the design does:
the address form is put to the owner as a question with three options,
because the trade is privacy against a stable address,
and the pick it recommends is `network`,
which hides the permanent address from the access point and from every peer
while keeping one address per network.

### iwd's profile in complain mode

`/etc/apparmor.d/iwd` is the apparmor.d project's profile,
and it is loaded in complain mode:

```text
# /etc/apparmor.d/iwd, line 11
profile iwd /{,usr/}lib{,exec,32,64}/iwd/iwd flags=(complain) {
```

Complain mode logs what the profile would refuse and lets it through,
so today the profile constrains nothing.
Two things about it are worth stating plainly.
It is compiled for the newer network mediation (`abi <abi/4.0>,`,
line 5),
and the solicitation probe of 2026-11-29 showed that a packet-socket send passes under this profile even in that state,
which is the shape ell uses.
It also allows the pieces iwd needs:
three capabilities (`net_admin`,
`net_raw`,
`net_bind_service`),
the socket types it opens,
`/var/lib/iwd/{,**} rw`,
`/etc/iwd/{,**} r`,
`/dev/rfkill rw`,
and writes under `/proc/sys/net/ipv{4,6}/conf/` for names `wlan@{int}` and `wlp*`:
`arp_*`,
`drop_*`,
`ndisc_*`,
`accept_ra` and `optimistic_dad`
(`/etc/apparmor.d/iwd`,
lines 38 to 47).
It is not the whole of what iwd writes,
and the difference matters to the option below:
ell also writes `addr_gen_mode` twice on the way to forming the link-local address,
and restores `disable_ipv6` and `optimistic_dad` when it stops
([`ell/netconfig.c`, lines 1956 to 1967][ell-addr-gen-mode],
and [lines 2165 to 2177][ell-restore-v6-settings]);
none of `addr_gen_mode` or `disable_ipv6` is in the profile,
and the profile has no `dbus` rule either,
although iwd talks to `systemd-resolved` over the system bus.
Under complain mode none of that is refused,
which is the state the option below recommends;
it is what enforcing the profile would have to cover.
What enforcing it would take,
as an option:
flip the `flags=(complain)` to `flags=(enforce)`,
reload that one profile with `apparmor_parser --replace /etc/apparmor.d/iwd`,
and watch `/var/log/audit/audit.log` through a rehearsal for any denial naming `profile="iwd"`;
each denial's fix belongs in `/etc/apparmor.d/local/iwd`,
which does not exist yet and which the profile already includes,
and the profile is then reloaded once more.
The cost is a profile whose every rule becomes a refusal,
found only by running the daemon against a radio and a router,
which is what the first rehearsal gives;
the gain is that the daemon's file opens and its network calls stop being unconstrained.
This design does not enforce it in the switch and offers it as a question.

### A resolver that restarts and is told nothing

`systemd-resolved` can restart:
its unit on this machine carries `Restart=always`,
and a package update restarts it too.
iwd hands the resolver a link's name servers when the link is configured,
and it watches the resolver's bus name only to know whether a call can be made at all:
the name appearing sets a flag and the name going clears it,
and nothing is sent when it comes back
([`src/resolve.c`, lines 332 to 340, `systemd_appeared` and `systemd_disappeared`][iwd-resolve-watch],
with the calls themselves guarded by that flag at lines 180 and 302).
NetworkManager does the opposite:
a new owner of the resolver's name makes it send every interface's settings again
(NetworkManager 1.58.1,
`src/core/dns/nm-dns-systemd-resolved.c`,
`name_owner_changed`,
lines 928 to 952).
So under iwd alone a resolver restart leaves the Wi-Fi link without its name servers until the network is joined again,
while under NetworkManager the resolver is told again within a moment.
Neither the waiter nor the way back's checks look at name resolution at all
(see "What the waiter checks,
and what it does not"),
so this is a loss with no guard behind it.
What the design does:
it states the loss here,
and the read-back list after the first boot asks the resolver what it holds for the link
(`resolvectl status`),
which is also how a reader would notice this later.
Rejoining the network is the remedy:
`iwctl station wlan0 disconnect` then `iwctl station wlan0 connect <the network's name>`,
which is the shape `iwctl(1)` at 3.12 takes (`station DEVICE connect SSID`),
and the name is the owner's to supply,
because this page never prints it.

## Who else on this machine reacts

### IVPN

IVPN's daemon does not name NetworkManager anywhere:
`rg -i 'networkmanager|nmcli' daemon/` in `ivpn/desktop-app` finds nothing,
so nothing in it can break on the name going away.
What it does instead,
and where each piece reads the machine:

- it listens to rtnetlink for address and route changes
  (`daemon/oshelpers/linux/netlink/netlink_listener_global.go`,
  the four message types at lines 96 to 99:
  `RTM_NEWADDR`,
  `RTM_DELADDR`,
  `RTM_NEWROUTE`,
  `RTM_DELROUTE`);
- on a change it asks which interface would carry traffic to a known address and compares that
  with the interface it protects
  (`daemon/netchange/net_change_detector_linux.go`,
  lines 42 to 71);
- it sets its name resolution per tunnel interface with `resolvectl domain`,
  `resolvectl default-route` and `resolvectl dns`
  (`daemon/service/dns/dns_linux_resolvectl.go`:
  the calls are at lines 67 to 138 of that file,
  and lines 114 to 116,
  which an earlier draft of this page named,
  are a comment),
  which is interface-indexed and does not care who configures the addresses;
- its split-tunnel script reads the default gateway and interface out of `ip route` and
  `ip -6 route` (`daemon/References/Linux/etc/splittun.sh`,
  lines 156 and 162),
  and the daemon re-runs `update-routes` two seconds after a netlink change
  (`daemon/splittun/splittun_linux.go`,
  lines 120 to 130);
- its Wi-Fi notifier scans over nl80211 directly
  (`daemon/wifiNotifier/wifiNotifier_linux.go`,
  the scan call at line 54).

So the daemon,
the DNS path and the split tunnel all read the kernel or the resolver,
and none of them reads NetworkManager.
What changes:
NetworkManager used to show the VPN's WireGuard interface as an externally managed device
(`nmcli` lists it as one now),
and with NetworkManager gone nothing but the client reports it;
and the two NetworkManager VPN plugins,
which this machine installs and does not use,
leave in the second moment.
The record of the client's own IPv6 fault is
`doc/troubleshooting/ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md`.

### OpenSnitch

The rules that name programs live in `/etc/opensnitchd/rules/`,
and every file in it is readable only by root (`-rw-------  root root`,
read with `ls -l`),
so their contents were not read and this design makes no claim about a rule it did not read.
What was read:
the daemon's defaults (`DefaultAction` is `allow`),
and the system firewall's own table `/etc/opensnitchd/system-fw.json`,
which accepts DHCPv4 replies,
DHCPv6 replies,
all ICMPv6 and both containers' and VMs' traffic,
and drops other devices' DHCP broadcasts and other IPv4 multicast.
That table names programs nowhere:
it is a packet filter,
so it behaves the same whichever daemon configures the link.
What changes:
the owner's `/etc/NetworkManager/conf.d/20-connectivity.conf` comment says OpenSnitch allows the
connectivity request through a rule for `/usr/bin/NetworkManager`;
that program's last run is the switch,
and the rule becomes dead.
No rule needs to be added for iwd,
since iwd's own traffic is unicast DHCP and multicast ICMPv6 that the table accepts,
and the table's accept rules come before its drops.
One open item a reader should know:
the rules that could not be read may include one for `/usr/lib/iwd/iwd`,
which would then never match.

### The repair unit of `package/firewall/ivpn-ipv6-rule-repair`

The unit reads this machine rather than a network daemon:
the four ip6tables tables,
the interfaces in `/sys/class/net`,
the device of the IPv6 default route
(`package/firewall/ivpn-ipv6-rule-repair/src/machine.ts`,
the route read at lines 237 to 279),
and the journal.
Its timer runs two minutes after boot and then once a minute.
The interface keeps its name:
iwd ships `/usr/lib/systemd/network/80-iwd.link`,
which asks the kernel to keep the name the kernel gave a wireless device.
So the unit does not change.
Two things do:
the IPv6 default route arrives in milliseconds rather than at the router's next advertisement,
because ell solicits at once,
so the window the unit was written to mend nearly closes;
and the timer's comment cites the times this machine's Wi-Fi link and tunnel came up on 2026-11-29,
which are NetworkManager's times and become history.
The library fix installed on 2026-11-29 changes the first of those in both directions,
and the section "The library fix installed on 2026-11-29,
and what it changes here" says how:
under NetworkManager the solicitations are sent again from its next start,
so the window closes under NetworkManager too,
and what the unit mends becomes rarer before the switch happens,
not only after it.
The unit's own record is `doc/troubleshooting/` and the owner's answer of 2026-11-29 named it.

### The virtual networks of libvirt, podman and incus

- libvirt:
  `libvirtd.service`,
  `virtqemud.service` and `virtnetworkd.service` are inactive and disabled now,
  and their network definitions are root-readable only,
  so this design says what happens rather than what they contain:
  a libvirt network that creates a bridge brings up a `virbr` interface with its own dnsmasq.
  The earlier draft of this page said NetworkManager learned to leave such bridges alone through
  `/usr/lib/udev/rules.d/85-nm-unmanaged.rules`,
  and that file does not mention them:
  it marks `vboxnet*`,
  `vmnet*`,
  `vnic*`,
  non-`eth` `veth` devices and USB gadgets,
  and nothing else
  (read whole;
  its first rule is `SUBSYSTEM!="net", GOTO="nm_unmanaged_end"`).
  The conclusion stands all the same,
  and on a better reason:
  with NetworkManager gone there is nothing to mark unmanaged and nothing to conflict,
  because iwd touches only wireless devices.
- podman:
  one bridge network exists,
  with an interface named `podman0` and a private subnet,
  and rootful containers reach the host through it.
  It does not involve a network daemon and does not change.
- incus:
  `incus.service` is disabled and inactive,
  its socket is root-only so its networks could not be listed,
  and it `Requires=network-online.target`,
  which is why the waiter named in "What stands behind `network-online.target`" has to be there
  before incus is ever enabled.

None of the three holds a dependency on NetworkManager,
and none of their interfaces would be touched by iwd.

### Programs that name NetworkManager in their optional dependencies

A reverse-dependency tree drawn from the daemon's own packages misses programs that only *suggest* them,
and `pacman` records those separately
(`pacman --query --info networkmanager`,
`pacman --query --info networkmanager-qt`,
both read as `Optional For`):

- `networkmanager` is `Optional For: firefox firefox-developer-edition`;
  what they use it for is geolocation from the networks in range,
  so a browser that asks where it is gets a coarser answer.
- `networkmanager-qt` is `Optional For: kdeplasma-addons ksystemstats plasma-workspace plasma5support`;
  that is the Plasma network usage monitor,
  IP-based geolocation in Plasma,
  and the picture-of-the-day wallpaper of `kdeplasma-addons`.
- `plasma-nm` is itself `Optional For: plasma-desktop`,
  which the second gate read's finding 17 adds:
  the desktop starts and runs without the applet,
  as it did before the applet was installed,
  and what it loses is the applet and the Network Settings page the applet provides,
  which are the two things "The Plasma applet and the settings page" already names.
  A reader who wants more than that has the package metadata and nothing else:
  `pacman --query --info plasma-desktop` names no network panel of its own,
  and this page does not claim one.

None of them fails without the daemon:
each one loses a feature and starts as it did before.
`networkmanager-qt` leaves with the first stage of the second moment,
so `ksystemstats` and the Plasma pieces lose it then,
not at the switch.
This is the list the owner should read before saying yes to "no network control";
it is on the page because an earlier draft's reverse-dependency tree held only hard dependencies.

One search,
so that a reader knows what "nothing else names it" rests on:
the literal bus name `org.freedesktop.NetworkManager` under `/usr/lib/systemd/{system,user}` and
`/etc/systemd/{system,user}` appears only in NetworkManager's own units and `nm-priv-helper.service`;
the wider words (`NetworkManager`,
`nm-dispatcher`,
`nm-online`) add only comments in the three
`wpa_supplicant*@.service` files and one ordering line in `xfs_scrub_all.service`
(`After=... NetworkManager.service connman.service`,
on a masked unit,
which does nothing);
`/usr/share/dbus-1/system-services/` holds `org.freedesktop.nm_dispatcher.service` and
`org.freedesktop.nm_priv_helper.service` and no `org.freedesktop.NetworkManager.service`;
and this repository,
searched with `--hidden` for the bus name,
`nm-dispatcher`,
`dispatcher.d`,
`nm-online` and `nmcli`,
holds only records,
a runbook and an audit's evidence file.
That is not the contents of every file on the machine,
only those places.

## The rehearsal

Three designs were worked until each showed a disqualifying problem or its absence.
All three test the same question in different places:
does iwd alone bring this machine's link,
an IPv4 route,
an IPv6 route and name resolution up,
under the kernel and the profile that will run it.

### First rehearsal: simulated radios in a network namespace, under the real profile

**It cannot run as it stands,
and this page says so here rather than at the foot.**
The fourth gate read of 2026-11-30 went through its container script line by line and found nine defects
that stop it before its first check,
and one of them is not a line of the script but the topology itself:
radios made in two different network namespaces do not hear each other at all,
because the kernel's simulated medium delivers a frame only between radios of the same namespace's group
(`mac80211_hwsim_main.c`,
`mac80211_hwsim_tx_frame_no_nl`:
`if (data->netgroup != data2->netgroup) continue;`,
[line 1983][hwsim-netgroup];
and a radio takes the group of the namespace that asked for it,
[line 6101][hwsim-radio-netgroup] and the group allocation at [lines 299 to 318][hwsim-netgroup-ida]).
So the topology has to change as well as the script,
and neither is done here:
this round may not load a kernel module on this machine,
and the rehearsal is the only arm that needs the host's module,
so no run of it could be shown.
What stands in the way,
in the order the read lists them,
and each of them a change to the script or to the page:

1. `iwd --version` names a program the package does not ship:
   `pacman --query --list iwd` lists `/usr/bin/iwctl`,
   `/usr/bin/iwmon`,
   `/usr/bin/hwsim` and `/usr/lib/iwd/iwd`,
   and no `/usr/bin/iwd`,
   so the script ends at that line under `set -eu`;
2. `--nointeractive` is not one of iwd's options
   ([`src/main.c`, lines 162 to 173][iwd-main-options]),
   and its parser returns failure for anything else ([lines 514 to 515][iwd-main-parse]);
3. no `/etc/iwd/main.conf` is written,
   so `EnableNetworkConfiguration` stays `false`,
   its DHCP client never starts,
   and the thing the rehearsal is about never happens;
4. the access point is never started:
   an `.ap` file is read when `net.connman.iwd.AccessPoint.StartProfile` is called
   ([`src/iwd.ap.rst`, lines 29 to 31][iwd-ap-startprof]),
   which the script never does;
5. two `iwd` on one bus cannot both hold the name
   ([`src/main.c`, lines 195 to 200 and 252 to 253][iwd-main-name]),
   and the script gives the two namespaces one bus between them;
6. the radios are made one per namespace,
   which is the defect above;
7. the four `/proc/sys/net/ipv6/conf/` reads and `resolvectl status` run in the container's own namespace
   and not in the station's,
   and the resolver the script reads is outside the namespace whose link it would describe;
8. `iw` is not in the container's package list and the move of a radio between namespaces needs it;
9. the package versions are the mirror's and not this machine's,
   while the script's own comment says they are this machine's.

What is corrected already,
and what the read's own list asked for:
the three anchors this page cites in `tools/hwsim.c` are right
(the create path at [3023 to 3058][iwd-hwsim-createradio],
the id line at [301][iwd-hwsim-create-id],
the destroy path at [3063][iwd-hwsim-destroy]),
the radio's lifetime is the command-line one and it is destroyed by id,
and the module is loaded with `radios=0`.
What is not corrected is the rest:
the script still starts `iwd` by a name the package does not ship,
still leaves `EnableNetworkConfiguration` off,
still never starts the access point,
and still puts the two radios in two namespaces that cannot exchange a frame.
A person who runs it today gets as far as its fourth step and no result,
and the run costs the module load and its window for nothing.

This is the design it would be once those nine are mended,
kept because it is what a later round corrects the script towards:

This is the one that runs the daemon the machine will run,
on the kernel it will run on,
under the profile it will run under,
with no radio and no real network involved.

What it stands up:

- two simulated radios from `mac80211_hwsim`,
  the kernel's own virtual wireless driver,
  each created through that driver's generic netlink interface by iwd's `/usr/bin/hwsim`,
  the tool the daemon's package ships for it
  ([`tools/hwsim.c`, the command-line create path at lines 3023 to 3058][iwd-hwsim-createradio]);
  the radio is created **in the namespace of the process that asks for it**,
  which is the correction an earlier draft of this page needed:
  the kernel takes the network namespace out of the netlink message
  (`drivers/net/wireless/virtual/mac80211_hwsim_main.c`,
  `mac80211_hwsim_new_radio`:
  `if (info) net = genl_info_net(info); else net = &init_net;`,
  [lines 5715 to 5718][hwsim-netns]),
  so a radio never appears in the host's namespace;
  the module-parameter path is the one that uses the initial namespace
  ([line 51][hwsim-default] and the loop at [line 7553][hwsim-init-loop]),
  which is why the module is loaded with `radios=0`;
  **the radios must be made in one namespace and moved**,
  one per side,
  because the frames go nowhere between two namespaces' groups:
  `iw phy <name> set netns name <namespace>` is the move,
  and it is what iwd's own runner does
  (`tools/run-tests`,
  lines 87 to 89);
- `hwsim --create --name <name>` asks for the radio and the one interface iwd's AP and iwd's station
  each need in the same call
  (`case ACTION_CREATE`,
  [`tools/hwsim.c`, lines 3023 to 3058][iwd-hwsim-createradio]);
  `--nointerface` exists too
  (`hwsim --help`,
  and `HWSIM_ATTR_NO_VIF` at [`tools/hwsim.c`, line 3043][iwd-hwsim-novif]) and is not used,
  because the rehearsal wants the interface;
  the radio **outlives the command**:
  `hwsim --create` sends its message and exits,
  and `HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` is set only on the D-Bus `CreateRadio` path
  ([`tools/hwsim.c`, line 1905, inside `radio_manager_create` at 1860][iwd-hwsim-destroy-on-close]),
  not on the command-line one,
  which is the second gate read's finding 10.
  So the rehearsal records the id each create prints
  (`Created new radio with id %u`,
  [`tools/hwsim.c`, line 301][iwd-hwsim-create-id]),
  runs `hwsim --destroy <id>` for each at the end,
  in the namespace that owns the radio's wiphy
  (`case ACTION_DESTROY`,
  [`tools/hwsim.c`, line 3063][iwd-hwsim-destroy]),
  and `rmmod mac80211_hwsim` is the guarantee that nothing outlives the rehearsal either way;
- two network namespaces,
  one for the access point and one for the station,
  which is the topology iwd's own access-point tests use:
  `autotests/testAP/validation.py` compares the two interfaces across namespaces
  (`testutil.test_ifaces_connected(..., group=False)`) and pings from one namespace into the other
  (`autotests/util/testutil.py`,
  `test_ip_connected`,
  lines 232 to 240),
  and its same-namespace DHCP test turns the address checks off
  (`autotests/testAP/dhcp_test.py`,
  `ip_checks=False`);
  with two namespaces a ping across the link proves that the layer-2 path carries packets,
  which one namespace cannot show;
  what makes that path exist is the move of one radio into each namespace from the one they were made in,
  and not where each was made;
- the station's namespace runs iwd as a station;
  the access-point namespace runs iwd's own AP mode,
  configured by a `.ap` file in `/var/lib/iwd/ap`,
  whose `[IPv4]` group turns on iwd's built-in DHCP server for a documentation-range IPv4 subnet
  ([`src/iwd.ap.rst`, line 123][iwd-ap-dhcp]);
- the router is `dnsmasq` (installed) bound to the access point's own interface in the AP namespace,
  with a documentation-range IPv6 prefix,
  so it sends router advertisements,
  answers a solicitation and serves DHCPv6;
  its DHCPv4 server stays off,
  because the access point has one;
  this replaces the earlier draft's "router behind a veth pair",
  which named no layer-2 path from that router to the radio and left the advertisements nowhere;
- the whole rehearsal,
  namespaces included,
  runs in a container of its own,
  from the repository's base image,
  and not on this machine's own mount and bus:
  the container shares this machine's kernel,
  which is the thing the rehearsal is about,
  and it carries a real `systemd-resolved` on its own system bus;
  so iwd's resolver calls are made for real and can be read back with `resolvectl`,
  which the earlier draft claimed and could not show
  (iwd reached a private bus with no resolver on it,
  and its resolver method returns at once when no resolver is on the bus:
  [`src/resolve.c`, lines 180 to 181][iwd-resolve-ready]);
- inside that container,
  iwd is started by hand,
  not through `iwd.service`,
  so the unit's sandbox (`ProtectSystem=strict`,
  `DevicePolicy=closed`,
  `CapabilityBoundingSet`,
  `LimitNPROC=1`) is **not** exercised;
  the container's own `systemd` is what would run it,
  and a second arm may do so,
  which is named as an open item below.

What it asks of the host,
which is one change somebody on this machine makes,
not this design:

- `modprobe mac80211_hwsim radios=0`,
  one module load as root.
  The module is built and installed at
  `/lib/modules/7.3.6-3-cachyos/kernel/drivers/net/wireless/virtual/mac80211_hwsim.ko.zst`
  and is not loaded now.
  What it adds to this machine until `rmmod mac80211_hwsim` ends the rehearsal,
  and this is the part an earlier draft of this page got wrong:
  the module registers one network device of its own,
  named `hwsim0` on a machine that has none,
  whatever the radio count is.
  The registration is after the radio loop and reads the count nowhere
  (`mac80211_hwsim_init`,
  `hwsim_mon = alloc_netdev(0, "hwsim%d", ...)` and `register_netdevice(hwsim_mon)`,
  `drivers/net/wireless/virtual/mac80211_hwsim_main.c`,
  the file this page already cites for where a radio is created).
  So the host's own list of interfaces gains `hwsim0` for the length of the rehearsal,
  no radio appears in the host's own **nl80211** list,
  no NetworkManager configuration line is needed,
  and no interface of the host's is renamed or moved.
  Three things the module adds are not true of the whole host and are said here because the fourth gate
  read of 2026-11-30 found them missing:

  - **a generic netlink family any local process can reach.**
    The module registers the family `MAC80211_HWSIM` with `HWSIM_CMD_NEW_RADIO` carrying
    `GENL_UNS_ADMIN_PERM` and `.netnsok = true`
    ([lines 7135 and 7161][hwsim-genl-flags]),
    so any process with administrative rights over its own network namespace may ask for a radio there;
    this machine lets an unprivileged process make such a namespace
    (`kernel.unprivileged_userns_clone` is 1 and `user.max_user_namespaces` is large,
    read with `sysctl`),
    which is why a radio the rehearsal makes is visible to nobody else's nl80211 list and the family is
    reachable by everyone's.
  - **per-namespace state in every namespace that exists.**
    `hwsim_init_net` allocates a group id for each network namespace,
    the host's and every container's,
    and `hwsim_exit_net` frees it ([lines 7243 to 7275][hwsim-net-exit]).
  - **each simulated radio in the host's own sysfs and rfkill,
    once it exists.**
    Neither `/sys/class/ieee80211` nor `/sys/class/rfkill` is per namespace,
    so every radio adds an entry to both,
    plus a uevent for the host's udev and an event on `/dev/rfkill` to every program that reads it.
    Whether NetworkManager,
    OpenSnitch,
    the VPN client or the repair unit reacts to one was not looked at,
    and it is an open item below.

  The window the module's load opens is therefore wider than one device:
  a family that can create radios,
  and the host's udev,
  rfkill and sysfs gaining an entry per radio.
  That is why the rehearsal is the one arm that is not run here,
  and why the page gives the commands and the watch list rather than a result.
  `sudo` is passwordless on this machine,
  and the owner's answer of 2026-11-30 puts both root commands in the session's hands:
  "You run it.
  sudo is passwordless here.",
  so the two root commands are the session's own and are not a request to the owner.

### The one command, and the two that need root

**None of the three commands below is run by this page's round,
and the first one does not work today.**
The script is marked not runnable above;
what follows is the shape it has when it is corrected,
bensible to a reader who wants to see how it is started and stopped,
and every command here is the shape this repository's own rules ask for:
the whole thing in a cgroup of its own with limits named,
and the two root commands apart.

The rehearsal is one command,
run by the session that owns this page,
from the top of this checkout,
inside a scope of its own:

```sh
# the rehearsal's driver, in a scope with its own limits: its preflight, its checks, and the radios' removal.
# The container it starts is a scope of its own, inside this one's lifetime and not inside its limits.  Nothing
# runs it: the script cannot reach its first check today.
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=8G -p CPUQuota=200% -p TasksMax=1024 -p IOWeight=1 -p RuntimeMaxSec=3600 \
  -- sh doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-first-rehearsal-run-in-a-container/the-first-rehearsal.sh
```

The two commands that need root are the session's own,
typed by hand before and after it,
and the script refuses to start until the first has run and prints the second on every path it ends by,
including a failure and a signal:

```sh
# the session's, before the rehearsal: one module load, and this machine gains a device named hwsim0
sudo modprobe mac80211_hwsim radios=0

# the session's, after it: the module and the device go, and nothing of the rehearsal is left on the host
sudo rmmod mac80211_hwsim
```

The script does not run either of them,
because a rehearsal that loads a kernel module on this machine should be one the session can see the two commands of.
It refuses rather than half-run:
if `/sys/module/mac80211_hwsim` is absent it says so and exits,
and if `hwsim0` is still in `/sys/class/net` when it ends it says that too.
Its own recipe,
what it checks and what it cannot check are in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-first-rehearsal-run-in-a-container/README.md`,
which now opens with the list of what stands in the way,
the nine defects above and the netgroup rule behind the topology,
and says plainly that the script is not runnable until they are mended.
It has never been run:
this round may not load a module on this machine.
The gate read's ninth change to its driver,
the one that makes every ending print the `rmmod` reminder and that traps `INT`,
`TERM` and `HUP`,
is not done either,
and the README says which of the nine are.

What it would prove once corrected:
iwd's own netconfig,
on this kernel,
including the DHCPv4 exchange,
the solicitation and the advertisement that answers it,
the address it forms from the prefix,
the routes it installs with priority 300,
the four `/proc/sys/net/ipv6/conf/` writes ell makes,
the resolver calls,
read back from a resolver inside the station's own namespace,
and a ping across the radio link between the two namespaces.
It also gives the evidence the AppArmor question needs:
run under the real profile in complain mode,
it writes an audit line for every access the profile would refuse,
and those lines are what enforcing it would have to cover.
What those two lines are worth is narrower than the earlier draft said:
a container's iwd,
started by hand under simulated radios,
does not make the accesses this machine's boot will,
so the lines say what the profile would refuse from a program started at that path with that configuration,
and not what this machine's first boot would meet.

What it cannot prove:
that this machine's own card and driver associate with this machine's access point,
that the real router's managed and other-configuration flags and its prefix produce the same path,
that the real passphrase works,
anything about the real link's timing,
SAE,
because iwd's access point is WPA-PSK only
([`src/iwd.ap.rst`, lines 93 to 103][iwd-ap-psk]) and the rehearsal's station therefore joins a WPA2 network,
while this machine's own connection is SAE (`nmcli --get-values 802-11-wireless-security.key-mgmt` answers `sae`),
the unit's sandbox,
because iwd is started by hand,
and the boot-time ordering of the units.

Its disqualifying problem,
if there is one:
the module load needs root and one window with nobody else's traffic in flight.
Whether a radio created by generic netlink inside an unprivileged container's namespace appears in that
namespace on this kernel is answered by the kernel's own flag and still has to be shown by the run:
`HWSIM_CMD_NEW_RADIO` carries `GENL_UNS_ADMIN_PERM`
([`mac80211_hwsim_main.c`, line 7135][hwsim-genl-flags]) and the family sets `.netnsok = true`
([line 7161][hwsim-netnsok]),
so a radio asked for from inside a namespace is created in that namespace,
which is what the source says and no run of this revision shows;
if it does not,
the rehearsal falls back to creating the radios on the host and moving them in with `iw phy <name> set netns <pid>`,
which is the path the earlier draft described and which does put a
radio in the host's namespace for the length of the move.

### Second rehearsal: a rented machine

What it stands up:
a rented machine,
iwd installed there,
the same namespace topology or the same hand-run,
and the same checks.

What it cannot reproduce,
and this is why it ranks last:
the rented machine's kernel is not this one,
so the AppArmor mediation that started this question is not there in the same form,
and the profile under test is not there at all;
it has a virtual Ethernet card rather than this machine's wireless driver and firmware;
it has no access point and no router of ours unless a second machine is rented to be one;
and its network path is a virtual one over the provider's fabric.
So it can show that iwd's own logic works on some Linux,
which the first rehearsal shows on the kernel that matters,
and it answers none of the questions the first rehearsal leaves open.
It also costs money and a provisioning round,
and it stores nothing this machine keeps.

### Third rehearsal: none, and the switch with its way back as the test

What it stands up:
nothing.
The switch runs at a boot,
the machine comes up on iwd alone,
and the way-back unit decides within its bound whether the machine is usable.

**It has one arm,
and the way back is never started on purpose.**
The fourth draft had a second arm here,
a boot at which the session started the guard by hand so that the return ran on the real machine before the
packages left.
The owner answered that on 2026-11-30
("Never on purpose",
the record's "Four points of the move to iwd alone"),
so it is gone from the design and from anything that waited on it:
the return path is shown by the container runs,
which fire the way back from every state it can be started in,
and outside them the first run of the unattended return on the real card is a real failure of iwd.
That cost is stated and not hedged:
the machine has no wired interface,
so a return that has never run on this card is what the guard would be on that day,
and the copies,
the stand-in and the reinstall are the machine's only way back.

- the switch boot itself,
  which proves the real card,
  the real access point and the real passphrase,
  and costs the machine a failed boot if any of them is wrong.

What it proves:
the real thing,
on the real card,
the real access point and the real passphrase,
which is more than either other design can prove.

What it costs:
the machine is down until the way back fires,
which is the bound in "The bound and the measurement behind it",
and a failure that is not one of the guard's checks (name resolution and the resolver restart of
"A resolver that restarts and is told nothing",
for two) is not caught at all.
It also puts the risk on the one moment with no rehearsal behind it,
which is why the guard exists and why its own script was run in a container first.

### The lists run in containers on 2026-11-30

Every list this page gives the owner or a unit was run in a container of this repository's base image,
and the ones whose text this draft changed were run again in it,
each from a state the page names as a start and with one step made to fail
(`docker.io/cachyos/cachyos-v4:latest`,
sized `--cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10`,
with a real systemd and the classic `dbus-daemon`),
with the packages this machine has
(`iwd 3.12-2.1`,
`ell 0.83-1.1`,
`networkmanager 1.58.1-3`,
`wpa_supplicant 2:2.12-2.1`),
the design's own unit files in the places the switch puts them,
and the design's own scripts and lists taken from this page.

The walks are the cells of "The states,
the lists and how each list ends",
and they are in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`,
with the fixture recipe that builds the machine's unit kinds and the stand-in device,
and the container's own limit named where it matters.

Which of their outputs a reader can open,
stated plainly because two earlier drafts of this page said "every one" and were wrong:

- **twenty runs are kept whole**
  (`ls the-runs/*.txt | wc --lines` answers 20),
  in that folder's `the-runs/`,
  one `.txt` per run,
  under names the repository's ignore rules do not drop
  (`git check-ignore --verbose` answers nothing for them):
  the fourth draft's five,
  `c3-switch-c-fails-before.txt`,
  `c3-switch-c-fails.txt`,
  `c3-switch-i-fails-before.txt`,
  `c3-switch-i-fails.txt` and `c3-libnm-stand-in.txt`;
  the fifth draft's three,
  `c4-way-back-beside-the-stand-in.txt`,
  `c4-copies-kept-fresh.txt` and `c4-first-boot-record.txt`,
  run again with this draft's texts;
  and this draft's twelve
  (`ls the-runs/c5-*.txt | wc --lines` answers 12),
  the cells named under "The fifth gate read of 2026-11-30,
  finding by finding",
  in its part "The runs this round made,
  and where each output is".
  The five are the two cells the third gate read's blocking finding asked for,
  each run twice over so that the list one draft replaces and the list it prints are read side by side,
  and the stand-in package's run;
  the three are the fourth read's blocking finding and its fixes,
  and each of them holds its container's package set-up in the same file,
  which is a thing the fourth read found missing from the five;
  the twelve are the fifth read's findings,
  and each of them names in its own heading what it shows.
- **the third draft's cells (`c1-*` and `c2-*`) have no kept output.**
  That draft said each run's whole output was in `the-runs/`,
  and that folder never existed:
  a `.log` name is dropped by this repository's ignore rules
  (`git check-ignore --verbose` names `.gitignore:130:*.log`),
  so nothing could have been committed under it.
  What this page says about those cells is therefore what their scripts and the folder's README report,
  and neither is a capture of a run.
  Their cell scripts are kept,
  and can be run again;
  the walk of states and interruptions they describe stands as a design argument and not as kept evidence.
- **the second moment's own list now runs to a zero exit**,
  which no draft before this one showed:
  every earlier attempt answered 1 at its read-back,
  because the container's package database had been through earlier arms of those runs.
  Cell `c5-second-moment` installs the packages the list removes,
  runs the list from the state the page names,
  and answers 0,
  its read-back printing the refresh's own
  `ready ...: the way back's transaction is 12 packages, every one of them a file in /var/cache/iwd-alone-way-back`
  and the two lines the list ends with,
  with the stand-in installed,
  the two libraries gone,
  the copies whole and the refresh's own line read back;
  its second arm runs the same list with the copy step made to refuse,
  and shows that nothing was removed.

What the containers do **not** show,
and what the evidence folder says in the same words:

- iwd never runs:
  the container has no radio,
  so no cell's ending rests on a wireless daemon starting.
  What the cells show is every list's own steps and every unit's own state.
- a real boot's clock:
  the container's boot does empty `/run` and does fire the guard's timer,
  which is what the interruption cells need,
  but `OnBootSec=30s` against a real initrd is not shown.
- a real association,
  a real access point,
  a real passphrase and this card's driver:
  nothing here shows them,
  and they belong to the third rehearsal's one arm on this machine.
- `pacman` as it runs on this machine:
  same version and same hooks,
  with `DisableSandboxNetwork` in the container's own `pacman.conf`,
  because an unprivileged container cannot make the network namespace the hooks ask for.

The first revision's runs are kept beside these,
in `way-back-run-in-a-container-2026-11-30/`,
and its README now says which revision's runs it records and that what it quotes are excerpts.

### The ranking

The three rehearsals rank **first,
third,
second**:
the simulated radios in a namespace first,
no rehearsal with the switch and its way back as the test third,
and a rented machine second.
The section's own names are the names used below;
the numbers here are the ranking,
said once,
which is what the second gate read's finding 9 was about.
The first ranks over the third because it catches a wrong passphrase,
a wrong `[Security]` group and a broken netconfig path **before** any boot,
while the third catches them only after the machine has failed a boot and the way back has fired;
and because it gives the AppArmor audit lines that the third cannot.
The third ranks over the second because it runs the real card,
the real access point and the real passphrase,
while the rented machine has a virtual Ethernet card,
no access point of ours,
another kernel and none of this profile,
so all it can show is what the first rehearsal already shows on the kernel that matters,
and it costs money and a provisioning round.
The order is not "cheapest first".
The first's own costs are what it builds and what it touches,
not why it ranks where it does:
one container of scratch space,
the time it takes (nothing has run it,
so no figure),
and one module load that adds a device named `hwsim0` to this machine until `rmmod`.
The third rehearsal's one arm is the switch's own boot,
which this machine goes through anyway;
the way back is not fired on purpose on top of it,
so no boot of this design exists only to be a rehearsal.

## The states, the lists and how each list ends

This part is the page's proof,
and the second gate read is why it exists.
Three of that read's findings were three cells of it:
a command list that cannot be run again after the way back has fired,
a hand undo that stops one daemon and then finds the other one gone,
and a reinstall that works until an orphan clean-up takes a library it needs.
The question behind them is one question,
and it is about the whole design rather than those three places:
**after any list this page gives the owner or a unit,
started in any state the machine can be in and interrupted after any one of its commands,
is there a network,
or a state the page names from which a named list recovers?**

Nothing on this machine was run for this part.
Every cell whose output a reader can open was run in a container of this repository's base image
with the same package versions this machine has,
the same unit files in the same places and of the same kinds,
a real service manager and the real package manager;
the cell scripts are in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`.
The whole output of this draft's five runs is kept there,
in `the-runs/`;
the earlier draft's cells' output was not kept,
and "Which of their outputs a reader can open" says which
readings rest on scripts and a README rather than on a capture.
The cells a container cannot fill are named at the end of this part,
with the check on this machine that would fill each.

### What a state is

A state is what is true of the machine at one moment,
and the page names it by six things and no more:

- which packages are installed,
  because that decides whether NetworkManager can be brought back at all;
- what form each unit's file has:
  a regular file in `/usr/lib/systemd/system` (the packages' own),
  a regular file in `/etc/systemd/system` (this design's three),
  a link to `/dev/null` in `/etc/systemd/system` (a persistent mask),
  a link to `/dev/null` in `/run/systemd/system` (a mask that ends at the next boot);
- which units are enabled,
  which is a link in a `*.wants` folder;
- which daemon is running;
- whether the guard is armed,
  which is its timer being enabled and its count being under its window;
- whether the wireless link is up,
  which the page takes to mean a carrier on the wireless device and an IPv4 default route through it.

Two details of systemd's that the whole table rests on,
both measured in a container of this machine's version:

- `systemctl mask` does not stop a running daemon and does not remove an enablement,
  so a mask decides the next boot and nothing about this one;
- `systemctl enable` is refused for a unit masked either way
  (`Failed to enable unit: Unit /etc/systemd/system/iwd.service is masked`,
  and the same with `/run/systemd/system` in the path),
  which is why "unmask,
  then enable" is the only order that works and why the switch's list does it in
  that order after a way back has left iwd masked.

### The three invariants

Every ending in the table follows from three properties,
and they are properties of the lists rather than of any one of their steps:

1. **No list masks `iwd.service` before NetworkManager is installed and enabled.**
   The way back installs the packages first (step 5 of its act sequence),
   then unmasks and enables NetworkManager's units,
   and only then masks iwd.
   The hand undo is the way back,
   so it inherits this,
   and the switch never masks iwd persistently at all.
   Hence "iwd masked" always implies "NetworkManager installed and enabled",
   which is what makes the guard's first answer safe.
2. **The guard is armed before anything is taken away.**
   The switch enables the timer (step 5) before it masks NetworkManager (step 6).
   Hence every state where NetworkManager cannot start has a timer that will run the way back at the next boot,
   and the guard's own window (five boots) covers the whole switch.
3. **Every list answers the same twice.**
   Each step is a write that replaces what is there,
   a `mask`,
   an `unmask`,
   an `enable`,
   a `disable` or the package reinstall,
   and each of those answers the same when it is asked again.
   The switch's list also clears iwd's *runtime* mask (step 4) as well as its persistent one,
   which is the step that the second gate read's finding 1 showed missing:
   without it,
   the second run of the list stopped at `enable iwd.service`.
4. **No list disables the daemon that carries the machine.**
   The switch's undo reads the state the list started in,
   and when iwd was enabled for the next boot and NetworkManager masked before the first step,
   a failure disables nothing,
   unmasks nothing and puts nothing back.
   The way back disables iwd only after NetworkManager is installed,
   unmasked and enabled,
   and only then does it stop it;
   the hand undo is the way back with `--force` and removes no file until that has answered 0.
   What a failure does from the untouched machine is the other half of the same rule:
   it undoes what the list wrote,
   because there the machine's daemon is NetworkManager.

### The states, named

The letter is only a handle for the table below;
the description is the state.

- **A:
  NetworkManager carries the machine and this design has not touched it.**
  NetworkManager's packages installed,
  its three units regular files in `/usr/lib/systemd/system`,
  enabled,
  unmasked,
  its daemon running;
  `iwd.service` a regular file in `/usr/lib/systemd/system`,
  disabled,
  unmasked;
  this design's units absent;
  no guard;
  the link up through NetworkManager.
- **B:
  the switch is written and the machine has not rebooted.**
  This design's three units installed in `/etc/systemd/system`;
  NetworkManager's three masked (their daemon still running,
  so the link is still up);
  `iwd.service` enabled and masked in `/run` for this boot;
  `iwd-wait-online.service` enabled;
  the timer enabled;
  `/etc/iwd/main.conf` and iwd's network file written.
- **C:
  the first boot,
  and iwd brought the link.**
  B rebooted:
  the runtime mask is gone,
  NetworkManager did not start,
  iwd is running,
  the wireless device has a carrier and an IPv4 default route.
- **D:
  the first boot,
  and iwd brought nothing.**
  C without the route:
  iwd did not associate,
  or DHCP failed,
  or the passphrase is wrong.
- **E:
  the guard has fired.**
  `iwd.service` masked persistently and disabled;
  its waiter disabled;
  the timer disabled;
  NetworkManager's three unmasked and enabled,
  its daemon running.
  The link is up through NetworkManager.
- **F:
  the switch was interrupted before its masks.**
  NetworkManager unmasked and enabled;
  `iwd.service` disabled (interrupted before step 7) or enabled (after it);
  the timer enabled (after step 5) or not (before it);
  no `main.conf` or no network file.
- **G:
  the switch was interrupted between its masks and its files.**
  NetworkManager's three masked;
  `iwd.service` enabled,
  its runtime mask in `/run` if the interruption was after step 8;
  no `main.conf` or no iwd network file.
- **H:
  a way back was interrupted after it began taking things away.**
  The marker `/var/lib/iwd-alone/way-back-in-progress` present;
  NetworkManager unmasked and enabled;
  `iwd.service` disabled and stopped,
  or already masked.
- **I:
  the second moment is done.**
  NetworkManager's packages gone;
  the copies in `/var/cache/iwd-alone-way-back`;
  NetworkManager's units masked;
  `iwd.service` and its waiter enabled,
  the timer enabled;
  the link up on iwd.
- **J:
  the second moment is done and a boot brings no link.**
  I without the route.
- **K:
  NetworkManager cannot start.**
  Its unit file is there and unmasked,
  its daemon fails to claim its name.
- **L:
  the guard's window is over.**
  Its count is at five,
  `iwd.service` enabled,
  NetworkManager masked,
  and no route on the wireless device.
- **M:
  the copies are gone and so are NetworkManager's packages.**
  I with an empty `/var/cache/iwd-alone-way-back`.
  Nothing on this machine can put NetworkManager back,
  and the page's job is to make sure no list of its own ever reaches this state.

### The lists, named

- **1.
  The switch**:
  `/root/iwd-alone/the-switch`,
  eleven steps,
  run once before a reboot.
- **2.
  The guard**:
  `/usr/local/lib/iwd-alone/way-back` with no word,
  run by the timer half a minute after every boot.
- **3.
  The way back by hand**:
  the same script with `--force`,
  which acts now instead of judging.
- **4.
  The reinstall**:
  the same script with `--packages-only`,
  which installs the copies and nothing else.
- **5.
  The hand undo**:
  `/root/iwd-alone/the-hand-undo`,
  which is list 3 and then the removals.
- **6.
  The copy step and the second moment**:
  `sh /root/iwd-alone/the-copies`,
  and `sh /root/iwd-alone/the-second-moment`,
  which runs it,
  then the two removal stages,
  then installs the four files that keep the copies fresh and runs the refresh once.
- **7.
  The refresh**:
  `/usr/local/lib/iwd-alone/refresh-copies`,
  started by `iwd-alone-copies.path` when the `pacman` hook writes its marker after a transaction,
  and started by hand after its start limit has been cleared when the network was not there.
- **8.
  The rehearsal's setup**:
  the container recipe in the evidence folder,
  which builds the machine's unit kinds,
  a stand-in wireless device and a fake carrier.
  It touches no file the design installs and no package,
  and it is a fixture rather than a step the owner runs.
- **9.
  The switch's own read-backs**:
  the commands after the reboot in "Every command in order",
  which change nothing and are what a person reads to know which state the machine is in.

### The switch's list (1), from each state and at each interruption

Run,
in a container,
as cell `c1-01`:

- from A:
  it ends in B,
  exit 0.
- from B:
  it ends in B again,
  and a fingerprint of `/etc/systemd/system`,
  `/run/systemd/system`,
  the unit enablements,
  the two iwd files and the guard's folder compared line for line between the two runs showed **no difference**.
  That is invariant 3 as a run.
- from E (after a way back has fired):
  it ends in B,
  exit 0 (cell `c1-02`).
  This is the second gate read's finding 1:
  the earlier list stopped here with NetworkManager masked,
  iwd masked and no guard.
- from E with NetworkManager's packages gone (after the second moment):
  it ends in B,
  exit 0.
  The passphrase step is skipped because `nmcli` is not installed and iwd's file from the first switch is still there;
  when both are absent the step fails and the list undoes itself,
  which is the one state this list cannot start in,
  and the page names it.

**What a failure leaves depends on the state the list started in**,
and getting that wrong is what blocked this design ("The third gate read of 2026-11-30,
finding by finding",
finding 1,
which is in this file).
The list reads two things before its first step:
whether `iwd.service`'s enablement link is in `/etc/systemd/system/multi-user.target.wants/`,
and what `systemctl is-enabled NetworkManager.service` answers.

- **Started from A**,
  iwd is not enabled and NetworkManager is not masked,
  so a failure at any step of a first run leaves A and not B,
  and a failure of a *second* run leaves B,
  because that run found NetworkManager already masked and iwd already enabled for the next boot:
  cell `c1-10` makes the passphrase step fail (it puts a regular file where `/var/lib/iwd` should be) and the
  undo unmasks NetworkManager's three units,
  clears both of iwd's masks,
  disables iwd's two units and the timer,
  and exits non-zero.
  The one change it leaves is `/etc/resolv.conf` as the resolver's stub link,
  which is the file both daemons hand their servers to.
- **Started from C,
  B or I**,
  iwd is enabled for the next boot and NetworkManager is masked,
  so iwd is the daemon carrying the machine and a failing step disables nothing:
  cells `c3-switch-c-fails` and `c3-switch-i-fails` build those two states,
  make `/etc/iwd` a regular file so step 10 cannot write `main.conf`,
  run the list this revision prints as their first run,
  and it answers 1;
  both cells then end with iwd's enablement link,
  iwd's waiter and the guard's timer exactly as they were,
  and each mends the cause and runs the same list once more,
  which answers 0 and ends in B.
  The two cells beside them,
  `c3-switch-c-fails-before` and `c3-switch-i-fails-before`,
  run the list this revision replaces from the same two states with the same failing step,
  and its undo disables all three and unmasks NetworkManager's units,
  which is the defect as a run:
  from C the old list never even reaches step 10,
  because step 9 runs the mover,
  and the real `nmcli` answers `Error: NetworkManager is not running.` with status 8 in that state
  (kept in the same cell's output).

Why the enablement link and not `systemctl is-enabled iwd.service`:
after the list's own step 8 that command answers `masked-runtime` while the link that decides the next boot
is still there,
so a run started from B would have read itself as a machine with no daemon and undone everything.
The first version of these two cells found that,
because it ran the list once with nothing made to fail before its failing run and so handed the failing run a
machine in B;
it is why the test is the link,
which is the same thing step 11 reads,
and it is why each cell now runs its failing run first and its completing run second.

Killed rather than failed,
the list is interrupted at each of its steps.
Each cell below ran the design's own script and killed it with `SIGKILL` the moment the named condition first held,
which is what a power cut does,
then booted the container's own systemd and waited for the timer.
The condition is asked every fifth of a second,
so a kill lands at the command that made it true or the one just after it,
and each cell says which state it actually left.
Each ending is a state from the table above:

- killed while the guard was armed and NetworkManager still unmasked (after step 5):
  **F**,
  and the only cell that reaches it.
  The next boot's guard finds NetworkManager unmasked and iwd not enabled,
  says no switch is waiting and changes nothing,
  so the machine comes up on NetworkManager (cell `c1-20`).
- killed the moment the timer was enabled (step 5):
  the kill landed one command later,
  inside step 6,
  with `NetworkManager.service` and its waiter masked and the dispatcher not:
  **G**,
  half done.
  The next boot has no daemon at all;
  the guard judges,
  finds no route,
  and puts NetworkManager back,
  so the machine ends in **E** (cell `c1-03`).
- killed the moment `NetworkManager.service` was masked (inside step 6):
  the same,
  **G** to **E** (cell `c1-04`).
- killed the moment all three NetworkManager units were masked (after step 6):
  **G** with iwd enabled and no configuration at all;
  the next boot starts iwd,
  it brings nothing,
  the guard puts NetworkManager back,
  **E** (cell `c1-05`).
- killed the moment `iwd.service`'s enable link existed (after step 7):
  the same,
  **G** to **E** (cell `c1-06`).
- killed the moment the runtime mask existed (after step 8):
  the same,
  **G** to **E** (cell `c1-07`).
- killed the moment iwd's network file existed (after step 9):
  the switch was in fact complete but for its read-back,
  so the state is **B**'s;
  the container's device carried no route at the next boot,
  so what ran is **D** to **E**
  (cell `c1-08`).
  A machine whose device does carry one would come up in **C**.
- killed the moment `/etc/iwd/main.conf` existed (after step 10):
  the same,
  **B** (complete but for the read-back) to **D** to **E** (cell `c1-09`).

So every interruption of the switch's list ends in E,
which carries the link on NetworkManager,
or in B/C
when the list had in fact finished.
No interruption of it ends with no daemon and no guard,
and since this revision a failure does not either,
whichever state the list started in.

### The guard (2), from each state

Run,
in a container:

- from C (the switch complete,
  a route on the wireless device):
  it records the boot,
  writes what IPv6 did,
  says iwd alone brought the route,
  and changes nothing (cell `c1-12b`,
  at a real boot of the container's systemd,
  and cell `c1-02`'s first run by hand).
- from D (no route):
  it waits its 90 s,
  then acts:
  the packages,
  NetworkManager unmasked and enabled,
  iwd out,
  NetworkManager started,
  iwd masked,
  the timer disabled.
  It ends in **E** (cells `c1-17b`,
  `c1-03` to `c1-09`).
- from E:
  it ends in E and says nothing was judged (cell `c1-13`'s first half,
  and `c1-14`'s first run
  after a way back).
- from F with `iwd.service` enabled:
  it stops iwd,
  disables its waiter,
  and ends in **A**'s unit state;
  the machine is on NetworkManager,
  and the owner runs the switch again to try iwd (cell `c1-11`).
- from F with `iwd.service` disabled and the timer armed:
  nothing to judge,
  nothing changes (cell `c1-03`'s boot).
- from H (the marker present):
  it finishes at once,
  without waiting a bound,
  and ends in E
  (cell `c1-14`).
- from J with the packages gone and the copies complete and the container's own link down:
  it reinstalls from the copies with no network at all and ends in E (cell `c2-05b`).
- from K (NetworkManager cannot start):
  it puts iwd back,
  masks NetworkManager again,
  and ends where it started,
  with the count one higher,
  so the next boot tries again (cell `c1-16`).
- from L (the window over):
  it judges nothing and says so,
  and the machine stays as it is;
  the way back by hand (list 3) is what ends it in E (cell `c1-13`).
- from M (the copies gone and the packages gone):
  the packages step answers 3 and nothing else runs:
  iwd keeps running and NetworkManager stays masked.
  The machine keeps the daemon it had;
  the state is the one the page must never reach,
  and "What the owner types in each state" says what to do if it does.
  Run as the earlier revision's state G;
  the same code path,
  and cell `c2-03`'s control shows a missing copy failing exactly there.

### The reinstall (4) and the copy step (6)

Run,
in a container:

- the copy step,
  from the switched machine:
  it works the set out from the two `pacman` queries,
  copies every name at the version installed now,
  and on this machine that set is eight files while in a container without Steam it is twelve
  (cells `c2-01` and `c2-10`,
  whose output the third draft did not keep;
  the sizes are in "The second moment").
  The eight are the six of the third draft's set plus `libnm` and `lib32-libnm`,
  which the owner's answer of 2026-11-30 puts on the removal's side and which the way back therefore has
  to be able to put back.
- the reinstall,
  from the state after both removal stages **and** an orphan clean-up of `libndp`,
  `libnewt` and `libteam`,
  with the container's own link down:
  `way-back --packages-only` installed `libndp` 1.9-1.2,
  `libnewt`,
  `libteam`,
  `wpa_supplicant` and `networkmanager` from the copies and answered 0 after 3 s,
  and `pacman --query` then answered for all of them (cell `c2-10`).
  That is the second gate read's finding 3 as a run.
- the copy step's download,
  with the cache lacking the installed `libndp` as this machine's does:
  it fetches the file while the link is up,
  and when the container could not reach a mirror it stopped with exit 1 and removed nothing
  (cell `c2-06`).
  The file the mirror serves was then put in the container's cache by hand,
  at the size the mirror serves it,
  which is what the two cells above ran with.
- the control that one missing copy fails the reinstall is **not** shown and is not claimed:
  the container's package database had been through earlier arms of these runs,
  so that cell's removals were refused and it never reached the state the control needs.
  An earlier draft of this page called it run in two other places;
  both sentences are withdrawn,
  and the evidence folder's README says the same.

### The hand undo (5), from each state

Run,
in a container:

- from C (the link up on iwd):
  the way back acts at once,
  NetworkManager comes back,
  iwd is masked,
  the guard disarmed,
  and the removals leave the machine in **E** plus an unmasked,
  disabled `iwd.service`.
  The link is dropped for the length of NetworkManager's start,
  which is stated in "Undoing the move by hand later" (cell `c1-15`).
- from E:
  the same list run again changes nothing and completes the removals it had not reached
  (cell `c1-15`'s second run).
- from C again after the undo:
  the switch's own list takes the machine back to B,
  because everything it
  needs is in `/root/iwd-alone` and iwd's network file is written again from NetworkManager's store
  (cell `c1-15`'s third run).
- from I (the packages gone):
  the way back's first step reinstalls them from the copies,
  so the undo works
  after the second moment,
  which it did not before the second gate read's finding 2
  (cell `c2-10`,
  whose `way-back --force` finished after the reinstall,
  and cell `c2-02`,
  whose first reinstall attempt answered 3 on a stale `pacman` lock and changed nothing).

### The second moment (6), from each state

- from C,
  with the link up (its copy step needs a network):
  the copies,
  then stage one,
  then stage two;
  the state after them is **I** (cells `c2-01` and `c2-10`).
  The read-back that ends the step was not shown clean in this session:
  the container's package database had been through several arms of these runs,
  so the names it asks about were no longer the ones it had recorded,
  and the step answered 1 there.
  It is one `pacman --query` per name against the file it wrote,
  and the machine's own run would show it.
- interrupted after stage one:
  **I**'s unit state with NetworkManager's daemon and libraries still installed,
  which the guard and the reinstall both handle,
  so no partial removal is a state without a way back.
- interrupted after stage two with the copies complete:
  **J**,
  from which the reinstall works offline (cell `c2-10`).
- started when the copies cannot be had at the installed version:
  it refuses before the first removal and nothing is removed (cell `c2-06`).
- after it,
  the way back's own transaction beside the stand-in:
  the copies go in with the stand-in still installed and the stand-in is removed after them,
  which answers 0 where the fourth draft's order answered 3
  (cell `c4-way-back-beside-the-stand-in`,
  both arms in one run).
- after it,
  the refresh:
  an upgrade that touches a name of the set writes the marker,
  the path unit starts the service,
  the refresh fetches what moved and the dry run reads `ready`;
  a copy taken out of the folder is refused and then rebuilt;
  and with the link down and a download needed,
  nothing is replaced and the marker stays
  (cell `c4-copies-kept-fresh`,
  four arms in one run).

### The rehearsal's setup (8)

The setup touches nothing of the design:
it installs the container's packages,
writes the design's files into `/root/iwd-alone`,
and builds the stand-in device and carrier.
It is run at every boot of the container by a fixture unit,
so a cell that reboots the container starts from the machine's unit kinds and a device the guard's own test recognises.
What it cannot show is named with the rest in the evidence folder.

### What no container can fill, and the check that would

- **the real card and access point**:
  no container has a radio,
  so nothing here shows iwd associating,
  DHCP succeeding,
  or an address change on this card.
  The check is the third rehearsal's one arm,
  on this machine,
  and for the way back there is no check beyond the container runs,
  because it is never started on purpose.
- **the timer firing on a real boot**:
  the container's boot does fire its own timer and does empty `/run`,
  which is what the interruption cells need,
  but a container's boot clock is the host's,
  so `OnBootSec=30s` against a real initrd and a real NetworkManager uptime is not shown.
  The check is one boot on this machine with the guard's journal read.
- **a boot with both daemons enabled**:
  the design produces it in one window and no cell boots it.
  The way back enables NetworkManager's units and stops iwd a moment later,
  so a power cut between those two steps leaves both enabled,
  with the marker present,
  and the guard's marker branch ends it thirty seconds into the next boot.
  That is a window of about one command and it is stated rather than removed,
  because the fallback after it needs NetworkManager enabled before iwd is stopped.
  What the container shows for state F is the guard's answer rather than the fight for the radio,
  and no cell boots the both-enabled state.
  The check,
  if the owner ever reaches it,
  is `systemctl is-active` on both after a boot.
- **the gap between stopping iwd and NetworkManager claiming the radio**:
  how long the link is absent.
  No check is planned for it:
  the only boot that could show it is the one the way back is fired on,
  and it is never fired on purpose.
  It is an open item below,
  with that reason.
- **`pacman` as it runs on this machine**:
  the container runs the same version,
  and it does not run the same hooks:
  this machine has 78 hook files,
  measured,
  and a container of these runs prints seven hook lines.
  Four of the machine's can fire for the packages this design touches,
  and "What the commands ask of the system's service manager" names each and what it runs.
  What the container does carry is this design's own hook,
  and `DisableSandboxNetwork` in its own `pacman.conf`,
  because an unprivileged container cannot make the network namespace the hooks ask for.
- **AppArmor**:
  a program started at `/usr/lib/iwd/iwd` inside a container of this machine attaches this
  machine's `iwd` profile in complain mode,
  which the second gate read measured,
  so no cell here starts iwd from that path.

## What the owner types in each state

This part needs no knowledge of systemd.
Each state is recognised by what two or three commands print,
and each has one list to run.

The commands are these,
they are typed as root,
through `sudo`,
by the session that owns this page,
which is the same hand that ran the switch,
and the owner types only the read-backs.
One of them is not safe in every state.
`iwctl` asks the system bus for `net.connman.iwd`,
and that name's bus-activation file names `iwd.service`
(`/usr/share/dbus-1/system-services/net.connman.iwd.service`:
`Exec=/bin/false`,
`SystemdService=iwd.service`),
so an `iwctl` run on a machine where iwd is not masked starts iwd on the live radio,
which is the link every session uses.
This machine's `iwd.service` is neither masked nor enabled now,
so the call would start it.
So the `iwctl` line is guarded by the test itself and not by a comment a paste runs past:
`[ "$(systemctl is-active iwd.service)" = active ] && iwctl station wlan0 show`
prints nothing at all when iwd is not running,
because the test's failure ends that line before `iwctl` is reached.
The fourth gate read of 2026-11-30 found the earlier form,
`systemctl is-active iwd.service` on one line and the comment on the next and `iwctl` under it,
which a paste into a shell runs as three separate commands and the last of them starts iwd.

```sh
# 1. Does this machine reach anything?
ip -4 route show default

# 2. Is iwd running, and only then: is the Wi-Fi up, and on which network?
# `active` means iwd is carrying the link and the second half of the line runs; anything else means the line
# prints nothing, because asking the bus for iwd's name is what starts iwd.
[ "$(systemctl is-active iwd.service)" = active ] && iwctl station wlan0 show

# 3. Which of the two programs is in charge?
systemctl is-active NetworkManager.service
systemctl is-enabled iwd.service

# 4. What did the guard do at this boot, and what did iwd do?  Read and keep these first: the journal holds one
# boot, a second run of the switch's list moves the two files aside under a name with the time, and a first
# boot that failed is the only one nobody can make again.
install -d -m 0700 /root/iwd-alone/a-failed-boots-record
cat /var/lib/iwd-alone/reverted
cat /var/lib/iwd-alone/first-boot
cat /var/lib/iwd-alone/boots-judged
journalctl --boot --unit=iwd-alone-way-back.service --output=cat
journalctl --boot --unit=iwd.service --output=short-iso
journalctl --boot --dmesg --output=short-iso
# and into a folder that survives the next run of the list, before anything else is typed:
cp /var/lib/iwd-alone/first-boot /var/lib/iwd-alone/reverted /root/iwd-alone/a-failed-boots-record/ 2>/dev/null || true
journalctl --boot --unit=iwd.service --output=short-iso >/root/iwd-alone/a-failed-boots-record/iwd.txt
journalctl --boot --dmesg --output=short-iso >/root/iwd-alone/a-failed-boots-record/dmesg.txt

# 5. Could the way back install what it holds, and what did its last refresh say?
cat /var/lib/iwd-alone/copies-readiness
cat /var/lib/iwd-alone/copies-refused
systemctl status iwd-alone-copies.path
```

Command 5 is the one that answers "are the copies still usable" without reading a script:
`copies-readiness` holds the line the last refresh wrote,
`copies-refused` holds every refusal this machine has recorded,
and the path unit's state says whether a refresh is still trying.
A path unit that has failed because the network was not there is started again by the next boot,
with the marker still in place;
a person who has just brought the network back starts it by hand,
and the service's own start limit has to be cleared first:

```sh
systemctl reset-failed iwd-alone-copies.service
systemctl start iwd-alone-copies.service
cat /var/lib/iwd-alone/copies-readiness
```

Then:

- **The Wi-Fi works** (command 1 prints a line that holds `wlan0`):
  nothing to run.
  If command 2's `systemctl is-active iwd.service` printed `active` and the station is connected,
  it is iwd carrying it (state C);
  if command 3 says `active` for NetworkManager and `masked` for iwd,
  it is NetworkManager (state E).
- **No route,
  and the boot was less than three minutes ago** (command 1 prints nothing,
  command 4's journal is empty):
  the guard has not finished.
  Wait three minutes and look again;
  nothing to run.
- **No route,
  and command 4 says `NetworkManager is carrying the machine and iwd is masked`** (state E):
  the guard has already put NetworkManager back,
  and the route comes back when NetworkManager joins.
  Before anything else is run,
  copy what this boot recorded into a folder of its own,
  which is command 4's last three lines:
  `first-boot`,
  `reverted`,
  iwd's own journal and the kernel's.
  A second run of the list moves `first-boot` and `reverted` aside under a name with the time and starts a new count,
  so the record of the boot that failed is what a reader of the failure has,
  and the iwd journal is the only place iwd's own reasons are written down.
  Then,
  to try iwd alone again,
  correct `/root/iwd-alone/main.conf` and run list 1,
  which installs it over the file the failed boot read.
- **No route,
  and command 4 says the window of five boots is over** (state L):
  run `/usr/local/lib/iwd-alone/way-back --force`.
  That is list 3,
  and it puts NetworkManager back even with its packages removed.
- **No route,
  and command 3 says `masked` for NetworkManager and `enabled` for iwd,
  and command 4 says nothing at all** (state J inside the window):
  the guard is about to act;
  wait three minutes.
  If it still has not,
  run `/usr/local/lib/iwd-alone/way-back` (list 2) by hand,
  which does what the timer would have.
- **No route,
  and `/var/cache/iwd-alone-way-back` is empty** (state M):
  nothing on this machine can put NetworkManager back,
  because its packages and the copies of them are both gone.
  This state must never happen,
  and the second moment's copy step is what prevents it:
  it refuses to remove anything unless the copies are the whole set.
  If it happens,
  the machine needs another machine and a copy of these three packages,
  or a wired connection it does not have.
  The page names it here rather than pretending there is a command for it.
- **The machine is on NetworkManager and you want iwd alone**:
  run list 1,
  `sh /root/iwd-alone/the-switch`,
  and reboot.
  A run from a machine iwd is **not** running on installs `/root/iwd-alone/main.conf` over the file that is there,
  which is what makes the recovery after a failed first boot work:
  the owner corrects the staged file and runs the list again.
  A run from a machine iwd is already running keeps the `/etc/iwd/main.conf` it has,
  so the per-network address the owner chose is not put back to the first boot's.
- **The machine is on iwd and you want NetworkManager for good**:
  run list 5,
  `sh /root/iwd-alone/the-hand-undo`.

## The switch

### The moment

At a boot,
and by a boot after the owner's yes to this page,
with every file in "Every file,
with its whole content" written and every command in "Every command in order" run beforehand.

**No baseline boot on NetworkManager comes first**,
which the owner answered on 2026-11-30:
"No baseline boot on NetworkManager"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The move of the workstation's Wi-Fi to iwd alone").
The switch's boot is therefore this machine's next boot.

What that nothing then never measures,
said here rather than found later:

- **what NetworkManager does with the library fix of 2026-11-29 in a boot**:
  the fixed `libndp` is mapped only when NetworkManager next starts,
  this machine's running daemon was started 2026-11-29T05:19:17-05:00 and the fix was installed
  2026-11-29T22:08:09-05:00,
  so no journal on this machine has a NetworkManager boot with the fix,
  and the way back's own NetworkManager is that unmeasured daemon.
  Whether it still logs `failure sending router solicitation`,
  which the record's own open item asks,
  stays unanswered until a way back fires.
- **NetworkManager's IPv6 timing with the fix**:
  it is not re-measured,
  so the 18.2 s figure stays the old daemon's figure (see "The bound and the measurement behind it").
- **the two daemons' behaviour on the same boot**:
  nothing on this machine runs both.

What the guard's first boot records in its place,
because it is the first boot of the whole move and the only one nobody can repeat cheaply,
is one file,
`/var/lib/iwd-alone/first-boot`,
written by the judge's first run (the `way-back` script writes it when its count goes from zero to one):

- the time of day it was recorded,
- the wireless device it judged,
- the uptime in seconds at which that device's IPv4 default route appeared,
  which is iwd's equivalent of the 18.2 s the baseline would have re-measured,
- whether the route was there at all,
- whether an IPv6 default route appeared,
- and which of the two units was in which state.

It is written whether the boot succeeded or the way back fired,
so the failed case records what a reader would most want.
Reading it is `cat /var/lib/iwd-alone/first-boot`.

The fourth gate read of 2026-11-30 found that the script wrote it on the **second** boot the guard judged and
never on a failed first one:
the test read the count before the increment,
said `[ "$judged" -eq 1 ]`,
and 0 is the first boot's value,
so it was true on the second boot only,
and a first boot that fails is never judged again because the way back masks iwd.
The test is now the count before the increment,
`[ "$judged" -eq 0 ]`,
and cell `c4-first-boot-record` of the evidence folder runs the two arms:
the first judged boot that brings the link writes the record,
and the second one does not overwrite it;
and the first judged boot that brings nothing writes it before it acts,
which is one 90 s bound later,
with `ipv4-default-route wlan0 has no IPv4 default route after 90 s` in the file and `iwd.service` masked afterwards.

It is not a baseline for anything NetworkManager did,
and the page does not use it as one:
it is what this machine has instead of that baseline,
so a later reader compares iwd's first boot with iwd's second rather than with a NetworkManager boot that
never happened.

The reason it is a boot rather than a live change:
the way-back unit is a boot-time guard,
and the thing it guards is the boot that comes next;
running the switch live would test a path that no later boot uses.
The reason it is not the only moment:
the packages do not leave in the same boot,
so the second moment in "The second moment:
removing the packages,
and the way back after it" follows once the first has held.

What it costs the work running on the machine:
a reboot ends every agent,
every container session and every rented machine's session,
and this machine's home is on a pool whose disk has lost data before,
so everything uncommitted goes first.
The commands that write the files do not interrupt the link,
because nothing starts iwd and nothing stops NetworkManager until the reboot,
and the one thing that could start iwd before the reboot,
bus activation,
is stopped by a runtime mask on a run from a machine where iwd is not already running
(see "What could start iwd between the commands and the reboot").

The other moment,
and what it would cost:
doing it live means stopping NetworkManager while iwd starts,
which drops the link for the length of an association plus a DHCP exchange.
Every session that reaches the machine from outside ends,
and a rental in flight is orphaned.
That is the moment to choose only if the owner is at the keyboard
and nothing is running.

Every step of the command list stops the list when it fails,
and what a failure does then depends on the state the list started in:
from the machine this design has not touched it undoes what the list wrote,
and from a machine iwd already carries it undoes nothing,
because the next boot is iwd's either way
("The states,
the lists and how each list ends").
The earlier draft said "run these" and nothing about a failure,
and that is a defect rather than a wording:
the list's safety rests on the secret mover succeeding before NetworkManager is masked,
so a list that carried on after a failed mover would mask the only working daemon,
leave iwd with no network file,
and hand the first boot to a guard whose way back had nothing to go back to.
The list below therefore runs under `set -eu` in one shell,
undoes itself on a failure when the machine started on NetworkManager,
leaves the enablement alone when the machine started on iwd,
reads its own result back at step 11,
and can be run a second time:
what each of those costs and how each ending was run is "The states,
the lists and how each list ends".

### What could start iwd between the commands and the reboot

`iwd.service` can be started by the system bus:
`/usr/share/dbus-1/system-services/net.connman.iwd.service` exists on this machine,
names `SystemdService=iwd.service`,
and every program that asks the bus for `net.connman.iwd` asks systemd to start that unit
(an `iwctl` run out of curiosity is enough).
Once `/etc/iwd/main.conf` says `EnableNetworkConfiguration=true` and the network's file exists,
such a start would put iwd's address configuration and an association attempt on the one radio while
NetworkManager and `wpa_supplicant` still own it,
which is the link every session uses.
So the switch's list puts the runtime mask in one particular place,
and the second gate read's finding 13 is why:

- step 6 masks NetworkManager,
  step 7 enables iwd's two units,
  and step 8 masks iwd's unit in `/run`.
  `enable` is refused for a masked unit,
  so the runtime mask cannot come before step 7;
- the passphrase step and `main.conf` come *after* the runtime mask (steps 9 and 10),
  because the network's file and `EnableNetworkConfiguration=true` are what would make a bus-started iwd
  associate and configure addresses on the one radio,
  and from step 8 on no start and no bus activation is possible.
  The window in which a bus call can start iwd is therefore step 7 to step 8 on a run from the machine this
  design has not touched,
  and in it iwd has no main.conf and no network file,
  so such a start does nothing at all.
- step 8 puts that mask on only when iwd is not already running.
  A daemon that is running cannot be started,
  so there is nothing for the mask to prevent,
  and on a re-run from the state the switch's own boot leaves the mask would refuse the
  `systemctl restart iwd.service` that applies the per-network `main.conf` one boot later.
  On such a re-run the window is wider and harmless:
  iwd is already running with both files,
  a bus call for its name reaches the daemon it wants,
  and no second copy of it can be started.
  The fourth gate read of 2026-11-30 is why this is stated and the mask is conditional:
  the earlier draft's step 8 masked the daemon that carried the machine,
  which left the page's own restart refused until the next boot.
- A plain mask would also work here,
  because `iwd.service`'s own file is in `/usr/lib/systemd/system`
  (measured in a container:
  masking that unit succeeds,
  where masking a regular file under `/etc/systemd/system` is refused,
  which is the first read's finding 1),
  but a plain mask would outlive the boot and leave one more thing to undo by hand.

What the earlier drafts did instead:
the first said "nothing here starts iwd",
which was true of the units it wrote and false of the machine;
the second wrote the mover's run and `main.conf` first and the runtime mask last,
which left a window in which a bus call would have started iwd with both files in place.
Both are the same defect,
and it is now a property of the order of the list rather than of a sentence.

### Every file, with its whole content

Every file below is written into `/root/iwd-alone`,
which is root's own and mode 0700,
and the commands in the next part install each one where it belongs;
nothing of them is read from a folder that expires.
One command writes all of them,
from this repository's own copy of this page,
and it is the script the containers of these runs themselves used,
so what the owner runs is byte for byte what this page prints:

```sh
# run from the top of this checkout, as root: every file this page prints, into /root/iwd-alone
sh doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/the-fixtures/the-script-that-extracts-the-pages-files.sh \
	doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md /root/iwd-alone
chmod 0700 /root/iwd-alone
```

It writes one file nobody reads,
whose name is `iwd`:

It is the AppArmor profile's path,
matched out of the first comment of the block that quotes the profile's own line,
and nothing of this design opens it.
The iwd configuration,
for the first boot:

```ini
# /etc/iwd/main.conf
# iwd's own address configuration, its name resolution handoff, and its route offset.
# Every key here is named by iwd.config(5) at 3.12; the values are the ones this machine needs.
[General]
# Make iwd configure addresses, routes and DNS for a connected device (iwd.config(5)).
EnableNetworkConfiguration=true
# The permanent hardware address, for the first boot only.  This machine's link has always carried it,
# so the router's lease, and any rule keyed on the address, still matches on the day the daemon changes;
# "AddressRandomization by network, once the link has held" below changes this one line afterwards.
AddressRandomization=disabled

[Network]
# Ask systemd-resolved for the interface's DNS through its own D-Bus API (iwd.config(5)).
NameResolvingService=systemd
# IPv6 from router advertisements or DHCPv6, on by default; stated so a reader sees it.
EnableIPv6=true
```

**`AddressRandomization` by network,
once the link has held.**
The switch's first boot runs with `disabled`,
for the reason "The address formed from the hardware address,
and `AddressRandomization`" gives:
the day the daemon changes is not the day the router should also see a new device and the card should
first be asked to change its address.
One boot later,
when the guard has reported the link up,
this is the step that changes it:

```sh
# Run by the session that watched the first boot come up, as root, once journalled from
# journalctl --boot --unit=iwd-alone-way-back.service:
install -D -m 0644 /root/iwd-alone/main.conf.by-network /etc/iwd/main.conf
systemctl restart iwd.service
```

with this as the file it installs:

The same file for every boot after it,
written as `/root/iwd-alone/main.conf.by-network`:

```ini
# /root/iwd-alone/main.conf.by-network, installed over /etc/iwd/main.conf
# once the first boot has held
# The same file as the first boot's, with the address randomized per network: the access point and every
# peer see an address derived from the network's name and the card, never the card's own (iwd.config(5),
# AddressRandomization).  The cost is that the router sees a new device on the next connection: a new IPv4
# lease, and any reservation or access list keyed on the old address stops matching.
[General]
EnableNetworkConfiguration=true
AddressRandomization=network

[Network]
NameResolvingService=systemd
EnableIPv6=true
```

That is the line the owner chose
("Question three,
decided:
the card presents a per-network address").
A later design that changed that answer would carry its line in this file instead,
and nothing else on the page would change.

The waiter that stands where NetworkManager's did:

```sh
#!/bin/sh
# /usr/local/lib/iwd-alone/wait-online
# Waits for the wireless link and an IPv4 default route on it, then exits 0; gives up after the bound
# and exits 1.  The bound is the one "The bound and the measurement behind it" cites.  It says nothing
# about IPv6 and nothing about name resolution, for the reasons "What the waiter checks, and what it
# does not" gives.
set -eu

device=
for link in /sys/class/net/*; do
	if [ -e "$link/phy80211" ]; then
		device=${link##*/}
	fi
done

if [ -z "$device" ]; then
	echo "no wireless device in /sys/class/net, nothing to wait for" >&2
	exit 0
fi

deadline=$(( $(cut -d. -f1 /proc/uptime) + 90 ))
while [ "$(cut -d. -f1 /proc/uptime)" -lt "$deadline" ]; do
	if [ "$(cat "/sys/class/net/$device/carrier" 2>/dev/null || echo 0)" = 1 ] &&
		ip -4 route show default dev "$device" | grep -q .; then
		echo "$device has a carrier and an IPv4 default route"
		exit 0
	fi
	sleep 2
done

echo "$device did not reach a carrier and an IPv4 default route within 90 s" >&2
exit 1
```

```ini
# /etc/systemd/system/iwd-wait-online.service
[Unit]
Description=Wait for iwd's link and IPv4 route before network-online.target
# The same ordering NetworkManager-wait-online.service carries, so the four units behind the target start
# after the link exists, not before it.  There is no Wants=iwd.service here: a unit that wants iwd starts
# iwd, and the way back disables this unit precisely so that no boot starts iwd after iwd was stopped.
After=iwd.service
Before=network-online.target

[Service]
Type=oneshot
ExecStart=/usr/local/lib/iwd-alone/wait-online
RemainAfterExit=yes
# The script's own bound is 90 s; this ends the unit if the script itself wedges.
TimeoutStartSec=120

[Install]
WantedBy=network-online.target
```

The way back:

```sh
#!/bin/sh
# /usr/local/lib/iwd-alone/way-back
# Puts NetworkManager back when iwd alone has not brought the wireless device's IPv4 default route in
# time, puts iwd back when NetworkManager cannot be brought back either, and finishes a way back that
# an earlier run was interrupted in.  Its inputs are unit-file state, the files under
# /var/lib/iwd-alone and the copies under /var/cache/iwd-alone-way-back, and no answer depends on the
# order an earlier run reached them in.
#
# Words it takes:
#   (none)           judge this boot, and act only if iwd brought no IPv4 default route in time
#   --force          act now whatever the link is doing: the hand undo, and a boot whose window is over
#   --packages-only  install the copies and nothing else, which needs no network
#
# Not `set -e`: once iwd has been stopped, a step that fails must not end this script before the
# machine has a daemon again.  Every step says in the journal what it did or could not do.
#
# Every deletion below writes its path literally, because a variable in a deletion path is a path a
# reader cannot check and an empty value widens it.
set -u

PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
export PATH

# How long the link is given before NetworkManager is put back, and how long NetworkManager is given to
# claim its bus name before iwd is started again.  Both are the bounds "The bound and the measurement
# behind it" describes.
ipv4_bound=90
networkmanager_bound=90

# How many boots this guard judges, counted from the switch's own commands.  The count is under /var, so
# closing this window lasts across boots: a boot months later is never judged by it.
armed_boots=5

state=/var/lib/iwd-alone
copies=/var/cache/iwd-alone-way-back

force=false
packages_only=false
for word in "$@"; do
	case $word in
	--force)
		force=true
		;;
	--packages-only)
		packages_only=true
		;;
	*)
		echo "way-back: '$word' is not a word this script takes; it takes --force and --packages-only" >&2
		exit 2
		;;
	esac
done

install -d -m 0700 "$state" || echo "way-back: $state could not be created"

# The copies folder is the way back, and the refresh replaces it.  A refresh that was killed in the middle of
# that replacement by a version that moved the old folder aside and then failed leaves no folder where this
# script reads, so that folder is put back before anything else looks at it.  This is the one state a broken
# replacement can leave, and it is repaired here whether or not the refresh ever runs again.
if [ ! -e "$copies" ] && [ -e /var/cache/iwd-alone-way-back.gone ]; then
	mv /var/cache/iwd-alone-way-back.gone "$copies" &&
		echo "way-back: the copies folder was missing, and the set a refresh had moved aside is back in its place"
fi

# pacman refuses a transaction while /var/lib/pacman/db.lck is there, and a lock a crash or a power cut left is
# the one thing that would stop this script with no other cause.  So it waits, and it removes the lock only
# when no pacman process runs: pacman's own manual says that is what a stale lock is.  The bound is under a
# minute and well inside this unit's TimeoutStartSec.
wait_for_the_lock() {
	waited=0
	while [ -e /var/lib/pacman/db.lck ]; do
		if [ "$waited" -ge 30 ]; then
			echo "way-back: /var/lib/pacman/db.lck was there for 30 s, so no package step is tried" >&2
			return 1
		fi
		if ! pgrep -x pacman >/dev/null 2>&1; then
			echo "way-back: no pacman process holds /var/lib/pacman/db.lck, so the lock a crash left is removed" >&2
			rm -f /var/lib/pacman/db.lck || return 1
			continue
		fi
		sleep 1
		waited=$(( waited + 1 ))
	done
	return 0
}

# The two packages and the libraries they need, from the copies and from nothing else.  This needs no
# network, and every path that has to put NetworkManager back runs it first, while iwd still runs, so a
# copy that cannot be installed changes nothing else.
install_the_copies() {
	if command -v NetworkManager >/dev/null 2>&1; then
		echo "way-back: NetworkManager is installed, so the copies are not needed"
		return 0
	fi
	found=
	for file in "$copies"/*.pkg.tar.zst; do
		[ -e "$file" ] && found=$file
	done
	if [ -z "$found" ]; then
		echo "way-back: NetworkManager is not installed and $copies holds no package file, so" >&2
		echo "way-back: nothing can be reinstalled; nothing was changed and iwd keeps running" >&2
		return 3
	fi
	# The stand-in the second moment installs provides the names `libnm` and `lib32-libnm` and holds no file,
	# which is what keeps an update from fetching the two libraries back.  It goes AFTER the copies and never
	# before them: while it is the only provider of `lib32-libnm`, a removal with the dependency check on is
	# refused for every package that needs that name (measured in a container: `error: failed to prepare
	# transaction (could not satisfy dependencies) :: removing libnm-stand-in breaks dependency 'lib32-libnm'
	# required by ...`), and a way back that removed it first could neither go on nor put it back.  Installing
	# the copies first is accepted with the stand-in still installed, and once the two real libraries are in,
	# the removal answers the same with the check on, because the names are then satisfied by the libraries.
	echo "way-back: NetworkManager is not installed; installing it and the libraries it needs"
	if ! wait_for_the_lock; then
		echo "way-back: the package database stayed locked, so nothing was changed and iwd keeps running" >&2
		return 3
	fi
	if ! pacman --upgrade --noconfirm "$copies"/*.pkg.tar.zst; then
		echo "way-back: the copies did not install; nothing else was touched and iwd keeps running" >&2
		return 3
	fi
	if pacman --query libnm-stand-in >/dev/null 2>&1; then
		echo "way-back: removing the stand-in, whose two names the real libraries now satisfy"
		if ! pacman --remove --noconfirm libnm-stand-in; then
			# NetworkManager is installed, which is what this step is for.  A stand-in that stays provides two
			# names nothing needs any more, so it is a leftover to remove by hand and not a reason to stop.
			echo "way-back: the stand-in did not go; NetworkManager is installed and this run goes on" >&2
		fi
	fi
	echo "way-back: installed $(pacman --query networkmanager wpa_supplicant 2>/dev/null | tr '\n' ' ')"
	return 0
}

if [ "$packages_only" = true ]; then
	install_the_copies
	exit $?
fi

iwd_state=$(systemctl is-enabled iwd.service 2>&1)
networkmanager_state=$(systemctl is-enabled NetworkManager.service 2>&1)

# 1. iwd masked is the move being off, whichever list left it so: a way back that finished, or the hand
#    undo.  Nothing is judged, and the two units that only matter while iwd is the daemon are turned off,
#    so a boot after a run that was interrupted at its own masking step ends tidy.
if [ "$iwd_state" = masked ] && [ "$force" = false ]; then
	rm -f /var/lib/iwd-alone/way-back-in-progress
	systemctl disable iwd-wait-online.service || echo "way-back: iwd-wait-online.service was not disabled"
	systemctl disable --now iwd-alone-way-back.timer ||
		echo "way-back: this guard's timer was not disabled"
	echo "way-back: iwd.service is masked, so this boot is NetworkManager's and nothing is judged"
	if ! command -v NetworkManager >/dev/null 2>&1; then
		echo "way-back: iwd.service is masked and NetworkManager is not installed, so this machine has" >&2
		echo "way-back: no network daemon; install the copies by hand, or unmask iwd and run the switch" >&2
	fi
	exit 0
fi

act=false

# 2. A run that was interrupted after it began taking things away left its marker: the boot it was
#    mending is the boot this one is, so it is finished rather than judged again.
if [ -e /var/lib/iwd-alone/way-back-in-progress ] && [ "$force" = false ]; then
	echo "way-back: a way back was interrupted before it finished, so it is finished now"
	act=true
fi

# 3. NetworkManager unmasked with iwd enabled is a boot with both daemons enabled, and it happens for
#    one boot in one window: this script enables NetworkManager's units and stops iwd a moment later, so a
#    power cut between those two steps leaves both enabled with the marker present.  It is also a switch
#    that was interrupted before its masks, or a way back interrupted before it stopped iwd.  It ends on
#    NetworkManager: iwd may have no configuration at all, and two daemons fight for the one radio.
if [ "$act" = false ] && [ "$force" = false ] &&
	[ "$networkmanager_state" != masked ] && [ "$iwd_state" = enabled ]; then
	echo "way-back: NetworkManager is not masked and iwd is enabled, so the switch never finished;"
	echo "way-back: iwd is turned off and NetworkManager keeps the machine"
	systemctl disable --now iwd.service || echo "way-back: iwd.service was not stopped"
	systemctl disable iwd-wait-online.service || echo "way-back: iwd-wait-online.service was not disabled"
	echo "way-back: run the switch's command list again to put iwd alone back"
	exit 0
fi

# 4. The judging branch: the switch is complete, so this boot was iwd's to carry.
if [ "$act" = false ] && [ "$force" = false ]; then
	if [ "$networkmanager_state" != masked ]; then
		echo "way-back: NetworkManager is not masked and iwd is not enabled, so no switch is waiting"
		echo "way-back: to be judged; nothing changes"
		exit 0
	fi
	judged=$(cat "$state/boots-judged" 2>/dev/null || echo unknown)
	case $judged in
	'' | *[!0-9]*) judged=0 ;;
	esac
	if [ "$judged" -ge "$armed_boots" ]; then
		echo "way-back: this guard judged $judged boots and its window of $armed_boots is over, so"
		echo "way-back: nothing is judged.  To judge again, run the switch's command list, or run this"
		echo "way-back: script with --force to put NetworkManager back now."
		exit 0
	fi
	printf '%s\n' "$(( judged + 1 ))" >"$state/boots-judged" ||
		echo "way-back: $state/boots-judged could not be written"

	device=
	for link in /sys/class/net/*; do
		if [ -e "$link/phy80211" ]; then
			device=${link##*/}
		fi
	done

	start=$(cut -d. -f1 /proc/uptime)
	ipv4_deadline=$(( start + ipv4_bound ))
	fail=
	route_after=none

	if [ -z "$device" ]; then
		fail="no wireless device in /sys/class/net"
	else
		while [ "$(cut -d. -f1 /proc/uptime)" -lt "$ipv4_deadline" ]; do
			if [ "$(cat "/sys/class/net/$device/carrier" 2>/dev/null || echo 0)" = 1 ] &&
				ip -4 route show default dev "$device" | grep -q .; then
				route_after=$(cut -d. -f1 /proc/uptime)
				break
			fi
			sleep 2
		done
		if ! ip -4 route show default dev "$device" | grep -q .; then
			fail="$device has no IPv4 default route after $ipv4_bound s"
		fi
	fi

	# IPv6 is recorded and never a trigger.  iwd's library gives the IPv6 family ten seconds and then
	# stops listening for router advertisements for that connection, so waiting longer cannot mend a lost
	# advertisement, and an IPv4-only network is not a failure of this link.
	ipv6_route=none
	if [ -n "$device" ]; then
		if ip -6 route show default dev "$device" | grep -q .; then
			ipv6_route=default
			echo "way-back: $device has an IPv6 default route"
		else
			echo "way-back: $device has no IPv6 default route; recorded, not acted on"
		fi
	fi

	# The baseline boot this design used to take is gone: no boot on NetworkManager with the library fix of
	# 2026-11-29 comes before the switch.  The first boot this guard judges is therefore the first boot of
	# the whole move, and it records in one file what that baseline's journal would have been read for:
	# when the IPv4 route appeared, whether IPv6 appeared at all, and which daemon was in charge.
	#
	# The test is the count read above and not the count the file holds now: that one was already incremented,
	# so `[ "$judged" -eq 1 ]` is true on the second boot this guard judges and never on the first, and a first
	# boot that fails is never judged again, because the way back masks iwd and no later boot is judged.  The
	# second test is there for a count that holds something other than digits: the case above reads that as zero,
	# which re-arms the window, and a record that already exists is not overwritten by it.
	if [ "$judged" -eq 0 ] && [ ! -e /var/lib/iwd-alone/first-boot ]; then
		{
			printf 'recorded %s\n' "$(date --iso-8601=seconds)"
			printf 'device %s\n' "${device:-none}"
			printf 'ipv4-default-route-after-s %s\n' "$route_after"
			printf 'ipv4-default-route %s\n' "${fail:-present}"
			printf 'ipv6-default-route %s\n' "$ipv6_route"
			printf 'iwd %s\n' "$iwd_state"
			printf 'networkmanager %s\n' "$networkmanager_state"
		} >/var/lib/iwd-alone/first-boot ||
			echo "way-back: $state/first-boot could not be written"
	fi

	if [ -z "$fail" ]; then
		echo "way-back: iwd alone brought $device its IPv4 default route"
		exit 0
	fi

	echo "way-back: $fail; putting NetworkManager back"
	act=true
fi

# 5. The way back itself.  The marker goes down before the first step that takes anything away, so a run
#    killed from here on is finished by the next boot instead of being judged from the start again.
printf 'started %s\n' "$(date --iso-8601=seconds)" >/var/lib/iwd-alone/way-back-in-progress ||
	echo "way-back: the marker could not be written, so a killed run will not be recognised"

install_the_copies || exit 3

# NetworkManager's units ready to start, and a daemon-reload so the manager sees the files a reinstall
# has just written.
systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
	NetworkManager-dispatcher.service || echo "way-back: some NetworkManager units were not unmasked"
systemctl enable NetworkManager.service NetworkManager-wait-online.service ||
	echo "way-back: some NetworkManager units were not enabled"
systemctl daemon-reload || echo "way-back: daemon-reload failed"

# iwd out and NetworkManager in.  iwd's waiter goes first, because it wants iwd.service: a boot that
# starts the waiter starts iwd, and iwd must not come back that way after this boot.  iwd's runtime mask
# comes off next, because `systemctl disable` refuses a masked unit, and its persistent mask goes on
# before it is stopped, so that no bus call can start it again in the gap before NetworkManager answers.
# NetworkManager is then started without waiting, and the wait is this script's own, so a start that
# hangs cannot hold the script past the bound.  There is a gap between the stop and NetworkManager
# claiming the radio, and that gap is what the fallback below is for.
systemctl disable iwd-wait-online.service || echo "way-back: iwd-wait-online.service was not disabled"
systemctl unmask --runtime iwd.service || echo "way-back: iwd.service's runtime mask stayed on"
systemctl disable iwd.service || echo "way-back: iwd.service was not disabled"
systemctl mask iwd.service || echo "way-back: iwd.service was not masked"
systemctl stop iwd.service || echo "way-back: iwd.service was not stopped"
systemctl start --no-block NetworkManager.service ||
	echo "way-back: NetworkManager.service was not started"

networkmanager_deadline=$(( $(cut -d. -f1 /proc/uptime) + networkmanager_bound ))
while [ "$(cut -d. -f1 /proc/uptime)" -lt "$networkmanager_deadline" ]; do
	if [ "$(systemctl is-active NetworkManager.service 2>&1)" = active ]; then
		break
	fi
	sleep 2
done

if [ "$(systemctl is-active NetworkManager.service 2>&1)" != active ]; then
	echo "way-back: NetworkManager did not become active, so iwd is put back: the machine keeps a daemon"
	echo "way-back: it had, NetworkManager's units are masked again, and the next boot tries this again"
	systemctl unmask iwd.service || echo "way-back: iwd.service was not unmasked"
	systemctl enable iwd.service || echo "way-back: iwd.service was not enabled"
	systemctl enable iwd-wait-online.service || echo "way-back: iwd-wait-online.service was not enabled"
	systemctl start iwd.service || echo "way-back: iwd.service did not start again"
	systemctl mask NetworkManager.service || echo "way-back: NetworkManager.service was not masked again"
	rm -f /var/lib/iwd-alone/way-back-in-progress
	exit 4
fi

# 6. The rest, which is also what finishes a way back that was interrupted after NetworkManager came up.
#    iwd.service was masked above, before it was stopped.  iwd-wait-online.service is this design's own
#    regular file under /etc/systemd/system, and `systemctl mask` refuses a regular file there, so it is
#    disabled and never masked; it was disabled above, before iwd was stopped.
systemctl disable --now iwd-alone-way-back.timer || echo "way-back: this guard's timer was not disabled"

# 7. The owner's connectivity setting, in case the switch moved it aside instead of leaving it in place.
if [ -e "$state/20-connectivity.conf.moved-aside" ]; then
	install -D -m 0644 "$state/20-connectivity.conf.moved-aside" \
		/etc/NetworkManager/conf.d/20-connectivity.conf &&
		echo "way-back: the owner's connectivity setting is back where NetworkManager reads it"
fi

printf 'reverted %s; %s\n' "$(date --iso-8601=seconds)" "${fail:-a way back was asked for}" \
	>"$state/reverted"
rm -f /var/lib/iwd-alone/way-back-in-progress
echo "way-back: NetworkManager is carrying the machine and iwd is masked; the way back is complete"
exit 0
```

```ini
# /etc/systemd/system/iwd-alone-way-back.service
[Unit]
Description=Put NetworkManager back when iwd alone brings no IPv4 route in time, or finish a way back
After=iwd.service

[Service]
Type=oneshot
ExecStart=/usr/local/lib/iwd-alone/way-back
# The script waits 90 s for the link, then up to 90 s for NetworkManager, and its package step took
# 11.6 s in a container of this machine's versions; this ends a wedged run instead of leaving it, and
# sits above the sum of the three by more than the sum's own variation.
TimeoutStartSec=360
TasksMax=64
```

```ini
# /etc/systemd/system/iwd-alone-way-back.timer
[Unit]
Description=Judge once, half a minute after boot, whether iwd alone brought the machine up

[Timer]
# Late enough that a healthy boot has its IPv4 route, early enough that a broken one is mended
# before the owner reaches for a keyboard.
OnBootSec=30s
AccuracySec=1s
Unit=iwd-alone-way-back.service

[Install]
WantedBy=timers.target
```

The name resolution file,
as a symlink rather than a file whose first line names NetworkManager:

```text
/etc/resolv.conf -> /run/systemd/resolve/stub-resolv.conf
```

The mover for the Wi-Fi secret,
run once as root by the session,
printing nothing but its own progress words:

```sh
#!/bin/sh
# /usr/local/lib/iwd-alone/move-secret
# Reads the one Wi-Fi connection's name, passphrase and hidden flag from NetworkManager's own reading of
# its store (`nmcli`), and writes iwd's own file for that network.  Prints neither value and never the
# network's name.  Run as root, from the switch's own list, before the reboot.
#
# iwd's file holds the passphrase in clear text, so the mode, the owner and the leaving behind of nothing
# else are part of what this writes (iwd.network(5), and "A WPA3 network's stored file").  The temporary
# file is removed whatever happens, so a failed write leaves no copy of the passphrase behind.
set -eu

LC_ALL=C
export LC_ALL

if [ "$(id -u)" -ne 0 ]; then
	echo "run me as root" >&2
	exit 1
fi

trap 'rm -f /var/lib/iwd/.move-secret.tmp' EXIT

# The type comes first so the name's own colons cannot be mistaken for the separator; --escape no keeps
# nmcli from backslash-escaping that name, which would then not be the name nmcli reads back.
connections=$(nmcli --escape no --terse --fields TYPE,NAME connection show |
	grep '^802-11-wireless:' || true)
if [ "$(printf '%s\n' "$connections" | grep -c .)" -ne 1 ]; then
	echo "expected exactly one Wi-Fi connection in NetworkManager's store" >&2
	exit 1
fi
connection=${connections#802-11-wireless:}

# Whether NetworkManager can hand the passphrase over without a prompt.  A key it keeps agent-owned is
# not readable here, and writing an empty file for it would look like success.
psk_flags=$(nmcli --escape no --get-values 802-11-wireless-security.psk-flags \
	connection show "$connection")
case $psk_flags in
	0 | 0x0 | '') ;;
	*)
		echo "NetworkManager keeps this connection's passphrase agent-owned (psk-flags $psk_flags)," >&2
		echo "so it cannot be read here; unlock the keyring and set the passphrase to be stored first" >&2
		exit 1
		;;
esac

ssid=$(nmcli --escape no --get-values 802-11-wireless.ssid connection show "$connection")
passphrase=$(nmcli --show-secrets --escape no --get-values 802-11-wireless-security.psk \
	connection show "$connection")
hidden=$(nmcli --escape no --get-values 802-11-wireless.hidden connection show "$connection")

if [ -z "$ssid" ] || [ -z "$passphrase" ]; then
	echo "NetworkManager holds no name or no passphrase for that connection" >&2
	exit 1
fi

# Two settings this page does not translate: iwd.network(5) writes a static address and a fixed DNS
# server in the network's own file, and a wrong translation would leave the machine without an address.
# Both are automatic on this machine today, so the check costs nothing and refuses loudly rather than
# writing a file iwd would read as automatic.
ipv4_method=$(nmcli --escape no --get-values ipv4.method connection show "$connection")
ipv6_method=$(nmcli --escape no --get-values ipv6.method connection show "$connection")
if [ "$ipv4_method" != auto ] || [ "$ipv6_method" != auto ]; then
	echo "this connection configures its addresses itself (IPv4 $ipv4_method, IPv6 $ipv6_method)," >&2
	echo "and iwd.network(5) carries that in the network's own file; write that file by hand from" >&2
	echo "'nmcli --show-secrets connection show' rather than using this mover" >&2
	exit 1
fi

# iwd refuses a passphrase that is not 8 to 63 printable ASCII characters (iwd 3.12, src/crypto.c,
# crypto_passphrase_is_valid), and a file it refuses leaves the first boot with no network at all.
case $passphrase in
	*[![:print:]]*)
		echo "the passphrase holds a character that is not printable ASCII, which iwd refuses" >&2
		exit 1
		;;
esac
if [ "${#passphrase}" -lt 8 ] || [ "${#passphrase}" -gt 63 ]; then
	echo "the passphrase is ${#passphrase} characters; iwd accepts 8 to 63" >&2
	exit 1
fi

# iwd's file name: the name verbatim when it holds only letters, digits, spaces, underscores and minus
# signs, otherwise an equals sign and the name's lower-case hex (iwd.network(5), NAMING).
case $ssid in
	*[!A-Za-z0-9\ _-]*) base="=$(printf '%s' "$ssid" | od -An -tx1 | tr -d ' \n')" ;;
	*) base=$ssid ;;
esac
target="/var/lib/iwd/$base.psk"

# The two characters of a printable passphrase that iwd's file format needs escaped: a backslash, and a
# first space, which would otherwise be read as the whitespace before the value.  ell reads `\\` as one
# backslash and `\s` as one space, and any other backslash pair makes the whole value unreadable
# (ell 0.83, ell/settings.c, unescape_value; iwd.network(5), FILE FORMAT).
escaped=$(printf '%s' "$passphrase" | sed -e 's/\\/\\\\/g')
case $escaped in
	' '*) escaped="\\s${escaped# }" ;;
esac

install -d -m 0700 /var/lib/iwd
rm -f /var/lib/iwd/.move-secret.tmp
(
	umask 077
	{
		printf '[Security]\n'
		printf 'Passphrase=%s\n' "$escaped"
		if [ "$hidden" = yes ]; then
			printf '\n[Settings]\nHidden=true\n'
		fi
	} >/var/lib/iwd/.move-secret.tmp
)
chmod 0600 /var/lib/iwd/.move-secret.tmp
mv /var/lib/iwd/.move-secret.tmp "$target"

# The file's name is the network's, so this list does not print it; the switch's read-back and the hand undo need
# to know which file this design wrote, and that is what this record is for.  It is root's, in a folder that is
# root's alone, and it holds a path and nothing else: the passphrase stays in the file at that path, mode 0600.
install -d -m 0700 /var/lib/iwd-alone
printf '%s\n' "$target" >/var/lib/iwd-alone/moved-file
chmod 0600 /var/lib/iwd-alone/moved-file

echo "wrote iwd's network file for the one Wi-Fi connection, owned by root, mode 0600; neither the"
echo "network's name nor its passphrase was printed."
```

The owner's connectivity setting,
which this switch **keeps where it is**:

```text
/etc/NetworkManager/conf.d/20-connectivity.conf
```

Why it stays,
and what the two alternatives would cost,
is in "NetworkManager's connectivity check" and in "Question eight,
decided:
the owner's connectivity setting stays where it is".
In short:
the way back starts NetworkManager again,
and this file is the check the owner asked for it to run;
a setting for a masked daemon traps nobody,
because the daemon answers `masked` to anyone who looks.

The masks and the enablement are not files this design writes by hand;
they are the three `systemctl mask` calls and the three `systemctl enable` calls in the next part,
which is where systemd puts its links.

### Every command in order

Run as root by the session,
in one shell,
before a reboot the owner chooses.
The files in "Every file,
with its whole content" are written first into `/root/iwd-alone`,
which is root's own and mode 0700,
so nothing the list installs is read from a folder that expires.
Four things about the order carry the design's safety:

- the guard is armed (step 5) before anything is taken away (step 6);
- iwd is unmasked (step 4) before it is enabled (step 7),
  and both masks are cleared,
  which is what makes the list runnable a second time,
  after a way back or after itself;
- iwd is masked for this boot (step 8) before its network file and its configuration are written
  (steps 9 and 10),
  so no bus call can start it on the live radio with a half-written file.
  That mask goes on only when iwd is not running,
  because a running daemon cannot be started and the mask would refuse the restart that applies the
  per-network `main.conf` one boot later;
- the read-back (step 11) does not use `systemctl status`,
  which exits 3 whenever any listed unit is inactive,
  which most of these are.

A step that fails runs `on_failure`,
and what it does depends on the state the list started in,
which the list reads before its first step:

- started from the machine this design has not touched,
  it unmasks NetworkManager's three units,
  clears both of iwd's masks,
  and disables iwd's two units and the guard's timer,
  stopping nothing,
  so a failed run leaves the machine on NetworkManager rather than half switched.
  It also removes the two files this run itself wrote for iwd,
  `/etc/iwd/main.conf` and the network file the mover recorded,
  and leaves alone any of them that was there before it started.
  `/etc/resolv.conf` is the one change such an undo leaves behind,
  because the link it writes is the file both daemons hand their servers to,
  and its last two lines say whether NetworkManager is still masked,
  which is the state that has no daemon at all,
  and that `iwctl` must not be run while a configured iwd's files are still on the machine;
- started from a machine iwd is carrying,
  which is iwd's enablement link present and NetworkManager masked,
  it disables nothing and unmasks nothing,
  because the next boot is iwd's whichever daemon is running now.
  Two cells run that from the state the switch's own boot leaves and from the state after the second moment,
  each with a step made to fail,
  and two cells run the list the fourth draft printed from the same states:
  "The states,
  the lists and how each list ends".
  The message it prints names the enablement link and not the running daemon,
  because in state B,
  and in state G after step 7,
  NetworkManager is the daemon running while iwd is the one the next boot starts.

A run that is killed rather than failed leaves a state the guard mends at the next boot,
and "The states,
the lists and how each list ends" walks each of those states one by one.

```sh
#!/bin/sh
# /root/iwd-alone/the-switch
# Run as root in one shell, before a reboot the owner chooses.
#
# Every line stops the list when it fails.  What a failure does then depends on the state the list
# started in, and that is the one thing the list must not get wrong: when iwd was enabled and
# NetworkManager masked before the first step, iwd is the daemon carrying the machine, and the undo
# disables nothing and unmasks nothing.  Started from the machine this design has not touched, a failure
# undoes what the list did, so the machine stays on NetworkManager rather than half switched.  A list that
# is killed instead of failing leaves a state the guard mends at the next boot; "The states, the lists
# and how each list ends" names each of them.
#
# Running it a second time does what running it once does: every step is a write that replaces what is
# there, an `unmask`, an `enable` or a `mask`, and each of those answers the same twice.
set -eu

switched=false
conf_created=false
psk_created=false

# The state the list starts in, read before the first step changes anything: iwd enabled for the next boot
# with NetworkManager masked is a machine iwd is carrying, and a failure must not take its daemon away.
# `systemctl is-enabled iwd.service` is not the test: after this list's own step 8 it answers `masked-runtime`
# while the enablement link that decides the next boot is still there, and step 11 reads the same link.
# `iwd_running` is read for a second reason: a daemon that is already running cannot be started by a bus call,
# so the runtime mask of step 8 has nothing to prevent on a re-run from a machine iwd carries, and leaving that
# mask out is what lets the per-network `main.conf` be applied with `systemctl restart iwd.service` before the
# next boot.
networkmanager_was=$(systemctl is-enabled NetworkManager.service 2>&1 || true)
iwd_running=$(systemctl is-active iwd.service 2>&1 || true)
iwd_carries=false
if [ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] &&
	[ "$networkmanager_was" = masked ]; then
	iwd_carries=true
fi

on_failure() {
	status=$?
	if [ "$switched" = true ]; then
		return 0
	fi
	echo "the switch stopped at status $status" >&2
	if [ "$iwd_carries" = true ]; then
		echo "iwd was enabled for the next boot and NetworkManager was masked before this list ran, so the" >&2
		echo "next boot is iwd's whichever daemon is running now: nothing is disabled, nothing is unmasked and" >&2
		echo "NetworkManager is not put back.  Only what the list had written when the failing step ran is left" >&2
		echo "as it is; run the list again once the cause is mended." >&2
		exit "$status"
	fi
	echo "this machine was on NetworkManager when the list started, so the parts of it that were done are" >&2
	echo "undone, and the machine stays on NetworkManager with nothing half switched" >&2
	systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service || true
	systemctl unmask iwd.service || true
	systemctl unmask --runtime iwd.service || true
	systemctl disable iwd.service iwd-wait-online.service iwd-alone-way-back.timer || true
	systemctl daemon-reload || true
	# The two files this list writes for iwd go too, but only when this run is what created them: a file that was
	# there before the run is the owner's, and a configured iwd left on a machine NetworkManager carries is what
	# would let an `iwctl` start it on the live radio.  The path of iwd's network file is the mover's record and
	# never a glob, because a glob would take the file of a network this run did not write.
	if [ "$conf_created" = true ]; then
		rm -f /etc/iwd/main.conf || echo "the /etc/iwd/main.conf this run wrote could not be removed" >&2
	fi
	if [ "$psk_created" = true ] && [ -s /var/lib/iwd-alone/moved-file ]; then
		rm -f "$(cat /var/lib/iwd-alone/moved-file)" || echo "the network file this run wrote could not be removed" >&2
	fi
	# The undo's own commands end in `|| true`, so nothing here can tell whether it worked.  This is the one
	# answer that matters after it: a machine that boots with NetworkManager masked and iwd's units disabled has
	# no daemon and no guard, and that is worth a louder line than a step's own message.
	if [ "$(systemctl is-enabled NetworkManager.service 2>&1)" = masked ]; then
		echo "the undo left NetworkManager.service masked: this machine would boot with no NetworkManager." >&2
		echo "Run /usr/local/lib/iwd-alone/way-back --force now, and do not reboot first." >&2
	fi
	if [ -e /etc/iwd/main.conf ] || [ -s /var/lib/iwd-alone/moved-file ]; then
		echo "iwd's configuration or its network file is still on this machine: do not run iwctl, because a call" >&2
		echo "for iwd's bus name starts it on the radio NetworkManager is carrying" >&2
	fi
	exit "$status"
}
trap on_failure EXIT

# 1. The three programs and the three unit files, and the manager's view of them.  Nothing here starts a
#    daemon or changes an enablement.
install -D -m 0755 /root/iwd-alone/move-secret /usr/local/lib/iwd-alone/move-secret
install -D -m 0755 /root/iwd-alone/wait-online /usr/local/lib/iwd-alone/wait-online
install -D -m 0755 /root/iwd-alone/way-back /usr/local/lib/iwd-alone/way-back
install -D -m 0644 /root/iwd-alone/iwd-wait-online.service \
	/etc/systemd/system/iwd-wait-online.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.service \
	/etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.timer \
	/etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload

# 2. Name resolution stops being NetworkManager's file and becomes the resolver's own stub link.  Both
#    stacks hand their servers to the same resolver, so the link is right in either direction, and
#    NetworkManager leaves a symlink alone.
ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf

# 3. The guard's count and marker go, so a re-run arms a guard whose window had closed and clears a run
#    that was interrupted.  A record of a boot that already happened is moved aside and never removed: after a
#    first boot that failed, `first-boot` and `reverted` are the only files that say what iwd did, the journal
#    says the rest and holds one boot, and this list would otherwise overwrite the first and delete the second.
stamp=$(date --iso-8601=seconds)
install -d -m 0700 /var/lib/iwd-alone
rm -f /var/lib/iwd-alone/boots-judged
for record in first-boot reverted; do
	if [ -e "/var/lib/iwd-alone/$record" ]; then
		mv "/var/lib/iwd-alone/$record" "/var/lib/iwd-alone/$record.$stamp"
	fi
done
rm -f /var/lib/iwd-alone/way-back-in-progress

# 4. iwd's own masks off, both of them: the persistent one a way back leaves, and the runtime one this
#    list's own earlier run leaves until a reboot.  `systemctl enable` refuses a unit masked either way,
#    so these two lines are what make the list runnable a second time, after a way back or after itself.
systemctl unmask iwd.service
systemctl unmask --runtime iwd.service

# 5. The guard armed before anything is taken away.  This is the only thing that can put NetworkManager
#    back without a keyboard, and every interruption after this line is mended by it.
systemctl enable iwd-alone-way-back.timer

# 6. NetworkManager's three units masked: the decisive step, and the last one that takes anything away.
#    `mask` does not stop a running daemon, so the link stays up until the reboot.
systemctl mask NetworkManager.service
systemctl mask NetworkManager-wait-online.service
systemctl mask NetworkManager-dispatcher.service

# 7. iwd's units enabled.  `enable` starts nothing, so nothing changes before the reboot.
systemctl enable iwd.service
systemctl enable iwd-wait-online.service

# 8. iwd cannot be started before the reboot: a client asking the system bus for net.connman.iwd would
#    start it on the live radio.  This mask is under /run, so it is gone at the reboot, and it is refused
#    to `enable`, which is why step 7 comes before it.  It is put on only when iwd is not running: a running
#    daemon cannot be started, the mask prevents nothing, and it would refuse the `systemctl restart
#    iwd.service` that applies the per-network `main.conf` one boot later.
if [ "$iwd_running" = active ]; then
	echo "iwd is running, so no bus call can start it: the runtime mask is left off, and iwd can be restarted"
else
	systemctl mask --runtime iwd.service
fi

# 9. The passphrase, into iwd's own file, from NetworkManager's own reading of its store.  It comes after
#    the runtime mask, so no start of iwd can read a half-written configuration.  The mover needs a running
#    NetworkManager, and a switched machine has none (`nmcli connection show` answers "Error: NetworkManager
#    is not running." with status 8), so the test is whether NetworkManager is running and not whether iwd
#    already has a file: a re-run from a machine whose first boot failed on that file has to replace it.
if [ "$(systemctl is-active NetworkManager.service 2>&1)" = active ]; then
	/usr/local/lib/iwd-alone/move-secret
	psk_created=true
elif [ -s /var/lib/iwd-alone/moved-file ] && [ -e "$(cat /var/lib/iwd-alone/moved-file)" ]; then
	echo "NetworkManager is not running, so the passphrase keeps the file iwd already has"
else
	echo "NetworkManager is not running and iwd has no network file, so nothing here can write one;" >&2
	echo "the guard judges this boot, and way-back --force puts NetworkManager back if it brings nothing" >&2
	exit 1
fi

# 10. iwd's configuration, which is the last file the first boot needs.  The staged file is installed over
#     whatever is there whenever iwd is not running, which is what makes the recovery the owner chose work: a
#     first boot that fails on this file leaves the guard behind, the owner corrects /root/iwd-alone/main.conf,
#     and the next run of this list installs the corrected file over the one that failed.  A file is kept only
#     on a machine iwd is already carrying, where the first boot's `AddressRandomization=disabled` must not go
#     back over the owner's per-network value one boot later.  The test is the running daemon and not the
#     file's presence: a file's presence is exactly what a failed first boot leaves behind.
if [ "$iwd_running" = active ] && [ -e /etc/iwd/main.conf ]; then
	echo "iwd is running and the /etc/iwd/main.conf this machine already has is kept"
else
	install -D -m 0644 /root/iwd-alone/main.conf /etc/iwd/main.conf
	conf_created=true
fi

# 11. Read back what the next boot needs.  `systemctl status` is not used here: it exits 3 whenever a
#     listed unit is inactive, which most of these are, so it cannot tell a good state from a bad one.
for unit in NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service; do
	[ "$(systemctl is-enabled "$unit")" = masked ] ||
		{ echo "$unit is not masked" >&2; exit 1; }
done
for unit in iwd-wait-online.service iwd-alone-way-back.timer; do
	[ "$(systemctl is-enabled "$unit")" = enabled ] ||
		{ echo "$unit is not enabled" >&2; exit 1; }
done
# iwd.service is enabled, so it is checked by its enablement link: `is-enabled` reports the runtime mask
# alone.  The runtime mask is checked only where step 8 put it on.
[ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] ||
	{ echo "iwd.service is not enabled for the next boot" >&2; exit 1; }
if [ "$iwd_running" != active ]; then
	[ -L /run/systemd/system/iwd.service ] ||
		{ echo "iwd.service is not masked for this boot" >&2; exit 1; }
fi
[ -e /etc/iwd/main.conf ] || { echo "/etc/iwd/main.conf is missing" >&2; exit 1; }
[ -L /etc/resolv.conf ] || { echo "/etc/resolv.conf is not the resolver's stub link" >&2; exit 1; }
# iwd's network file, checked through the record the mover wrote and never by printing its name: the file the
# mover wrote is there, root's, and mode 0600.  A count of `*.psk` files is not the test, because iwd writes one
# file for every network it joins: a machine whose owner joined a second network with `iwctl` would fail a count
# that has nothing to do with what this list did.
[ -s /var/lib/iwd-alone/moved-file ] || { echo "the mover recorded no network file" >&2; exit 1; }
[ -e "$(cat /var/lib/iwd-alone/moved-file)" ] ||
	{ echo "the network file the mover recorded is not there" >&2; exit 1; }
[ "$(stat --format '%a %U' "$(cat /var/lib/iwd-alone/moved-file)")" = "600 root" ] ||
	{ echo "the network file the mover recorded is not root's, mode 0600" >&2; exit 1; }

switched=true
echo "the switch is written: NetworkManager's units are masked, iwd's are enabled, the guard is armed,"
echo "and nothing has restarted.  Reboot when you choose; after the reboot, the file /root/iwd-alone"
echo "holds the read-backs to run."
```

Then the reboot,
and after it these read-backs,
which are also what "Question eleven,
decided:
the switch happens at the machine's next boot" had to be read
before the second moment:

```sh
# wifi, addresses, routes and the resolver, in that order
iwctl station wlan0 show
ip -4 route show default
ip -6 route show default
resolvectl status wlan0
# the guard's decision, in its own words: whether the link came up, and what IPv6 did
journalctl --boot --unit=iwd-alone-way-back.service --output=cat
# the waiter's decision
journalctl --boot --unit=iwd-wait-online.service --output=cat
# what iwd's profile saw while iwd came up.  A profile in complain mode denies nothing: it writes
# `apparmor="ALLOWED"` lines, and this machine's AppArmor writes them to its audit log and not to the kernel
# log, so this reads that file and counts them by operation and by name.
awk '/profile="iwd"/ { for (i = 1; i <= NF; i++)
	if ($i ~ /^operation=/) op = $i
	else if ($i ~ /^name=/) name = $i
	count[op " " name]++ }
END { for (k in count) print count[k], k }' /var/log/audit/audit.log
# how many of them there are, and whether any is a denial
grep --count 'profile="iwd"' /var/log/audit/audit.log
# the count of denials, and it is one number: a `|| echo 0` would print a zero from grep and another from echo
grep --count 'profile="iwd".*apparmor="DENIED"' /var/log/audit/audit.log || true
```

One boot later,
with the link seen up,
the address file changes and nothing else does:

```sh
install -D -m 0644 /root/iwd-alone/main.conf.by-network /etc/iwd/main.conf
systemctl restart iwd.service
iwctl station wlan0 show
```

and the router's own lease table is worth a look at that moment,
because that is the connection where it sees a new device
(see "Question three:
which address the access point and the peers see").

### What the commands ask of the system's service manager

Every `systemctl` in this page's lists is a call on the **system** manager,
made as root by the session,
through `sudo`;
none of them is a `--user` call and none names the account's manager.
The lists run with no `--no-reload`,
so `enable`,
`disable`,
`mask`,
`unmask` and `preset` each reload the manager's own configuration as part of the call,
and a `daemon-reload` is a reload of its own.
Counted from the lists in "Every file,
with its whole content":

- **the switch,
  a run from the untouched machine** asks for ten reloads:
  one `daemon-reload` in step 1,
  `unmask iwd.service` and `unmask --runtime iwd.service` in step 4,
  `enable iwd-alone-way-back.timer` in step 5,
  three `mask` calls in step 6,
  `enable iwd.service` and `enable iwd-wait-online.service` in step 7,
  and `mask --runtime iwd.service` in step 8.
  The same run makes eight reads and starts,
  stops,
  restarts,
  masks or enables nothing else:
  `is-enabled NetworkManager.service` and `is-active iwd.service` before its first step,
  `is-active NetworkManager.service` at step 9,
  two `is-enabled` calls in step 11's first loop and two in its second,
  and the `is-enabled` the undo reads only on a failure.
- **the switch's undo**,
  when a step fails on a machine that was on NetworkManager,
  asks for five more:
  three `unmask` calls,
  one `disable` of three units together,
  and one `daemon-reload`.
  Nothing in it is a start,
  a stop or a restart.
- **the second moment** asks for two:
  one `daemon-reload` and one `enable` of `iwd-alone-copies.path`.
  It also starts the path unit and the service once each,
  which are starts and not reloads.
- **the way back**,
  when it acts,
  asks for nine:
  `unmask` of NetworkManager's three units,
  `enable` of two of them,
  one `daemon-reload`,
  `disable` of iwd's waiter,
  `unmask --runtime` of iwd's unit,
  `disable` and `mask` of iwd's unit,
  and `disable --now` of this guard's timer.
  It also stops iwd and starts NetworkManager,
  each once.
  Its failing branch,
  where NetworkManager does not become active,
  asks for five more,
  one of them a `mask` of NetworkManager.
- **the hand undo** asks for five:
  `disable --now` of the path unit,
  two `daemon-reload` calls,
  `unmask iwd.service` and `disable iwd.service`.

Two things are worth saying plainly beside those counts,
because both are what a reader wants to know before running a list:

- **no command of this design starts,
  stops or restarts a daemon except the way back's own two**,
  `systemctl stop iwd.service` and `systemctl start --no-block NetworkManager.service`,
  and both are in the step that hands the radio over;
- **the account's manager is asked nothing at all**,
  by any list.
  The recorded failure of 2026-11-14 is a reload of that manager
  (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`,
  `user@1000.service: Reload operation timed out`),
  and it comes from pacman's `30-systemd-daemon-reload-user.hook`,
  which runs `systemctl reload 'user@*.service'` for a change under `usr/lib/systemd/user/`.
  Measured over the fourteen packages this design installs or removes
  (`pacman --query --list` over the eight copy names and the six the second moment removes),
  none of them ships a single file under `usr/lib/systemd/user/`,
  so none of this design's transactions can fire that hook.

Pacman's own hooks on this machine make requests of their own during this design's transactions,
and they are the manager's,
not the lists':
78 hook files,
measured with `ls /usr/share/libalpm/hooks | wc --lines` (77) plus `ls /etc/pacman.d/hooks | wc --lines` (1),
of which four can fire for the packages this design touches:

- `30-systemd-daemon-reload-system.hook` runs `/usr/share/libalpm/scripts/systemd-hook daemon-reload-system`,
  which is `systemctl --system daemon-reload`,
  for any change under `usr/lib/systemd/system/`
  (NetworkManager ships eight such paths,
  `wpa_supplicant` five and `libteam` two);
- `dbus-reload.hook` runs `systemctl try-reload-or-restart dbus.service`
  (NetworkManager seven D-Bus files,
  `wpa_supplicant` four,
  `libteam` two and the openvpn plugin two);
- `35-systemd-udev-reload.hook` runs `udevadm control --reload`,
  `udevadm trigger -c change` and `udevadm settle`,
  which is the device manager and not the service manager,
  and `udevadm trigger -c change` re-fires a change event for every device
  (NetworkManager ships three udev rule files);
- `apparmor.hook` runs `aa-install --install` on every transaction on every package,
  and what it does to `/etc/apparmor.d/iwd`,
  a file no package owns,
  is not read here:
  its manual says it manages only the files its own manifest records and leaves any other profile alone,
  reported as skipped,
  and that is all the page claims.

The container these lists were run in has seven hook files and prints seven hook lines,
so what the four above do on this machine is named here and not shown by any run
("What no container can fill" says the same).

### What is stored for good

- `/etc/iwd/main.conf`,
  which is the whole of iwd's configuration on this machine;
- `/var/lib/iwd/<the name>.psk`,
  owned by root,
  mode 0600,
  holding the network's passphrase in clear;
- `/usr/local/lib/iwd-alone/{move-secret,wait-online,way-back}`;
- `/etc/systemd/system/{iwd-wait-online.service,iwd-alone-way-back.service,iwd-alone-way-back.timer}`;
- the link `/etc/resolv.conf -> /run/systemd/resolve/stub-resolv.conf`,
  replacing a file that named NetworkManager;
- three masks,
  of `NetworkManager.service`,
  `NetworkManager-wait-online.service` and `NetworkManager-dispatcher.service`;
- `/var/lib/iwd-alone/moved-file`,
  root's and mode 0600,
  holding the one path the mover wrote and no secret,
  which is what the switch's read-back and the hand undo read;
- three enablements,
  of `iwd.service`,
  `iwd-wait-online.service` and `iwd-alone-way-back.timer`;
- `/var/lib/iwd-alone/`,
  which holds the guard's boot count,
  the first boot's record,
  and,
  once the guard fires,
  a line saying so;
- and,
  after the second moment,
  the five files that keep the copies fresh:
  `/etc/pacman.d/hooks/iwd-alone-copies.hook`,
  `/etc/systemd/system/iwd-alone-copies.path` and `iwd-alone-copies.service`,
  and `/usr/local/lib/iwd-alone/{mark-copies,refresh-copies}`,
  with `/var/lib/iwd-alone/{copies-wanted,copies-readiness,copies-refused}` and the record beside the copies;
  what they store for good is a marker written after every transaction,
  and the line a person is told when a transaction would be refused;
- and,
  after the second moment,
  the installed package `libnm-stand-in` and the package file it was built from,
  which is what keeps the two libraries from being fetched back
  ("The two libraries,
  and the package that stands in for them");
- a runtime mask of `iwd.service` under `/run/systemd/system` on a run from a machine where iwd is not running,
  which the reboot ends and which a re-run from a machine iwd carries does not put on;
- and,
  after the second moment,
  the copies of every package file an offline reinstall needs under `/var/cache/iwd-alone-way-back/`,
  which on this machine is eight files,
  measured over this machine's own `pacman --query --info`
  (see "The second moment").

### What leaves

- NetworkManager's control of `/etc/resolv.conf`;
- NetworkManager's claim on the device,
  which its mask makes permanent until unmasked;
- and in the second moment,
  `plasma-nm`,
  `networkmanager-qt`,
  `networkmanager-openvpn`,
  `networkmanager-vpn-plugin-openvpn`,
  `libnma-gtk4`,
  `libnma-common`,
  `networkmanager`,
  `wpa_supplicant`,
  and the two libraries `libnm` and `lib32-libnm`,
  which a stand-in package then provides by name and by no file
  ("The two libraries,
  and the package that stands in for them").

`/etc/NetworkManager/system-connections/` and its one file stay,
so the way back has the owner's own connection to return to;
the cost is a second root-only copy of the same passphrase.
That is a decision the record lists under "Adopted unasked",
not the owner's own words:
"the passphrase stays in NetworkManager's connection file too" is one of the five items the record settles
"each settled by a record or a measurement the reader names",
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The move of the workstation's Wi-Fi to iwd alone").

## The way back that fires without anyone

### How it works

`iwd-alone-way-back.timer` fires half a minute after every boot,
and `iwd-alone-way-back.service` runs `/usr/local/lib/iwd-alone/way-back` once.
The script's whole text is in "Every file,
with its whole content".
It reads two things and no third:
the kind of unit each of `iwd.service` and `NetworkManager.service` is,
which `systemctl is-enabled` answers,
and one marker file under `/var/lib/iwd-alone`.
It never decides from a route at a particular second,
which is what the second gate read's finding 4 is about:
on this machine NetworkManager is active 22.49 s into a boot and online at 40.69 s,
so a guard that asked "does NetworkManager carry the link" thirty seconds in would usually be told no.

What it does,
in the order it does it:

1. It reads the two units' kinds and answers four states:
   - `iwd.service` masked:
     the move is off,
     whichever list left it so (a way back that finished,
     or the hand undo).
     Nothing is judged,
     its waiter and its timer are turned off if they are still on,
     and the marker an interrupted run left is cleared.
     If NetworkManager is not installed in that state,
     the script says so and names what can be done,
     because that state has no daemon at all.
   - the marker `/var/lib/iwd-alone/way-back-in-progress` present:
     a run was interrupted after it began taking things away,
     and the boot it was mending is this boot.
     The rest of the way back runs at once,
     without waiting a bound first (steps 4 to 9).
   - `NetworkManager.service` unmasked and `iwd.service` enabled:
     a boot with both daemons enabled.
     That state ends on NetworkManager:
     iwd is stopped and its waiter disabled,
     because iwd may have no configuration at all and two daemons fight for the one radio.
     Three things reach it,
     and the third is why this branch is not an accident of an edit by hand:
     a way back that a power cut took between enabling NetworkManager's units and stopping iwd,
     recognised by its marker,
     which is present and makes this the finishing run;
     a switch interrupted before its masks;
     and an edit by hand.
     The window is about one command wide and it is stated rather than removed,
     because the fallback at the end of step 7 needs NetworkManager enabled before iwd is stopped.
   - `NetworkManager.service` masked and `iwd.service` enabled:
     the switch is complete,
     so this boot was iwd's to carry,
     and it is judged (steps 2 and 3).
     `NetworkManager.service` unmasked with `iwd.service` not enabled is no switch at all,
     and nothing changes.
2. In the judging branch it counts the boot in `/var/lib/iwd-alone/boots-judged`,
   stops with a line to the journal when the count is past the window
   (which is "Question nine,
   decided:
   the guard judges five boots"),
   finds the wireless device by `phy80211`,
   and gives it 90 s for a carrier and an IPv4 default route.
   The count is under `/var`,
   so the window lasts across boots;
   the earlier draft kept its stamp in `/run`,
   which meant every boot was judged for ever.
   On the first boot it judges,
   which is the boot the switch produced,
   it also writes `/var/lib/iwd-alone/first-boot`,
   the one record that stands where a baseline boot on NetworkManager would have stood:
   the uptime at which the device's IPv4 route appeared,
   whether it appeared at all,
   whether an IPv6 route did,
   and which of the two units was in which state (see "The moment").
   That file is written whether the boot succeeded or the way back fired.
3. It writes what IPv6 did as one journal line and **never acts on it**:
   iwd's library gives the IPv6 family ten seconds and then stops listening for router advertisements for
   that connection (see "Router advertisements,
   the IPv6 address,
   and DHCPv6"),
   so waiting longer cannot help,
   and an IPv4-only network is not a failure of this link.
   That is the owner's answer
   ("Question ten,
   decided:
   an IPv4 default route alone counts as up"),
   and not this page's own pick.
4. When it acts,
   it writes the marker first,
   which is the one thing that tells a later run the machine is mid-way-back.
5. Then the packages,
   from the copies and from nothing else,
   while iwd is still running,
   so a copy that cannot be installed changes nothing else and leaves iwd carrying whatever it carries.
   It is skipped when NetworkManager is installed,
   and it answers 3 when it fails.
   The two real libraries are among the copies,
   and they go in **before** the stand-in that provides their names by no file is removed:
   with the copies installed every dependency on `libnm` and `lib32-libnm` is satisfied by the real libraries,
   so the removal with the dependency check on is accepted,
   and with the stand-in removed first that removal is refused for every installed package that needs the name,
   which is where the fourth gate read's blocking finding was.
   A stand-in that stays installed after the copies are in is a leftover that provides two names nothing needs,
   and the run goes on without it rather than stopping with NetworkManager already back.
6. Then NetworkManager's units are unmasked and enabled,
   and `daemon-reload` runs,
   so the manager sees the files a reinstall has just written.
7. Then iwd goes out,
   in this order:
   its waiter first,
   because the waiter wants `iwd.service` and a boot that starts the waiter starts iwd;
   its runtime mask lifted,
   because `systemctl disable` refuses a masked unit;
   its enablement removed;
   its persistent mask put on,
   so that no bus call can start it in the gap before NetworkManager answers;
   and it is stopped.
   That gap is real and the design says so:
   there is a moment with neither daemon running,
   and the step after it is what closes it.
8. NetworkManager is started with `--no-block` and the wait is the script's own 90 s poll of `is-active`,
   so a start that hangs cannot hold the script past its bound.
   If it does not become active,
   iwd is unmasked,
   enabled,
   its waiter enabled and it started,
   and NetworkManager's units are masked again,
   so the next boot judges the same way and the machine is left exactly as that boot found it.
   That is the state "The state where NetworkManager cannot start" in the evidence folder.
9. When NetworkManager is active it disables this guard's timer,
   puts the owner's connectivity file back if the switch moved it aside
   (it is not moved aside by this design:
   the record lists "the owner's connectivity file is left alone" among the decisions it adopted unasked,
   settled by that file being the check the owner asked NetworkManager to run),
   writes `/var/lib/iwd-alone/reverted` and one line to the journal,
   and clears the marker.
   Every step writes its own line whether it worked or not,
   so a run that stopped halfway says where.

The one unit it never masks is `iwd-wait-online.service`,
and that is the first gate read's finding 1:
the switch installs that unit as a regular file in `/etc/systemd/system`,
`systemctl mask` refuses a regular file there,
and a script that called it would fail there.
It is disabled instead,
and it no longer wants `iwd.service`,
so a disabled waiter starts nothing.
Measured on systemd 262.2 in a container:
`systemctl mask iwd.service` (a file in `/usr/lib/systemd/system`) succeeds,
`systemctl mask iwd-wait-online.service` (the design's regular file in `/etc/systemd/system`) fails with
`Failed to mask unit: File '/etc/systemd/system/iwd-wait-online.service' already exists`,
and `systemctl mask --force` fails the same way.

The other thing it never does is tell the owner in a way that needs a session:
the journal carries it,
`systemctl status iwd.service` shows the unit masked,
and `iwctl` finds no station,
which is what "What the owner types in each state" tells them to look at.

It leaves `/etc/resolv.conf` alone in either direction,
because the link to the resolver's stub is what answers in both stacks:
NetworkManager hands its servers to the same resolver iwd does.

### What the waiter checks, and what it does not

The waiter's whole text is in "Every file,
with its whole content".
It waits for a carrier on the wireless device and an IPv4 default route through it,
for at most 90 s,
and its exit status is that answer.
It does not look at IPv6,
at name resolution,
or at whether anything outside this machine answers.
That is deliberate,
and it is narrower than "the network works":
`network-online.target` is reached for the four units behind it as soon as an address and a route exist,
which is what NetworkManager's own waiter did here,
and a check that also waited for name resolution would make a boot slower without making it better.
The consequence for the owner is in "A resolver that restarts and is told nothing":
a resolver problem is not something either unit sees.

One ordering it does **not** carry is `Wants=iwd.service`,
which the earlier draft's unit had:
a unit that wants iwd starts iwd,
and the way back disables this waiter precisely so that no boot starts iwd after iwd was stopped.
`After=iwd.service` stays,
so the waiter still runs after the daemon is up when both are started,
and measured in a container,
starting only this waiter no longer starts iwd at all.

### The bound and the measurement behind it

The bound is 90 s from the moment the timer fires,
for the carrier and the IPv4 default route,
and it is the only bound that decides anything.
Two other bounds in the same unit are not decisions of the design:
NetworkManager's own start is given 90 s of polling,
and the guard's unit is killed at `TimeoutStartSec=360`,
which is above the three things it waits for (90 s,
the package step,
90 s) with room over.
The package step's own figure is measured,
not chosen:
`pacman --upgrade` of the copies in a container of this machine's versions took 11.6 s.

Where 90 s comes from,
and what it is not:
the machine's own timestamps from one boot,
read with `systemctl show -p ActiveEnterTimestampMonotonic`:

- `NetworkManager.service` entered its active state at monotonic 22491333 µs;
- `NetworkManager-wait-online.service` entered its active state at 40693863 µs,
  and reaching the online state is the last thing it does;
- `network-online.target` was reached at 40694174 µs.

That is 18.2 s from NetworkManager starting to the machine being called online,
and 90 s is that figure times five,
which is a margin and not a measurement.
With the library fix installed on 2026-11-29 this figure is the *old* daemon's,
and it stays so:
no baseline boot re-measures it (the owner's answer of 2026-11-30),
so the first figure from a fixed NetworkManager is the one a fired way back's own boot gives,
and the guard's first boot records iwd's equivalent figure in `/var/lib/iwd-alone/first-boot`
(see "The moment").
The bound is a wait,
not an expectation,
so a smaller figure would not change what the guard does;
it would only shorten a failed boot.

The IPv6 number the earlier draft used,
600 s,
is gone with the IPv6 check.
It rested on the router's own advertisement spacing,
read from this boot's journal as 57 lines with 594 s
as the longest gap,
and the NetworkManager record's longer window says 111 gaps running from 203 s to 728 s
(its "Symptom" section),
so 594 s was never "the longest this router has been seen to stay silent".
Measured again for this revision,
with `journalctl --boot --unit=NetworkManager.service --output=short-unix --no-hostname` and the gaps
computed from the times of the lines that report a solicitation:

- 107 lines,
  106 gaps,
  minimum 32 s,
  median 387 s,
  maximum 715 s.

That figure measures the wrong thing for iwd in any case,
and that is the finding:
under iwd a route arrives because a solicitation was answered,
and the record's own probe shows this router answering one in 7 ms and in 5 ms,
while ell stops listening after ten seconds.
So there is no IPv6 bound on this page any more.

Two limits of these measurements a reader should know:
the journal holds one boot and no more,
so no second boot could be compared;
and the two earlier boots' times
(84 s and 9 min 27 s from the failed solicitation to the IPv6 default,
in the NetworkManager solicitation record) come from journals that are no longer on the machine,
so they are quoted from that record and were not re-measured.

### The library fix installed on 2026-11-29, and what it changes here

The owner chose "Install the library fix" on 2026-11-29,
and `libndp 1.9-1.2` was installed at 2026-11-29T22:08:09-05:00
(`doc/troubleshooting/networkmanager-router-solicitation-refused-by-apparmor-for-libndps-unset-address-family.md`,
"Installed on this machine,
2026-11-29T22:08:09-05:00").
NetworkManager kept the old library mapped,
so the fix takes effect when NetworkManager next starts,
which is the next boot.

What it changes in this design's account of the IPv6 wait:

- the 600 s figure is gone entirely,
  and nothing waits on IPv6 ("The bound and the measurement behind it").
  It was derived from a defect that the fix removes,
  and from a quantity,
  the router's silence,
  that never applied to iwd's solicitation-answer path.
- the first boot after the fix would have been the first boot on this machine where NetworkManager sends its
  solicitation at all,
  and the owner's answer of 2026-11-30 is that no such baseline boot comes first.
  So what NetworkManager does now is never seen before the switch,
  the way back's own NetworkManager is the daemon nobody has watched with the fix,
  and the record's own open item ("read the next boot's journal") is answered only by a boot that fires the way back.
- the repair unit in `package/firewall/ivpn-ipv6-rule-repair` loses most of its reason to run,
  for the same reason it loses it under iwd:
  the default route arrives in seconds rather than at the router's next advertisement.
   It is not removed by this design;
  its timer keeps running either way.

What it does not change:

- iwd's own path.
   iwd never used libndp;
  ell sends its own solicitation over a packet socket,
  which is the shape AppArmor does not refuse,
  and the ten-second IPv6 deadline is in ell,
  not in libndp.
- the four `/proc` writes,
  the address form,
  the resolver handoff,
  or anything else this page says about iwd.
- the way back's ability to reinstall NetworkManager:
  the copied package file is the current one,
  and a reinstall from it therefore brings the fixed library in as its own dependency,
  since the distribution's `libndp` is now at the fixed version on this machine.
- the AppArmor refusal as a recorded defect.
  The record's own "Open" item is to read the next boot's journal;
  if that boot still holds "failure sending router solicitation",
  the fix did not take,
  and with no baseline boot this page cannot show it before the switch does anything:
  it is the first boot after a way back that shows it,
  and the page says so.

### The second moment: removing the packages, and the way back after it

After the first boot has held and then a week,
with the owner's word asked again at that moment
("Question four,
decided:
the packages go after the first boot has held,
and then a week").
Nothing else is waited for:
the way back is never started on purpose on this machine,
so no rehearsal of it stands before this step.

What the way back needs it needs with no network at all,
so the step before the removal is a copy,
and the copy step works out its own list rather than taking one from this page:
the two packages,
then the packages their `Depends On` lines name,
and of those,
every one that no other installed package requires,
because an orphan clean-up after the removal takes exactly those and a reinstall would then ask a
repository for them with no network.
It walks the whole dependency closure and not one level:
both fixed points in the step's `awk` are loops that repeat until nothing changes,
the first over "which packages the removal leaves unrequired" and the second over "what a reinstall of the two needs",
so a library two steps away is in the set and one step's worth of names is not the answer.
Two things catch what that still misses:
the read-back at the end of the step,
which wants one file per name at the version installed now,
and the reinstall itself,
which `pacman` refuses if a dependency is not there.
The list comes from two commands,
both inside the step:
`pacman --query --info` over every installed package for what each one depends on and what requires it,
and the step's own `awk` for the two fixed points.
On this machine that names eight files:

- `networkmanager` 1.58.1-3,
  4231256 bytes (the cache holds it);
- `wpa_supplicant` 2:2.12-2.1,
  3015783 bytes (the cache holds it);
- `libnm` 1.58.1-3,
  953191 bytes (the cache holds it);
- `lib32-libnm` 1.58.1-2,
  475405 bytes (the cache holds it);
- `libndp` 1.9-1.2,
  20552 bytes (the cache holds only 1.9-1.1,
  so this one is fetched:
  the size is the one the mirror serves,
  read with `curl --head` at 2026-11-30T15:50-05:00);
- `libnewt` 0.52.25-2.1,
  107340 bytes (the cache holds it);
- `libteam` 1.32-3.1,
  118638 bytes (the cache holds it);
- `mobile-broadband-provider-info` 20261111-1,
  65893 bytes (the cache holds it,
  and the step's own fixed point puts it in even though `modemmanager` stays,
  because `modemmanager` is explicitly installed and its only requirer is `modemmanager-qt`,
  which the removal takes;
  the step therefore errs toward copying one package too many,
  which costs 65893 bytes and breaks nothing).

That is 8,988,058 bytes,
about 8.57 MiB,
which is the sum of the sizes above;
the eight names are what the step's own `awk` printed over this machine's
`pacman --query --info` at 2026-11-30T15:49-05:00.
The count is eight and not six because `libnm` and `lib32-libnm` are now on the removal's side
("The two libraries,
and the package that stands in for them"),
and the way back needs the real files:
a package that provides a name is not the library its daemon links against.
`lib32-libnm` is named by the step explicitly,
because nothing in NetworkManager's own dependencies asks for the 32-bit library.
A machine with another set of packages gets another set of copies and no edit to the page.

Two earlier sentences are withdrawn by this,
and both were the second gate read's finding 3:

- "every other name in `Depends On` stays installed with `libnm`" was true at the moment of removal and
  false afterwards:
  the three libraries become orphans,
  a `pacman -Qdtq` clean-up removes them,
  and the machine's cache holds `libndp` only at `1.9-1.1` while `1.9-1.2` is what is installed,
  so a reinstall would have stopped at a name it could not fetch.
- "a reinstall from it therefore brings the fixed library in as its own dependency" had nothing behind it:
  `pacman --upgrade` does not install a dependency that is already installed,
  and the fixed file was not among the copies.
  The fixed library is now one of the copies,
  which is the only reason a reinstall can bring it.

The copies are at the version installed now,
and the step refuses rather than copying another version:
a copy at another version is a daemon the week of iwd alone did not test.
Where the cache does not hold the installed version,
the step fetches that one with `pacman --sync --downloadonly` while the link is still up,
which on this machine is `libndp` 1.9-1.2.
When a copy cannot be had at the installed version the step stops,
the second moment's own first line has already proved that nothing has been removed yet,
and the page says what to do:
update the machine,
then run the step again.

Both lists,
whole:

```sh
#!/bin/sh
# /root/iwd-alone/the-second-moment
# Removing NetworkManager's packages once iwd alone has held.
#
# Run as root, in one shell, some days after the first boot under iwd alone.  Step 2 is the copy that
# makes every step after it recoverable with no network; it refuses when it cannot keep what a reinstall
# needs, and it comes before the first removal, so a refusal leaves the machine as it was.
set -eu

# 1. The machine must be the one this moment is for: iwd carried the last boot, NetworkManager is the
#    masked one, iwd has its network file, and the link is up now (the copy step needs it).
[ "$(systemctl is-enabled iwd.service)" = enabled ] ||
	{ echo "iwd.service is not enabled, so the switch is not the state this machine is in" >&2; exit 1; }
[ "$(systemctl is-enabled NetworkManager.service)" = masked ] ||
	{ echo "NetworkManager.service is not masked, so the machine has not been switched" >&2; exit 1; }
[ -n "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' -print -quit)" ] ||
	{ echo "iwd has no network file" >&2; exit 1; }
device=
for link in /sys/class/net/*; do
	[ -e "$link/phy80211" ] && device=${link##*/}
done
[ -n "$device" ] || { echo "no wireless device in /sys/class/net" >&2; exit 1; }
ip -4 route show default dev "$device" | grep -q . ||
	{ echo "the wireless device $device has no IPv4 default route now, and the copy step needs one" >&2
		exit 1; }

# 2. Everything an offline reinstall needs, at the versions installed now, in
#    /var/cache/iwd-alone-way-back, which is the only place the way back reads.  What the copy step writes
#    beside the files is the record the refresh compares against.  It is run with `sh` because a file written by
#    the extraction command below is mode 0644 and a program's own mode is only consulted when it is run by its
#    path with no interpreter in front of it (see "Every file, with its whole content").
sh /root/iwd-alone/the-copies

# 3. The applet, its framework and the two plugins nothing requires, which cannot give a link anyway.
#    The list does not ask a question: what it removes is printed at step 2's copies and in the removal's
#    own summary, and a list that stops to ask cannot be finished by a shell.
pacman --remove --noconfirm plasma-nm networkmanager-qt networkmanager-openvpn \
	networkmanager-vpn-plugin-openvpn libnma-gtk4 libnma-common

# 4. The daemon and the supplicant only it used.  After this line the copies are the only way back.
pacman --remove --noconfirm networkmanager wpa_supplicant

# 5. The two libraries, and the package that stands in for them.  They are what `steam` and
#    `proton-cachyos-slr` name, and a plain removal would be undone at the first update of either package:
#    measured 2026-11-30T15:24:20-05:00 on another pair, and again in this design's own container where the
#    sync after the removal installed libnm back (cell c3-libnm-stand-in, arm 1).  The stand-in holds no
#    file and provides both names, so nothing can fetch either library back, and it goes before the removal
#    so that the names are never unsatisfied.  The removal has its dependency check off because `steam` and
#    `proton-cachyos-slr` stay installed and name exactly these two.
sh /root/iwd-alone/the-libnm-stand-in
# A machine that never had the 32-bit library, a container of this image among them, has nothing to remove for it,
# and `pacman --remove` stops at a name that is not installed; so the removal names it only where the package
# itself is installed.  The test is the package's own name and not a query, which the stand-in's `provides`
# answers for a package that was never there.
if [ "$(pacman --query --quiet lib32-libnm 2>/dev/null)" = lib32-libnm ]; then
	pacman --remove --noconfirm --nodeps --nodeps libnm lib32-libnm
else
	pacman --remove --noconfirm --nodeps --nodeps libnm
fi

# 6. The four files that keep the copies usable from here on, installed only now: a hook writes a marker
#    after every transaction and cannot do more (pacman holds its database lock for the whole of a
#    transaction, and a hook runs in a network namespace with only a loopback interface), so
#    iwd-alone-copies.path starts iwd-alone-copies.service once the transaction has ended, and that service
#    reads the repositories' database and fetches what moved.  They come after the removals and not before
#    them, because a refresh is started by the first transaction this list runs and would then meet the
#    database lock of the next one: measured in a container of these versions, where an arm of the run that
#    shows this step wrote its marker before a removal and that removal stopped with `error: failed to init
#    transaction (unable to lock database)`.  The refresh waits for that lock itself, for a minute, so this
#    ordering keeps it from ever having to.
install -D -m 0755 /root/iwd-alone/mark-copies /usr/local/lib/iwd-alone/mark-copies
install -D -m 0755 /root/iwd-alone/refresh-copies /usr/local/lib/iwd-alone/refresh-copies
install -D -m 0644 /root/iwd-alone/iwd-alone-copies.hook /etc/pacman.d/hooks/iwd-alone-copies.hook
install -D -m 0644 /root/iwd-alone/iwd-alone-copies.path /etc/systemd/system/iwd-alone-copies.path
install -D -m 0644 /root/iwd-alone/iwd-alone-copies.service \
	/etc/systemd/system/iwd-alone-copies.service
systemctl daemon-reload
systemctl enable iwd-alone-copies.path
systemctl start iwd-alone-copies.path

# 7. Read back: the daemon's programs are gone, the two libraries are gone, the stand-in provides both
#    names, the copies are still the whole set, and the refresh's own answer is written down.
if command -v NetworkManager >/dev/null 2>&1; then
	echo "NetworkManager is still installed" >&2
	exit 1
fi
if command -v wpa_supplicant >/dev/null 2>&1; then
	echo "wpa_supplicant is still installed" >&2
	exit 1
fi
# `pacman --deptest` prints each dependency that nothing satisfies, so it answers nothing here only when
# the stand-in provides both names.
if [ -n "$(pacman --deptest libnm lib32-libnm 2>/dev/null)" ]; then
	echo "nothing provides libnm and lib32-libnm, so an update would fetch the two libraries back" >&2
	exit 1
fi
if ! pacman --query libnm-stand-in >/dev/null 2>&1; then
	echo "the stand-in package is not installed" >&2
	exit 1
fi
while IFS= read -r name; do
	installed=$(sed -n "s/^$name //p" /var/cache/iwd-alone-way-back/the-versions)
	found=
	for candidate in /var/cache/iwd-alone-way-back/"$name"-"$installed"-*.pkg.tar.zst; do
		[ -e "$candidate" ] && found=$candidate
	done
	[ -n "$found" ] || { echo "the copies no longer hold $name" >&2; exit 1; }
done </var/cache/iwd-alone-way-back/the-set

# The refresh, once, over the state this moment leaves: it prepares the way back's package transaction with
# pacman's --print and writes the line a person is told in /var/lib/iwd-alone/copies-readiness.  A refusal it writes
# is also printed at the end of every later pacman transaction, by the hook's own program.
systemctl start iwd-alone-copies.service || {
	echo "the way back's transaction would be refused; read /var/lib/iwd-alone/copies-readiness" >&2
	exit 1
}
cat /var/lib/iwd-alone/copies-readiness

echo "NetworkManager's packages are gone and the copies are the whole set a reinstall needs."
echo "Nothing removes /var/cache/iwd-alone-way-back: it is the way back."
```

```sh
#!/bin/sh
# /root/iwd-alone/the-copies, which the second moment runs as its step 2.
#
# Copies into /var/cache/iwd-alone-way-back every package file an offline reinstall of NetworkManager
# needs, at the version installed now, and records beside them the names and the versions the folder is for.
# The set is worked out, not taken from the page: the two packages, and of everything a reinstall of them
# needs, every package that the removal would leave unrequired, so that an orphan clean-up afterwards cannot
# take a library the reinstall would then ask a repository for.
#
# The record is the whole of what iwd-alone-copies.service compares the repositories against at every
# refresh: after the removals `pacman --query` answers nothing for these names, so nothing else on the
# machine remembers which versions the folder was made for.
#
# It refuses rather than copying a different version: a copy at another version is a daemon the week of
# iwd alone did not test.
set -eu

copies=/var/cache/iwd-alone-way-back
staged=/root/iwd-alone
list=$staged/the-copy-names

install -d -m 0755 "$copies"

# The removal, as the second moment runs it, and the package sets on this machine read once.  The awk
# settles two questions: which packages the removal leaves unrequired, and what a reinstall of the two
# needs, each as a fixed point.
pacman --query --info |
	awk '
	BEGIN {
		split("plasma-nm networkmanager-qt networkmanager-openvpn networkmanager-vpn-plugin-openvpn " \
			"libnma-gtk4 libnma-common networkmanager wpa_supplicant libnm lib32-libnm", removal, " ")
		for (i in removal) removed[removal[i]] = 1
	}
	/^Name *:/ { name = $3; names[++count] = name; installed[name] = 1; next }
	/^Depends On *:/ { dep = $0; sub(/^Depends On *: */, "", dep); depends[name] = dep; next }
	/^Required By *:/ { req = $0; sub(/^Required By *: */, "", req); required[name] = req; next }
	END {
		# A package is left unrequired when every package that requires it is being removed.
		do {
			changed = 0
			for (i = 1; i <= count; i++) {
				pkg = names[i]
				if (pkg in removed) continue
				n = split(required[pkg], who, " ")
				if (n == 0) continue
				all = 1
				for (j = 1; j <= n; j++) if (!(who[j] in removed)) all = 0
				if (all) { removed[pkg] = 1; changed = 1 }
			}
		} while (changed)

		# Everything a reinstall of the two needs, through their dependencies.
		seen["networkmanager"] = 1
		seen["wpa_supplicant"] = 1
		queue[++tail] = "networkmanager"
		queue[++tail] = "wpa_supplicant"
		while (head < tail) {
			pkg = queue[++head]
			n = split(depends[pkg], need, " ")
			for (j = 1; j <= n; j++) {
				if (need[j] == "" || (need[j] in seen)) continue
				seen[need[j]] = 1
				queue[++tail] = need[j]
			}
		}

		print "networkmanager"
		print "wpa_supplicant"
		# libnm is in the closure above; lib32-libnm is not, because no dependency of NetworkManager names
		# it, and the stand-in that provides the two names goes when the real libraries come back, so both
		# files are kept.  It is copied only where it is installed: a machine without the 32-bit library, and
		# a container of this image among them, has no package file to copy for it, and the step would stop
		# there with `error: package 'lib32-libnm' was not found` before anything was removed.
		if ("lib32-libnm" in installed) print "lib32-libnm"
		for (pkg in seen) if ((pkg in removed) && pkg != "networkmanager" && pkg != "wpa_supplicant")
			print pkg
	}
' | sort >"$list"

# The versions, kept in a file of their own: after the removal `pacman --query` cannot answer for a
# package that is gone, and the read-back that ends the second moment needs the answer.
while IFS= read -r name; do
	installed=$(pacman --query "$name")
	printf '%s %s\n' "$name" "${installed#* }"
done <"$list" >"$staged/the-copies-installed"

while IFS= read -r name; do
	installed=$(pacman --query "$name")
	version=${installed#* }
	file=
	for candidate in /var/cache/pacman/pkg/"$name"-"$version"-*.pkg.tar.zst; do
		[ -e "$candidate" ] && file=$candidate
	done
	if [ -z "$file" ]; then
		echo "the cache holds no $name $version, so it is fetched now, while the link is still up"
		pacman --sync --downloadonly --noconfirm "$name" </dev/null
		for candidate in /var/cache/pacman/pkg/"$name"-"$version"-*.pkg.tar.zst; do
			[ -e "$candidate" ] && file=$candidate
		done
	fi
	if [ -z "$file" ]; then
		echo "no package file for $name $version could be had, so nothing was copied and nothing may" >&2
		echo "be removed: update the machine (pacman --sync --sysupgrade) and run this step again" >&2
		exit 1
	fi
	install -m 0644 "$file" "$copies/"
done <"$list"

# Read back: one file in the copies for every name, at the version installed now.
while IFS= read -r name; do
	installed=$(pacman --query "$name")
	version=${installed#* }
	found=
	for candidate in "$copies"/"$name"-"$version"-*.pkg.tar.zst; do
		[ -e "$candidate" ] && found=$candidate
	done
	if [ -z "$found" ]; then
		echo "the copies hold no $name $version, which the reinstall needs; nothing may be removed" >&2
		exit 1
	fi
done <"$list"

# The record the refresh reads, beside the files it is about: the names, and the version of each.
install -m 0644 "$list" "$copies/the-set"
install -m 0644 "$staged/the-copies-installed" "$copies/the-versions"

echo "the copies hold, at the versions installed now:"
while IFS= read -r name; do
	echo "  $name"
done <"$list"
# The apparent size, not the disk use: these files are copies of files already on the same filesystem, so
# `du` counts shared extents once and a copy of a reflinked file reads as almost nothing.
du -ch --apparent-size --total "$copies"/*.pkg.tar.zst | tail --lines=1
```

That is two of the second moment's three scripts.
The third is the stand-in for the two libraries,
which the second moment runs as its step 5:

```sh
#!/bin/sh
# /root/iwd-alone/the-libnm-stand-in
# Builds and installs the package that stands in for `libnm` and `lib32-libnm` once the second moment has
# taken the two libraries away.
#
# It holds no file.  It provides the two names, so `pacman --sync` and `pacman --sysupgrade` find the
# dependency `steam`, `proton-cachyos-slr` and NetworkManager's own packages name already satisfied, and
# neither library can be fetched back.  It satisfies pacman and not the dynamic loader: a library Steam
# needs at load is named `libnm.so.0` in Steam's own 32-bit client, no file here provides it once
# `lib32-libnm` is gone, and Steam is therefore expected not to load.  The owner accepted that on 2026-11-30
# ("Libraries out, stand-in in"), and the trial of Steam's next start is when the step is done.
#
# `makepkg` refuses to run as root and this step runs as root in one shell, so the package is written by
# hand: a package is an archive holding `.PKGINFO`, and pacman needs nothing else in it to install one.
# The archive is written where the way back looks for its copies' neighbour, and installing it answers the
# same twice.
set -eu

staged=/root/iwd-alone
work=$staged/the-libnm-stand-in.build
package=$staged/libnm-stand-in-1.0-1-any.pkg.tar.zst

rm -rf /root/iwd-alone/the-libnm-stand-in.build
install -d -m 0755 "$work"
{
	printf 'pkgname = libnm-stand-in\n'
	printf 'pkgbase = libnm-stand-in\n'
	printf 'pkgver = 1.0-1\n'
	printf 'pkgdesc = Provides libnm and lib32-libnm and holds no file, so neither can be fetched back\n'
	printf 'url = none\n'
	printf 'builddate = %s\n' "$(date +%s)"
	printf 'packager = the owner of this machine\n'
	printf 'size = 0\n'
	printf 'arch = any\n'
	printf 'license = custom:none\n'
	printf 'provides = libnm\n'
	printf 'provides = lib32-libnm\n'
} >"$work/.PKGINFO"

# The archive's first member is `.PKGINFO`, which is what makes pacman read it as a package.
( cd "$work" && bsdtar --create --format=pax --file - .PKGINFO | zstd --quiet --stdout >"$package" )
rm -rf /root/iwd-alone/the-libnm-stand-in.build

pacman --upgrade --noconfirm "$package"
echo "the stand-in is installed; pacman answers these names as provided by"
pacman --query --info libnm-stand-in | sed -n 's/^Provides *: */  /p'
echo "and what each name answers a query with, which is what an update of a package that needs it reads:"
# A query per name and not one `--deptest` for both:
#  a machine that never had one of the two names,
#  and a container of this image is one,
#  answers with `error: target not found` and a non-zero status for that name alone,
#  which is pacman saying it has no such package to ask about rather than that the name is unsatisfied.
for name in libnm lib32-libnm; do
	printf '  %s: %s\n' "$name" "$(pacman --query "$name" 2>&1 | tr '\n' ' ' || true)"
done
```

The four files that keep the copies usable once the second moment has removed what made them,
and the two programs behind them.
The hook first,
which is the only part that runs inside a transaction:

```ini
# /etc/pacman.d/hooks/iwd-alone-copies.hook
[Trigger]
# Every transaction, on every package: a copy goes stale when any library the copies need moves, and a list of
# names written here would be a second copy of the set that goes stale by itself.  alpm-hooks(5) allows it and
# its own example uses `Target = *`; the whole cost is one file written after each transaction, and the
# refresh behind it reads the repositories' database and stops when nothing of the set moved.
Operation = Install
Operation = Upgrade
Operation = Remove
Type = Package
Target = *

[Action]
Description = Mark the way back's package copies, so iwd-alone-copies.path refreshes them
When = PostTransaction
Exec = /usr/local/lib/iwd-alone/mark-copies
# Hands the hook every package the transaction touched, on standard input, which is what it records.
NeedsTargets
```

The marker writer the hook runs:

```sh
#!/bin/sh
# /usr/local/lib/iwd-alone/mark-copies
# The hook's whole program: it records which packages the transaction touched and writes the marker
# iwd-alone-copies.path watches.  It is the only part of the refresh that runs inside a transaction, and it
# writes one file and reads nothing, because a hook cannot do more:
# pacman holds its database lock for the whole of a transaction, so the copy step cannot run beside it, and
# hooks run in a network namespace that holds only a loopback interface unless the hook sets
# NetworkAccess = allowed (alpm-hooks(5), "NetworkAccess"), so a fetch from here would fail even without the
# lock.  So the hook marks; iwd-alone-copies.service refreshes.
set -eu

install -d -m 0700 /var/lib/iwd-alone

# NeedsTargets hands the hook every package the transaction touched, one name to a line; the time is there so
# that two transactions in a row write different bytes, which is the change a path unit watches for.
{
	printf 'marked %s\n' "$(date --iso-8601=seconds)"
	sed -e 's/^/touched /'
} >/var/lib/iwd-alone/copies-wanted

# And the refusal that still stands, if there is one.  pacman prints what a hook's program prints, so every
# transaction from here on ends with the line, until a refresh has finished ready and emptied the file.  This is
# the half of the answer that needs no session and no notification service: it is what makes the line something
# the owner meets without going to look for it.
if [ -s /var/lib/iwd-alone/copies-refused ]; then
	echo "the way back's copies were refused at the last refresh, and the cause is not mended yet:"
	sed -e 's/^/  /' /var/lib/iwd-alone/copies-refused
fi
```

The path unit that watches the marker,
and the service it starts:

```ini
# /etc/systemd/system/iwd-alone-copies.path
[Unit]
Description=Refresh the way back's package copies after a transaction that may have moved them

[Path]
# PathExists fires when the path unit starts, so a refresh that failed while the network was down is tried
# again after a boot; the refresh removes the marker only when it has finished its work.  PathModified fires
# when a transaction writes the marker.
PathExists=/var/lib/iwd-alone/copies-wanted
PathModified=/var/lib/iwd-alone/copies-wanted
Unit=iwd-alone-copies.service

[Install]
WantedBy=paths.target
```

```ini
# /etc/systemd/system/iwd-alone-copies.service
[Unit]
Description=Refresh the way back's package copies and prepare the way back's transaction
Wants=network-online.target
After=network-online.target
# The way back's own package step takes /var/lib/pacman/db.lck, and this service's refresh takes it too.  Each of
# the two waits for the other's lock with a bound of its own (the refresh 60 s, the way back 30 s under its own
# unit's TimeoutStartSec), and this line keeps the two from starting in the same transaction.
After=iwd-alone-way-back.service
# A path unit starts its service again as soon as it ends, so a refresh that fails while the network is down
# would be started over and over.  Two attempts, then the path unit fails as well and stops trying until the
# next boot, which starts it again with the marker still in place.  The window is ten minutes and not the one
# minute it first carried: a refresh that waits out its own 60 s lock bound lasts the whole of a one-minute
# window, so two of them never fell inside one window and the path unit was never the thing that stopped them.
StartLimitIntervalSec=10min
StartLimitBurst=2

[Service]
Type=oneshot
ExecStart=/usr/local/lib/iwd-alone/refresh-copies
# The set is under 10 MB and one fetch of it took a few seconds in a container of these versions; this ends a
# wedged run instead of leaving it.
TimeoutStartSec=900
```

And the refresh itself,
which reads the repositories' database,
fetches what moved,
replaces the whole folder,
and prepares the way back's package transaction with `pacman --print`:

```sh
#!/bin/sh
# /usr/local/lib/iwd-alone/refresh-copies
# Keeps the way back's package copies at the versions the repositories serve, and prepares the way back's
# whole package transaction with pacman's --print at every refresh.
#
# It runs after the transaction and never inside it: iwd-alone-copies.path starts it when the hook
# /etc/pacman.d/hooks/iwd-alone-copies.hook writes the marker, and the hook cannot fetch (see its own text).
#
# The versions come from the repositories' database and never from the installed packages, because after the
# second moment NetworkManager, wpa_supplicant, libnm and lib32-libnm are not installed at all: `pacman
# --query` answers nothing for them, and it answers `libnm-stand-in 1.0-1` for the two names the stand-in
# provides, which names no package file.
#
# The line a person is told is /var/lib/iwd-alone/copies-readiness: the last answer to "could the way back
# install what it holds".  A refusal is also appended to /var/lib/iwd-alone/copies-refused, so a later
# successful refresh cannot hide it.
#
# When the network is not there it fetches nothing, replaces no copy, writes that line, and exits non-zero;
# the marker stays, so the next boot tries again.
#
# Every deletion below writes its path literally: a whole folder by its own name, never a variable, because
# an empty value widens what a reader thinks the command deletes.
set -eu

copies=/var/cache/iwd-alone-way-back
names=$copies/the-set
versions=$copies/the-versions
state=/var/lib/iwd-alone
readiness=$state/copies-readiness
refusals=$state/copies-refused
served=$state/copies-served
refused=0

line() {
	printf '%s\n' "$*"
	printf '%s\n' "$*" >"$readiness"
}

# A refusal is written into copies-refused and nothing empties that file at the start of a run: it stands until
# a refresh finishes ready, and /usr/local/lib/iwd-alone/mark-copies prints it at the end of every later pacman
# transaction.  So a refusal is not the last run's alone, and a run that starts before the owner has read the
# previous one does not wipe it.  The journal holds every refusal this machine has recorded.
refuse() {
	line "$*"
	printf '%s\n' "$*" >>"$refusals"
	refused=1
	return 1
}

# One desktop notification for each logged-in user, once per refresh that ended refused, the way
# /usr/share/libalpm/scripts/cachyos-reboot-required does it after a kernel upgrade: the notification service is
# asked on the user's own session bus, with a short timeout when no service owns the name, because an activation
# that never completes would hold this script.  Nothing here fails the refresh: the line is already in the file,
# in the journal, and in pacman's next summary.
# The EXIT trap below is what calls this, and the checker does not follow a trap.
# shellcheck disable=SC2329
notify_the_refusal() {
	[ "$refused" = 1 ] || return 0
	for user in $(users | tr ' ' '\n' | sort --unique); do
		uid=$(id -u "$user" 2>/dev/null || true)
		[ -n "$uid" ] || continue
		[ -S "/run/user/$uid/bus" ] || continue
		run_timeout=25
		busctl --user --address="unix:path=/run/user/$uid/bus" --timeout="$run_timeout" \
			status org.freedesktop.Notifications >/dev/null 2>&1 || run_timeout=2
		busctl --user --address="unix:path=/run/user/$uid/bus" --timeout="$run_timeout" call \
			org.freedesktop.Notifications /org/freedesktop/Notifications \
			org.freedesktop.Notifications Notify susssasa\{sv\}i \
			"iwd alone" 0 dialog-warning \
			"the way back's copies would be refused" \
			"$(sed -n '$p' "$refusals" 2>/dev/null || true)" \
			0 1 urgency 2 25000 >/dev/null 2>&1 ||
			printf 'the refusal could not be sent to %s\n' "$user"
	done
	return 0
}

trap notify_the_refusal EXIT

# Every name the set records, checked against the folder.  pacman's print below never names a copy the
# transaction does not need, so a name the set records and the folder does not hold is invisible to it, and the
# way back would find out on the day it needed that name.  This is also the control an earlier draft claimed and
# never ran: a copy taken out of the folder is refused in words a person can act on.
check_the_set_is_whole() {
	absent=
	while IFS= read -r name; do
		at=$(sed -n "s/^$name //p" "$versions" 2>/dev/null | head --lines=1)
		found=
		for candidate in "$copies"/"$name"-"$at"-*.pkg.tar.zst; do
			[ -e "$candidate" ] && found=$candidate
		done
		[ -n "$found" ] || absent="$absent $name"
	done <"$names"
	if [ -n "$absent" ]; then
		refuse "refused $(date --iso-8601=seconds): the copies no longer hold$absent, which the way back's reinstall needs, so a file went out of /var/cache/iwd-alone-way-back after the second moment made it.  Run the copy step again while the link is up."
		return 1
	fi
	return 0
}

# The way back's whole package transaction, prepared and nothing installed: pacman loads every copy, resolves
# what they need, checks for conflicts, and prints the packages it would install.  --print installs nothing,
# and it does resolve: a dependency that is not among the copies appears in the print as a package from a
# repository, which is the case this line exists for, because the way back runs with no network to fetch one.
prepare_the_way_back() {
	if ! printed=$(pacman --upgrade --print --print-format '%n %v' \
		/var/cache/iwd-alone-way-back/*.pkg.tar.zst 2>&1); then
		refuse "refused $(date --iso-8601=seconds): pacman would not prepare the way back's transaction: $(printf '%s' "$printed" | tr '\n' ' ')"
		return 1
	fi
	elsewhere=
	for name in $(printf '%s\n' "$printed" |
		awk 'NF == 2 && $1 != "warning:" && $1 != "error:" { print $1 }'); do
		found=
		for candidate in /var/cache/iwd-alone-way-back/"$name"-*.pkg.tar.zst; do
			[ -e "$candidate" ] && found=$candidate
		done
		[ -n "$found" ] || elsewhere="$elsewhere $name"
	done
	if [ -n "$elsewhere" ]; then
		refuse "refused $(date --iso-8601=seconds): the way back's transaction would need$elsewhere, which is not among the copies, and the way back runs with no network to fetch one.  Add the name to $names and run this again."
		return 1
	fi
	line "ready $(date --iso-8601=seconds): the way back's transaction is $(printf '%s\n' "$printed" | grep -c .) packages, every one of them a file in /var/cache/iwd-alone-way-back"
	return 0
}

install -d -m 0700 "$state"

# The copies folder is the way back.  A refresh killed by a version that moved the old folder aside and then
# failed leaves no folder at all, so one that was moved aside is put back before anything is read from it.
if [ ! -e "$copies" ] && [ -e /var/cache/iwd-alone-way-back.gone ]; then
	mv /var/cache/iwd-alone-way-back.gone "$copies" &&
		echo "the copies folder was missing, and the set an earlier refresh had moved aside is back in its place"
fi

# pacman holds /var/lib/pacman/db.lck for the whole of a transaction, and the hook writes the marker inside
# one, so the pacman that wrote it releases the lock a moment after this script starts; whoever ran that
# transaction may take the lock again at once, which is why the second moment installs these files only after
# its own removals.  So the refresh waits for the lock to be gone, for at most a minute, and says so.
waited=0
while [ -e /var/lib/pacman/db.lck ]; do
	if [ "$waited" -ge 60 ]; then
		echo "another pacman has held /var/lib/pacman/db.lck for a minute, so this refresh changes" >&2
		echo "nothing; the marker stays and the next boot tries again" >&2
		exit 1
	fi
	sleep 1
	waited=$(( waited + 1 ))
done

if [ ! -e "$names" ]; then
	echo "the second moment has not written $names, so there is no copy set to keep fresh" >&2
	exit 1
fi

# 1. What the machine holds now, which needs no network, so a refusal is said before anything is fetched.  The
# print runs first and the set's own check second, so that a refusal is the last thing the readiness file is
# given: a refusal may be overwritten by `ready` only when there is nothing left to refuse.
ready=0
prepare_the_way_back || ready=1
check_the_set_is_whole || ready=1

# 2. The versions the repositories' database names.  The database is read and not refreshed: `--sync
#    --refresh` would leave a database newer than the installed packages, which is what a partial upgrade is
#    made of, and the copies have to match the system they would be installed onto.  What is read here is
#    therefore the database the last upgrade or `--sync --refresh` left, and a copy is fetched only when that
#    database names another version than the one the folder holds.
echo "the versions, from the repositories' database on disk:"

: >"$served"
moved=
while IFS= read -r name; do
	at=$(pacman --sync --info "$name" 2>/dev/null | sed -n 's/^Version *: *//p' | head --lines=1)
	if [ -z "$at" ]; then
		echo "the repositories' database names no $name, so the copies cannot be checked" >&2
		exit 1
	fi
	printf '%s %s\n' "$name" "$at" >>"$served"
	recorded=$(sed -n "s/^$name //p" "$versions" 2>/dev/null | head --lines=1 || true)
	# The repositories' database can be ahead of the system: `pacman --sync --refresh` without its upgrade leaves
	# exactly that, and a copy of a newer file then is a daemon no boot on this machine has run.  So a name that is
	# installed at another version than the one the database names is refused, and nothing is replaced until the
	# upgrade has run.  The version is read only when the package under that name is the one installed: after the
	# second moment a query for `libnm` answers `libnm-stand-in 1.0-1`, which is a provider and not the package the
	# repositories name.
	queried=$(pacman --query --quiet "$name" 2>/dev/null | head --lines=1 || true)
	installed=
	if [ "$queried" = "$name" ]; then
		installed=$(pacman --query "$name" 2>/dev/null | sed -n 's/^[^ ]* //p' | head --lines=1 || true)
	fi
	if [ -n "$installed" ] && [ "$installed" != "$at" ]; then
		refuse "refused $(date --iso-8601=seconds): the repositories name $name $at and this machine has $installed installed, so the machine is between a database refresh and its upgrade.  Nothing is replaced until that upgrade has run: run pacman --sync --sysupgrade."
		exit 1
	fi
	held=
	for candidate in /var/cache/iwd-alone-way-back/"$name"-"$recorded"-*.pkg.tar.zst; do
		[ -e "$candidate" ] && held=$candidate
	done
	if [ "$at" != "$recorded" ] || [ -z "$held" ]; then
		moved="$moved $name"
	fi
done <"$names"

if [ -z "$moved" ]; then
	echo "every name in the set is at the version the copies hold: nothing to fetch"
	[ "$ready" = 0 ] || exit 1
	: >"$refusals"
	rm -f /var/lib/iwd-alone/copies-wanted
	exit 0
fi

echo "the copies are not what the repositories serve, for:$moved"
echo "fetching those, which is the step that needs the network"
# shellcheck disable=SC2086
if ! pacman --sync --downloadonly --noconfirm $moved </dev/null; then
	echo "nothing could be fetched, so no copy is replaced and the copies are exactly as they were;" >&2
	echo "the marker stays, and the next boot tries again" >&2
	exit 1
fi

# 3. A whole folder built beside the one the way back reads, and swapped into its place in one rename: a copy
#    is never removed before its replacement is in hand, and no path this deletes is built from a variable.
#    `mv --exchange` exchanges the two directories with a single rename(2) (coreutils 9.12, the version this
#    machine and the container have), so there is no moment in which the folder the way back reads does not
#    exist, whatever is killed or powered off in the middle of this step.  The set that was in place is left in
#    .building, which is deleted here and is also what the next run deletes before it builds a new one.
#    `--no-target-directory` is not decoration: without it GNU mv treats an existing folder as the place to move
#    *into* and tries to rename the new folder to a path inside the old one, which fails with `cannot exchange` and
#    leaves the set as it was.
rm -rf /var/cache/iwd-alone-way-back.building
install -d -m 0755 /var/cache/iwd-alone-way-back.building
while IFS= read -r name; do
	at=$(sed -n "s/^$name //p" "$served" | head --lines=1)
	file=
	for candidate in /var/cache/pacman/pkg/"$name"-"$at"-*.pkg.tar.zst; do
		[ -e "$candidate" ] && file=$candidate
	done
	if [ -z "$file" ]; then
		echo "the package cache holds no $name $at even after the fetch, so no copy is replaced" >&2
		rm -rf /var/cache/iwd-alone-way-back.building
		exit 1
	fi
	install -m 0644 "$file" /var/cache/iwd-alone-way-back.building/
done <"$names"
install -m 0644 "$names" /var/cache/iwd-alone-way-back.building/the-set
install -m 0644 "$served" /var/cache/iwd-alone-way-back.building/the-versions
if ! mv --exchange --no-target-directory /var/cache/iwd-alone-way-back.building "$copies"; then
	echo "the new folder could not be swapped into the way back's place, so the copies are exactly as they were" >&2
	exit 1
fi
rm -rf /var/cache/iwd-alone-way-back.building
echo "the copies are at the versions the repositories serve:"
while IFS= read -r name; do
	printf '  %s\n' "$(sed -n "s/^$name //p" "$served" | head --lines=1) $name"
done <"$names"

# 4. The transaction again, now over the new copies.
prepare_the_way_back || exit 1
check_the_set_is_whole || exit 1
# The cause is mended, so the line mark-copies prints after every transaction stops being printed.  The file is
# emptied and not removed, so that command 5 in "What the owner types in each state" always has something to
# read.
: >"$refusals"

if pacman --query libnm-stand-in >/dev/null 2>&1; then
	echo "the stand-in is installed: the way back installs these copies first and removes the stand-in after"
	echo "them, because its removal with the dependency check on is refused while it is the only provider of"
	echo "lib32-libnm (see the way back's own text)"
fi

rm -f /var/lib/iwd-alone/copies-wanted
exit 0
```

What each of them does,
and what each does when the network is not there:

- **the hook** runs after every transaction,
  writes one file and reads nothing.
  It cannot do more,
  and both reasons are pacman's own:
  pacman holds its database lock for the whole of a transaction,
  so a fetch from inside one would wait for the pacman that started it,
  and a hook runs in a network namespace with only a loopback interface unless it asks for `NetworkAccess = allowed`
  (`pacman.conf(5)`,
  "DisableSandboxNetwork",
  and `alpm-hooks(5)`,
  "NetworkAccess").
  With no network there is nothing for it to do differently:
  it writes the marker whether the network is there or not,
  and the cost of `Target = *` is that one file is written after every transaction.
- **the path unit** watches that file.
  `PathExists=` fires when the unit starts,
  so a refresh that failed is tried again after the next boot,
  and `PathModified=` fires when a transaction writes the marker.
  It needs no network and does nothing while the marker is absent.
  One consequence belongs here because it is a behaviour of path units and not of this design:
  when the service ends,
  the watched paths are checked again at once,
  so a failing refresh would be started over and over,
  and the service's own `StartLimitBurst=2` over `StartLimitIntervalSec=1min` ends that loop
  by failing the path unit too (`systemd.path(5)`).
  A boot starts the path unit again with the marker still in place,
  and the refresh is tried once more.
- **the refresh** reads the versions from the repositories' database and never from the installed packages,
  which is the part the fourth gate read found broken in the earlier page:
  after the second moment `pacman --query networkmanager` answers nothing,
  and `pacman --query libnm` answers `libnm-stand-in 1.0-1`,
  which names no package file.
  It reads the database on disk and does not run `pacman --sync --refresh` itself,
  because a database newer than the installed packages is what a partial upgrade is made of and the copies
  have to match the system they would be installed onto;
  what it compares against is the record the copy step wrote beside the files.
  With no network it fetches nothing,
  replaces no copy,
  writes the line,
  and exits non-zero,
  which leaves the marker in place for the next boot;
  a copy whose file is already in the package cache needs no download,
  so a refresh can finish with the link down when nothing has to be fetched.
  The folder is rebuilt beside the one the way back reads and moved into its place,
  so no copy is removed before its replacement is in hand,
  and every path it deletes is written literally.
- **the dry run** is part of the refresh and runs at every refresh,
  once over the copies as they are found and again after they are replaced:
  `pacman --upgrade --print` loads every copy,
  resolves what they need,
  checks for conflicts between them and prints the packages it would install,
  and installs nothing.
  It is a dependency and conflict check and not a promise that the commit will be accepted:
  pacman checks for file conflicts after the print,
  in `checking for file conflicts`,
  and it runs no scriptlet at all in a print.
  A name in that print which is not a file in the folder is a package from a repository,
  and the way back runs with no network to fetch one;
  that,
  and pacman's own refusal,
  are what the one line in `/var/lib/iwd-alone/copies-readiness` reports,
  and a refusal is also appended to `/var/lib/iwd-alone/copies-refused`,
  so that a later successful refresh cannot hide it.
  It prepares the copies' transaction and not the removal of the stand-in,
  because that removal's dependency check passes only once the copies' libraries are installed,
  which is the order the way back now uses.

**The stand-in,
shown in a container before this design relies on it.**
The record's own words are that the stand-in "was not tried;
the design's round shows it in a container before the design relies on it",
and cell `c3-libnm-stand-in` is that run
(its whole output is in `the-runs/c3-libnm-stand-in.txt`,
and the script both arms run is the one above,
copied in unchanged).
It runs `libnma-common` as the consumer,
because `libnma-common` depends on `libnm` by name exactly as `steam` and `proton-cachyos-slr` depend on `lib32-libnm`,
and because installing Steam's 48 dependencies is not what the question is about.
The two arms:

- **the control,
  the libraries removed and nothing in their place**:
  `pacman --remove --nodeps --nodeps libnm lib32-libnm` takes both,
  `pacman --deptest libnm lib32-libnm` then answers both names as unsatisfied,
  and `pacman --sync libnma-common` installs `libnm` again
  (`installing libnm...`,
  and `pacman --query libnm` answers `1.58.1-3` after it).
  That is the same shape the session measured at 2026-11-30T15:24:20-05:00 with `jq` and `oniguruma`,
  and it is why a plain removal is not the design.
- **the design's arm,
  the same removal with the stand-in installed first**:
  the stand-in installs,
  `pacman --query --list libnm-stand-in` holds no file,
  `pacman --query libnm` and `pacman --query lib32-libnm` both answer `libnm-stand-in 1.0-1`,
  the same `pacman --sync libnma-common` reinstalls `libnma-common` alone and brings nothing back,
  `pacman --deptest libnm lib32-libnm` answers nothing,
  `pacman --sync --sysupgrade --print` names neither library nor the stand-in,
  and the plan for `steam` names neither library.

So the stand-in does what the answer says it does,
and what it cannot do is make Steam start:
nothing on this machine runs Steam without the library,
and the owner's words are "Yes Steam and the like haven't been tried,
but we can try as soon as we do it.",
so the first start of Steam after the second moment is the trial and no sentence here rests on it.
`libnm-stand-in` is a package of this machine's own,
not of any repository:
it stays installed until the way back removes it,
and the hand undo leaves it in place only if the way back was never run,
which cannot happen because the hand undo starts with the way back.

What the two lists came to on this machine is the eight files,
the sizes and the total above,
and the read-only check the owner can repeat before the second moment is the same `awk` over `pacman --query --info`,
which printed eight names at 2026-11-30T15:49-05:00 and no more.
An earlier draft of this page said five,
counting the set before `libnm` and `lib32-libnm` were on the removal's side and before the step's own
inclusion of `mobile-broadband-provider-info` was read:
it printed six then and eight now,
and the third gate read measured the six (its finding 4).

`du` is not the tool for the size:
the copies share their extents with the files in the cache,
and `du` counts a shared extent once,
so a reflinked copy reads as almost nothing (6.0K was what it printed for a copy set of megabytes).
`ls -l` and a sum,
or the apparent size,
is what the figures above are.

In a container of this machine's base image the same step names more files,
and that is not a defect in it:
`steam` and `lib32-libnm` are not installed there,
so the 32-bit library is not in the container's database at all,
and `gpm`,
`pcre`,
`slang` and `pcsclite` are required by nothing else in that container either.
The container's set is a *larger* one,
so the offline reinstall run there shows the harder case,
and the machine's own set is the eight above.

The applet,
the framework and the two openvpn plugins are **not** copied,
because none of them is needed to get a network back,
and including them is what made the earlier draft's transaction fail.
They come back afterwards,
with the network already up,
from the repositories:
`pacman --sync plasma-nm networkmanager-qt networkmanager-openvpn networkmanager-vpn-plugin-openvpn`,
which needs nothing this design keeps.

That the reinstall works with no network at all after every package the switch and an orphan clean-up can
remove is gone is reported from one cell (cell `c2-02`,
whose output the third draft did not keep):
in a container with the same packages,
both removal stages ran,
`pacman --query --unrequired --deps --quiet` showed the three libraries and they were removed,
the container's own link was taken down,
and the design's own `way-back --packages-only` installed every file from the copies and answered 0.

The control that a missing copy makes the reinstall fail was written twice and never reached its state
(cells `c2-03` and `c2-10` of the third draft),
and the two sentences that called it "the control in the same arm" were withdrawn.
It is shown now,
by the refresh's dry run rather than by a hand-run arm:
the fourth cell below takes one copy out of the folder,
and pacman's own resolution names the file it cannot read or the package it would have to fetch,
which is the line a person is told,
printed at the end of every later pacman transaction.

### The way back's package transaction beside the stand-in

The fourth gate read of 2026-11-30's blocking finding,
as a run,
in cell `c4-way-back-beside-the-stand-in` of the evidence folder,
whose whole output is `the-runs/c4-way-back-beside-the-stand-in.txt`.
The container holds the shape the finding is about:
a package that needs the name `lib32-libnm`,
built in the cell because `steam` brings 48 dependencies and none of them is the question,
the stand-in installed,
NetworkManager's packages gone,
the copies on disk,
and the container's own link down,
so neither arm can fetch anything.

- **the control,
  which is the command this page printed before this round**:
  the way back removed the stand-in first,
  with the dependency check on,
  and pacman refused it:
  `error: failed to prepare transaction (could not satisfy dependencies)`,
  `:: removing libnm-stand-in breaks dependency 'lib32-libnm' required by lib32-consumer`.
  The way back answered 3,
  NetworkManager stayed absent,
  the stand-in stayed installed,
  and neither the guard nor the hand undo could have gone further.
  That is the finding,
  as output rather than as a reading.
- **the way back this round prints**:
  the copies install first,
  with the stand-in still there and every dependency satisfied by them,
  and the stand-in is removed after them with the check on,
  by which time the two real libraries answer for its two names.
  It answered 0,
  `pacman --query` answers `networkmanager 1.58.1-3`,
  `wpa_supplicant`,
  `libnm` and `lib32-libnm`,
  and `pacman --deptest libnm lib32-libnm` answers nothing,
  so no dependency on either name is left unsatisfied.

What the run does not show:
that NetworkManager then starts,
because the container has no radio and no NetworkManager configuration,
and that Steam then starts,
because Steam is not installed and the answer to its library question is in "What Steam does without the library".

### The copies kept fresh: the marker, the refresh and the dry run

Cell `c4-copies-kept-fresh`,
whose whole output is `the-runs/c4-copies-kept-fresh.txt`,
in a container of the same base image,
with the design's own hook,
path unit,
service,
marker writer and refresh script copied in unchanged.

- **the state and the files.**
  The copy step works out the set and writes the record beside the files
  (nineteen names in that container,
  where this machine's is eight),
  the four files go into the places the design puts them,
  and the path unit answers `active` with no marker.
- **an upgrade that changes a package of the set.**
  A real transaction upgrades `libnewt`,
  a member of the set,
  and the hook writes the marker:
  a line `marked <the time>` and a line `touched libnewt`.
  The path unit starts the service,
  the refresh reads the repositories' database,
  finds one name that is not what the copies hold,
  fetches it,
  replaces the folder,
  and writes the line:
  `ready ...: the way back's transaction is 19 packages, every one of them a file in /var/cache/iwd-alone-way-back`.
  The marker is gone afterwards,
  which is what a finished refresh leaves.
  The record is put one version behind for that name before the transaction,
  which stands in for a mirror that has published a newer version since the copies were made,
  because no container can make a mirror publish one;
  the stand-in is named in the same output.
- **a copy taken out of the folder.**
  One name is removed from the machine first,
  as the orphan clean-up removes it,
  and then from the copies;
  the refresh's first dry run refuses it in pacman's own words,
  `refused ...: pacman would not prepare the way back's transaction: error: '...libndp-...':
  could not find or read package`,
  and the same refresh then rebuilds the folder from the package cache and answers `ready` with nineteen.
  The refusal is kept in `/var/lib/iwd-alone/copies-refused` and the folder holds every name again.
  A copy missing for a package the machine still has changes nothing,
  which the first run of this arm showed and which is why the arm removes it from the machine too.
- **the link down.**
  With a name removed from the machine,
  from the copies and from the package cache,
  the refresh has to download it,
  the container's own link is down,
  and pacman's fetch fails with `Could not resolve host` for every mirror.
  The refresh says `nothing could be fetched, so no copy is replaced and the copies are exactly as they were`,
  leaves the marker in place,
  and exits 1,
  so the next boot tries again.

What the run does not show:
an upgrade of a name only the repository has,
because a mirror in a container cannot be made to publish one,
and a boot of this machine,
where the refresh runs after the waiter has reached the target.
The unit's journal in the cell shows the fetch and the line;
what it cannot show is a real rolling upgrade.

What the second moment costs,
and what it does not:
the owner's own connection definition in `/etc/NetworkManager/system-connections/` stays,
because `pacman --remove` leaves files it does not own,
so a restored NetworkManager reads it exactly as it did before;
and what the way back cannot restore is the applet and the plugins,
which the owner reinstalls with the network up.

One claim of the first draft is withdrawn here:
it said a week of iwd alone "proves the return path while the packages are still installed".
A week in which nothing fails proves only that iwd holds.
The return path is shown by the container runs above and by nothing on this machine;
the week is there so that a failure happens before the copies are the only thing left,
not to prove anything by itself.

## Undoing the move by hand later

If the owner wants NetworkManager back for good,
the way back's own steps are the ones to run,
and the list below is them:
one word tells the script to act now instead of judging,
and it reinstalls NetworkManager's packages first if the second moment removed them.
That reinstall is what the second gate read's finding 2 was about:
the earlier hand list stopped iwd and then found no NetworkManager to start,
so the one documented route back after the second moment did not work.

```sh
#!/bin/sh
# /root/iwd-alone/the-hand-undo
# NetworkManager back for good, and this design's files gone.
#
# Run as root, in one shell.  Its first step is the way back itself with --force, which is what puts
# NetworkManager's packages back if they were removed, so this list works after the second moment and
# works while the link is up.  Everything after it only removes files, and the way back answers 0 only
# with NetworkManager carrying the machine, so a failure there stops this list before any file goes.
set -eu

if [ -x /usr/local/lib/iwd-alone/way-back ]; then
	/usr/local/lib/iwd-alone/way-back --force
else
	echo "the way back's script is already gone, so this machine is already back on NetworkManager"
	[ "$(systemctl is-enabled NetworkManager.service)" = enabled ] ||
		{ echo "the way back's script is gone and NetworkManager is not enabled: stop here and read" >&2
			echo "'The states, the lists and how each list ends', the state where no list can mend it" >&2
			exit 1; }
fi

# The files this design added, by their literal paths.  The network's own file is the one file whose path is
# read from a record: the mover wrote it, iwd names it after the network, and a glob over /var/lib/iwd would take
# the file of a network the owner joined with `iwctl`, which this design did not write.  The record is checked to
# be non-empty first, so a missing record deletes nothing.
# The refresh goes first, because a running path unit whose service file has just gone fails on its next
# attempt, and nothing writes the marker after this.
systemctl disable --now iwd-alone-copies.path || true
rm -f /etc/iwd/main.conf
if [ -s /var/lib/iwd-alone/moved-file ]; then
	rm -f "$(cat /var/lib/iwd-alone/moved-file)" ||
		echo "the network file this design wrote could not be removed; its path is in" >&2
fi
rm -f /var/lib/iwd-alone/moved-file
rm -f /etc/systemd/system/iwd-wait-online.service
rm -f /etc/systemd/system/iwd-alone-way-back.service
rm -f /etc/systemd/system/iwd-alone-way-back.timer
rm -f /etc/systemd/system/iwd-alone-copies.path
rm -f /etc/systemd/system/iwd-alone-copies.service
rm -f /etc/pacman.d/hooks/iwd-alone-copies.hook
systemctl daemon-reload
rm -f /var/lib/iwd-alone/boots-judged
rm -f /var/lib/iwd-alone/reverted
rm -f /var/lib/iwd-alone/way-back-in-progress
rm -f /var/lib/iwd-alone/20-connectivity.conf.moved-aside
rm -f /var/lib/iwd-alone/copies-wanted
rm -f /var/lib/iwd-alone/copies-wanted-versions
rm -f /var/lib/iwd-alone/copies-served
rm -f /var/lib/iwd-alone/copies-readiness
rm -f /var/lib/iwd-alone/copies-refused
rm -f /var/cache/iwd-alone-way-back/*.pkg.tar.zst
rm -f /var/cache/iwd-alone-way-back/the-set
rm -f /var/cache/iwd-alone-way-back/the-versions
rm -rf /var/cache/iwd-alone-way-back.building
rm -rf /var/cache/iwd-alone-way-back.gone
# The programs last, so a run that is interrupted above can be started again.
rm -f /usr/local/lib/iwd-alone/move-secret
rm -f /usr/local/lib/iwd-alone/wait-online
rm -f /usr/local/lib/iwd-alone/way-back
rm -f /usr/local/lib/iwd-alone/mark-copies
rm -f /usr/local/lib/iwd-alone/refresh-copies

# iwd's mask comes off before its enablement is removed: `systemctl disable` refuses a masked unit, and the
# way back leaves iwd masked.
systemctl unmask iwd.service || true
systemctl disable iwd.service || true
systemctl daemon-reload
echo "NetworkManager is carrying this machine, and the files this design added are gone."
```

Three things about the order:

- the way back answers 0 only with NetworkManager carrying the machine,
  and the list stops on a non-zero answer,
  so no file goes while the machine is offline;
- the programs go last,
  so a run that is interrupted above can be finished by running the list again,
  which then does nothing to the machine and only completes the removals;
  and a second run of the whole list is exactly that,
  because the way back's script is gone and its first step says so;
- the link is dropped for the length of NetworkManager's start,
  which is the one cost the way back cannot avoid:
  between stopping iwd and NetworkManager claiming the radio there is a moment with neither daemon,
  and the way back's own fallback is what covers a start that fails.

What the list leaves:
NetworkManager's packages (reinstalled if the second moment had removed them),
its three units unmasked and enabled,
`iwd.service` disabled and unmasked,
the one iwd network file this design wrote gone,
`/etc/iwd/main.conf` gone,
this design's three units and three programs gone,
and the copies gone,
and `/etc/resolv.conf` still the resolver's stub link,
which is right under NetworkManager as it was under iwd,
so it needs no hand work.
A network file iwd wrote for another network the owner joined is **not** touched:
the mover records the one path it wrote in `/var/lib/iwd-alone/moved-file`,
and the undo removes that path and never a glob,
which is cell `c5-hand-undo`'s own subject.
`/var/lib/iwd`,
`/etc/iwd`,
`/var/cache/iwd-alone-way-back` and `/var/lib/iwd-alone` stay,
empty of what this design wrote except the guard's own records:
a `first-boot` or `reverted` the guard wrote is left where it is,
and so are the older copies of them a re-run of the switch moved aside,
because they are the record of a boot and not a setting.
The passphrase needs no hand work in that direction,
because NetworkManager's own copy was never deleted.

Run,
in a container
(cells `c1-15` and `c2-02`):

- from the switched machine with the link up:
  NetworkManager back,
  iwd masked,
  the guard disarmed,
  the design's files gone,
  and the way back's own answer 0 before a single file was removed;
- a second time:
  nothing to the machine,
  and the removals it had already done are all there was;
- from the second moment's state,
  with the packages gone and no network:
  the first step reinstalled them from the copies before anything else happened.

If the owner wants iwd alone again after a way back or a hand undo,
the switch's list is the one to run once more;
it needs nothing from the way back's folder,
and "The states,
the lists and how each list ends" has that cell as a run.

## The answers, and what each one decides

The thirteen questions this page put to its owner are answered,
and this part is what each answer is,
which section of the record decides it,
and what changed on the page
because of it.
Nothing here is a question any more;
a reader who wants the question as it was put finds it in the git history of this file and in
`doc/planning/`'s record of the round that wrote the third draft.

The record is `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.
Three of its sections decide what follows:

- **"The move of the workstation's Wi-Fi to iwd alone"**,
  which holds the owner's answers of 2026-11-30 from 15:11:57 to 15:16:18 and the list of what was adopted unasked;
- **"How `libnm` and `lib32-libnm` leave the workstation"**,
  in the part headed "How the two libraries go,
  the firewall's patched kernel program,
  and the checks owed
  before any upstream report:
  answers of 2026-11-30 from 15:19 to 15:29 -05:00",
  which holds "Libraries out,
  stand-in in.";
- **"Four points of the move to iwd alone"**,
  in the part headed "A public reproduction repository,
  the worktree rule's shape,
  the forced removal's order,
  and four points of the network switch:
  answers of 2026-11-30T17:31:06-05:00 to 2026-11-30T17:39:50-05:00",
  which holds the four answers the fourth gate read's findings produced,
  and which are questions fourteen to seventeen below.

Each item below says which of three kinds it is:

- **the owner's answer**,
  typed at the time the section names,
  and not open to a veto;
- **the session's pick,
  veto open**,
  which the record says stands as the session's because the owner's answer does not name it;
- **adopted unasked**,
  which the record lists as "settled by a record or a measurement the reader names".

The count is thirteen questions,
as the page numbered them,
and fourteen items for them here,
because question three's second part,
which the third draft split out,
is decided beside question three.
Four more items follow them,
numbered from fourteen,
and each of those was put to the owner after the fourth gate read of 2026-11-30 had found what stood in
the way of the design as written.

### Question one, decided: iwd hands its names to systemd's resolver

The question was how iwd names its resolver.

**Decided:
`NameResolvingService=systemd`.**
Adopted unasked,
settled by a measurement and by `iwd.config(5)` at 3.12:
the default is `systemd`,
`systemd-resolved.service` is enabled and active on this machine,
and the `resolvconf` value would run `/usr/sbin/resolvconf`,
which is a symlink to `resolvectl` here
(`ls -l /usr/sbin/resolvconf` answers `-> resolvectl`),
so it ends at the same resolver by a longer path.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"iwd hands names to systemd's resolver".

What changed:
`/etc/iwd/main.conf` keeps the line,
the switch's step 2 keeps making `/etc/resolv.conf` the resolver's stub link,
and the `resolvconf` option's own text is corrected where the alternatives are described below:
the third gate read's finding 12 held,
because the old sentence said `/etc/resolv.conf` "is left as `resolvconf` writes it,
which on this machine means a link to `/usr/sbin/resolvconf`'s target",
and `resolvectl` writes no `/etc/resolv.conf`.

The two values the manual names that are not taken:
`resolvconf` would add a child process per change and depend on a symlink a package update can move,
and `none` would leave the machine with no name resolution from any program,
because nothing else configures it.
Both are stated here rather than offered,
and the third read's finding 12 is the reason the first is stated differently than it was.

### Question two, decided: a new waiter stands behind `network-online.target`

The question was whether anything stands behind the target the four services order themselves after.

**Decided:
a new waiter,
`iwd-wait-online.service`.**
The owner's answer,
"A new waiter (Recommended)",
at 2026-11-30T15:11:57.
Record:
"The move of the workstation's Wi-Fi to iwd alone".

What changed:
the unit and its script are printed in "Every file,
with its whole content" exactly as they were,
and the four units behind the target are still not touched.
The alternative the third draft offered,
a drop-in for each of the four units that clears `Wants=` and `After=`,
is not an option:
it produces what "nothing stands behind the target" produces,
with four files instead of none,
so it is dominated by the owner's own rejected reading of the option's text.
That is what the third read's finding 13 said,
and the page no longer offers it as a choice.

The waiter's own limits,
which are the page's and not the owner's,
are in question ten below:
an IPv4 default route and a 90 s bound.

### Question three, decided: the card presents a per-network address

The question was which address the access point and every peer sees from the second boot on.

**Decided:
`AddressRandomization=network`.**
The owner's answer,
"Per network (Recommended)",
at 2026-11-30T15:11:57.
Record:
"The move of the workstation's Wi-Fi to iwd alone".

What it costs,
stated as the corrected text now states it,
because the third read's finding 8 held:
iwd derives the address from the network's name and the card's permanent address,
so the same network always sees the same address,
and the first connection under it looks like a new device to the router:
a new IPv4 lease,
and any reservation,
access list or port forward keyed on today's address stops matching.
What it buys:
the access point,
every device on the Wi-Fi network,
and every remote host reached over IPv6 see an address that is not the card's.

That last part is where the third draft was wrong and this one is not.
Today the access point and the devices on the link see the card's **permanent** address:
`nmcli --get-values 802-11-wireless.cloned-mac-address connection show <the connection>` answers an empty
value (read as a length of zero,
so the name is never printed),
no file under `/etc/NetworkManager/conf.d`,
`/usr/lib/NetworkManager/conf.d` or `NetworkManager.conf` names `cloned-mac`,
and `NetworkManager.conf(5)` says of `wifi.cloned-mac-address`:
"If left unspecified,
it defaults to \"preserve\"".
So the stable-privacy identifier this machine has today hides the card's address only inside the IPv6 address,
which is what "The address formed from the hardware address" says and what the third draft's option text contradicted.

`once` is described correctly too:
`man iwd.config` at 3.12 says the address is randomized "a single time when iwd starts or when the hardware
is detected for the first time",
so a reconnect inside one run of iwd keeps the address and only a restart changes it,
which is what the option's own text now says.

#### Question three, second part, decided: the per-network address starts one boot later

**Decided:
the first boot runs `AddressRandomization=disabled`,
and the per-network file is installed once the first boot has held,
with a restart of iwd.**
The session's pick (**Written by an agent**),
veto open;
the record lists it that way.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"The picks the answer does not name stand as the session's,
veto open".

What changed:
`/etc/iwd/main.conf` for the first boot carries `disabled`,
`/root/iwd-alone/main.conf.by-network` carries `network`,
and the step that installs the second and restarts iwd is in "Every file,
with its whole content".
The way out of a restart that does not bring the link back is the first file again and one more restart,
which is the same two commands in the other direction
(the third read's minor 7 is why the term is not called "the way back" there:
the way back is what the guard does).

### Question four, decided: the packages go after the first boot has held, and then a week

**Decided:
the second moment waits until the first boot has held and then a week,
and the owner's word is asked again at that moment.**
The session's pick (**Written by an agent**),
veto open.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"The picks the answer does not name stand as the session's,
veto open".

What changed:
nothing in the lists.
The second moment is unchanged in when it runs,
and the page's claim that a week proves the return path stays withdrawn:
a week in which nothing fails proves only that iwd holds,
and the return path is shown by the container runs and by nothing on this machine,
because the owner answered "Never on purpose" on 2026-11-30.
The third read's finding 4 (the copies were six files and not five) does change this question's own text,
and the eight files are in "The second moment".

### Question five, decided: the passphrase stays in NetworkManager's connection file too

**Decided:
`/etc/NetworkManager/system-connections/` keeps the owner's connection,
and the second moment removes nothing there.**
Adopted unasked,
settled by a measurement of the way back:
the third draft offered deleting the file and said "the way back would have to write a fresh connection
from iwd's file",
and the way back holds no step that writes a connection at all
(`grep -c 'nmcli\|system-connections\|nmconnection'` over the way back's script in the evidence folder answers 0).
A deletion would leave the unattended way back starting NetworkManager with no saved Wi-Fi connection,
on a machine with no wired interface.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"the passphrase stays in NetworkManager's connection file too,
since the way back has no step that writes one".

What changed:
the delete option is no longer offered,
and the cost of the two copies (a second root-only copy of one secret) is stated as the price of the unattended return.
That is the third read's finding 11,
which held.

### Question six, decided: iwd's profile stays in complain mode for the switch

**Decided:
no change to `/etc/apparmor.d/iwd`.
Enforcing it is a later step,
with the audit lines in hand.**
Adopted unasked,
settled by the machine-wide record's own status.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"iwd's AppArmor profile stays in complain mode for the switch".

What changed:
the enforce option is no longer offered as part of this switch,
and what enforcing would take is stated as a step of its own:
`addr_gen_mode` and `disable_ipv6` under `/proc/sys/net/ipv6/conf/`,
a `dbus` rule for the resolver calls,
and the audit lines the first rehearsal's complain-mode run writes.
The example the third draft gave,
"a missing rule for `addr_gen_mode` refuses one `/proc` write,
iwd forms no link-local address,
and the boot's link never comes up",
was an inference from source that nothing ran
(the third read's minor 9),
and the page now says it is one:
what ell does when that write is refused has not been run here.

### Question seven, decided: the two libraries go, with a stand-in that provides their names

The question was how far "no NetworkManager" reaches.

**Decided:
`libnm` and `lib32-libnm` are removed at the second moment with `pacman --remove --nodeps --nodeps`,
and a local package named `libnm-stand-in` that holds no file and provides both names is installed before the removal,
so no update can fetch either library back.
`steam`,
`proton-cachyos-slr` and the two gaming meta packages stay installed.**
The owner's answer,
twice over:
"Remove libnm too.
If Steam requires it,
too bad;
feel free to break Steam.",
and then,
with the measurement of a plain removal in hand,
"Libraries out,
stand-in in."
Record:
"How `libnm` and `lib32-libnm` leave the workstation".

What changed,
and this is the largest change the answers made to the design:

- the second moment gains a step 5 that installs the stand-in and then removes the two libraries,
  and its read-back now asks `pacman --deptest libnm lib32-libnm` for an answer,
  and expects none;
- the stand-in's own script is a file of this design (`/root/iwd-alone/the-libnm-stand-in`),
  printed with the second moment's other two;
- the copies keep the two **real** libraries,
  because NetworkManager's daemon needs the library and not a name,
  and the way back removes the stand-in before it installs them;
- the copies are eight files,
  not six,
  and the sizes are in "The second moment";
- "What leaves" and "What is stored for good" name the two libraries and the stand-in;
- and the run that shows the stand-in working,
  the removal,
  and nothing coming back,
  is cell `c3-libnm-stand-in`,
  whose whole output is in `the-runs/c3-libnm-stand-in.txt`.

The risk the owner accepted is stated and not hedged:
Steam has not been started without the library,
on this machine or anywhere,
and "we can try as soon as we do it" is when that is known.

### Question eight, decided: the owner's connectivity setting stays where it is

**Decided:
`/etc/NetworkManager/conf.d/20-connectivity.conf` is not touched,
moved,
or removed.**
Adopted unasked;
the third draft already left it alone and the question's other two options were alternatives nobody asked
for.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"the owner's connectivity file is left alone".

What changed:
nothing in the lists;
question eight is no longer offered,
and the way back's step that would restore a moved-aside copy is described as a step that only runs if some
later design moves it.
The file is the check the owner asked NetworkManager to run,
and a masked daemon that nobody can start is not a trap for a reader:
`systemctl is-enabled NetworkManager.service` answers `masked`.

### Question nine, decided: the guard judges five boots

**Decided:
`armed_boots=5`.**
The owner's answer,
"Five boots (Recommended)",
at 2026-11-30T15:16:18.
Record:
"The move of the workstation's Wi-Fi to iwd alone".

What changed:
the constant stays as it was,
and two things around it do not:

- the loss is stated as the loss it is:
  from the sixth boot on,
  an iwd that brings nothing is mended by nothing,
  and the remedy is the way back by hand at the keyboard,
  which needs NetworkManager's packages or the copies,
  and the second moment's copies are what makes it work there;
- the window can be had again by running the switch's list,
  which this draft made work from a machine iwd is carrying
  (step 9 no longer runs the mover when iwd already has its file,
  and the undo disables nothing),
  or by deleting `/var/lib/iwd-alone/boots-judged`,
  which the guard reads as a count of zero.

The third option the third draft offered,
"until the owner disarms it",
is not offered:
the script's `armed_boots` is a number and not a switch,
so the option needed a mechanism the design does not have
(the third read's minor 6),
and a guard that judges every boot for ever makes every later boot a judgement nobody asked for.
What it would take is one line (a very large count) and a command that disarms it;
neither is in this design.

### Question ten, decided: an IPv4 default route alone counts as up

**Decided:
the waiter and the guard test `ip -4 route show default dev <the device>`,
wait 90 s for it,
and the guard records IPv6 and never acts on it.
A boot with IPv4 and no IPv6 is a success.**
The owner's answer,
"No:
IPv4 alone counts (Recommended)",
at 2026-11-30T15:16:18.
Record:
"The move of the workstation's Wi-Fi to iwd alone".

What changed:
the script and the waiter are unchanged in what they test,
and the question no longer bundles the test with a bound:
the 90 s bound and the thirty-second timer are stated as this page's figures and not as choices,
because neither is a value an owner can judge
(the page itself calls them "this design's figure and not a measurement" and "a margin,
not a measurement").
The alternative is stated with its cost:
testing both families would revert a boot on which IPv4 worked throughout,
on the strength of an advertisement iwd heard or did not hear inside its ten seconds,
and would hand the machine to a NetworkManager whose IPv6 with the library fix has never been measured here
(no baseline boot:
"The moment").

The owner's recorded interest in IPv6 is why that alternative is stated at all rather than dropped:
"Fix ipv6."
is in the record of 2026-11-29,
and it is a reason to watch IPv6,
not a reason to revert a working link.

### Question eleven, decided: the switch happens at the machine's next boot, and no baseline boot comes first

**Decided:
the switch's commands run,
and the machine's next boot is the boot under iwd alone.
No boot on NetworkManager with the library fix comes before it.**
The owner's answer:
"No baseline boot on NetworkManager."
Record:
"The move of the workstation's Wi-Fi to iwd alone".

What changed:
"The moment" no longer asks for a baseline boot,
and three things follow that the page now says where a reader meets them:

- **what is never measured**:
  what NetworkManager does with the fixed library in a boot,
  including whether it still logs `failure sending router solicitation`,
  and NetworkManager's own IPv6 timing with the fix;
- **what stands in its place**:
  the guard's first boot writes `/var/lib/iwd-alone/first-boot` with the time of day,
  the device,
  the uptime at which the IPv4 route appeared,
  whether it appeared,
  whether an IPv6 route did,
  and which unit was in which state;
- **what the way back's own daemon is**:
  the unmeasured one,
  because the way back starts NetworkManager and no boot here has run it with the fix.

The other options the third draft listed are gone with the question:
"a boot named later" was scheduling,
not a design choice,
and "right now,
live" tests a path no later boot uses,
which the page's own design excludes.

### Question twelve, decided: the first rehearsal is run, and the session runs its two root commands itself

**Decided:
the session that owns this page loads and unloads the simulated-radio module itself,
because `sudo` is passwordless on this machine,
and the switch does not wait for the rehearsal to pass.**
The owner's answer,
typed at 2026-11-30T15:16:18:

> You run it.
> sudo is passwordless here.

and,
on the order,
"Question fourteen" above.
Record:
"The move of the workstation's Wi-Fi to iwd alone".

What changed:
the rehearsal is one command in a scope of its own
(`systemd-run --user --scope --slice=agent-work.slice ... -- sh doc/planning/...-evidence/the-first-rehearsal-run-in-a-container/the-first-rehearsal.sh`),
the two commands that need root are printed apart from it as the session's own,
and what the module load adds to this machine is stated where a reader meets it:
a network device named `hwsim0` until `rmmod`,
whatever the radio count is,
a generic netlink family any local process with its own network namespace can reach,
a group id for every network namespace that exists,
and a sysfs and rfkill entry for every radio the rehearsal makes
(the third read's finding 6 held,
its statement of what the module adds was incomplete,
and the third draft's "stores nothing on this machine" was false).
The rehearsal itself is marked not runnable in that part,
with the nine defects the fourth read found and the netgroup rule behind its topology,
because this round may not load a module on this machine and so could not show it running.

### Question thirteen, decided: a fired way back leaves iwd off until the owner turns it on again

**Decided:
unchanged from today's script.
The guard masks `iwd.service`,
disables its timer,
and putting iwd alone back is the switch's list.**
Adopted unasked,
settled by the script's own behaviour.
Record:
"The move of the workstation's Wi-Fi to iwd alone",
"after the guard fires,
iwd stays off until the owner turns it on".

What changed:
nothing in `way-back`,
and the second option the third draft offered is withdrawn rather than described as if it worked.
Its example was "after the router comes back,
the next boot is on iwd alone again with nobody touching the machine",
and with the guard as written the next boot ends on NetworkManager,
because the guard's branch 3 stops iwd and disables its waiter
(the third read's finding 10 held).
What that option would take is stated,
so a later design can build it:
NetworkManager masked again after the boot it carries,
iwd left enabled,
and branch 3 rewritten to do neither on the boot it judges.

### Question fourteen, decided: the switch does not wait for the first rehearsal

**Decided:
the switch's commands run and the machine's next boot is the boot under iwd alone,
whether or not a corrected first rehearsal has passed.**
The owner's answer,
"No,
switch at the next boot",
at 2026-11-30T17:37:37-05:00.
Record:
"Four points of the move to iwd alone".

What changed:
question twelve's answer said the first rehearsal runs **before** the switch,
and the record never said that;
the fourth read found the order asserted and not decided.
It is decided now,
the other way,
and the rehearsals part says so where the switch's steps are listed:
the rehearsal is no longer a gate,
and a switch boot that has no rehearsal behind it is what the page expects.

What it costs,
stated because it is the answer's own cost:
a wrong setting in iwd's address configuration or its resolver handoff is found by a boot instead of by a container.
On a machine with no wired interface that boot has no network for the length of the guard's bound,
and it ends on NetworkManager.
The guard is the net that answer relies on,
which is why the way back's own cells are the ones this round ran most.

### Question fifteen, decided: the way back is never started on purpose

**Decided:
nothing on this machine fires the way back to see it work.
It runs when iwd fails,
and not before.**
The owner's answer,
"Never on purpose",
at 2026-11-30T17:37:37-05:00.
Record:
"Four points of the move to iwd alone".

What changed:
the third rehearsal's second arm is withdrawn,
and three places that waited on it are:
the second moment no longer waits for it,
the ranking's "every arm of the third is a boot this machine goes through anyway" is corrected,
and "What no container can fill" no longer names it as the check for the gap between stopping iwd and
NetworkManager claiming the radio.
The return path is shown by the container runs,
which fire it from every state it can be started in,
and by nothing on this machine.

What it gives up,
as the question's own option said:
the first run of the unattended return on the real card and router is the day iwd fails,
on a machine with no wired interface.
The page states that where it meets a reader
("Third rehearsal"),
and does not soften it.

### Question sixteen, decided: a hook marks and a unit refreshes the copies

**Decided:
a file in `/etc/pacman.d/hooks/` writes a marker after a transaction that may have moved the set,
and a systemd path unit starts a refresh that reads the repositories' database and fetches what moved.**
The owner's answer,
"A hook marks,
a unit refreshes (Recommended)",
at 2026-11-30T17:37:37-05:00.
Record:
"Four points of the move to iwd alone".

What changed,
and why it is the largest change this round made after the way back's order:

- the copy step writes the names and versions it made the folder for beside the files,
  in `/var/cache/iwd-alone-way-back/the-set` and `the-versions`;
- five new files are printed in "The second moment":
  the hook,
  the two units,
  the marker writer and the refresh;
- the refresh reads the versions from the repositories' database and not from `pacman --query`,
  which is what the fourth read's finding 15 and its fix 4 are about:
  after the second moment a removed package answers nothing to a query of the installed ones,
  and the two library names answer `libnm-stand-in 1.0-1`,
  which names no package file;
- the second moment installs those five files only after its own removals,
  because a refresh is started by the first transaction of that list and would then meet the database lock
  of the next one (measured in a container,
  where an arm of cell `c4-copies-kept-fresh` wrote a marker
  before a removal and that removal stopped with `error: failed to init transaction (unable to lock database)`;
  the refresh also waits for the lock,
  for a minute).

What it stores for good:
the hook file,
the path unit,
the service,
the two programs,
three files under `/var/lib/iwd-alone/`,
the record beside the copies,
and a network fetch of at most the set's size after an upgrade that moved a name of it.

### Question seventeen, decided: the refresh prepares the way back's transaction at every refresh

**Decided:
the refresh runs `pacman --upgrade --print` over the copies at every refresh,
which resolves dependencies and conflicts and installs nothing,
and writes a line a person is told when that transaction would be refused:
the refresh notifies each logged-in user once,
and the hook's own program prints the standing refusal at the end of every later `pacman` transaction,
which is the adoption the record took with the owner's veto open
("Question seventeen",
and "The fifth gate read of 2026-11-30,
finding by finding",
Fix N).**
The owner's answer,
"A dry run at every refresh (Recommended)",
at 2026-11-30T17:39:50-05:00,
put to the owner under rule `QBP` with the way back's refusal as the reason.
Record:
"Four points of the move to iwd alone".

What changed:
the refresh prints the transaction and compares every name in it against the folder,
and a name that is not a file there is a package a repository would have to serve,
which the way back cannot reach;
the line goes to `/var/lib/iwd-alone/copies-readiness`,
and a refusal is also appended to `/var/lib/iwd-alone/copies-refused`.
Cell `c4-copies-kept-fresh` runs it in both directions and with the link down.

What it does not show,
and the answer's own text said so:
that NetworkManager starts from the copies.
It shows that the transaction pacman would run is one pacman accepts,
which is a different claim and the one the guard's repair depends on.

### The way back to a page that held fewer answers

If a reading of this page wants the fifth draft back,
it is in this branch's history and not on the page:

```sh
# the page the fifth read read, from this branch's own history
git show 637001ae89c6671305a74614e5fa5ba6ceec0828:doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md
```

Each of its findings is answered here against its own line numbers.
Nothing in the fourth draft's part,
the third's,
the second's or the first's is withdrawn by this draft,
except where one of the items above says so and names the newer sentence that stands in its place.

## The fifth gate read of 2026-11-30, finding by finding

A fifth read was made on 2026-11-30,
a second pass by a reader of the same vendor and never an independent review,
of the fifth draft,
and it is now in this repository unchanged
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-30-a-fifth-read.md`):
the reads that came before it lived in scratch that expires,
and a finding this page answers has to be a source a reader can open.
Its verdict on the switch's list was "RUN IT WITH THESE CHANGES":
nothing it found can leave this machine without a network the guard cannot mend,
so nothing blocks the switch;
six things were to be mended before it (A to F),
eight before the second moment (G to N,
of which N was the one choice no recorded answer covered and which the record settled on the same day),
and nine were minor.
It also went back over the fourth read's twenty-one findings
and found two of them made wrongly (Minor 3 and Minor 5),
one not made (Minor 6),
six made in part (Block 1's own numbering,
Fix 3,
4,
5,
6,
10 and 11),
and,
for Fix 4,
5 and 6,
answers in the fourth read's part that claimed changes the page did not show.

Each item below says what the finding claimed,
whether it held,
the source it rests on,
the run that shows it where a container could be made to show it,
and what the page now says.
**Every finding held.**
Where the read offered more than one remedy,
the one taken is named and the other is named as the one not taken;
where this round found the read's own words short of what the code needed,
that is said in the item it belongs to.
A reviewer told to find issues returns issues,
so it is worth saying what was done with them:
each was opened against the script or the run it names before anything was changed,
and the one the read called the switch's decider (Fix A) decided the shape of this whole round.

### The runs this round made, and where each output is

Every one is a cell of
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`,
run by that folder's `arm-c5.sh` in a container of this repository's base image,
sized `--cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10`,
with a real systemd and this machine's package versions,
and each cell's whole output is a file under `the-runs/` whose name begins `c5-`:

- `c5-switch-untouched`:
  the switch's list in its final text,
  run twice from state A,
  with a fingerprint of the two states compared line for line.
- `c5-switch-a-fails`:
  the same list from state A with a step made to fail,
  so that its own undo is what runs.
- `c5-switch-c-fails`:
  the same list from state C,
  a machine iwd carries,
  with a step made to fail,
  so that the undo does nothing to the daemon the next boot needs.
- `c5-switch-guard-state`:
  state E,
  the state the guard leaves,
  with the configuration file the first boot failed on still in place,
  run twice:
  once with the fifth draft's step 10 as the control,
  and once with the step this round prints.
- `c5-second-moment`:
  the second moment's own list,
  whole,
  to its read-back,
  and a second run of it with the copy step made to refuse.
- `c5-way-back-judge`:
  the guard judging a boot with no route,
  and putting NetworkManager back.
- `c5-way-back-stale-lock`,
  `c5-way-back-live-lock`,
  `c5-way-back-gone-folder`:
  the way back's package step over a database lock no process holds,
  over one a process named `pacman` holds,
  and with the copies folder missing under the name a killed refresh leaves.
- `c5-refusal-reaches-the-owner`:
  a refusal that outlives its run,
  a pacman transaction that ends with it,
  and the refresh that mends it.
- `c5-hand-undo`:
  the hand undo from the switched machine,
  twice,
  with a second network's file in iwd's folder.
- `c5-copies-swap`:
  the fifth draft's two renames with a kill between them,
  and the single rename that replaced them.

Three cells an earlier round wrote were run again with this draft's texts,
so that no kept log is of a draft this page no longer prints:
`c4-first-boot-record`,
`c4-way-back-beside-the-stand-in` and `c4-copies-kept-fresh`,
each under its own name in `the-runs/`.

### Fix A, which decides the switch: step 10 kept a file the first boot had failed on

Claim:
step 10 kept any existing `/etc/iwd/main.conf`,
so after a first boot that failed on that file the corrected file was never installed,
the next boot failed the same way,
and the recovery the owner chose
("No,
switch at the next boot",
whose stated consequence is that a wrong setting is found by a boot instead of by a container) did not work.

Held:
**yes,
and it is the finding that decided this round.**
The source is the list's own step 10 as the fifth draft printed it,
against the state the guard leaves:
the guard masks iwd,
starts NetworkManager and removes nothing of iwd's,
so `/etc/iwd/main.conf` is still there in state E,
and with it in place the write never happened.
The earlier read's Fix 3 is the other half of the same line:
a re-run from a machine iwd carries must not put the first boot's file back over the owner's per-network one,
and the test that tells those two states apart is whether iwd is running,
not whether a file exists.

Changed:
the test is `[ "$iwd_running" = active ] && [ -e /etc/iwd/main.conf ]`,
so a machine iwd is not running on has the staged file installed over whatever is there,
which is what makes the owner's recovery work.
Run:
cell `c5-switch-guard-state` builds state E with the file the first boot failed on,
puts the owner's correction in `/root/iwd-alone/main.conf`,
and runs both lists from the same state,
printing step 10 of each beside its result.
The control,
which is the fifth draft's own step 10 restored on top of the final list so that the two runs differ in that
one condition and nothing else,
answers 0 and leaves the failed file in place:
`the corrected file is the one on the machine now: no`.
The final list answers 0 and installs it:
`the corrected file is the one on the machine now: yes`,
and the line the correction added is read back from `/etc/iwd/main.conf`.
What no cell of these runs shows is the other branch,
the one a machine iwd is already running on takes and which keeps the file:
no container of them has a running iwd,
because the container has no radio and the daemon exits.
The check is one run of the list on this machine after a first boot under iwd has held,
where `systemctl is-active iwd.service` answers `active`,
and the cell's own print of step 10 names the condition it read.

Two sentences of the page are corrected with it:
"What the owner types in each state" no longer says a run from a machine iwd carries keeps the file
(as if that were the rule for every re-run),
and step 10's own comment says which state keeps a file and why.

### Fix B: the list's final text had not been run, and four sentences said every list was

Claim:
the switch's list changed in steps 8,
9,
10 and its closing message after the kept runs,
the kept `c3-switch-*` runs are of the fourth draft's list,
none of the three new cells ran the switch,
and four sentences said every list was run from every state.

Held:
**yes.**
The source is `git diff` over the page between the draft whose runs were kept and the draft the read read,
and the four sentences,
one of which was this part's own opening.

Changed:
the switch's final text is run in `c5-switch-untouched` (twice,
from A),
`c5-switch-a-fails` (from A,
with step 9 failing),
`c5-switch-c-fails` (from C,
with step 10 failing) and `c5-switch-guard-state` (from E,
twice);
the second moment's own list is run in `c5-second-moment`,
which is the first time it answers 0 in a container;
the guard and the way back are run in `c5-way-back-judge` and `c4-first-boot-record`;
the reinstall in `c5-way-back-stale-lock` and `c5-way-back-gone-folder`;
the refresh in `c5-refusal-reaches-the-owner` and `c4-copies-kept-fresh`;
and the hand undo in `c5-hand-undo`.
The four sentences now say what was run and what was not,
and "Not run,
and why" names each list that still has no run and why:
the first rehearsal,
which cannot reach its first check,
and the switch itself,
which runs on this machine and nowhere else.

### Fix C: the page never said what its commands ask of the system's service manager

Claim:
`daemon-reload` appeared as a step and never as a request to the system manager,
and nothing on the page said that every `enable`,
`mask`,
`unmask` and `disable` reloads the manager's own configuration.

Held:
**yes.**
The source is `systemctl`'s own manual,
which says `--no-reload` exists precisely because `enable`,
`disable`,
`mask`,
`unmask` and `preset` reload daemon configuration after they change it,
and the lists themselves.

Changed:
a new part of "The switch",
"What the commands ask of the system's service manager",
counts every request each list makes,
names which command makes it,
and says what the account's manager is asked (nothing),
with the reason it is asked nothing:
no package this design installs or removes ships a user unit,
so pacman's `30-systemd-daemon-reload-user.hook` never fires for one of its transactions.

### Fix D: a failed first boot's own record was removed or overwritten by the re-run the failure invites

Claim:
step 3 removed `reverted` and `boots-judged`,
and `first-boot` was written whenever the count read zero,
so a re-run of the list destroyed the only files that say why the first boot failed,
while the journal that says the rest holds one boot on this machine.

Held:
**yes.**
The source is the list's own step 3 and the way back's own writer,
which is tested on the count read before the increment.

Changed:
step 3 moves `first-boot` and `reverted` aside under a name that carries the time instead of removing them,
so no run of the list can destroy a record of a boot that already happened,
and "What the owner types in each state" now opens state E with what to read and copy before anything is run again:
`first-boot`,
`reverted`,
`journalctl --boot --unit=iwd.service`,
`journalctl --boot --unit=iwd-alone-way-back.service`
and `journalctl --boot --dmesg`,
into `/root/iwd-alone/a-failed-boots-record/`.
The reason is the one the read gives:
`first-boot` is what the page offers in place of a baseline boot,
the journal holds one boot,
and a second run of the list would otherwise be the last thing the record of the first ever saw.

### Fix E: the undo's account of itself was wrong in three ways, and the undo could not say it had failed

Claim:
the undo left more than `/etc/resolv.conf`,
it stopped and disabled nothing,
a configured iwd it left behind could be started with `iwctl` on the radio NetworkManager holds,
and all six of its commands ended in `|| true` with nothing reading the result.

Held:
**yes,
all four.**
The source is the undo function in the list.

Changed:
the undo now removes the two files this design wrote for iwd,
but only the ones the run itself created:
`/etc/iwd/main.conf` and the network file the mover recorded,
neither of them if they were there before the run.
It also ends with two readings of its own:
a loud line if `NetworkManager.service` is still masked,
because that machine would boot with no daemon and no guard,
and a line saying not to run `iwctl` while iwd's configuration or its network file is still on the machine.
Run:
`c5-switch-a-fails` shows the undo from A with step 9 failing,
and `c5-switch-c-fails` shows the other branch,
where the undo disables nothing.
What no run shows is the loud line itself:
it needs the undo's own `unmask` of NetworkManager to fail,
and a container will not make a root `systemctl unmask` fail.

### Fix F: the answers to the fourth read claimed changes the page did not show

Claim:
eleven places still carried the text of the defect each fourth-read finding named,
including "stops and disables iwd's two units",
two statements that called an adopted-unasked decision the owner's,
a sentence about what a failure leaves from a step number,
live questions for decisions the record had made,
and a `c2-03` control that the same part said was withdrawn.

Held:
**yes,
and each one is answered where it stands.**
The source is each sentence the read quotes,
opened in the page as the read gives it.

Changed:
each is rewritten as the decided statement the answers part already holds,
or struck;
the fourth read's part now carries a note at its head saying which of its own "Changed" claims the fifth read
found false and where each stands now,
so a reader is not left with two answers that disagree.
The two the read named as misattributions are described as adopted unasked,
with the record's own section,
as the record lists them.

### Fix G: the way back ran `pacman` once with no handling of the database lock

Claim:
after the second moment the way back's only step is `pacman --upgrade` over the copies,
so a `db.lck` left by a crash or a power cut,
or held by the refresh service,
makes it answer 3 and leaves iwd carrying a failed link until a person acts.

Held:
**yes.**
The source is the way back's own package step,
and the page's own record of a first reinstall attempt that answered 3 on a stale lock.

Changed:
the way back waits up to 30 s for the lock before it runs `pacman`,
and removes the lock only when no process named `pacman` is running,
which is pacman's own account of what a stale lock is;
if the lock is still held after the bound it says so and changes nothing,
which leaves iwd running.
`iwd-alone-copies.service` gained `After=iwd-alone-way-back.service`,
so the two are not started in one transaction,
with a comment saying that each side's own bound is the real protection.
Run:
`c5-way-back-stale-lock` removes the lock a crash left and reinstalls NetworkManager from the copies
(`way-back: no pacman process holds /var/lib/pacman/db.lck, so the lock a crash left is removed`,
then `installing networkmanager`,
answer 0);
`c5-way-back-live-lock` meets a lock that a process named `pacman` holds,
waits its bound,
removes nothing,
and answers 3 with the copies untouched.
The second is the control:
without it the first shows only that the lock goes,
not that a lock someone holds is left alone.

### Fix H: the refresh's two renames left no copies folder, and nothing recovered

Claim:
`mv "$copies" ...gone` then `mv ...building "$copies"` are two renames with a gap between them,
a kill or a power loss in that gap leaves no folder where the way back reads,
and neither the way back nor the next refresh looks in either place.

Held:
**yes.**
The source is the two lines of the refresh's third arm,
and the read's own naming of that state as the one the page says must never happen.

Changed,
and this is where the remedy taken is not the one the read ranked first:
the folder is swapped with one rename instead of two.
`mv --exchange --no-target-directory` makes the kernel exchange the two directories in a single `renameat2`,
so there is no moment in which the folder the way back reads does not exist,
which is a stronger answer than restoring the moved-aside folder afterwards.
`--no-target-directory` is not decoration:
without it GNU mv treats an existing folder as a place to move the new one *into*,
which is what the first run of this cell showed as `cannot exchange`.
The repair the read also offered is kept as a second line of defence:
the refresh and the way back each put a moved-aside set back if the folder is missing,
which is what repairs a machine a killed run of the *fifth* draft's refresh left.
Run:
`c5-copies-swap` stages the fifth draft's gap with a `SIGKILL` between the two renames and prints what it
leaves (`the folder the way back reads: MISSING`),
then runs the repair and the way back's own first step over that state,
and then traces the final swap:
```text
# the one system call the swap makes, from c5-copies-swap's strace of it
renameat2(AT_FDCWD, "/var/cache/iwd-alone-way-back.building", AT_FDCWD, "/var/cache/iwd-alone-way-back", RENAME_EXCHANGE) = 0
```
`c5-way-back-gone-folder` runs the way back's package step over a missing folder and shows the set restored
before any `pacman` runs.
What none of them can show is a power cut,
which is the same statement as the one `renameat2` makes for it.

### Fix I: `copies-refused` was emptied at every run

Claim:
the refresh truncated the refusal file at the start of every run,
so the page's "a later successful refresh cannot hide it" was true inside one run and false across runs.

Held:
**yes.**
The source is the truncation line,
and the kept run that showed the within-run case only.

Changed:
nothing empties the file at the start of a run.
A refusal is appended,
with its time,
and the file stands until a refresh finishes ready,
which is what "until its cause is mended" means;
the history of every refusal is in the journal,
which this machine keeps persistently.
The page's sentence now says exactly that,
and the sentence that said a successful refresh cannot hide a refusal is corrected to say what it does:
a successful refresh is what mends the cause,
and it is the only thing that empties the file.
Run:
`c5-refusal-reaches-the-owner` takes a copy out of the folder and the link away,
so the refusal cannot be mended inside the same run;
two refreshes in that state leave two refusals in the file,
and the refresh that follows the repair leaves it empty.

### Fix J: the dry run does not check file conflicts or scriptlets, and the page said the container runs the same hooks

Claim:
`pacman --upgrade --print` stops before file conflicts are checked and runs no scriptlet,
so a transaction the dry run calls ready can still be refused at the commit;
and the sentences that said the container runs "the same version and the same hooks" were wrong,
because this machine has 78 hook files where the container has 7,
including `apparmor.hook`,
which runs on every transaction and which none of the runs prints.

Held:
**yes,
both.**
The source is pacman's own order of work,
which prints the transaction before `checking for file conflicts`,
and the hook files themselves:
77 under `/usr/share/libalpm/hooks` and one under `/etc/pacman.d/hooks`,
measured with `ls | wc --lines`,
against the seven hook lines a container's kept run shows.

Changed:
the dry run is described as what it is,
a dependency and conflict check over the copies,
and not a promise that the commit will be accepted;
the two "same hooks" sentences are corrected;
and "What no container can fill" now names the hooks this machine runs that no container of these runs does,
with what each asks of the system:
`30-systemd-daemon-reload-system.hook` runs `systemctl --system daemon-reload` when a transaction touches
`usr/lib/systemd/system/`,
`dbus-reload.hook` runs `systemctl try-reload-or-restart dbus.service`,
`35-systemd-udev-reload.hook` runs `udevadm control --reload`,
`udevadm trigger -c change` and `udevadm settle`,
and `apparmor.hook` runs `aa-install --install` on every transaction on every package.
The page also says what it can say about that last one without claiming more:
it reads the manual,
which says `aa-install` manages only the files its own manifest records,
reloads AppArmor,
and leaves any other profile in `/etc/apparmor.d` untouched and reported as skipped,
and that `/etc/apparmor.d/iwd` is owned by no package;
what it does to that profile at each of this design's transactions is not run here.

### Fix K: the second moment could not run as written, and nothing said how the files get to `/root/iwd-alone`

Claim:
`/root/iwd-alone/the-copies` and `the-libnm-stand-in` were run by their own paths,
the repository's copies of them are mode 644,
and a file of that mode run by path answers 126 under `set -eu`,
so the list stopped at its second step;
and no sentence said how the page's blocks become files in `/root/iwd-alone`.

Held:
**yes,
both.**
The source is the list's own second and fifth steps,
the mode of the files in the evidence folder (`stat`),
and the absence of an installing command.

Changed:
both are run as `sh /root/iwd-alone/...`,
which needs no mode at all,
and a command is printed that writes every file the page shows into `/root/iwd-alone`:
the extraction script the containers themselves ran,
so the files the owner runs are byte for byte the page's own blocks.
It writes one file nobody reads,
which is the AppArmor profile's path matched through its own first comment;
the page says so where the command stands.
Run:
every cell this round ran the files by that same command's output,
which is `the-designs-files/`.

### Fix L: the hand undo deleted every `*.psk` in `/var/lib/iwd`

Claim:
the undo removed `/var/lib/iwd/*.psk`,
and iwd writes one file for every network it joins,
so a network the owner joined with `iwctl` lost its file with the one this design wrote.

Held:
**yes.**
The source is that line and `iwd.network(5)`'s naming rule.

Changed:
the mover records the one path it wrote,
`/var/lib/iwd-alone/moved-file`,
root's and mode 0600,
holding a path and no secret;
the hand undo removes that file and never a glob.
This is the one deletion in the design whose path is read from a record,
and the reason is stated beside it:
a glob over iwd's own folder takes files this design did not write,
and the record holds exactly what the mover made.
It cannot widen:
the deletion is behind a test that the record is not empty,
and `rm -f ''` removes nothing.
The switch's step 11 reads the same record instead of counting `*.psk` files,
which is the same defect in the other direction:
a count of one would fail on a machine whose owner joined a second network.
Run:
`c5-hand-undo` builds state C with two network files,
the design's own and one for a network joined later,
and shows the undo leaving `another-network.psk` and removing `probe-network.psk`.

### Fix M: the hook's cost was stated as one file written, and it is also a refresh after every transaction

Claim:
the hook triggers on `*`,
so every transaction on every package starts the refresh service,
and the kept run measures about five seconds of CPU and 81 MB for a run that fetched one package;
the page said "the whole cost is one file written".

Held:
**yes.**
The source is the hook's own `Target = *` and the kept run's own
`Consumed 5.304s CPU time over 7.388s wall clock time`.

Changed:
the page says the cost is a file written after every transaction *and* a run of the refresh behind it,
with the measured figure from the container and the note that it is the container's figure,
and says why `Target = *` was chosen over a list of names:
a list of names written in the hook is a second copy of the set that goes stale by itself.

### Fix N: the line was "read", not "seen", which was the read's one open question

Claim:
the record says the refresh writes "a line the owner sees",
and the page wrote a line the owner reads in a file only root can read,
in the journal at normal priority,
and in a failed service.

Held:
**yes,
and it was the read's one question no recorded answer covered.**
The record then took the read's first option
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"How a refused dry run reaches the owner:
taken by the session,
with the owner's veto open"),
unapproved and not final,
with the owner's veto open.

Changed,
as an adoption the project can strike:
the hook's own program,
`mark-copies`,
which runs at the end of every transaction,
prints the standing refusal in pacman's own output,
so every later `pacman` ends with the line until a refresh finishes ready;
and the refresh sends one notification to each logged-in user,
on that user's own session bus,
with the short timeout the CachyOS reboot hook uses when no notification service owns the name,
so an activation that never completes cannot hold the refresh.
Adopted unasked,
veto open,
and the other three of the read's options are unchanged in what they would cost:
this one is struck by removing the print and the notification from two scripts the design already installs,
and the page goes back to the file,
the journal and the failed service.
What it gives up is stated where it stands:
the pacman line is one transaction late,
because the refresh runs after the transaction ends,
and a notification is gone once dismissed and reaches only a logged-in graphical session.
Run:
`c5-refusal-reaches-the-owner` shows the pacman line,
inside pacman's own output,
under `(2/2) Mark the way back's package copies, so iwd-alone-copies.path refreshes them`,
with both standing refusals under it,
and then a refresh that ends ready,
after which the same program prints nothing.
The notification is not shown:
a container has no logged-in session and no notification service,
so that half is read from the script and from the CachyOS hook it copies,
and the check is one refused refresh on this machine with a session logged in.

### Minor 1: the record's "whole package transaction" is written as part of it

The record says the unit "prepares the way back's whole package transaction";
the refresh prepares the copies' transaction and not the removal of the stand-in,
which cannot stop the way back any more.
The page now says "the install half" where the answer is restated,
and says why the removal is not part of it.

### Minor 2: a count that holds something other than digits read as zero, and rewrote the first boot's record

The guard read `boots-judged` as zero when the file held anything that is not digits,
which re-armed a window that had closed and let `first-boot` be written again.
The writer now also tests that the file is not there,
so a corrupt count cannot overwrite a record that already exists.

### Minor 3: with a stale lock the refresh was restarted once a minute instead of failing the path unit

Each failed run lasts the 60 s the lock wait allows,
which is the whole of `StartLimitIntervalSec=1min`,
so two starts never fell inside one window and the path unit never failed.
`StartLimitIntervalSec` is now `10min`,
which is above the wait,
so two attempts inside the window fail the path unit as the page says they do.
The figure and its reason are beside it.

### Minor 4: the comment above the rehearsal command said the container is inside the scope

The container is a scope of its own,
started by the script,
so the comment was not true of the container.
The comment now says what the scope holds (the driver,
the rehearsal's checks and the radios' removal) and that the container is its own.

### Minor 5: the audit read-back printed `0` twice

`grep --count ... || echo 0` prints a zero from `grep` and another from `echo`.
The line now prints one number,
and says which number it is.

### Minor 6: who runs the commands was said in three different ways

The page said "typed as root (the same person who ran the switch)",
"run as root by the session" and "the two root commands are the session's own".
It now says once,
where the commands first appear,
that the session that owns this page runs the lists through `sudo`,
and that the owner types the read-backs.

### Minor 7: the refresh compared the repositories' version with the recorded one, not with the installed one

After `pacman --sync --refresh` without its upgrade the database is ahead of the system,
so the refresh would replace tested copies with untested newer ones,
and the dry run would then resolve against the installed system and could refuse them.
The refresh now refuses,
with its own line,
when a name of the set is installed at a version other than the one the repositories name:
that is the state of a machine between a database refresh and its upgrade,
and nothing is replaced until the upgrade has run.
Not run:
staging a database refresh without its upgrade is not something a container of these runs can be made to do,
and the page says so rather than implying a run.

### Minor 8: the undo was unverified, and a machine it half undid could boot with no daemon

The undo's six commands end in `|| true` and nothing read the result,
and from a failure after step 9 it left a configured iwd that `iwctl` could start.
The undo now ends with the two read-backs Fix E describes.
The second half of the finding,
the same hole after a failure of a re-run's step 5,
6 or 7 from B or G,
is answered by the same two read-backs,
because the branch they run in is the one a re-run from those states takes.

### Minor 9: the Sources paragraph's counts

It said "Eight of the kernel links" and "The eight iwd `src/main.c` and `src/iwd.ap.rst` anchors".
Both counts are now the ones the reference list holds,
counted from that list,
and the paragraph says how:

```sh
grep --count '^\[hwsim-' doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md
grep --count --extended-regexp '^\[iwd-(main|ap)-' doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md
```

### The fourth read's findings, as the fifth read judged them

Six of the fourth read's answers claimed more than the page showed,
one called an adopted-unasked decision the owner's,
one left a question where the record had decided,
and two were made wrongly.
Each is answered here,
and the fourth read's own part carries a note saying so:

- **Block 1** held and is a disclosure,
  with one slip the fifth read named:
  the part called the netgroup defect "the ninth" while the page's own list has it sixth.
  The word is corrected.
- **Fix 3** was made in part:
  step 8's conditional mask was right,
  and step 10's condition was the defect Fix A answers.
- **Fix 4** was made in the design and not in the text:
  the sentence "a copy is good until an update touches one of its dependencies" was said to be in
  "The second moment" and was not,
  and the sentence that stood in its place said the copy step is re-run after every `pacman --sync --sysupgrade`,
  which cannot work after the removal.
  The sentence is now in "The second moment",
  in the form the refresh's own behaviour gives it,
  and the copy step's re-run is gone from it.
- **Fix 5** was made in part:
  the anchor is line 301 everywhere and the evidence README's twenty `Run:` lines are gone,
  and three of the five were not made:
  the `c2-03` claim still stood,
  the copy's sentence still stood,
  and the bus-activation window was still described as step 7 to step 8 only.
  All three are now what the fourth read asked for,
  and the window on a re-run from E,
  which is the case the read named and nothing described,
  is its own paragraph.
- **Fix 6** was made in part:
  the heading is gone and the failure message names the link,
  and "stops and disables iwd's two units",
  the two misattributions,
  the "a failure at or after step 6 leaves A and not B" sentence and the live questions were all still there.
  Each is corrected (Fix E and Fix F above).
- **Fix 10** was made in part:
  the wrapper and its limits were printed,
  and the comment above the command still said the container was inside the scope (Minor 4 above).
- **Fix 11** was made in part:
  three cells were new,
  and four sentences said every list was run (Fix B above).
- **Minor 3** was made wrongly:
  the Sources paragraph's two counts were wrong (Minor 9 above).
- **Minor 5** was made wrongly:
  the second moment's own calls to `the-copies` and `the-libnm-stand-in` were by path (Fix K above).
- **Minor 6** was not made:
  the status line's time was not the clock's,
  and it is now the time of the commit that carries this revision's change (`git log --format=%cI`).

### What this round found that the read did not

Four things came out of the runs rather than out of the read,
and each is mended and named here rather than left for the next reader:

- **the copy step stopped on a library a machine never had.**
  Its own `awk` printed `lib32-libnm` unconditionally,
  and a container of this image,
  or any machine without the 32-bit library,
  answered `error: package 'lib32-libnm' was not found` before anything was removed.
  The name is now printed only where it is installed.
  Cell `c5-second-moment` runs the copy step on a machine without it.
- **the second moment's removal named a package that may not be installed.**
  `pacman --remove --nodeps --nodeps libnm lib32-libnm` stops at a name that is not installed,
  so the removal now names the 32-bit library only where it is there.
  The same cell runs that branch.
- **the refresh read an unset variable.**
  A refusal before a run ever set the variable the exit trap reads,
  under `set -u`,
  so the trap itself failed and the script's own account of the refusal was lost.
  It is initialised with the rest of the state.
- **`mv --exchange` needs `--no-target-directory`**,
  and without it the swap fails with `cannot exchange` and leaves the set as it was.
  The first run of `c5-copies-swap` is what showed it.

## The fourth gate read of 2026-11-30, finding by finding

A fourth read was made on 2026-11-30,
a second pass by a reader of the same vendor and never an independent review,
of the fourth draft.
**A note on this part,
added in the sixth draft.**
The fifth read went back over these twenty-one answers and found six of them made in part,
two made wrongly and one not made,
and,
for Fix 4,
5 and 6,
claims of changes the page did not show.
Each of those is answered in "The fifth gate read of 2026-11-30,
finding by finding",
under "The fourth read's findings,
as the fifth read judged them",
and the answers below are now true or say where the newer part corrects them.
It found the earlier blocking defect mended and listed twenty-one findings:
two that block,
thirteen to fix before the owner is asked,
and six minor.
It is not in this repository and it will not be:
it lived in scratch that expires,
and what it found stands here,
answered,
so nothing a reader needs rests on that document.
Each answer below says what the finding claimed,
whether it held,
what decided it,
and what the page now says.

Sixteen of the twenty-one held in full and five in part
(block 1,
whose script defects hold and whose list I could not extend to a run;
fix 3,
whose first half holds and whose second is read from the same refusal and made unconditional;
fix 11,
which holds and is answered by three new cells that do not walk every state either;
minor 2,
which holds for the earlier cells and is answered for the new ones;
and minor 4,
which holds and whose mend is a sentence rather than a document).
Nothing in it was rejected.
That is worth saying plainly,
because a reviewer told to find issues returns issues:
each one was opened against the source or the run the read named before anything was changed,
and the two it called blocking were the two that changed this round's design.

### Block 1: the first rehearsal cannot reach its first check, and would not show its subject

Claim:
the container script ends at its fourth step,
and would not show its subject if it got further,
for nine sourced reasons;
and the page's account of what the run touches on the host is incomplete.

Held:
**yes,
all nine,
and the ninth defect it names is a property of the topology and not of the script.**
Read again here:
`pacman --query --list iwd` lists no `/usr/bin/iwd`,
so `iwd --version` fails and `set -eu` ends the script;
`--nointeractive` is not in `main_options`
([`src/main.c`, lines 162 to 173][iwd-main-options]);
the script never writes `/etc/iwd/main.conf`,
so `EnableNetworkConfiguration` stays `false`;
an `.ap` file is read only by `AccessPoint.StartProfile`
([`src/iwd.ap.rst`, lines 29 to 31][iwd-ap-startprof]),
which the script never calls;
two `iwd` cannot share one bus name
([`src/main.c`, lines 195 to 200][iwd-main-name]);
the four `/proc` reads and `resolvectl` run outside the station's namespace;
`iw` is not installed in the container;
and the package versions are the mirror's.
The ninth is new and is the one that matters most:
a frame is delivered only between radios of the same namespace's group
(`mac80211_hwsim_tx_frame_no_nl`,
`if (data->netgroup != data2->netgroup) continue;`,
[line 1983][hwsim-netgroup]),
and a radio takes the group of the namespace that asked for it
([line 6101][hwsim-radio-netgroup]),
so the page's "two namespaces,
one radio each,
made where they are used" can never carry a beacon.
I read that line in the clone at the commit the page's kernel links name,
and it is as the read quotes it.

Changed:
the rehearsal part opens by saying it cannot run as it stands,
gives the nine,
and says which of them are mended and which are not;
the topology it describes is one radio made in one namespace and moved into each side,
which is what iwd's own runner does (`tools/run-tests`,
lines 87 to 89);
the anchor for `Created new radio with id %u` is line 301 in all three places;
and the README of `the-first-rehearsal-run-in-a-container/` opens with the same list.
**What is not done:
the script is not corrected and no run of it is shown.**
The rehearsal is the one arm that needs `modprobe mac80211_hwsim` on this machine,
this round may not load a module,
so a corrected script could not be run either;
the page chose to say that plainly rather than to ship a correction nobody could run.

### Block 2: after the second moment, the way back is refused by `pacman`

Claim:
the stand-in is the only provider of `lib32-libnm` after the second moment,
`steam` and `proton-cachyos-slr` stay installed and need it,
a removal with the dependency check on is refused,
so `install_the_copies` returns 3,
the guard takes the marker branch every boot and fails the same way,
and neither the guard nor the hand undo can put NetworkManager back.

Held:
**yes,
and it is now a measured refusal rather than a reasoned one.**
Cell `c4-way-back-beside-the-stand-in` builds the shape in a container:
the copies on disk,
the stand-in installed,
NetworkManager's packages gone,
a package that needs `lib32-libnm` by name installed in `steam`'s place,
and the container's own link down.
The way back the page printed before this round answers 3 with

```text
error: failed to prepare transaction (could not satisfy dependencies)
:: removing libnm-stand-in breaks dependency 'lib32-libnm' required by lib32-consumer
```

and NetworkManager is still absent afterwards.

Changed:
the way back installs the copies first and removes the stand-in after them.
That order is accepted by pacman with the stand-in still installed,
because the copies bring the two real libraries as explicit targets,
and once they are in the removal with the check on is accepted too;
the same cell's second arm answers 0,
`pacman --query` answers for all four packages,
and `pacman --deptest libnm lib32-libnm` answers nothing.
A stand-in that fails to go after the copies are in no longer stops the run:
NetworkManager is back by then,
and a package that provides two names nothing needs is a leftover.
"The two libraries,
and the package that stands in for them",
"The second moment" and the way back's own comment say all of it.

### Fix 1: the guard's first-boot record is written on the second judged boot

Claim:
`judged` is read before the increment and never updated,
so `[ "$judged" -eq 1 ]` is true on the second boot and never on the first,
and a first boot that fails is never judged again.

Held:
**yes,
and it is now a run in both directions.**
Cell `c4-first-boot-record`,
in a container of this machine's versions:
the first judged boot that brings the link writes the record and the second one does not overwrite it;
the first judged boot that brings nothing writes it before it acts,
with `ipv4-default-route wlan0 has no IPv4 default route after 90 s` in the file and `iwd.service` masked afterwards.

Changed:
the test is the count read before the increment,
`[ "$judged" -eq 0 ]`,
with the reason written beside it,
and "The moment" says what the earlier test did to the record the page offers in place of the baseline boot.

### Fix 2: step 9 skipped the mover whenever any network file existed

Claim:
the file is written once and kept,
so a re-run from E or U cannot repair a wrong file or follow a changed passphrase,
and the guard fires again.

Held:
**yes.**
The test was `find /var/lib/iwd -maxdepth 1 -name '*.psk' -print -quit`.

Changed:
the test is whether NetworkManager is running,
which is what the mover actually needs:
`if [ "$(systemctl is-active NetworkManager.service 2>&1)" = active ]` runs the mover,
and otherwise iwd's existing file is kept,
with a line saying so.
From A,
B and E the mover runs and replaces the file;
from C,
I and L it cannot,
and the list says which file it kept.
The switch's own comment says why the old test was wrong.

### Fix 3: re-running the list wrote the first-boot `main.conf` over the owner's per-network one, and the runtime mask refused the page's own restart

Claim:
step 10 is unconditional,
so a re-run from C,
I or L silently reverts `AddressRandomization=network`;
and step 8 runtime-masks the iwd that carries the machine,
so `systemctl restart iwd.service` is refused
until the next boot.

Held:
**the first half yes,
and the second half is read and made unnecessary rather than run.**
The mask's refusal is systemd's:
a masked unit cannot be started,
and `restart` starts it.
I did not run a restart under a runtime mask,
so nothing here rests on that measurement;
what the page does instead is remove the occasion.

Changed:
step 10 keeps an existing `/etc/iwd/main.conf` and says so,
and installing either file is the pair of commands the page prints;
step 8 puts the runtime mask on only when iwd is **not** running,
because a running daemon cannot be started and the mask prevents nothing,
and the read-back at step 11 tests the mask only where step 8 set it.
"What could start iwd between the commands and the reboot" says what that does to the window on a re-run:
it is wider and harmless,
because iwd is already running with both files.

### Fix 4: the copies cannot be refreshed after the second moment

Claim:
the copy step reads `pacman --query`,
which answers nothing for a removed package and `libnm-stand-in 1.0-1` for the two names,
so a re-run of it stops under `set -eu`;
and the page's sentence about a copy being good until an update is not in "The second moment".

Held:
**yes,
and it is the finding that decided question sixteen.**
`pacman --query` was measured in a container after the second moment:
`error: package 'networkmanager' was not found`,
and `libnm 1.0-1` from the stand-in.

Changed:
the refresh reads the versions from the repositories' database,
the copy step writes the names and versions beside the files,
and "The second moment" and question sixteen state what a copy is good for and what keeps it current.

### Fix 5: paragraphs said a change was made that the text did not show

Claim,
five items:
`line 296` in three places against "the anchor is line 301";
the bus-activation window still described as step 7 to step 8;
"a copy is good until an update touches one of its dependencies" said to be in "The second moment" and not there;
`c2-03`'s control still claimed at one place;
the evidence README's twenty `Run: the-runs/<cell>.log` lines,
where no such file exists and a `.log` name would be dropped by the ignore rules.

Held:
**yes,
all five.**
The read checked the anchor against the clone at `d003d0e5`;
I read it again here and `l_info("Created new radio with id %u", radio_id);` is at line 301.

Changed:
the anchor is 301 where it stands and in the reference at the foot of the page;
the bus-activation part says step 7 to step 8 on a first run and what the wider window on a re-run comes to;
the copy's sentence is now in "The second moment" and in question sixteen;
the `c2-03` sentence is withdrawn and the control is shown by the refresh's dry run instead;
and the README's twenty lines are corrected to say what that folder holds and what it does not.

### Fix 6: text left as before the answers, text against the code, and two misattributions

Claim:
eleven places still put a decided choice to the owner,
one names a heading that no longer exists,
three contradict the undo the script has,
and two call an "adopted unasked" decision the owner's.

Held:
**yes,
each one checked against its line.**

Changed:
each is rewritten as a decided statement,
or struck;
`AddressRandomization`'s paragraph no longer says the page puts it to the owner;
the failure paragraphs say what the undo does from the state the list started in,
not from a step number,
and the sentence that said the undo "stops and disables iwd's two units" is corrected,
because the undo disables them and stops nothing;
the passphrase file and the connectivity file are described as adopted unasked,
as the record has them.

### Fix 7: the second moment waited on a rehearsal the record does not decide

Claim:
the second moment waits for "the second arm of the third rehearsal",
and nothing in the record decides that a way back is fired on purpose.

Held:
**yes,
and the owner answered it in the meantime:
"Never on purpose".**

Changed:
the third rehearsal has one arm again;
the second moment waits for the first boot and the week and nothing else;
the ranking no longer says every arm of the third is a boot the machine goes through anyway;
"What no container can fill" no longer names the arm as the check for the gap between stopping iwd and
NetworkManager claiming the radio;
and question fifteen states what "never on purpose" gives up.

### Fix 8: what the stand-in leaves Steam

Claim:
the stand-in's header said "nothing on this machine linked against either library stopped working",
which is not what the owner said ("hasn't been tried");
the page predicted a slower start;
and Steam's own 32-bit client names `libnm.so.0` at load,
so it is expected not to load at all.

Held:
**yes,
and I measured the library line myself.**
`readelf --dynamic ~/.local/share/Steam/ubuntu12_32/steamclient.so` prints `Shared library: [libnm.so.0]`;
`pacman --query --list lib32-libnm` prints `/usr/lib32/libnm.so.0`,
and `pacman --query --info lib32-libnm` lists `steam` and `proton-cachyos-slr` as its requirers;
`find ~/.local/share/Steam -maxdepth 2 -name 'libnm*'` finds nothing;
and the 64-bit `linux64/steamclient.so` names no `libnm`.

Changed:
the stand-in's header says it satisfies pacman and not the loader,
and that Steam is expected not to load;
"What Steam does without the library" leads with the loader and keeps the slower start as the other,
separately sourced,
effect,
with the moment each begins.

### Fix 9: the page's account of what the rehearsal does to the host was incomplete

Claim:
the module load adds a netlink surface any unprivileged namespace can reach and per-namespace state everywhere,
the radios show in the host's sysfs,
rfkill and udev,
and the run leaves `the-run.txt` in the tracked tree.

Held:
**yes for the first two,
and the third is the script's own defect,
named with the others.**

Changed:
"What it asks of the host" lists the three things and what each costs,
with the lines they are read from
([7135 and 7161][hwsim-genl-flags] for the family,
[7243 to 7275][hwsim-net-exit] for the per-namespace state),
and says the window is wider than one device.

### Fix 10: the one command is not the one the repository's rule asks for

Claim:
the page printed `sh .../the-first-rehearsal.sh` bare,
while the README wraps it in a scope with limits;
the driver prints its `rmmod` reminder on one path only and traps no signal;
and the container is a separate scope that outlives a killed driver.

Held:
**yes.**

Changed:
the command is printed as the `systemd-run --user --scope --slice=agent-work.slice` wrapper with its five limits,
with a line saying nothing runs it today;
the driver's own defects are named as the ninth of the list that stands in the way,
because this round did not edit a script it could not run.

### Fix 11: the evidence does not cover the lists as changed

Claim:
the kept runs cover the switch's new list from two states with one failing step and the stand-in's install;
the earlier walk ran against the earlier list and way back and has no kept output;
and no cell runs the second moment,
the copies,
the way back with the stand-in,
or the unit under its limits.

Held:
**yes,
and it is answered in part.**
Three new cells are kept,
each with its whole output,
its container's package set-up and the versions that ran:
`c4-way-back-beside-the-stand-in` (two arms,
one run),
`c4-copies-kept-fresh` (four arms,
one run),
and `c4-first-boot-record` (two arms,
one run).
What is still not covered:
a full walk of the switch's list from every state against the changed list,
the second moment's own list to a zero exit,
and the way back under its unit's `TasksMax=64` and `TimeoutStartSec=360`.
Those are named in "Not run,
and why" with the reason each is open.

### Fix 12: the guard against starting iwd sat as a comment between two lines a paste runs together

Claim:
`systemctl is-active iwd.service`,
then a comment,
then `iwctl ...`,
which a paste into a shell runs as three commands and the third starts iwd.

Held:
**yes.**
The page itself says a bus call for `net.connman.iwd` starts `iwd.service`.

Changed:
the guard is one line,
`[ "$(systemctl is-active iwd.service)" = active ] && iwctl station wlan0 show`,
whose right-hand side never runs when the test fails.

### Fix 13: the read-back for the profile's audit lines asked for the wrong word in the wrong place

Claim:
a profile in complain mode denies nothing,
so its lines read `apparmor="ALLOWED"`;
and this machine's AppArmor writes to `/var/log/audit/audit.log` and not to the kernel log;
so `journalctl --boot --grep='apparmor="DENIED"'` prints nothing whether or not the profile lacks rules.

Held:
**yes.**
This repository's own records say complain mode logs `ALLOWED`
(`doc/troubleshooting/apparmor-complain-mode-leaves-a-null-learning-profile-for-every-new-program-it-starts.md`,
and `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
which is also where the rule that this machine's lines go to the audit log is recorded).

Changed:
the read-back reads `/var/log/audit/audit.log` for every line naming `profile="iwd"`,
counts them by `operation=` and `name=`,
counts the total,
and counts the denials separately,
which is what "the audit lines" in question six needs.
The comment beside it and the word at line 883 of the earlier draft say the same as the command now does.

### Minor 1: the failure message named the wrong daemon

Claim:
"iwd was enabled and NetworkManager masked before this list ran,
so iwd is the daemon carrying this machine" is false in state B and in state G after step 7,
where NetworkManager is the running daemon;
the decision to change nothing is right.

Held:
**yes.**
The test is the enablement link,
which decides the next boot,
and not the running daemon.

Changed:
the message says "iwd was enabled for the next boot and NetworkManager was masked before this list ran,
so the next boot is iwd's whichever daemon is running now".

### Minor 2: the kept logs hold the cell's output and not the container's set-up

Claim:
`c3-container-setup.sh`'s output went to the driver's terminal,
so the five kept logs do not say which `iwd` and `ell` ran;
and the `awk` run,
the `curl --head` size and the sizes are not kept.

Held:
**yes for the five earlier logs,
and the three new ones answer it.**
`arm-c4.sh` prints the package set-up inside each cell's kept log,
so `the-runs/c4-*.txt` each hold the mirror list fix and `pacman --query iwd networkmanager ell`.
The earlier five are left as they are and the README says what they hold and what they do not.

Changed:
the driver,
and the README's own account of what a kept run is.

### Minor 3: the Sources paragraph described the kernel links wrongly

Claim:
it says "the two `mac80211_hwsim` links point at `torvalds/linux` tag `v7.3`",
and there are five links,
all to commit `c03c1a14507d`.

Held:
**yes.**
Counted in the page's reference list.

Changed:
the paragraph says how many there are and that all of them name a commit and no tag,
with the reason the tag was not fetched.

### Minor 4: citations of the third read by number, while the page says that read is not in the repository

Claim:
"the third gate read's finding N" appears three times,
and the page says the read "is not in this repository and it will not be",
so the citation cannot be followed.

Held:
**yes.**
The numbers are not wrong;
the pointing is.

Changed:
the part that answers that read by number says that a citation of one of its findings means a finding of
that part of this page,
and the one place that cited it outside that part now names the part.

### Minor 5: the second moment's scripts are run by path and the page installs only the first moment's files

Claim:
`/root/iwd-alone/the-copies` and `the-second-moment` are printed as paths to run,
and the switch's step 1 installs and `chmod`s only the first moment's files,
so the cells had to `chmod` them.

Held:
**yes.**
No step of the design sets their mode.

Changed:
the page says `sh /root/iwd-alone/the-copies` and `sh /root/iwd-alone/the-second-moment`,
which needs no mode at all,
and the two places that said "run list 6,
`the-second-moment`" say the same.

### Minor 6: the status line's time was not the clock's

Claim:
"Status at 2026-11-30T15:43:07-05:00" while the runs the page relies on are stamped later.

Held:
**yes.**

Changed:
the status line is the time this round's revision was written,
read with `date --iso-8601=seconds`.

## The third gate read of 2026-11-30, finding by finding

A third read was made on 2026-11-30,
a second pass by a reader of the same vendor and never an independent review,
of the third draft.
It listed twenty-four findings:
one that blocked the design,
fourteen to mend before the owner is asked,
and nine minor.
It is not in this repository and it will not be:
it lived in scratch that expires,
and what it found stands here,
answered,
so nothing a reader needs rests on that document.
Each answer below says what the finding claimed,
whether it held,
what decided it,
and what the page now says.
Where another part of this page says "the third read's finding N",
or "the third gate read's finding N",
it means finding N of this part and not a document a reader has to go and find.

The count of what held:
**all twenty-four held**,
twenty-two in full and two in part
(finding 6,
whose statement that the module load stores nothing is false,
and minor 1,
which the page's own file confirmed).
That is worth saying plainly,
because a reviewer told to find issues returns issues:
each one was checked against the source or the command the read named before anything was changed,
and the four that the code or the runs changed shape of are marked below.

### Finding 1, which blocked the design: the switch's undo is not state-aware

Claim:
`on_failure` runs for a failure at any step and disables `iwd.service`,
its waiter and the guard's timer,
so a failure on a machine iwd is carrying leaves no daemon and no guard,
or puts the next boot on NetworkManager;
and from the state where iwd carries,
the list cannot even reach its decisive step,
because step 9 runs the mover and `nmcli` needs NetworkManager running.

Held:
**yes,
both halves.**

Decided by:
the script and NetworkManager's own source,
then by a run.
The source:
`nmcli`'s command table gives `connection show` the `needs_nm_running` flag
(NetworkManager 1.58.1,
`src/nmcli/connections.c` line 10385,
the last two fields of the row being `needs_client` and `needs_nm_running` from `src/nmcli/nmcli.h` lines 242 to 247),
which `src/nmcli/common.c` lines 1435 to 1440 turn into `Error: NetworkManager is not running.` and exit status 8.
The run:
cells `c3-switch-c-fails-before` and `c3-switch-i-fails-before` run the list this draft replaces
from the state iwd carries and from the state after the second moment,
with `/etc/iwd` made a regular file so a step fails,
and with the **real** `nmcli` (this design's containers install NetworkManager and do not run it,
and there is no stand-in `nmcli` in these two cells).
In the state-iwd-carries cell the old list never reaches step 10:
step 9 runs the mover,
the real `nmcli` answers `Error: NetworkManager is not running.` with status 8,
the mover refuses with `expected exactly one Wi-Fi connection in NetworkManager's store`,
and the undo disables iwd,
its waiter and the timer and unmasks NetworkManager's units.
Both cells' whole output is in `the-runs/`.

Changed:
`on_failure` reads the state the list started in and disables nothing when iwd was enabled for the next boot
and NetworkManager masked;
step 9 skips the mover when iwd already has its network file,
which is what makes the list runnable again from the state the guard's window leaves;
cells `c3-switch-c-fails` and `c3-switch-i-fails` run the mended list from the same two states with the same
failing step and end with iwd's enablement link,
its waiter and the timer exactly as they were;
"Every command in order",
the script's own header,
"The states,
the lists and how each list ends" (invariant 4 and the failure paragraphs),
and question nine's re-arm all say this.

One thing the run found that the finding did not:
the test for "iwd is carrying" cannot be `systemctl is-enabled iwd.service`,
because after the list's own step 8 that command answers `masked-runtime` while the enablement link that
decides the next boot is still there.
The first of the mended cells' two runs read itself that way and undid everything;
the test is the link at `/etc/systemd/system/multi-user.target.wants/iwd.service`,
which is what step 11 reads too.

### Finding 2: no run output is in the repository, and the page said it was

Claim:
the page said each cell's whole output was in `the-runs/`,
no such folder exists,
and `git check-ignore --verbose` names `.gitignore:130:*.log` for the path the README gives,
so nothing could have been committed there.

Held:
**yes.**

Decided by:
`find` over the evidence folder and `git check-ignore --verbose`,
both repeated here:
the folder holds no `the-runs/`,
and a `.txt` name under it is not ignored while a `.log` name is.

Changed:
this draft's five runs keep their whole output in `the-runs/`,
as `.txt`,
and "Which of their outputs a reader can open" says which readings rest on a capture and which on the
earlier draft's scripts and README.
Every sentence that said the earlier cells' output was kept is corrected or withdrawn,
and the second moment's read-back is stated as never having run to a zero exit.

### Finding 3: a control was claimed twice and denied once

Claim:
two places said the missing-copy control was run in cell `c2-03`,
one said it was not,
the README says the same as the "not",
and `c2-10` holds no control.

Held:
**yes.**

Decided by:
the three passages and the cell's script.

Changed:
both claims are withdrawn,
the page says the control was never run and why its state could not be reached,
and what would make the reinstall a measurement is written down instead.
A control the page does not have is not claimed.

### Finding 4: the copy set on this machine is six files, not five

Claim:
the page's own `awk` over `pacman --query --info` prints six names,
not five,
because `modemmanager` is explicitly installed and its only requirer goes with `plasma-nm`,
so `mobile-broadband-provider-info` is in the set;
and "It goes one level deep and not further" describes code that walks the whole closure.

Held:
**yes,
both parts.**

Decided by:
the page's own `awk`,
run read-only over this machine's `pacman --query --info` at 2026-11-30T15:49-05:00:
six names before the libraries were added to the removal,
and eight after.
The sizes are 4231256,
3015783,
953191,
475405,
20552 (fetched),
107340,
118638 and 65893 bytes,
8,988,058 bytes in total.

Changed:
the count,
the sizes,
the total and the over-inclusion are in "The second moment";
"one level deep" is replaced by the two fixed points the `awk` actually has;
and the eight-file set is in the answers to questions four and seven.

### Finding 5: the "both daemons enabled" boot was said never to happen

Claim:
the way back enables NetworkManager before it disables iwd,
so a power cut between the two leaves both enabled with the marker present,
and the page said the design's order never produces that state.

Held:
**yes.**

Decided by:
the way back's own order and the guard's marker branch.

Changed:
the page says the window exists,
how wide it is (about one command),
what recovers it (the guard's marker branch,
thirty seconds into the next boot),
and why the order is that way (the fallback needs NetworkManager enabled before iwd is stopped).
The `way-back` script's own branch-3 comment says the same,
and "What no container can fill" no longer claims the state never occurs.

### Finding 6: the module load adds a device named `hwsim0` to the host

Claim:
`mac80211_hwsim` registers a monitor interface at module load whatever the radio count is,
so `modprobe mac80211_hwsim radios=0` leaves a network device named `hwsim0` on this machine until `rmmod`,
and the question twelve text said the rehearsal stores nothing on the machine.

Held:
**yes**,
and the page's "nothing else about the host is touched" was false.

Decided by:
the kernel file the page already cites,
`drivers/net/wireless/virtual/mac80211_hwsim_main.c`:
the registration is after the radio loop and reads the count nowhere
(`hwsim_mon = alloc_netdev(0, "hwsim%d", ...)` and `register_netdevice(hwsim_mon)`).
This draft did not re-download the file to re-read those two lines;
it read them in the third read's account,
which quotes the file at the commit the page's own links name,
and it says so here rather than implying a fresh read.

Changed:
"First rehearsal" states the device,
its name and its lifetime;
question twelve's answer states it;
and whether any host program reacts to a device named `hwsim0` is an open item,
because nothing looked.

### Finding 7: a command in "What the owner types in each state" can start iwd

Claim:
`iwctl station wlan0 show` is not safe in any state,
because a call asks the system bus for `net.connman.iwd`,
whose bus-activation file names `iwd.service`,
and this machine's `iwd.service` is neither masked nor enabled,
so the call starts it on the live radio.

Held:
**yes.**

Decided by:
`/usr/share/dbus-1/system-services/net.connman.iwd.service` on this machine,
read here:
`Exec=/bin/false`,
`SystemdService=iwd.service`;
and `ls -l /etc/systemd/system/iwd.service` answering that there is no mask link,
with no `*.wants/iwd.service` link either,
so the unit is neither masked nor enabled.
Nothing ran `iwctl`,
because running it here would start iwd.

Changed:
the part's "safe to run in any state" is gone,
the `iwctl` line is guarded by `systemctl is-active iwd.service` and the page says what the guard is for,
and the state recognition that used command 2 now reads the `is-active` line.

### Finding 8: question three's `disabled` option named the wrong audience

Claim:
under NetworkManager here the access point already sees the card's permanent address,
so what `disabled` gives up is the hiding inside the IPv6 address and not the hiding from the access point,
and `once` was described as changing the address at every reconnect.

Held:
**yes,
both.**

Decided by:
`nmcli --get-values 802-11-wireless.cloned-mac-address connection show <the connection>` answering an empty
value (printed as a length of zero,
never as the name),
no `cloned-mac` in any of the three NetworkManager configuration places,
`NetworkManager.conf(5)`'s "If left unspecified,
it defaults to \"preserve\"",
and `man iwd.config`'s "a single time when iwd starts or when the hardware is detected for the first time".

Changed:
the answer to question three states the corrected audience and the corrected `once`,
and "The address formed from the hardware address" no longer contradicts itself.

### Finding 9: question ten offered the wrong alternative and bundled two decisions

Claim:
its options mixed the test with the bound,
so "IPv4 or IPv6 within 90 s" and "both families" were unreachable;
the middle adjacent-pair reason compared two options that differ in two things;
the thirty-second timer was a decision hidden in an option's text;
and the alternative that fits this owner,
a boot with IPv4 and no IPv6,
was missing.

Held:
**yes,
every part.**

Decided by:
reading the options as a reader who has not read the page,
and `QSP`'s rule that separable decisions are not bundled.

Changed:
question ten is answered,
the test and the figures are separated,
the 90 s bound and the 30 s timer are stated as the page's figures and not as choices,
and the alternative (both families must have a route) is stated with its cost.

### Finding 10: question thirteen's second option cannot happen

Claim:
the option promised "the next boot is on iwd alone again with nobody touching the machine",
and the guard's branch 3 stops iwd and ends on NetworkManager,
so the next boot is on NetworkManager.

Held:
**yes.**

Decided by:
the guard's branch 3 and the page's own account of it.

Changed:
question thirteen is answered as today's behaviour,
and what the second option would take is stated instead of offered:
NetworkManager masked again after the boot it carries,
iwd left enabled,
and branch 3 rewritten.

### Finding 11: question five's delete option promised a way back the design does not have

Claim:
the way back has no step that writes a connection,
so deleting NetworkManager's file would leave the unattended way back with no saved Wi-Fi connection.

Held:
**yes.**
`grep -c 'nmcli\|system-connections\|nmconnection'` over the way back's script in the evidence folder answers 0.

Changed:
question five is answered as keeping the file,
and the delete option is withdrawn with that reason.

### Finding 12: question one's second option described something that does not happen, and the step numbers were stale

Claim:
`/etc/resolv.conf` "is left as `resolvconf` writes it,
which on this machine means a link to `/usr/sbin/resolvconf`'s target",
and `resolvectl` writes no `/etc/resolv.conf`;
and the option texts named step 2 and step 3 for commands that are not those steps.

Held:
**yes.**
`ls -l /usr/sbin/resolvconf` answers `-> resolvectl`.

Changed:
question one is answered as `systemd`,
the `resolvconf` value is described by what it runs and not by a file it does not write,
and the option texts that named step numbers by number are gone with the questions.

### Finding 13: questions two and eleven offered dominated or bundled options

Claim:
the drop-ins option gives what "nothing stands behind the target" gives with four more files,
and "nothing" was not offered;
and question eleven mixed whether to take a baseline with when.

Held:
**yes,
both.**

Decided by:
reading both option sets against the design's own text.

Changed:
question two is answered as the new waiter,
and the drop-in set is stated as dominated rather than offered;
question eleven is answered as "no baseline boot,
the next boot is the switch's",
and the three options are gone with the question.

### Finding 14: owner-facing text carried page-internal references

Claim:
the questions told the owner the history of the drafts,
named "the second gate read's finding 1",
numbered the rehearsals without defining them,
and pointed at tables by their section names.

Held:
**yes.**

Changed:
this part is answered items and not questions put to a reader who has not read the page,
and each item names the record's own section rather than a finding of a read.

### Finding 15: the offline copies are pinned to one day on a rolling system

Claim:
`pacman` lists bare names in `Depends On`,
so an old copy of NetworkManager installs onto a system whose libraries have moved,
and the daemon may then fail to start,
with the fallback putting iwd back but mending nothing.

Held:
**yes.**
`pacman --query --info networkmanager` on this machine lists `audit  bash  curl  glib2 ...` with no `.so=` entries.

Changed:
what a copy is good for is stated in "The second moment":
a copy is good until an update touches one of its dependencies,
and the copy step is re-run after every `pacman --sync --sysupgrade`,
which is one command and fetches nothing when nothing moved.
The way back's own behaviour with a copy that will not start is the one the page already describes:
it puts iwd back,
masks NetworkManager again and exits 4,
so the machine keeps a daemon and loses nothing.

### Finding 16 (minor 1): a doubled line in the timer unit

Held:
**yes.**
The header line appeared twice,
in the page and in the evidence copy.

Changed:
once,
in both,
and the page's block is the evidence file byte for byte.

### Finding 17 (minor 2): one source anchor was five lines off

Claim:
`Created new radio with id %u` is at `tools/hwsim.c` line 301 at commit `d003d0e5`,
not 296.

Held:
**yes**,
on the read's own clone.

Decided by:
the read's read of the clone at that commit.
This draft did not fetch the clone again,
so the anchor is marked as read by the third read and not by this one,
which is weaker than the other anchors and says so.

Changed:
the anchor is line 301,
in the text and in the reference at the foot of the page.

### Finding 18 (minor 3): the `plasma-desktop` elaboration had no source

Claim:
`pacman --query --info plasma-desktop` names no network panel,
so "the desktop's own system monitor loses the network panel" is unsourced.

Held:
**yes.**

Decided by:
`pacman --query --info plasma-desktop` on this machine:
its `Optional Deps` names `bluedevil` and not `plasma-nm`,
and `plasma-nm`'s own metadata says `Optional For: plasma-desktop`.

Changed:
the claim is the sourced one:
the applet and the Network Settings page go,
the desktop runs without them,
and no panel of the system monitor is claimed.

### Finding 19 (minor 4): the bus-activation window is wider in a re-run

Claim:
in a re-run from E,
iwd's persistent mask comes off at step 4 and the runtime mask goes on at step 8,
and `main.conf` and the network file are already there,
so a bus call in that window starts a configured iwd while NetworkManager holds the radio.

Held:
**yes.**

Changed:
"What could start iwd between the commands and the reboot" says the window is step 7 to step 8 on the first
run and step 4 to step 8 on a re-run,
that a bus call in the second window starts a configured iwd,
and that the list's own runtime mask closes it as soon as it runs,
with the mask being what the step is for.

### Finding 20 (minor 5): the README said "the boot started iwd"

Claim:
the cell's remark says the boot started iwd with no configuration,
while the same README says iwd never runs in a container.

Held:
**yes.**
What ran is the unit,
which fails with no radio.

Changed:
the README says the boot started the unit and that iwd itself never runs;
the page's own cells' wording already said it.

### Finding 21 (minor 6): question nine's third option had no mechanism, and "five years" had no source

Held:
**yes.**

Changed:
the option is withdrawn with the mechanism it would need (a very large `armed_boots` and a command that disarms it),
and the example says "months later" instead of a horizon nothing measured.

### Finding 22 (minor 7): "the way back" was used in two senses

Claim:
question three's second part called the first `main.conf` again "the way back",
which is the defined term for what the guard does.

Held:
**yes.**

Changed:
the answer to question three's second part says "the first file again and one more restart",
and the way back keeps its one meaning.

### Finding 23 (minor 8): the guard's reinstall under its own unit limits was never run

Claim:
the unit sets `TasksMax=64` and `TimeoutStartSec=360`,
and the cells that reinstalled ran the script from a shell,
so the package step under the unit's own limits is not shown.

Held:
**yes.**

Changed:
nothing in the unit,
and the page says it in "Not run,
and why":
the reinstall ran from a shell and not under the timer's own unit,
and the check that would show it is one way back fired by a boot with the packages gone.

### Finding 24 (minor 9): question six's example was an inference

Claim:
what ell does when its `addr_gen_mode` write is refused was never run.

Held:
**yes.**

Changed:
the answer to question six marks it as an inference and names the run that would settle it
(the first rehearsal under an enforcing profile).

## The second gate read of 2026-11-30, finding by finding

A second read of the second draft was made on 2026-11-30
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`).
It labels itself a second-pass read,
unapproved and not final,
and it listed twenty-one findings,
one of which it said blocked a yes and twelve of which it said should be fixed before the owner is asked.
This part answers each in its order:
what it claimed,
whether it held,
what decided it,
and what changed.
Seven of the twenty-one I answer differently from the read,
and each of those says why.

What the read is worth saying plainly:
the one it said blocked a yes was right,
and the property behind it was never checked before.
Three of its findings were the same defect in three places,
and the answer to all three is the walk in "The states,
the lists and how each list ends",
which is now the page's proof rather than an argument.

Every claim below that says "run" names a cell in the evidence folder
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`.

### Finding 1, which blocked a yes: the command list cannot be run again after a way back

Claim:
after the way back fires it leaves `iwd.service` masked,
and the switch's list masks NetworkManager and then runs `systemctl enable iwd.service`,
which systemd refuses for a masked unit,
so `set -eu` ends the list with NetworkManager masked,
iwd masked and no guard,
one reboot from no network;
and the same list makes its damaging change before the ones that can fail.

Held:
**yes,
both halves.**
The refusal is systemd's own
(`install_info_may_process` returns `-ERFKILL`,
systemd v262.2 `src/shared/install.c` lines 1176 to 1180),
and the read's own run reproduces it.

Decided by:
run.
Cell `c1-02` runs the switch,
runs the guard with no link so that the way back fires,
and then runs the switch again:
the earlier list stops there with `Failed to enable unit: Unit /etc/systemd/system/iwd.service is masked`,
and the revised list returns 0 and ends in the switched state.
The mechanism of the fix is one line the read named:
`systemctl unmask iwd.service`,
plus a second it did not,
`systemctl unmask --runtime iwd.service`,
which the list's own earlier run needs (measured:
`enable` is refused for a runtime mask too,
and `unmask --runtime` succeeds whether a mask is there or not).
For the second half,
the list now arms the guard (step 5) before it masks NetworkManager (step 6),
and each of its interruption points was run (cells `c1-03` to `c1-09`):
every one ends in a state from which the guard puts NetworkManager back,
and none ends with no daemon and no guard.

Changed:
the whole list,
"Every command in order" (the order and its reasons),
"What could start iwd between the commands and the reboot",
"How it works" (the state machine),
the new section "The states,
the lists and how each list ends",
and question nine,
whose claim that the count "is reset by re-running the switch's commands" now rests on a run.

### Finding 2: the hand undo stops iwd and then finds no NetworkManager

Claim:
the way back's first step is the reinstall from the kept copies,
the hand undo has no such step,
so after the second moment it disables and stops iwd,
fails to enable NetworkManager,
masks iwd and disables the guard,
and that is the only documented route once the window has closed.

Held:
**yes.**
The read's own `t8` log shows it on a container:
`Failed to enable unit: Unit NetworkManager.service does not exist`,
`Removed '/etc/systemd/system/multi-user.target.wants/iwd.service'`,
`Failed to start NetworkManager.service: Unit NetworkManager.service not found.`

Decided by:
run,
and by removing the list that could disagree with it.
The hand undo is now the way back with `--force` and then the removals,
so there is one implementation of the return path and not two,
and the reinstall is its first step (cell `c2-02`,
where the packages are gone and the network is down).
Its second run does nothing to the machine,
because the way back's script is gone and its first step says so
(cell `c1-15`).

Changed:
"Undoing the move by hand later",
which is now a list that runs `/usr/local/lib/iwd-alone/way-back --force`
and then removes files,
and the way back,
which takes the word `--force`.

### Finding 3: the offline reinstall breaks at an orphan clean-up, and the library sentence has no basis

Claim:
`libndp`,
`libnewt` and `libteam` are installed only for networkmanager,
so after stage two they are orphans and a `pacman -Qdtq` clean-up removes them;
the machine's cache holds `libndp` only at `1.9-1.1` while `1.9-1.2` is installed;
and "a reinstall from it therefore brings the fixed library in as its own dependency" rests on nothing,
because `pacman --upgrade` does not install a dependency that is already installed.

Held:
**yes,
every part.**
Measured on this machine:
`pacman --query --info libndp` says `Required By: networkmanager`,
`ls /var/cache/pacman/pkg` holds `libndp-1.9-1.1` and not `1.9-1.2`,
and `pacman --query libndp` says `1.9-1.2`.

Decided by:
run,
in cells `c2-01` and `c2-02`.
The copy step now works out its list instead of taking one from the page:
`pacman --query --info networkmanager wpa_supplicant` gives the dependencies and
`pacman --query --unrequired --deps --quiet` gives the ones nothing else requires,
which on this machine is the three the read named,
and it fetches the installed `libndp` when the cache does not hold it.
Then stage one,
stage two,
the orphan clean-up of the three,
the container's own link down,
and `way-back --packages-only`:
it installed every file from the copies and returned 0.
The control that a missing copy makes the same command fail was written and never reached its state,
so this page does not claim it
(see "The second moment" and this section's own finding 3).

Changed:
"The second moment" (the computed list,
the withdrawn sentences,
the run and its control),
two new lists (`the-second-moment` and `the-copies`),
the way back's package step (it installs the whole folder,
so a file added later needs no edit),
and "The library fix installed on 2026-11-29",
where the unsupported sentence is withdrawn.

### Finding 4: an interrupted way back goes unrecognised at boot, and the waiter starts the disabled iwd

Claim,
in three parts:
the script decides "NetworkManager carries the link" from `is-active` plus a route at the instant it runs,
and at thirty seconds into a boot this machine has no route yet,
so an interrupted way back is misread;
the waiter `Wants=iwd.service`,
so a boot after an interrupted way back starts both daemons;
and the "iwd still enabled" branch misreads a half reverted machine,
because `systemctl mask` never removes the enablement links,
so after the way back's `unmask` NetworkManager is enabled again while iwd is still enabled.

Held:
**yes on the first two,
and the third is why the branch is gone.**
The timing is the read's measurement and this page's own:
NetworkManager active at 22.49 s and online at 40.69 s.

Decided by:
source and run.
The script no longer asks about a route to decide what the boot is:
it reads the two units' kinds,
which `systemctl is-enabled` answers,
and one marker file.
The marker is written before the first step that takes anything away and cleared when a run completes,
so an interrupted way back is recognised whatever the routes are doing (cell `c1-14` finishes it at once) and
the misread the read describes cannot happen (cell `c1-11`:
NetworkManager unmasked with iwd enabled ends on NetworkManager,
iwd stopped and its waiter disabled).
The waiter's `Wants=iwd.service` is gone,
and starting only the waiter no longer starts iwd (cell `c1-18`).

Changed:
the way back (the four answers and the marker),
the waiter's unit,
"How it works" (rewritten),
and the state F row of the new table.

### Finding 5: the list's own read-back aborts the list

Claim:
step 7's `systemctl status` of four units exits 3 when any of them is inactive,
which at that point all of them are,
so `set -e` ends the list before the `is-enabled` loops and the link tests,
and a session that reads `rc=3` cannot tell that from a real failure.

Held:
**yes.**
The read's `t1` and `t1b` show `list rc=3`,
and `rc=3` for every arrangement of active and inactive units it tried.

Decided by:
run and by removing the command.
Step 11 uses `systemctl is-enabled` for each unit,
two link tests for `iwd.service` (whose `is-enabled` reports only the runtime mask),
a test that `main.conf` exists,
that `/etc/resolv.conf` is the stub link,
and a name-free test that iwd has exactly one network file,
owned by root,
mode 0600.
Cell `c1-01` returns 0 from a clean run and from a second run.

Changed:
step 11 of the list,
and the prose that said each step reads its result back.

### Finding 6: the rehearsal differs from the machine in ways that bear on its results

Claim,
in six parts:
iwd never ran in any state;
state H's unit is a regular file in `/etc/systemd/system` that the switch's masking cannot mask,
and NetworkManager was never masked in it;
states A and B had the machine's enablement links removed first;
the route was in place when the guard started,
and the timer never fired;
the `wpa_supplicant` package file is not the machine's (3087219 bytes against the cache's 3015783);
and the device and the carrier are fixtures.

Held:
**yes for the first,
the fourth and the sixth,
and partly for the second,
third and fifth.**
The `wpa_supplicant` file the read compared was a file a container had downloaded in 2026-11-30's first revision's run,
not this machine's;
the version string is the same either way,
and the page's "the same two" was a claim about bytes that the page should not have made.

Decided by:
run and by rebuilding what could be rebuilt.
The new runs never claim iwd ran:
the page says so in the table's "What no container can fill" and in the evidence folder,
and no cell's ending rests on iwd starting.
State K (the read's H) is now built the way the machine builds it:
the design's own file is not touched,
NetworkManager's own unit stays in `/usr/lib/systemd/system`,
and the start is made to fail by a drop-in whose `ExecStart` is `/bin/false`,
with the daemon stopped first
so the guard meets a daemon that is not running (cell `c1-16`).
Every state whose link fails starts with no route and no carrier,
and every boot cell is a real boot of the container's own systemd,
so the timer fires and `/run` is emptied (cells `c1-03` to `c1-09`,
`c1-12b`,
`c1-17b`,
`c2-05b`).
The enablement links are the machine's three,
created by `systemctl enable` in the container,
and the cells that mask NetworkManager leave them in place,
which is what the machine does.

Changed:
the page's own account of what the container runs (the renamed part of this section),
the evidence folder (new runs,
the fixture recipe and its limits),
and "The rehearsal of the way back,
run in a container on 2026-11-30",
which is now a summary of the new folder with its limits stated.

### Finding 7: the evidence record is not what the page and README say it is

Claim:
the page says the runs' "whole output" is in the folder and the folder holds no `.log` at all;
the unit files,
`main.conf` and the mover that were installed are not kept;
the page says "seven states" in four places and eight in another;
and the README reports a counter file absent in one run and present in another with no explanation.

Held:
**yes,
every part.**
The first revision's runs were reported from a README of excerpts and their logs were never kept.

Decided by:
`ls` of that folder,
and the count of its state scripts:
eight.

Changed:
the third draft's evidence folder kept every cell's script and the design's own files,
and no cell's output (this draft's runs are the first whose output is kept,
and "Which of their outputs a reader can open" says which);
the old folder's README is now titled as the record of the *first revision's* runs and says that its quoted
output is excerpts and that its logs were not kept;
the page says eight states in one place and points at the folder for the rest;
and the counter-file question is answered:
`systemctl show --property=Result` answers `success` even for a unit that never ran,
which is what made one report read absent and another present,
and no run of this revision waits on `Result` (the cells wait on an invocation id).

### Finding 8: the network's name is still printed, and the mover has no trap

Claim:
the mover no longer prints the name,
but the list that runs it does,
because iwd's file is named for the network,
and the read's own run printed it;
and the temporary file holding the passphrase stays behind if `mv` fails,
so the fix is a literal name removed at the next run and not a trap.

Held:
**yes,
both.**

Decided by:
reading the two listings the page printed,
and `iwd.network(5)` NAMING,
which the page already quoted:
the file is named for the network.

Changed:
both listings are gone.
The switch's read-back tests the file by count and by mode and owner
(`find /var/lib/iwd -maxdepth 1 -name '*.psk' -printf '%m %u\n'`,
which prints neither the name nor a value),
the hand undo removes it with a glob that prints nothing,
and the mover has `trap 'rm -f /var/lib/iwd/.move-secret.tmp' EXIT`.
The mover's output is what a reader of that cell would see,
and no name is in it
(no output of that cell was kept,
as "Which of their outputs a reader can open" says).

### Finding 9: the ranking contradicts its own reasons

Claim:
the list under "The ranking" reads as an order,
the reasons give first over third and third over second,
and the page's answer to the first read only relabelled the list.

Held:
**yes.**
The list's names were never an order,
and the paragraph's reasons were.

Decided by:
reading the paragraph against the list,
which is all this needs.

Changed:
"The ranking" states the order once,
first,
third,
second,
and gives the reason for each adjacent pair.

### Finding 10: three source anchors do not match, and the recipe rests on the wrong path

Claim,
from iwd 3.12 `tools/hwsim.c` at `d003d0e5`:
line 1960 is the D-Bus method's registration and not the command-line create path;
line 1956 is a closing brace,
and `HWSIM_ATTR_NO_VIF` is at 1936 and 3043;
line 1909 is `strlen(name) + 1, name);` and `HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` is at 1905;
`HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` is set only in the D-Bus `radio_manager_create`,
so `hwsim --create` leaves its radio until `hwsim --destroy <id>` or the module is removed;
and the kernel answers the page's open question:
`HWSIM_CMD_NEW_RADIO` carries `GENL_UNS_ADMIN_PERM` and the family has `.netnsok = true`.

Held:
**yes,
every part.**
I read the same file at the same commit:
`case ACTION_CREATE` is lines 3023 to 3058,
`HWSIM_CMD_NEW_RADIO` at 3035,
the name attribute at 3037 to 3039 and `HWSIM_ATTR_NO_VIF` at 3043;
`HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE` is appended at 1905,
inside `radio_manager_create` (1860);
and `$MAC80211_HWSIM`'s ops give `HWSIM_CMD_NEW_RADIO` `GENL_UNS_ADMIN_PERM` at 7135 with `.netnsok = true` at 7161.

Decided by:
source,
read at the commit the page names.

Changed:
the three anchors,
the create path's description,
and the radios' lifetime:
the rehearsal now runs `hwsim --create` inside the namespace,
records the id each create prints (`Created new radio with id %u`,
`tools/hwsim.c` line 301),
and runs `hwsim --destroy <id>` for each at the end,
with `rmmod mac80211_hwsim` as the guarantee that nothing can outlive the rehearsal;
and the open question about a container's namespace is answered from the kernel's own flag.

### Finding 11: question nine's first option "gives up nothing", and its example contradicts the way back

Claim:
the option stops the guard after the fifth boot,
so what it gives up is the only unattended way back for every later boot;
the example describes a machine that does not exist,
because a revert masks iwd and disables the timer,
so nothing is judged afterwards;
and the count's reset rests on finding 1.

Held:
**yes,
all three.**

Decided by:
the way back's own steps and the read's `t2a` run,
which shows both the mask and the timer's disable after a revert.

Changed:
question nine is rewritten:
the window's loss is stated as the loss it is,
the example is a machine that stayed on iwd,
and the reset now rests on a list that was run twice (cell `c1-02`).

### Finding 12: question three bundles two decisions, and one adjacent-pair reason does not carry

Claim:
the four options mix two separable decisions,
the steady-state address and when it starts,
so an owner cannot say "`disabled` first and then `once`";
and the reason for `network` from the first boot over `disabled` gives a cost of each and does not say why
one outweighs the other.

Held:
**yes,
both.**

Decided by:
reading the options as an owner would,
and `QSP`'s rule that separable decisions are not bundled,
which the repository's own guidelines carry.

Changed:
question three is the address alone,
with three options and a ranking whose reasons are the trade of the address itself;
and "Question three,
second part" asks only whether the first boot already carries it,
with two options,
and only for the answers that change the address.

### Finding 13: the text says the network's file and `main.conf` are written last, and the list does not

Claim:
the two bullets contradict each other,
because the mover writes the network's file and runs at step 2;
and from step 2 to the runtime mask a client that asks the bus for `net.connman.iwd` starts iwd on the live radio,
without `main.conf` until step 5 and with it from step 5 to step 6.

Held:
**yes.**
The list enabled iwd at step 4 and wrote the two files at steps 2 and 5,
before the runtime mask at step 6.

Decided by:
reading the list against the paragraph,
and the container's own measurement that `enable` is refused under a runtime mask,
which fixes the relative order of those two commands.

Changed:
the list's order (enable at step 7,
runtime mask at step 8,
the passphrase at step 9,
`main.conf` at step 10),
"What could start iwd between the commands and the reboot" (the window is now step 7 to step 8 and
holds no configuration),
and "Every command in order".

### Finding 14: wording and count slips

Claim,
six of them:
"The third:"
twice;
a sentence that joins two quotations with no break;
"a five-line script" for the waiter;
seven states in four places and eight in another;
"answered `sa` for the key management",
where the real answer is `sae`;
and "the one order that hands the radio over without a step in which neither daemon is running".

Held:
**yes,
all six.**
The `sa` slip is in the first read's own answer,
and the read is right that `nmcli` prints `sae`
(and the machine's connection is SAE,
which this page says elsewhere).

Decided by:
reading each place,
and the read's own `nmcli` run for the key-management value.

Changed:
each one,
in place;
the state count is eight,
once;
and the "one order" sentence is replaced by the plain description of the order,
which now includes the gap and the fallback that covers a failure inside it.

### Finding 15: question five names the wrong source for the connection file's name

Claim:
the page says the session reads the connection file's literal path from `nmcli --get-values 802-11-wireless.ssid`,
but the file is named for the connection and not for the network,
which the mover itself keeps apart.

Held:
**yes.**
The mover reads `TYPE,NAME` for the connection's name,
and the page's own sentences about the mover's two values say the same.

Decided by:
reading the mover against the question,
and `nmcli`'s own shape which the mover relies on.

Changed:
question five's last paragraph now gives the command the mover uses and the `.nmconnection` suffix.

### Finding 16: the questions lean on page-only terms, and most second and third options carry no example

Claim:
the questions use "stub",
"lease table",
"EUI-64",
"stable-privacy",
"masked daemon",
"the second moment",
"the way back" and "the guard" with no definition inside the question;
examples are missing for most second and third options;
question one's `none` is still an option the first read called one listed to be dismissed,
and the page's answer to that read named the two it removed and not this one;
and question four says "a week of carrying two masked daemons" while `wpa_supplicant` is not masked.

Held:
**mostly yes.**
The examples were missing,
which is a real defect for an owner who has to answer them;
the terms were defined in the page's glossary and not in the question,
which is the same defect for a reader
who arrives at a question first.

Decided by:
reading each question as a reader who has not read the page.

Changed:
"Three words this part uses" plus two more where a question needs them;
an example for every option of every question;
"a masked NetworkManager" in question four;
and `none` **stays**,
with its reason stated:
it is one of the three values `iwd.config(5)` gives the setting,
a reader who opens the manual will meet it,
and it is a real choice for a machine whose resolver another program feeds.
That is where I answer the read differently:
dropping it would hide a documented value rather than save the owner a choice.

### Finding 17: the optional-consumer list omits one

Claim:
`pacman --query --info plasma-nm` lists `Optional For: plasma-desktop`,
and the page lists the optional consumers of `networkmanager` and `networkmanager-qt` and not of `plasma-nm`,
which the second moment removes.

Held:
**yes.**
Measured:
`Optional For: plasma-desktop`.

Decided by:
`pacman --query --info plasma-nm` on this machine.

Changed:
the optional-consumer list gains `plasma-desktop` and what it loses,
which is the network status in the desktop's own system monitor.

### Finding 18: the second `main.conf` is applied by a live restart with no stated way out

Claim:
the page says the address change may fail and that the guard runs at boot,
so a failure here drops the link under the running session and the only stated recovery is the next boot.

Held:
**yes.**
The restart is `systemctl restart iwd.service` with a changed `main.conf`,
and the page named no revert.

Decided by:
reading the step against the page's own account of a failed address change
(iwd's comment at `src/netdev.c` lines 3783 to 3786).

Changed:
"Question three,
second part" now states the revert as the page's own step does:
install the first file again and restart iwd,
which is the same two commands in the other direction.

### Finding 19: the rejoin remedy is incomplete

Claim:
`iwctl station wlan0 disconnect` then `iwctl station wlan0 connect` is a usage error,
because `iwctl(1)` at 3.12 takes `station DEVICE connect <network name>`.

Held:
**yes.**

Decided by:
`iwctl(1)` at the installed version,
which the page already cites.

Changed:
the remedy is `iwctl station wlan0 connect <the network's name>`,
with the sentence that the name is the owner's to supply and is never printed by this page.

### Finding 20: the NetworkManager start bound is unreachable for a hung start

Claim:
`systemctl start NetworkManager.service` blocks until the daemon claims its bus name,
which the unit allows 600 s,
while the guard's own unit is killed at `TimeoutStartSec=300`,
so the 90 s test and the fallback cover a start that fails quickly and not one that hangs.

Held:
**yes,
by reading both units.**
I did not run a start that hangs,
and I say so below.

Decided by:
the two unit files,
read whole:
NetworkManager's own unit allows a long start,
and the guard's `TimeoutStartSec` was below it.

Changed:
the way back starts NetworkManager with `--no-block` and does its own waiting with a 90 s poll of `is-active`,
so the bound is the script's and not the manager's;
and the guard's `TimeoutStartSec` is 360,
above the three things it waits for with room over.
Cell `c1-16` runs the branch that answers a start that never becomes active,
which is the same branch a hung start reaches;
a start that hangs *inside* systemd rather than failing is left for the machine,
and the check is named in "What was read,
what was measured,
what is open".

### Finding 21: two remarks in the evidence README do not match their sources

Claim:
one remark says `--force` not helping is "a detail neither the finding nor systemd's source promised",
where `create_symlink` returns `-EEXIST` for a non-symlink before it tests `force`,
so the source does say it;
and the second calls the copied files "the same two this page's design copies",
where `wpa_supplicant`'s file differs in size.

Held:
**yes,
both.**
I read `create_symlink` (systemd v262.2 `src/shared/install.c` lines 573 to 627):
it `readlink`s,
turns `EINVAL` into `EEXIST`,
and returns it without testing `force`,
which is why masking a regular file is refused with and without `--force`.

Decided by:
that source,
and the file sizes.

Changed:
both remarks are corrected in that README,
which now also says which revision's runs it records.

### What the read listed as settled without the owner, and what this revision does

The read named five decisions the text made and no question asked.
Two are now questions and three are stated as forced,
with the reason:

- **what a fired way back leaves behind**:
  now "Question thirteen",
  with the two mechanisms and their costs.
- **that the switch is a boot and not a live change**:
  question eleven gains the live option it was missing,
  ranked last,
  with the cost the page already described.
- **that an unattended boot may install two packages**:
  forced,
  and now said where it happens
  (a way back that cannot reinstall after the second moment is no way back at all,
  and the alternative is a machine with no recovery without a keyboard).
- **the thirty-second timer**:
  now part of question ten's option text,
  with the reason for the figure and the fact that it is the author's choice.
- **the two 90 s bounds**:
  question ten,
  which now says which of the two is a margin over a measurement and
  which is a limit on a start.

## The first gate read of 2026-11-29, finding by finding

A read of the first draft was made on 2026-11-29 by a model other than the one that wrote it,
and it labelled itself a second-pass read,
unapproved and not final.
It is now in this repository,
unchanged,
at `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-29-a-second-pass-read.md`.
It listed seventeen findings and said two of them blocked a yes.
Each is answered here,
in its order:
what the finding claimed,
in this page's words;
whether it held;
what decided it,
by source line or by a run;
and which section changed,
or why nothing did.

**A note on what these answers cite,
added in the third draft.**
The runs this part names are the *second* draft's,
and they are in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/way-back-run-in-a-container-2026-11-30/`,
which the second gate read examined and whose limits its findings 6,
7 and 21 list.
The runs of the third draft are in `the-lists-run-in-a-container-2026-11-30/`,
and where the two disagree the newer folder is the one to read.
The numbers this part quotes ("seven states",
"the two package files") are that draft's,
and each is either corrected in the third draft's own parts or,
where it is a count,
written down here as the second draft's.

Every finding held.
That is worth saying plainly,
because the reviewer was told to find issues and a list found by instruction is not a list of defects by itself:
each one below was checked against the source the reviewer cited,
at the version installed here
(iwd 3.12,
ell 0.83,
NetworkManager 1.58.1,
systemd 262.2),
and each of the seven claims that could be run was run,
in a container of this repository's base image.

### Finding 1: the way back stops at its own `systemctl mask iwd-wait-online.service` and leaves no network

Claim:
the restore branch masks a unit this design installs as a regular file under `/etc/systemd/system`,
which `systemctl mask` refuses,
so `set -e` ends the script after iwd is masked and before NetworkManager is unmasked,
and every later boot reads the way back as already done.
Held:
**yes**,
and the run adds a detail the reviewer could not have:
`--force` does not help either.
Decided by:
a container with the design's own unit files and versions,
where `systemctl mask no-such-unit-here.service` succeeded (the control the reviewer's own probe lacked),
`systemctl mask iwd.service` (a file in `/usr/lib/systemd/system`) succeeded,
and `systemctl mask iwd-wait-online.service` (the design's regular file) failed with
`Failed to mask unit: File '/etc/systemd/system/iwd-wait-online.service' already exists`,
exit status 1,
and `systemctl mask --force` failed the same way;
systemd 262.2,
`src/shared/install.c`,
`unit_file_mask` (lines 2353 to 2394) reaching `create_symlink`
(lines 573 to 627),
whose `readlink` turns `EINVAL` into `EEXIST` and returns it without `force`.
Changed:
the whole of "How it works" (its last steps,
and the paragraph on the one unit it never masks),
the `way-back` script it prints,
the runtime mask in "What could start iwd between the commands and the reboot",
and "Undoing the move by hand later",
which carried the same line.

### Finding 2: after the packages go, the way back cannot reinstall what a link needs

Claim:
the copied set is five files that held neither `wpa_supplicant` nor `libnma-*`,
so one offline `pacman --upgrade` transaction fails on a missing dependency and installs nothing,
while the link is down by definition.
Held:
**yes**.
Decided by:
`pacman --query --info networkmanager` lists `wpa_supplicant` in `Depends On`;
for each stage,
`pacman --remove --print` names the package that needs the daemon;
and in a container with the same packages and every interface down,
`pacman --upgrade /var/cache/iwd-alone-way-back/networkmanager-*.pkg.tar.zst` alone ended in
`error: failed retrieving file 'wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst' ... Could not resolve host`
and installed nothing,
after which the design's own way back installed the two copied files and brought NetworkManager up.
Changed:
"The second moment" (the copy list,
why two files are enough,
the control run,
and a withdrawn claim about what a week proves),
step 1 of the way back,
"What is stored for good",
and question four.

### Finding 3: the guard judges every boot, and its IPv6 leg rests on a number the record contradicts and a mechanism iwd does not have

Claim:
the guard's stamp is under `/run`,
so every boot is judged and a boot without a link two minutes in reverts for good;
and its 600 s IPv6 bound both exceeds the longest silence the NetworkManager record measured and cannot matter,
because iwd's library stops listening for advertisements after ten seconds.
Held:
**yes**,
on both halves.
Decided by:
the draft's own line saying the stamp is under `/run` and its own line saying `/run` is gone at each boot;
the NetworkManager record's "Symptom" (111 gaps from 203 s to 728 s),
against the draft's 594 s;
this revison's own count,
`journalctl --boot --unit=NetworkManager.service --output=short-unix --no-hostname`
with the gaps computed from the times (107 lines,
106 gaps,
32 s to 715 s,
median 387 s);
ell 0.83,
`ell/netconfig.c` `netconfig_ra_timeout_cb` (lines 736 to 742) and `netconfig_failed`
(lines 184 to 197) stopping the ICMPv6 client,
and `ell/icmp6.c` `l_icmp6_client_stop` (lines 638 to 649);
and iwd 3.12,
`src/netconfig.c` (lines 675 to 687),
which reports a failure only for `AF_INET`.
Changed:
"How it works" (the count under `/var`,
the window,
and IPv6 recorded and never acted on),
"The bound and the measurement behind it" (the 600 s is gone,
the fresh count is in),
question nine and question ten.

### Finding 4: nothing exercises the guard's restore branch, and the command list does not stop when a step fails

Claim:
the restore branch is what everything depends on,
no rehearsal runs it,
and the switch's list is a plain sequence that carries on after a failure,
so a failed secret mover would still mask NetworkManager.
Held:
**yes** on both counts.
Decided by:
reading the draft's list,
which had no stop;
and the runs now recorded under "The rehearsal of the way back,
run in a container on 2026-11-30",
which start from seven states of the machine and end with the way back complete in each state where it should fire,
untouched in the state where it should not,
and refusing in the state where it cannot.
Changed:
"Every command in order" (one `set -eu` shell,
each step read back),
"The moment" (a paragraph on why the list stops),
the third rehearsal (a second arm that fires the way back on purpose before the packages go,
which the owner's "Never on purpose" of 2026-11-30 later withdrew),
and the new subsection named above.

### Finding 5: the secret mover writes the passphrase without iwd's escaping, prints the network name, and carries only two values

Claim:
`Passphrase=%s` writes a value that ell cannot read when it holds a backslash or a leading space;
the last line prints the network's name;
two values are not what a connection can carry;
and the temporary file stays behind on a failed `mv`.
Held:
**yes**,
every part.
Decided by:
`iwd.network(5)` FILE FORMAT (five characters may be escaped,
the backslash,
carriage return and newline must,
a first space must be);
ell 0.83,
`ell/settings.c` `unescape_value` (lines 175 to 215),
which returns nothing for any other backslash pair;
iwd 3.12,
`src/network.c` (lines 655 to 662) refusing a network whose passphrase is unreadable,
and `src/crypto.c` `crypto_passphrase_is_valid` (lines 524 to 546) for the 8 to 63 printable ASCII rule;
and a container run in which the same made-up passphrase,
written the draft's way,
was read back by ell's own parser as `NO-VALUE`,
while the revised mover's file was read back as exactly the bytes put in
(`205c70726f62655c207061746839`).
The name and the two values are decided by reading the script and by `nmcli --get-values` on the machine's
one connection,
which answered `sae` for the key management,
`no` for hidden,
`0` for the key's storage flag and `auto` for both address methods,
so the mover now refuses a static address rather than writing one it cannot translate,
reads the hidden flag,
and prints no value and no name.
Changed:
the whole `move-secret` script,
"A WPA3 network's stored file" (the escaping and the passphrase rules),
and question five's example.

### Finding 6: `network` changes what the router sees on the first boot, and question three said neither

Claim:
`AddressRandomization=network` makes the access point and the router see an address they have never seen,
from the first connection,
and adds a driver-dependent address change to the same boot as the daemon change;
question three listed the first cost only under `once`.
Held:
**yes**.
Decided by:
iwd 3.12,
`src/wiphy.c` `wiphy_generate_address_from_ssid` (lines 832 to 846);
`iwd.config(5)` at 3.12,
`AddressRandomization` and `AddressRandomizationRange`;
`src/netdev.c` (lines 3783 to 3786,
and the power-down-and-up change at 3792 to 3842);
and the machine's card being `ath12k`,
with no record of iwd changing an address on it.
Changed:
"The address formed from the hardware address,
and `AddressRandomization`" (both costs,
with lines),
`main.conf` in "Every file,
with its whole content" (`disabled` for the first boot),
the second,
later file that sets `network`,
the switch's step for it,
and question three.

### Finding 7: the owner's connectivity file is deleted without being asked, without a copy, and the way back does not return to it

Claim:
the switch deletes `/etc/NetworkManager/conf.d/20-connectivity.conf`,
no question covers it,
no copy is kept,
and question five promises a way back that returns to the connection the owner actually has.
Held:
**yes**.
Decided by:
the draft's own deletion step,
its absent copy,
and question five's promise.
Changed:
"NetworkManager's connectivity check" (the file stays,
and why),
the switch's file list and command list (no step touches it),
step 5 of the way back (which restores it if the owner picks moving it aside),
"What leaves",
and the new question eight.

### Finding 8: the first rehearsal cannot show several of the things the page says it shows, and misstates how its radios are made

Claim:
radios made through generic netlink are created in the namespace of the process that asks,
not moved into it;
the AP's own interface has no layer-2 path to the draft's veth router,
so its advertisements reach nothing;
a private bus with no resolver on it cannot show the resolver calls;
and the AP is WPA-PSK only,
so the SAE path this machine uses is unexercised.
Held:
**yes**,
each part.
Decided by:
`mac80211_hwsim_main.c`,
`mac80211_hwsim_new_radio` (`if (info) net = genl_info_net(info); else net = &init_net;`,
lines 5715 to 5718) against the module-parameter path the draft's citations pointed at (line 51 and the loop at 7553);
iwd 3.12,
`tools/hwsim.c` (the create path,
`--nointerface` and `HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE`);
`src/resolve.c` (lines 180 to 181,
which return at once when no resolver owns the name);
iwd's own access-point tests (`autotests/testAP/validation.py`,
`autotests/util/testutil.py`,
`autotests/testAP/dhcp_test.py`),
which put the two sides in separate namespaces and turn the address checks off when they do not;
`src/iwd.ap.rst` (WPA-PSK at lines 93 to 103,
the gateway falling back to the access point's own address at 168 to 172);
and the machine's own connection being SAE (`nmcli --get-values 802-11-wireless-security.key-mgmt`).
Changed:
the whole of "First rehearsal" (radios created where they are used,
two namespaces,
a resolver on a bus of the rehearsal's own,
`dnsmasq` on the access point's interface,
what it proves and what it cannot,
and the open question of whether an unprivileged container can create a radio at all),
and "The ranking".

### Finding 9: the design predates the library fix and does not mention it

Claim:
the owner chose the library fix,
it was installed on 2026-11-29 and takes effect at NetworkManager's next start,
and the draft still presents the silent router as the live defect and derives a bound from it.
Held:
**yes**.
Decided by:
the NetworkManager record's "Installed on this machine,
2026-11-29T22:08:09-05:00" (pacman upgraded `libndp` 1.9-1.1 to 1.9-1.2,
and NetworkManager kept the old library mapped);
`pacman --query libndp` answering `1.9-1.2`;
and `systemctl show -p ActiveEnterTimestamp NetworkManager.service` answering `Sun 2026-11-29 05:19:17 EST`,
so the running daemon started long before the install.
Changed:
a new section,
"The library fix installed on 2026-11-29,
and what it changes here";
the baseline boot in "The moment",
which the owner's answer of 2026-11-30 then removed (see "The third gate read of 2026-11-30",
finding 13,
and the answer to question eleven);
the 600 s bound's removal in "The bound and the measurement behind it";
the repair unit's paragraph;
and question eleven.

### Finding 10: the questions leave out decisions the text makes, and one ranking is inverted

Claim:
the draft settled the guard's permanence,
the connectivity file's deletion,
the first rehearsal,
the choice of boot,
the waiter's IPv4-only rule and its 90 s bound,
and `/etc/resolv.conf`'s becoming a link,
without asking;
and the ranking's reason for "no rehearsal over a rented machine" was a rented machine's virtues.
Held:
**yes**,
except for one part this page answers differently:
the draft did say the address configuration,
`iwctl` and the supplicant picks are questions,
and they are not,
because the owner's chosen option's own text says "iwd handles Wi-Fi and addresses" and "Control is `iwctl` in a
terminal",
which is quoted in "What the owner's yes covers".
Decided by:
reading the draft's questions against its text,
and the option's text in the owner-answers record.
Changed:
questions eight to twelve are new,
question ten writes the waiter's rule out as a choice,
question three carries the first boot's file,
question one carries what `/etc/resolv.conf` becomes,
"The ranking" gives the reason in the right direction with the rehearsal names,
and the two options the review
called "listed only to be dismissed" are gone (question two's third and question seven's third,
the second of
which is now a sentence saying why it is not offered).

### Finding 11: "Nothing here starts iwd" is not true while `iwd.service` is bus-activatable

Claim:
`/usr/share/dbus-1/system-services/net.connman.iwd.service` names `SystemdService=iwd.service`,
so the first client that asks the bus for `net.connman.iwd` starts iwd,
and once the configuration and the network file
exist that start would put iwd on the one radio while NetworkManager and `wpa_supplicant` still own it.
Held:
**yes**.
Decided by:
that file on this machine (`SystemdService=iwd.service`),
and a container run in which `systemctl mask --runtime iwd.service` created a mask under `/run/systemd/system`,
which is the shape the fix uses.
Changed:
a new subsection,
"What could start iwd between the commands and the reboot",
the command list
(the two iwd files written last,
the runtime mask last of all),
and "What is stored for good".

### Finding 12: the route preference claim is inverted for IPv4

Claim:
the draft said iwd's metric-300 default routes are preferred over any metric-less route,
which is backwards for IPv4,
where no metric means 0.
Held:
**yes**.
Decided by:
`iwd.config(5)` at 3.12,
`RoutePriorityOffset`:
"The route with lower priority offset is preferred".
Changed:
"Routes and their priority",
which now says what the offset does decide,
and that what the VPN client leaves on this machine was not measured (it is an open item).

### Finding 13: the libvirt claim cites a rules file that does not name libvirt bridges

Claim:
`/usr/lib/udev/rules.d/85-nm-unmanaged.rules` does not mention libvirt's bridges,
so it cannot be the reason NetworkManager leaves them alone.
Held:
**yes**.
Decided by:
reading that file whole:
it marks `vboxnet*`,
`vmnet*`,
`vnic*`,
non-`eth` `veth` devices and USB gadgets and nothing else.
Changed:
the libvirt bullet in "The virtual networks of libvirt,
podman and incus",
which keeps the conclusion
and gives the reason that survives:
with NetworkManager gone there is nothing to mark unmanaged,
and iwd touches only wireless devices.

### Finding 14: optional consumers of NetworkManager and its Qt library are missing from "Who else reacts"

Claim:
`firefox`,
`firefox-developer-edition`,
`ksystemstats`,
`plasma-workspace`,
`plasma5support` and `kdeplasma-addons` name those packages as optional dependencies,
so they lose a feature,
and the page's reverse-dependency tree showed only hard dependencies.
Held:
**yes**.
Decided by:
`pacman --query --info networkmanager` (`Optional For: firefox firefox-developer-edition`) and
`pacman --query --info networkmanager-qt`
(`Optional For: kdeplasma-addons ksystemstats plasma-workspace plasma5support`).
Changed:
a new subsection,
"Programs that name NetworkManager in their optional dependencies",
with what each loses and the searches that back "nothing else names it".

### Finding 15: iwd does not re-send a link's servers when the resolver restarts, and NetworkManager does

Claim:
a restart of `systemd-resolved` leaves the Wi-Fi link without name servers until the next connection,
which is a property NetworkManager has and the page did not list among the losses.
Held:
**yes**.
Decided by:
iwd 3.12,
`src/resolve.c` (`systemd_appeared` and `systemd_disappeared`,
lines 332 to 340,
which set and clear a flag and send nothing on reappearance);
NetworkManager 1.58.1,
`src/core/dns/nm-dns-systemd-resolved.c`,
`name_owner_changed` (lines 928 to 952),
which sends every interface's settings again on a new owner;
and `systemd-resolved.service` on this machine carrying `Restart=always`.
Changed:
a new loss,
"A resolver that restarts and is told nothing",
and a new subsection,
"What the waiter checks,
and what it does not",
so that the guard's silence about name resolution is stated
where a reader meets it.

### Finding 16: the profile "allows the pieces iwd needs" is not the whole picture, and iwd writes four settings, not two

Claim:
ell also writes `addr_gen_mode` and reads and may write `disable_ipv6`,
and the profile allows neither,
and it has no `dbus` rule either,
which matters to what enforcing the profile would take.
Held:
**yes**.
Decided by:
`/etc/apparmor.d/iwd` (lines 38 to 47 list `arp_*`,
`drop_*`,
`ndisc_*`,
`accept_ra` and `optimistic_dad` only,
and the file has no `dbus` rule);
ell 0.83,
`ell/netconfig.c` (lines 1956 to 1967 writing `addr_gen_mode` twice and reading `disable_ipv6`,
and lines 2165 to 2177 restoring `disable_ipv6` and `optimistic_dad` when it stops).
Changed:
"iwd's profile in complain mode" (what the profile allows,
what it does not,
and what enforcing would have to add) and question six.

### Finding 17: wording and count errors, none of which changes a decision

Claim:
five smaller errors:
"nothing touches a raw socket" invites the wrong reading;
the passphrase and the pre-shared key are the wrong way round;
57 gaps need 58 lines;
an arm is described that no rehearsal has;
and `incus.service` is called disabled and inactive while its socket is enabled.
Held:
**yes**,
each one.
Decided by:
ell 0.83,
`ell/dhcp-transport.c` (`dhcp_transport_send` fills a `sockaddr_ll` and calls `sendmsg`) and
`ell/icmp6.c` (`socket(AF_PACKET, SOCK_DGRAM | SOCK_CLOEXEC, ...)`,
line 124) for the first;
iwd 3.12,
`src/network.c` line 654,
"PSK can be generated from the passphrase but not the other way",
for the second;
the counts themselves for the third,
and this revision's own count (107 lines,
106 gaps) for the shape of it;
the draft's "The rehearsal" for the fourth,
and the absence of `org.freedesktop.NetworkManager.service` from
`/usr/share/dbus-1/system-services/` for the claim that follows it;
and `systemctl show -p UnitFileState -p ActiveState incus.socket` answering `enabled` and `active` for the fifth.
Changed:
"DHCPv4" (packet sockets,
and why the AppArmor refusal is not their shape),
"A WPA3 network's stored file" (the direction,
and the escaping rule that finding 5 needed anyway),
"The bound and the measurement behind it" (the count),
"What Steam does without the library" (no arm,
and the first moment is when the shape starts),
"The four services behind `network-online.target`" (the socket).

### What the read did not settle, and what is still open here

The review listed what it could not read,
and this revision could not read them either:
the network's connection file (by the brief's rule,
which forbids reading NetworkManager's stored connections),
the journal of earlier boots,
OpenSnitch's per-program rules,
libvirt's and incus's definitions,
and iwd 3.12 on this card with a changed address.
Two things it named as doubts are now open items in this page's own list:
what NetworkManager does with the interface's address after another daemon has changed it,
and how long the link is absent during the switch's boot and during the way back.

## What was read, what was measured, what is open

### Read whole

- `doc/troubleshooting/networkmanager-router-solicitation-refused-by-apparmor-for-libndps-unset-address-family.md`,
  in particular "Three sends under each network daemon's profile" and "Another program configures the addresses:
  read from source and imitated,
  never run";
- the owner's answer to both questions,
  in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`;
- `iwd.config(5)`,
  `iwd.network(5)`,
  `iwd.ap(5)`,
  `iwd(8)` and `hwsim(1)` at 3.12;
- iwd 3.12's `src/{netconfig,resolve,network,storage,common,wiphy,netdev,iwd.service.in}.c`,
  `src/{iwd.config,iwd.network,iwd.ap}.rst`,
  and `tools/hwsim.c` for the rehearsal's radios;
- ell 0.83's `ell/{netconfig,icmp6,dhcp6-transport,dbus,settings,dhcp-transport}.c`;
- systemd 262.2's `src/shared/install.c`,
  for what `systemctl mask` does to each kind of unit file;
- `mac80211_hwsim_main.c` at the commit the kernel links name,
  for where a radio is created;
- iwd's own access-point tests,
  `autotests/testAP/{validation,dhcp_test}.py` and `autotests/util/{testutil,hwsim}.py`,
  for the topology the first rehearsal now uses;
- `/usr/share/dbus-1/system-services/` (names) and `net.connman.iwd.service`,
  whole;
- `/usr/lib/udev/rules.d/85-nm-unmanaged.rules`,
  whole;
- the gate read named in "The gate read of 2026-11-29,
  finding by finding",
  whole,
  before any of its findings was checked;
- the fourth gate read of 2026-11-30,
  whole,
  before any of its findings was checked,
  and each source its findings name,
  opened again here:
  iwd's `src/main.c`,
  `src/iwd.ap.rst`,
  `tools/run-tests` and `tools/hwsim.c` at the page's commit,
  and `mac80211_hwsim_main.c` at the page's kernel commit,
  for the flags,
  the netgroup rule and the destroy path;
- `alpm-hooks(5)` and `pacman.conf(5)` at the installed pacman 7.1.0,
  for what a hook may do and where it runs,
  and `systemd.path(5)` at the installed systemd's documentation,
  for what a path unit does when its service ends;
- NetworkManager 1.58.1's `src/libnm-core-impl/nm-setting-ip6-config.c` and
  `src/libnm-core-impl/nm-setting-wireless-security.c`,
  for the two properties this change touches;
- `NetworkManager.conf(5)` at the installed version,
  for the per-device section;
- IVPN's `daemon/{netchange,oshelpers/linux/netlink,service/dns,splittun,wifiNotifier}` and
  `daemon/References/Linux/etc/splittun.sh`;
- `package/firewall/ivpn-ipv6-rule-repair`'s unit,
  timer and `src/machine.ts`;
- this machine's `/etc/apparmor.d/iwd`,
  `/etc/systemd/…` units,
  `/etc/resolv.conf`,
  `/etc/NetworkManager/conf.d/20-connectivity.conf`,
  `/usr/lib/systemd/network/80-iwd.link`,
  `/usr/lib/NetworkManager/conf.d/*`,
  `/etc/opensnitchd/system-fw.json`.

### Measured, with the command that measured it

- installed versions:
  `pacman --query --info iwd`,
  `ell`,
  `networkmanager`;
- what removing NetworkManager pulls:
  `pacman --remove --print --cascade networkmanager`,
  `pacman --remove --print` for the two stages,
  `pactree --reverse networkmanager`,
  `pactree --reverse wpa_supplicant`,
  `pactree --reverse iproute2`;
- which processes hold `libnm`:
  `/proc/<pid>/maps` for every process of the account;
- the one connection's settings:
  `nmcli --get-values` on six keys,
  with the connection's name and the network's name left out of this page;
- the units behind the target and their states:
  `systemctl show -p WantedBy -p RequiredBy`,
  `systemctl cat`,
  `systemctl show -p ActiveState -p UnitFileState`;
- this boot's timings:
  `systemctl show -p ActiveEnterTimestampMonotonic` on four units;
- the router's advertisement spacing,
  twice:
  `journalctl --boot --unit=NetworkManager.service --output=cat --no-hostname` for the count of lines,
  and `journalctl --boot --unit=NetworkManager.service --output=short-unix --no-hostname` with the gaps
  computed from their times (107 lines,
  106 gaps,
  32 s to 715 s,
  median 387 s);
- the package files an offline reinstall needs:
  `pacman --query --info networkmanager wpa_supplicant` for the dependencies,
  `pacman --query --unrequired --deps --quiet` for the ones nothing else requires,
  `pacman --query libndp libnewt libteam` for the three,
  `ls /var/cache/pacman/pkg` for what the cache holds
  (it holds `libndp-1.9-1.1` and not the installed `1.9-1.2`),
  and the sizes and the `du -ch --total` of the copies,
  measured in a container of this machine's versions and reported in "The second moment";
- the two removal stages:
  `pacman --remove --print` on the packages each stage names;
- the one connection's settings this page needs,
  each read with `nmcli --get-values` on one key and no value printed that is private:
  `802-11-wireless-security.key-mgmt` (sae),
  `802-11-wireless.hidden` (no),
  `802-11-wireless-security.psk-flags` (0,
  so the passphrase can be read without a prompt),
  `ipv4.method` and `ipv6.method` (auto,
  auto);
- whether `incus.socket` is enabled and active:
  `systemctl show -p UnitFileState -p ActiveState incus.socket`;
- the interface name and the wireless device:
  `/sys/class/net`;
- every list and every interruption point,
  in containers,
  as the cells of "The states,
  the lists and how each list ends",
  whose outputs the third draft did not keep and whose scripts and README report them,
  and the five runs of this draft,
  whose whole output is kept in
  `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/the-runs/`;
- the first revision's way-back runs,
  from eight states of the machine,
  in `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/way-back-run-in-a-container-2026-11-30/`;
- the mover's escaping,
  read back by ell's own parser in the same kind of container;
- what the real `nmcli` answers on a machine whose NetworkManager is masked and not running:
  `Error: NetworkManager is not running.` with status 8,
  in the container of cells `c3-switch-c-fails` and `c3-switch-c-fails-before`;
- the copy set:
  the page's own `awk` over `pacman --query --info`,
  run read-only on this machine at 2026-11-30T15:49-05:00,
  printing eight names,
  and `ls -l` plus a sum over the eight package files for the sizes
  (the fetched `libndp`'s size read with `curl --head`,
  20552 bytes);
- that no installed package depends on the two libraries by soname:
  `pacman --query --info libnm lib32-libnm libnma-common steam proton-cachyos-slr networkmanager`,
  whose `Depends On` lines name `libnm` and `lib32-libnm` as names;
- that `wifi.cloned-mac-address` is unset on this machine's one connection:
  `nmcli --get-values 802-11-wireless.cloned-mac-address connection show <the connection>`,
  printed as a length of zero;
- that `/usr/sbin/resolvconf` is a link to `resolvectl`:
  `ls -l /usr/sbin/resolvconf`;
- that a call for `net.connman.iwd` would start iwd here:
  `/usr/share/dbus-1/system-services/net.connman.iwd.service`,
  read whole,
  and `ls -l /etc/systemd/system/iwd.service` plus the absence of any `*.wants/iwd.service` link,
  so the unit is neither masked nor enabled;
- the stand-in package:
  built and installed in a container,
  its file list (nothing),
  `pacman --deptest`'s answer after it,
  `pacman --sync libnma-common` before and after it,
  `pacman --sync --sysupgrade --print`,
  and the plan for `steam`,
  all in cell `c3-libnm-stand-in`;
- that Steam's 32-bit client needs the library at load:
  `readelf --dynamic ~/.local/share/Steam/ubuntu12_32/steamclient.so`,
  whose `NEEDED` lines hold `Shared library: [libnm.so.0]`,
  and the same over `~/.local/share/Steam/linux64/steamclient.so`,
  whose lines hold no `libnm`;
- which package supplies that file:
  `pacman --query --list lib32-libnm` (`/usr/lib32/libnm.so.0`),
  and `pacman --query --info lib32-libnm`,
  whose `Required By` names `steam` and `proton-cachyos-slr`;
- that Steam's own tree holds no `libnm`:
  `find ~/.local/share/Steam -maxdepth 2 -name 'libnm*'`,
  which printed nothing;
- the way back's transaction beside the stand-in:
  cell `c4-way-back-beside-the-stand-in`,
  whose control is the way back this page printed before this round;
- the copies kept fresh:
  cell `c4-copies-kept-fresh`,
  with the marker,
  the unit's journal,
  the readiness line,
  the refusal and the offline fetch;
- the guard's first-boot record:
  cell `c4-first-boot-record`,
  both arms;
- every citation anchor:
  loaded in `agent-browser` against `kernel.googlesource.com` by the round that wrote the first draft,
  and re-read for this revision in clones at the same commits,
  including the three of `tools/hwsim.c` that the second gate read found wrong and that are now the
  command-line create path,
  the destroy path and the D-Bus-only attribute;
  this revision re-read the lines each finding rests on,
  in clones at the same commits,
  and added anchors
  for the ones it cites anew.

### What could not be sourced, and what this page does instead

- OpenSnitch's per-program rules could not be read:
  every file in `/etc/opensnitchd/rules/` is root's alone and mode 0600.
  The page says so and makes no claim about a rule it did not read.
- libvirt's and incus's network definitions could not be read:
  root-only files and a root-only socket.
  The page describes what such a network does rather than what this machine holds.
- NetworkManager's stored connection files were not read,
  by the brief's rule.
  Every setting this page reports about the connection came from `nmcli --get-values` instead,
  which is NetworkManager's own reading of it.
- The timing measurement of a boot before this one is quoted from the NetworkManager record rather
  than re-measured,
  because the journals that carried it are no longer on this machine.
- Steam's behaviour without NetworkManager is read from its tracker and its own log,
  and not run.

### Not run, and why

- the first rehearsal,
  and so the module load,
  the namespaces and any start of iwd against the real radio:
  each would change the one link every agent and every rented session uses,
  and the module load is a host change this round may not make;
- no AppArmor load and no profile change;
- the switch itself,
  the second moment and the reboot:
  nothing on this machine changes before the owner's yes;
- no `nmcli` write,
  no `iwctl` call and no unit of this machine started,
  stopped,
  masked or enabled:
  the containers were the only service managers touched,
  and they are removed;
- the first rehearsal's one command,
  and so the module load,
  the namespaces and any start of iwd against a simulated radio:
  this round may not load a kernel module on this machine,
  and the owner's answer puts that command in the owning session's hands;
- the second moment's own list to a zero exit,
  and its read-back's clean pass:
  the container runs reached stage two and the read-back refused;
- the missing-copy control of the reinstall as a hand-run arm:
  the cell written for it never reached its state,
  and what shows it now is the refresh's dry run in cell `c4-copies-kept-fresh`,
  which refuses a copy that is not in the folder;
- the notification half of the refusal's answer,
  which needs a logged-in session and a notification service this machine's container has neither of:
  cell `c5-refusal-reaches-the-owner` shows the pacman half in pacman's own output,
  and the notification is read from the script and from the CachyOS hook it copies;
- the undo's loud line for a machine it left with NetworkManager masked,
  which needs a root `systemctl unmask` to fail and no container makes one fail;
- the refresh's refusal of a copy of a version the machine has not been upgraded to,
  which needs a database refresh without its upgrade and no container of these runs can be put in that state;
- what `aa-install --install` does to `/etc/apparmor.d/iwd` at each of this design's transactions,
  which is a compiled program of `apparmor.d-tools-git`;
  its manual is read,
  and it says it manages only the files its own manifest records and leaves any other profile alone,
  which is the whole of what the page claims;
- a power cut in the middle of the refresh's replacement of the copies folder,
  which the single `renameat2` makes the same statement as any kill:
  cell `c5-copies-swap` traces the one rename and stages the older two-rename gap beside it;
- and a corrected first rehearsal,
  and so anything it would show:
  the script cannot reach its first check today and the mends are a later round's work,
  which is why the page marks it not runnable instead of shipping a correction nobody could run;
- the switch's list from every state against this round's changes,
  and the second moment's own list to a zero exit:
  the three new cells cover the way back beside the stand-in,
  the refresh and the first-boot record,
  and nothing walks the switch's eleven steps from every state again;
- a reinstall under the guard unit's own `TasksMax=64` and `TimeoutStartSec=360`:
  every cell ran the script from a shell;
- Steam's first start without the two libraries:
  nothing here runs Steam;
- a start of NetworkManager that hangs inside systemd:
  the branch that answers a start that never becomes active was run,
  and a start that wedges before systemd can say anything is left to the machine,
  where the check is `systemctl is-active NetworkManager.service` from a second terminal while the way back
  is in its 90 s poll;
- no browser render of the page itself:
  `pandoc --from=gfm --to=html5` is the render this repository asks for,
  and it was run over this file.

What **was** run,
and where it is written down:
the three runs of this draft,
whole output kept:
the way back's transaction beside the stand-in with its control,
the copies kept fresh through an upgrade,
a damaged folder and a link that is down,
and the guard's first-boot record in both directions;
the five runs of the fourth draft,
whole output kept:
the switch's list from the state iwd carries and from the state after the second moment,
each with a step made to fail,
each arm run with the list this draft replaces and with the one it prints,
and the stand-in package for the two libraries;
every other list,
from every start state and every interruption point,
in disposable containers of this repository's base image,
as the cells of "The states,
the lists and how each list ends",
whose outputs the third draft did not keep;
the second moment,
the orphan clean-up,
and the offline reinstall,
whose output the third draft did not keep and whose control was never run;
the hand undo,
twice in a row and again from the second moment's state;
the copy step with the installed version missing from the cache,
and with the network down;
the guard's answers from every state it can be started in,
including a real boot of the container's own systemd for each interruption point;
and the mover's escaping,
read back by ell's own parser.
Each of those runs used the same package versions this machine has.

### Open

- every question's own open end,
  which "The answers,
  and what each one decides" states with the answer;
- the first rehearsal,
  not runnable as it stands,
  whose correction is nine script changes and one topology change,
  and which asks for one module load as root when it is;
  whether a radio created through generic netlink inside an unprivileged container's namespace appears there
  on this kernel is still unanswered by any run,
  and the topology the netgroup rule forces makes the question narrower:
  the radios have to be made in one namespace and moved;
- a second arm of the first rehearsal with `iwd.service` running the daemon,
  which is the only way the unit's sandbox is exercised;
- the link's absence during the switch's boot and during a way back:
  no figure is given here,
  and nothing on this machine will measure it,
  because the way back is never started on purpose;
- what NetworkManager does with an interface's address after another daemon has changed it,
  which matters if the owner picks `network` from the first boot and a way back follows;
- what routes the VPN client leaves on this machine,
  and whether any is metric-less,
  which is what finding 12's correction leaves open;
- the second moment,
  which asks for the owner's word after the first boot has held;
- and the AppArmor enforcement,
  which asks for a second rehearsal pass if it is ever wanted;
- the thirty-second timer and the 90 s bound,
  which are this page's figures and not measurements,
  and which question ten puts to the owner with their reasons;
- a NetworkManager start that wedges inside systemd rather than failing quickly,
  which no cell of this revision produced and which the way back's `--no-block` poll bounds anyway;
- the length of the gap between stopping iwd and NetworkManager claiming the radio,
  which the container cannot measure because iwd does not run there,
  and which no boot of this machine will measure for the same reason;
- whether any host program reacts to the `hwsim0` device,
  the rfkill and sysfs entries and the generic netlink family the module load adds,
  which nothing looked at;
- what an update after the second moment does to the two libraries,
  which the stand-in exists to prevent and
  which one system upgrade in a container shows only for that container;
- the refresh after a real rolling upgrade,
  whose fetch,
  folder rebuild,
  marker and line are shown in a container,
  where a mirror cannot be made to publish a new version,
  so the move it sees was staged in the record the copy step wrote;
- whether the way back's transaction stays acceptable over months,
  which the dry run at every refresh is what would say,
  and which no run here spans;
- whether iwd raises a denial the profile would refuse when its `addr_gen_mode` write is refused,
  which question six now marks as an inference;
- whether the notification reaches a person on this machine,
  which is one refused refresh with a desktop session logged in,
  and which no container can show;
- and what `aa-install --install` does to `/etc/apparmor.d/iwd`,
  which nothing here read and which every transaction on every package runs.

## Sources

Every source below was read at the commit named in its link.
Every one of the iwd,
ell and kernel links was loaded in a browser on 2026-11-29,
and each anchor's line was compared with the same clone;
the check and its output are in that run's `keep/`,
which expires a day after its last change and is not a record this page can point at.
Nine of the kernel links point at `torvalds/linux` commit `c03c1a14507dfaf8b856c2608f9ac216021fc222`
and no tag,
whose path under `drivers/net/wireless/virtual/` is the one the installed module sits under;
the distribution's own kernel tag was not fetched.
The six iwd `src/main.c` and `src/iwd.ap.rst` anchors the fourth and fifth gate reads' findings rest on were
read in a clone of iwd at the commit above,
and the three of `tools/hwsim.c` too.
Those three counts are the reference list's own,
counted from this file:

```sh
grep --count '^\[hwsim-' doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md
grep --count --extended-regexp '^\[iwd-(main|ap)-' doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md
grep --count '^\[iwd-hwsim-' doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md
```
The manuals this page quotes without a link,
`alpm-hooks(5)` and `pacman.conf(5)`,
were read as the installed package's own pages (pacman 7.1.0),
and `systemd.path(5)` from the upstream documentation of the same systemd version this machine runs.

## What the owner is asked

One thing,
and nothing else:
**when to run the switch.**

Everything else this page decides is decided,
each with the section of the record that decides it,
every finding of the four reads is answered in the part that carries its name,
and the lists whose text changed since the fifth draft were each run once more in a container,
from a state the page names as a start and with one step made to fail,
with their whole output in the evidence folder.
The one choice that is still open is the moment,
and it is open because the switch is a boot:
the machine's next boot.
A boot is the owner's to time,
for three reasons this page has already stated and now gathers in one place:

- the reboot ends every agent,
  every container session and every rented session's work,
  and this machine's home is on a pool whose disk has lost data before,
  so everything uncommitted goes first
  ("The moment");
- the link is gone from that boot until iwd's own link is up or the guard has put NetworkManager back,
  which is about two and a half minutes when it fails
  ("The states,
  the lists and how each list ends",
  the walk of the first boot);
- and the first boot's record is the only one nobody can make again,
  so it is worth being at the machine when it happens
  ("The moment").

So the question is one sentence:
**when may the switch's commands be run and the machine rebooted?**

Nothing on this machine changes until the owner says so.
After that word,
in this order:

1. the session writes the files with the command in "Every file,
   with its whole content" and runs list 1,
   and the owner reads its own last three lines;
2. the machine is rebooted at the time the owner named;
3. the owner reads the five commands of "What the owner types in each state" and,
   if the guard fired,
   copies what the failed boot recorded before running anything else;
4. a week later,
   with the link seen up through iwd alone,
   the second moment is put to the owner again,
   and it waits for that word as it always did
   ("Question four,
   decided:
   the packages go after the first boot has held,
   and then a week").

Two things the owner may strike,
and neither waits for an answer:

- **the way a refused dry run reaches you**,
  which the record took on 2026-11-30T19:21:45-05:00 with the veto open:
  one desktop notification for each logged-in user,
  and the standing refusal at the end of every later `pacman` transaction.
  Struck,
  the page goes back to the file,
  the journal and the failed service,
  which is the fourth of the read's own options
  ("The fifth gate read of 2026-11-30,
  finding by finding",
  Fix N).
- **the two figures this page chose and did not measure**,
  the thirty-second timer and the 90 s bound,
  whose reasons stand in "Question ten,
  decided:
  an IPv4 default route alone counts as up".

Nothing else is asked.
This page is unapproved and non-final;
the owner declares it complete,
part by part.

[iwd-dhcp-attempts]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netconfig.c#55
[iwd-dhcp-client]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netconfig.c#731
[iwd-nodelay]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netconfig.c#738
[iwd-route-offset]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netconfig.c#772
[iwd-resolve-iface]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#116
[iwd-resolvconf-popen]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#387
[iwd-resolve-default]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#625
[iwd-addr-from-ssid]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/wiphy.c#832
[iwd-addr-ssid-input]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/wiphy.c#838
[iwd-addr-constrain]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/wiphy.c#794
[iwd-file-path]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/storage.c#279
[iwd-rename]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/storage.c#182
[iwd-security-to-str]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/common.c#44
[iwd-is-sae]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/network.c#631
[iwd-write-passphrase]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/network.c#735
[iwd-rst-addrrand]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.config.rst#91
[iwd-rst-nrs]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.config.rst#252
[iwd-rst-statedir]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.network.rst#33
[iwd-rst-passphrase]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.network.rst#205
[iwd-ap-dhcp]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.ap.rst#123
[ell-rs-socket]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#124
[ell-rs-dest]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#223
[ell-rs-interval]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#527
[ell-accept-ra]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1379
[ell-eui64]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#760
[ell-mac-read]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1981
[ell-ra-10s]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#2104
[ell-managed]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1243
[ell-route-priority]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#213
[ell-icmp6-route]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1172
[ell-dhcp6-family]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/dhcp6-transport.c#93
[hwsim-default]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#51
[hwsim-init-loop]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#7553
[iwd-resolve-domains]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#241
[ell-dhcp-start]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1998
[iwd-hwsim-createradio]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#3023
[iwd-v4-only-notify]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netconfig.c#675
[iwd-resolve-ready]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#180
[iwd-resolve-watch]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#332
[iwd-psk-direction]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/network.c#654
[iwd-enokey]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/network.c#655
[iwd-passphrase-valid]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/crypto.c#524
[iwd-mac-change]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netdev.c#3783
[iwd-hwsim-novif]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#3043
[iwd-hwsim-destroy-on-close]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#1905
[iwd-hwsim-create-id]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#301
[iwd-hwsim-destroy]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#3063
[hwsim-genl-flags]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#7135
[hwsim-netnsok]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#7161
[iwd-ap-psk]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.ap.rst#93
[ell-ra-timeout]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#736
[ell-v6-failure]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#184
[ell-icmp6-stop]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#638
[ell-addr-gen-mode]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1956
[ell-restore-v6-settings]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#2165
[ell-unescape]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/settings.c#175
[hwsim-netns]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#5715
[hwsim-netgroup]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#1983
[hwsim-radio-netgroup]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#6101
[hwsim-netgroup-ida]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#299
[hwsim-net-exit]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#7243
[iwd-main-options]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/main.c#162
[iwd-main-parse]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/main.c#514
[iwd-main-name]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/main.c#195
[iwd-ap-startprof]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.ap.rst#29
