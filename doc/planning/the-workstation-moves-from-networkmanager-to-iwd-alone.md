# The workstation moves from NetworkManager to iwd alone: the rehearsal, the switch, and the way back

Status at 2026-11-30T10:05:00-05:00:
agent-written,
unapproved and non-final;
the owner declares completion,
part by part,
and nothing on this machine changes until then.
This is the third draft.
The first was written 2026-11-29T21:21:52-05:00,
and a gate read of it on the same day
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-29-a-second-pass-read.md`)
found seventeen things to answer.
The second was written 2026-11-30T02:43:01-05:00,
and a second gate read of it on 2026-11-30
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-30-a-second-pass-read.md`)
found twenty-one,
one of which blocked a yes.
Both reads are answered here,
finding by finding,
in the two parts that carry their names:
the second read's twenty-one,
then the first read's seventeen.
What this draft changed most:
the machine is now described as a set of states,
every list of commands is walked from every state it can start in,
including the states an interruption leaves,
and that walk is the page's proof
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
and every list was run in a container from each start state and each interruption point.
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
every question in "The questions left for the owner",
the first rehearsal,
which asks something of the host,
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
and nothing here has run,
except the way back in a container
and the readings of this machine the page names.

## Every dependency, and the pick this design puts to the owner

iwd alone brings its own supplicant,
its own DHCP client and its own IPv6 client,
and that is why it needs no NetworkManager and no systemd-networkd.
Five dependencies are answered one after another in this part,
and the library pair that must stay closes it.
Each one's pick is this page's recommendation and each is a question in "The questions left for the owner".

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

### The two libraries that must stay

`libnm` is required by `lib32-libnm`,
`libnma-common`,
`networkmanager`,
`networkmanager-openvpn`,
`networkmanager-vpn-plugin-openvpn` and `plasma-nm`;
`lib32-libnm` is required by `steam` and `proton-cachyos-slr`.
So `libnm` and `lib32-libnm` stay,
and only the packages that close the loop around them go.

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
What this design does about both,
and what it puts to the owner instead of deciding:
"Question three:
which address the access point and the peers see" offers the choice,
and the first boot of the switch writes `AddressRandomization=disabled`,
with `network` written once the link has held
(see "The switch" and "Every file,
with its whole content").
So the day the daemon changes is not the day the router sees a new device,
unless the owner picks otherwise.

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
What stays and why is in "The two libraries that must stay".

### What Steam does without the library

Read,
not run.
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
So the expected cost here is a slower start with a saved password and,
on some clients,
a login screen that says the network is waiting while the network is fine.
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
is when Steam's shape starts.
Nothing in iwd can serve that D-Bus name,
and a stand-in on the system bus would be a program this machine runs for no other reason.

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
"Question eight:
the owner's connectivity setting" offers the two other ways anyway,
and the way back in "How it works" restores the file if the owner picks one of them.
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
  the desktop's own system monitor loses the network panel it shows when the applet is installed,
  and `plasma-desktop` starts and runs without it,
  as it did before the applet was installed.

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
  so nothing has to be moved afterwards and no radio ever appears in the host's namespace;
  the module-parameter path is the one that uses the initial namespace
  ([line 51][hwsim-default] and the loop at [line 7553][hwsim-init-loop]),
  which is why the module is loaded with `radios=0`;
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
  [`tools/hwsim.c`, line 296][iwd-hwsim-create-id]),
  runs `hwsim --destroy <id>` for each at the end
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
  and is not loaded now;
  nothing else about the host is touched,
  because no radio is created outside the container,
  no NetworkManager configuration line is needed,
  and no interface of the host's is renamed or moved.
  The module stays loaded until `rmmod mac80211_hwsim` ends the rehearsal;
  with no radio created at load,
  nothing on the host sees a simulated device at any point.

What it proves:
iwd's own netconfig,
on this kernel,
including the DHCPv4 exchange,
the solicitation and the advertisement that answers it,
the address it forms from the prefix,
the routes it installs with priority 300,
the four `/proc/sys/net/ipv6/conf/` writes ell makes,
the resolver calls,
read back from the container's own resolver,
and a ping across the radio link between the two namespaces.
It also gives the evidence the AppArmor question needs:
run under the real profile in complain mode,
it writes an audit line for every access the profile would refuse,
and those lines are the list of what enforcing it would take.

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

It has two arms,
and the earlier draft named only the first:

- the switch boot itself,
  which proves the real card,
  the real access point and the real passphrase,
  and costs the machine a failed boot if any of them is wrong;
- **the way back fired on purpose**,
  once,
  at a boot the owner chooses before the packages leave:
  the switch's commands run,
  the machine boots on iwd alone,
  and then the guard is started by hand with
  `systemctl start iwd-alone-way-back.service` while `iwd.service` is stopped,
  so the return path runs on the real machine with the packages still installed and the cache still full.
  What it shows is that NetworkManager comes back,
  that the wifi returns,
  and how long both take;
  what it costs is one boot on NetworkManager,
  after which the switch's commands are run again
  (they reset the guard's count,
  see "Every command in order").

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

### The lists run in containers on 2026-11-30, second revision

Every list this page gives the owner or a unit was run in a container of this repository's base image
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
and the whole of each run's output is in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`,
named for its cell,
with the fixture recipe that builds the machine's unit kinds and the stand-in device,
and the container's own limit named where it matters.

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
  and they belong to the third rehearsal's two arms on this machine.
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
The order is not "cheapest first":
every arm of the third is a boot this machine goes through anyway,
and the first costs one module load.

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
Every cell that could be run was run in a container of this repository's base image
with the same package versions this machine has,
the same unit files in the same places and of the same kinds,
a real service manager and the real package manager;
the commands and what they printed are in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`.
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
  `/root/iwd-alone/the-copies`,
  and `the-second-moment`,
  which runs it and then the two removal stages.
- **7.
  The rehearsal's setup**:
  the container recipe in the evidence folder,
  which builds the machine's unit kinds,
  a stand-in wireless device and a fake carrier.
  It touches no file the design installs and no package,
  and it is a fixture rather than a step the owner runs.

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

A step that fails at or after step 6 leaves A,
not B:
cell `c1-10` makes the passphrase step fail (it puts a regular file where `/var/lib/iwd` should be) and the
undo unmasks NetworkManager's three units,
clears both of iwd's masks,
disables iwd's two units and the timer,
and exits non-zero.
The one change it leaves is `/etc/resolv.conf` as the resolver's stub link,
which is the file both daemons hand their servers to.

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
No interruption of it ends with no daemon and no guard.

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
  and on this machine that set is five files while in a container without Steam it is twelve
  (cells `c2-01` and `c2-10`;
  the sizes are in "The second moment").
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
- the control that one missing copy fails the reinstall is **not** shown:
  the container's package database had been through earlier arms of these runs,
  so that cell's removals were refused and it never reached the state the control needs.
  The page does not claim it,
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

### The rehearsal's setup (7)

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
  The check is the third rehearsal's first arm,
  on this machine,
  and its second arm for the way back.
- **the timer firing on a real boot**:
  the container's boot does fire its own timer and does empty `/run`,
  which is what the interruption cells need,
  but a container's boot clock is the host's,
  so `OnBootSec=30s` against a real initrd and a real NetworkManager uptime is not shown.
  The check is one boot on this machine with the guard's journal read.
- **a boot with both daemons enabled**:
  the design's order never produces it,
  so what the container shows
  for state F is the guard's answer rather than the fight for the radio.
  The check,
  if the owner ever reaches F,
  is `systemctl is-active` on both after a boot.
- **the gap between stopping iwd and NetworkManager claiming the radio**:
  how long the link is absent.
  The check is the second arm of the third rehearsal,
  with the link watched.
- **`pacman` as it runs on this machine**:
  the container runs the same version and the same hooks,
  with `DisableSandboxNetwork` in its own `pacman.conf` because an unprivileged container cannot make the
  network namespace the hooks ask for.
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
they are typed as root (the same person who ran the switch),
and they are safe to run in any state:

```sh
# 1. Does this machine reach anything?
ip -4 route show default

# 2. Is the Wi-Fi up, and on which network?
iwctl station wlan0 show

# 3. Which of the two programs is in charge?
systemctl is-active NetworkManager.service
systemctl is-enabled iwd.service

# 4. What did the guard do at this boot?
cat /var/lib/iwd-alone/reverted
cat /var/lib/iwd-alone/boots-judged
journalctl --boot --unit=iwd-alone-way-back.service --output=cat
```

Then:

- **The Wi-Fi works** (command 1 prints a line that holds `wlan0`):
  nothing to run.
  If command 2 says the station is connected,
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
  To try iwd alone again,
  run list 1.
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
  `/root/iwd-alone/the-switch`,
  and reboot.
- **The machine is on iwd and you want NetworkManager for good**:
  run list 5,
  `/root/iwd-alone/the-hand-undo`.

## The switch

### The moment

At a boot,
and by a boot after the owner's yes to this page,
with every file in "Every file,
with its whole content" written and every command in "Every command in order" run beforehand,
and **after one boot on NetworkManager with the library fix installed**,
whose journal is read first
(see "The library fix installed on 2026-11-29,
and what it changes here").

Which boot,
and what one boot on NetworkManager with the fix first buys,
are "Question eleven:
which boot the switch happens at".
This design's pick,
with the veto open:
the first boot after the owner's yes,
preceded by that one baseline boot.
The reason:
without a baseline the first boot under the fix and the first boot under iwd are the same boot,
and then nothing on this machine ever shows what NetworkManager does with the fix,
which is what the way back's NetworkManager would be.
It costs one extra boot and nothing else.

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
is stopped by a runtime mask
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
and a step that fails at or after the decisive mask undoes the list.
The earlier draft said "run these" and nothing about a failure,
and that is a defect rather than a wording:
the list's safety rests on the secret mover succeeding before NetworkManager is masked,
so a list that carried on after a failed mover would mask the only working daemon,
leave iwd with no network file,
and hand the first boot to a guard whose way back had nothing to go back to.
The list below therefore runs under `set -eu` in one shell,
undoes itself on a failure at or after step 6,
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
  The window in which a bus call can start iwd is therefore step 7 to step 8,
  and in it iwd has no main.conf and no network file,
  so such a start does nothing at all.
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

If the owner picks another option of "Question three:
which address the access point and the peers see",
this second file carries that option's line instead,
and nothing else on the page changes.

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
	echo "way-back: NetworkManager is not installed; installing it and the libraries it needs"
	if ! pacman --upgrade --noconfirm "$copies"/*.pkg.tar.zst; then
		echo "way-back: the copies did not install; nothing else was touched and iwd keeps running" >&2
		return 3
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

# 3. NetworkManager unmasked and iwd enabled is a switch that never reached its masks.  It ends on
#    NetworkManager: iwd may have no configuration at all, and a boot with both daemons enabled has them
#    fight for the one radio.  Only an edit by hand reaches this, because a switch that fails undoes
#    itself and a switch that is killed is either before this state or after it.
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

	if [ -z "$device" ]; then
		fail="no wireless device in /sys/class/net"
	else
		while [ "$(cut -d. -f1 /proc/uptime)" -lt "$ipv4_deadline" ]; do
			if [ "$(cat "/sys/class/net/$device/carrier" 2>/dev/null || echo 0)" = 1 ] &&
				ip -4 route show default dev "$device" | grep -q .; then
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
	if [ -n "$device" ]; then
		if ip -6 route show default dev "$device" | grep -q .; then
			echo "way-back: $device has an IPv6 default route"
		else
			echo "way-back: $device has no IPv6 default route; recorded, not acted on"
		fi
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
is in "NetworkManager's connectivity check" and in "Question eight:
the owner's connectivity setting".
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
  so no bus call can start it on the live radio with a half-written file;
- the read-back (step 11) does not use `systemctl status`,
  which exits 3 whenever any listed unit is inactive,
  which most of these are.

A step that fails at or after step 6 runs `on_failure`,
which unmasks NetworkManager's three units and stops and disables iwd's two,
so a failed run leaves the machine on NetworkManager rather than half switched.
`/etc/resolv.conf` is the one change the undo leaves behind,
because the link it writes is the file both daemons hand their servers to.
A run that is killed rather than failed leaves a state the guard mends at the next boot,
and "The states,
the lists and how each list ends" walks each of those states one by one.

```sh
#!/bin/sh
# /root/iwd-alone/the-switch
# Run as root in one shell, before a reboot the owner chooses.
#
# Every line stops the list when it fails, and a line that fails after the decisive step (step 6) runs
# the undo in `on_failure` first, so a list that fails leaves the machine on NetworkManager rather than
# half switched.  A list that is killed instead of failing leaves a state the guard mends at the next
# boot; "The states, the lists and how each list ends" names each of them.
#
# Running it a second time does what running it once does: every step is a write that replaces what is
# there, an `unmask`, an `enable` or a `mask`, and each of those answers the same twice.
set -eu

switched=false

on_failure() {
	status=$?
	if [ "$switched" = true ]; then
		return 0
	fi
	echo "the switch stopped at status $status; undoing the parts of it that were done, so this" >&2
	echo "machine stays on NetworkManager with nothing half switched" >&2
	systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service || true
	systemctl unmask iwd.service || true
	systemctl unmask --runtime iwd.service || true
	systemctl disable iwd.service iwd-wait-online.service iwd-alone-way-back.timer || true
	systemctl daemon-reload || true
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
#    that was interrupted.
install -d -m 0700 /var/lib/iwd-alone
rm -f /var/lib/iwd-alone/boots-judged
rm -f /var/lib/iwd-alone/reverted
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
#    to `enable`, which is why step 7 comes before it.
systemctl mask --runtime iwd.service

# 9. The passphrase, into iwd's own file, from NetworkManager's own reading of its store.  It comes after
#    the runtime mask, so no start of iwd can read a half-written configuration.  After the second moment
#    NetworkManager's packages are gone and the file this step wrote then is still there, so the step
#    writes nothing and says so.
if command -v nmcli >/dev/null 2>&1; then
	/usr/local/lib/iwd-alone/move-secret
elif [ -z "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' -print -quit 2>/dev/null)" ]; then
	echo "NetworkManager's packages are gone and iwd has no network file, so nothing here can write" >&2
	echo "one; the switch stops and undoes itself" >&2
	exit 1
fi

# 10. iwd's configuration, which is the last file the first boot needs.
install -D -m 0644 /root/iwd-alone/main.conf /etc/iwd/main.conf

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
# iwd.service is enabled and masked at the same time, so it is checked by its two links: `is-enabled`
# reports the runtime mask alone.
[ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] ||
	{ echo "iwd.service is not enabled for the next boot" >&2; exit 1; }
[ -L /run/systemd/system/iwd.service ] ||
	{ echo "iwd.service is not masked for this boot" >&2; exit 1; }
[ -e /etc/iwd/main.conf ] || { echo "/etc/iwd/main.conf is missing" >&2; exit 1; }
[ -L /etc/resolv.conf ] || { echo "/etc/resolv.conf is not the resolver's stub link" >&2; exit 1; }
# iwd's network file, checked without printing its name: one file, owned by root, mode 0600.
[ "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' | wc --lines)" = 1 ] ||
	{ echo "iwd does not have exactly one network file" >&2; exit 1; }
[ "$(find /var/lib/iwd -maxdepth 1 -name '*.psk' -printf '%m %u\n')" = "600 root" ] ||
	{ echo "iwd's network file is not root's, mode 0600" >&2; exit 1; }

switched=true
echo "the switch is written: NetworkManager's units are masked, iwd's are enabled, the guard is armed,"
echo "and nothing has restarted.  Reboot when you choose; after the reboot, the file /root/iwd-alone"
echo "holds the read-backs to run."
```

Then the reboot,
and after it these read-backs,
which are also what "Question eleven" waits for before the second moment:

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
# whether anything was refused by the profile while iwd came up (complain mode writes these lines)
journalctl --boot --grep='apparmor="DENIED"' --output=cat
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
- three enablements,
  of `iwd.service`,
  `iwd-wait-online.service` and `iwd-alone-way-back.timer`;
- `/var/lib/iwd-alone/`,
  which holds the guard's boot count and,
  once it fires,
  a line saying so;
- a runtime mask of `iwd.service` under `/run/systemd/system`,
  which the reboot ends;
- and,
  after the second moment,
  the copies of every package file an offline reinstall needs under `/var/cache/iwd-alone-way-back/`,
  which on this machine is five files,
  measured in a container of this machine's versions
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
  `networkmanager` and `wpa_supplicant`.

`/etc/NetworkManager/system-connections/` and its one file stay,
so the way back has the owner's own connection to return to;
the cost is a second root-only copy of the same passphrase,
and that cost is a question in "The questions left for the owner".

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
     a switch that never reached its masks.
     That state ends on NetworkManager:
     iwd is stopped and its waiter disabled,
     because iwd may have no configuration at all and a boot with both daemons enabled has them fight for
     the one radio.
     Only an edit by hand reaches this state,
     because a list that fails undoes itself and a list that is killed is before this state or after it.
   - `NetworkManager.service` masked and `iwd.service` enabled:
     the switch is complete,
     so this boot was iwd's to carry,
     and it is judged (steps 2 and 3).
     `NetworkManager.service` unmasked with `iwd.service` not enabled is no switch at all,
     and nothing changes.
2. In the judging branch it counts the boot in `/var/lib/iwd-alone/boots-judged`,
   stops with a line to the journal when the count is past the window
   (which is "Question nine:
   how many boots the way back watches"),
   finds the wireless device by `phy80211`,
   and gives it 90 s for a carrier and an IPv4 default route.
   The count is under `/var`,
   so the window lasts across boots;
   the earlier draft kept its stamp in `/run`,
   which meant every boot was judged for ever.
3. It writes what IPv6 did as one journal line and **never acts on it**:
   iwd's library gives the IPv6 family ten seconds and then stops listening for router advertisements for
   that connection (see "Router advertisements,
   the IPv6 address,
   and DHCPv6"),
   so waiting longer cannot help,
   and an IPv4-only network is not a failure of this link.
   "Question ten:
   what counts as the network being up" is where that choice belongs,
   and it is the owner's,
   not this page's.
4. When it acts,
   it writes the marker first,
   which is the one thing that tells a later run the machine is mid-way-back.
5. Then the packages,
   from the copies and from nothing else,
   while iwd is still running,
   so a copy that cannot be installed changes nothing else and leaves iwd carrying whatever it carries.
   It is skipped when NetworkManager is installed,
   and it answers 3 when it fails.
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
   puts the owner's connectivity file back if the switch moved it aside,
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
With the library fix installed on 2026-11-29 this figure is also the *old* daemon's:
the baseline boot the switch starts with re-measures it,
and if that boot shows a different figure the margin can be restated then.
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
- the first boot after the fix is the first boot on this machine where NetworkManager sends its solicitation at all,
  so the baseline boot "The moment" asks for is the only chance to see what NetworkManager does now.
  Its journal is what the switch reads before it changes anything,
  and it is also what the way back's own NetworkManager will be.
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
  and this page's baseline boot would show it before the switch does anything.

### The second moment: removing the packages, and the way back after it

After the first boot has held,
and after the second arm of the third rehearsal has shown the way back on this machine while the packages
are still installed.

What the way back needs it needs with no network at all,
so the step before the removal is a copy,
and the copy step works out its own list rather than taking one from this page:
the two packages,
then the packages their `Depends On` lines name,
and of those,
every one that no other installed package requires,
because an orphan clean-up after the removal takes exactly those and a reinstall would then ask a
repository for them with no network.
It goes one level deep and not further,
and two things catch what that misses:
the read-back at the end of the step,
which wants one file per name at the version installed now,
and the reinstall itself,
which `pacman` refuses if a dependency is not there.
Neither the machine's set nor the container's needed more than one level.
The list comes from two commands:
`pacman --query --info networkmanager wpa_supplicant` for the dependencies,
and `pacman --query --unrequired --deps --quiet` for the installed packages nothing else requires.
On this machine that is `libndp`,
`libnewt` and `libteam`:
`libmm-glib` and `mobile-broadband-provider-info` are needed by `modemmanager`,
which stays,
so they are not in the set.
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
#    /var/cache/iwd-alone-way-back, which is the only place the way back reads.
/root/iwd-alone/the-copies

# 3. The applet, its framework and the two plugins nothing requires, which cannot give a link anyway.
#    The list does not ask a question: what it removes is printed at step 2's copies and in the removal's
#    own summary, and a list that stops to ask cannot be finished by a shell.
pacman --remove --noconfirm plasma-nm networkmanager-qt networkmanager-openvpn \
	networkmanager-vpn-plugin-openvpn libnma-gtk4 libnma-common

# 4. The daemon and the supplicant only it used.  After this line the copies are the only way back.
pacman --remove --noconfirm networkmanager wpa_supplicant

# 5. Read back: the daemon's programs are gone and the copies are still the whole set.
if command -v NetworkManager >/dev/null 2>&1; then
	echo "NetworkManager is still installed" >&2
	exit 1
fi
if command -v wpa_supplicant >/dev/null 2>&1; then
	echo "wpa_supplicant is still installed" >&2
	exit 1
fi
while IFS= read -r name; do
	installed=$(sed -n "s/^$name //p" /root/iwd-alone/the-copies-installed)
	found=
	for candidate in /var/cache/iwd-alone-way-back/"$name"-"$installed"-*.pkg.tar.zst; do
		[ -e "$candidate" ] && found=$candidate
	done
	[ -n "$found" ] || { echo "the copies no longer hold $name" >&2; exit 1; }
done </root/iwd-alone/the-copy-names

echo "NetworkManager's packages are gone and the copies are the whole set a reinstall needs."
echo "Nothing removes /var/cache/iwd-alone-way-back: it is the way back."
```

```sh
#!/bin/sh
# /root/iwd-alone/the-copies, which the second moment runs as its step 2.
#
# Copies into /var/cache/iwd-alone-way-back every package file an offline reinstall of NetworkManager
# needs, at the version installed now.  The set is worked out, not taken from the page: the two packages,
# and of everything a reinstall of them needs, every package that the removal would leave unrequired, so
# that an orphan clean-up afterwards cannot take a library the reinstall would then ask a repository for.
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
			"libnma-gtk4 libnma-common networkmanager wpa_supplicant", removal, " ")
		for (i in removal) removed[removal[i]] = 1
	}
	/^Name *:/ { name = $3; names[++count] = name; next }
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

echo "the copies hold, at the versions installed now:"
while IFS= read -r name; do
	echo "  $name"
done <"$list"
# The apparent size, not the disk use: these files are copies of files already on the same filesystem, so
# `du` counts shared extents once and a copy of a reflinked file reads as almost nothing.
du -ch --apparent-size --total "$copies"/*.pkg.tar.zst | tail --lines=1
```

What the two lists came to on this machine,
measured in a container of this machine's versions with its cache condition reproduced
(`libndp` 1.9-1.1 in the cache and 1.9-1.2 installed):

On this machine,
the two commands name five files and no more,
which is the read-only check the owner can repeat before the second moment:

- `networkmanager-1.58.1-3-x86_64.pkg.tar.zst`,
  4231256 bytes (the cache holds it);
- `wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst`,
  3015783 bytes (the cache holds it);
- `libndp-1.9-1.2-x86_64_v4.pkg.tar.zst`,
  20552 bytes (the cache holds only 1.9-1.1,
  so this one is fetched);
- `libnewt-0.52.25-2.1-x86_64_v4.pkg.tar.zst`,
  107340 bytes (the cache holds it);
- `libteam-1.32-3.1-x86_64_v4.pkg.tar.zst`,
  118638 bytes (the cache holds it).

The total is 7493569 bytes,
about 7.15 MiB,
measured with `ls -l` over the five and a sum.
`du` is not the tool for this:
the copies share their extents with the files in the cache,
and `du` counts a shared extent once,
so a reflinked copy reads as almost nothing (6.0K was what it printed for a copy set of megabytes).

In a container of this machine's base image the same step names twelve files,
and that is not a defect in it:
`steam` and `lib32-libnm` are not installed there,
so `libnm` is left unrequired and must be copied,
and `gpm`,
`pcre`,
`slang` and `pcsclite` are required by nothing else in that container either.
The container's set is a *larger* one,
so the offline reinstall run there shows the harder case,
and the machine's own set is the five above.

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
remove is gone was run,
not argued (cell `c2-02`):
in a container with the same packages,
both removal stages ran,
`pacman --query --unrequired --deps --quiet` showed the three libraries and they were removed,
the container's own link was taken down,
and the design's own `way-back --packages-only` installed every file from the copies and answered 0.
The control in the same arm is what makes it a measurement (cell `c2-03`):
the same command with one copy taken away,
still offline,
answered 3 and installed nothing,
and putting the copy back made it work.
The runs' output is in the evidence folder named in "The states,
the lists and how each list ends".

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
The return path is shown by the second arm of the third rehearsal and by the container runs above;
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

# The files this design added, by their literal paths.  The network's own file is a glob, so its name,
# which is the network's, is never printed.
rm -f /etc/iwd/main.conf
rm -f /var/lib/iwd/*.psk
rm -f /etc/systemd/system/iwd-wait-online.service
rm -f /etc/systemd/system/iwd-alone-way-back.service
rm -f /etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload
rm -f /var/lib/iwd-alone/boots-judged
rm -f /var/lib/iwd-alone/reverted
rm -f /var/lib/iwd-alone/way-back-in-progress
rm -f /var/lib/iwd-alone/20-connectivity.conf.moved-aside
rm -f /var/cache/iwd-alone-way-back/*.pkg.tar.zst
# The programs last, so a run that is interrupted above can be started again.
rm -f /usr/local/lib/iwd-alone/move-secret
rm -f /usr/local/lib/iwd-alone/wait-online
rm -f /usr/local/lib/iwd-alone/way-back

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
iwd's network file gone,
`/etc/iwd/main.conf` gone,
this design's three units and three programs gone,
the guard's folder and the copies gone,
and `/etc/resolv.conf` still the resolver's stub link,
which is right under NetworkManager as it was under iwd,
so it needs no hand work.
`/var/lib/iwd` and `/etc/iwd` stay,
empty,
because the iwd package owns the first and the switch created the second;
an empty configuration folder changes nothing.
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

## The questions left for the owner

Each question says,
in plain words,
what the choice is;
how each option works;
what it stores or changes for good;
what it gives up;
one example taken from this machine's shape (and holding no private detail);
a ranking with the reason for every adjacent pair;
and what changes on this page if the owner picks something other than the recommended option.
The recommendation is this design's pick,
and the design holds whichever option the owner chooses:
nothing beyond "What the owner's yes covers" is settled until the owner answers.

Three words this part uses,
because a question that leans on the page's own shorthand is a question a reader cannot answer:

- **the guard**:
  the timer and script that run half a minute after every boot,
  judge whether iwd brought the wireless link's IPv4 default route,
  and put NetworkManager back if it did not;
- **the way back**:
  what the guard does when it acts,
  and what `way-back --force` does when the owner asks for it;
- **the second moment**:
  the later step that removes NetworkManager's packages,
  days after the switch's first boot has held.

Two more,
where a question uses them:
a **masked daemon** is a program whose unit file has been replaced by a link to `/dev/null`,
so nothing can start it;
and **the router's lease table** is the list of addresses the router has handed out,
which is where a new device shows up first.

The first draft had seven questions and settled six things in its text instead of asking.
Those six were questions eight to twelve;
this revision adds two more,
because the second gate read found decisions the text still made on its own:
the second part of question three (whether the first boot already carries the per-network address),
and question thirteen (what a fired way back leaves behind).
The two decisions that were buried in an option's text are written out as choices:
the waiter's IPv4-only rule,
its 90 s bound and the guard's thirty seconds (question ten),
and the first boot's address randomization (question three,
second part).

### Question one: how iwd names its resolver

- `systemd` (recommended):
  iwd calls `systemd-resolved` over the system bus for the link's servers and search domains
  (`SetLinkDNS`,
  `SetLinkDomains`),
  and `/etc/resolv.conf` becomes a link to `/run/systemd/resolve/stub-resolv.conf`.
  Stores nothing new;
  the machine's resolver is enabled and active already.
  Gives up nothing here.
  Example:
  a name asked for on `wlan0` is answered through the local stub at `127.0.0.53` exactly as it is today.
- `resolvconf`:
  iwd runs the `resolvconf` program with the link's servers,
  and `/etc/resolv.conf` is left as `resolvconf` writes it,
  which on this machine means a link to `/usr/sbin/resolvconf`'s target.
  Stores a dependency on the `/usr/sbin/resolvconf` symlink,
  today a link to `resolvectl`.
  Gives up the independence from that link,
  and adds a child process per change.
- `none`:
  iwd records no name servers at all,
  and `/etc/resolv.conf` is whatever was there.
  Gives up name resolution for every network the machine joins,
  which no other program would then set.
  Example:
  `getent hosts` answers nothing,
  and every program that resolves a name hangs until it times out.

Ranking:
`systemd` > `resolvconf` > `none`,
because `systemd` needs no child process and no symlink that a package update can move,
`resolvconf` needs both but still resolves names,
and `none` leaves the machine without name resolution.

`none` stays in the list although it ranks last,
because it is one of the three values `iwd.config(5)` gives the setting,
so a reader who opens the manual will meet it,
and because it is a real choice for a machine whose resolver another program feeds.
It is not an option listed to be dismissed:
if the owner picks it,
step 2 of the switch's list is dropped and the loss is the owner's.

If the owner picks `resolvconf`,
the switch's step 3 changes from the stub link to nothing,
and the way back's note that "the link answers in both stacks" becomes the `resolvconf` writer's own file;
if `none`,
step 3 is dropped and the page's loss in "The name-resolution handoff" becomes the owner's.

### Question two: what stands behind `network-online.target`

- One new waiter (recommended):
  `iwd-wait-online.service`,
  wanted by and ordered before `network-online.target` exactly as NetworkManager's waiter was,
  running a short script (its whole text is in "Every file") that waits for the wireless device's carrier
  and an IPv4 default route.
  Stores a unit file and one small program for good.
  Gives up nothing:
  the four units behind the target are not touched.
  Example:
  `incus.service`,
  which `Requires=network-online.target`,
  still cannot start before the link is up.
- A drop-in for each of the four units that clears `Wants=` and `After=`:
  four small files in `/etc/systemd/system/*.d/`.
  Stores four drop-ins.
  Gives up the ordering `incus.service` requires,
  so enabling incus later would start it before the link
  and its first start would fail.

Keeping NetworkManager's own waiter by keeping the package is not offered:
it is the one package the direction removes,
and a waiter for a daemon that is not there is a unit that never succeeds.

Ranking:
the new waiter > the four drop-ins,
because the waiter keeps the ordering every one of the four units asks for,
and the drop-ins give up `incus.service`'s requirement to buy one less unit file.

If the owner picks the drop-ins,
the waiter's file,
its enablement and its program leave the switch,
and the way back stops disabling it.

### Question three: which address the access point and every peer sees

The choice here is the address the card presents to the network from the second boot on.
Whether the first boot already carries it is the next question and a separate one:
the second gate read's finding 12 is that the earlier draft bundled the two,
so an owner could not say "the permanent address first,
then a per-network one",
which is what the design recommends.

The words:
`network` derives an address from the network's name and the card's permanent address,
so the same network always sees the same address;
`once` picks a random address at each start;
`disabled` leaves the card's permanent address in place;
and an IPv6 address formed by **EUI-64** carries the hardware address in its last 64 bits,
while one formed by **stable-privacy** carries a hash instead.

- A per-network address (`network`;
  recommended):
  iwd derives an address from the network's name and the card's own address,
  the same one on every connection to that network.
  Stores one line in `/etc/iwd/main.conf`.
  Gives up the card's permanent address as what the network sees:
  the router sees a new device once,
  with a new IPv4 lease,
  and a reservation or access list keyed on today's address stops matching.
  Example:
  a router that has a fixed-address reservation for today's address hands the machine a different one,
  and the reservation sits unused.
- The card's own address (`disabled`):
  nothing is changed;
  the IPv6 address is EUI-64 and so carries the card's address.
  Stores one line.
  Gives up the hiding of the card's address from the access point and from every peer on the link,
  which today's stable-privacy IPv6 identifier does hide.
  Example:
  a shop or hotel network can follow the machine from visit to visit by the address alone.
- A new random address at each start (`once`):
  iwd picks a random address when it starts.
  Stores one line.
  Gives up stability across reboots and reconnects,
  so a router-side reservation is right only until the next start.
  Example:
  a reservation made today never matches after the next reboot.

Ranking:
`network` > `disabled` > `once`,
because `network` hides the card's address from every peer and costs one new lease,
while `disabled` exposes the card's address everywhere to avoid that one lease;
and `disabled` > `once`,
because `disabled` keeps every router-side rule working and `once` breaks them at every start.

Every option gives up the stable-privacy IPv6 identifier this machine has today,
because iwd forms the identifier itself and cannot make that form:
that cost is the same in all three and is not what separates them.

What the page cannot read,
and the owner can say:
whether the router holds a reservation,
an access list or a port forward keyed on the address the machine has today.

If the owner picks `network`,
the file the switch writes one boot later carries that line.
If `disabled` or `once`,
it carries that line instead and nothing else on the page changes.

### Question three, second part: whether the first boot already carries that address

Only for `network` and `once`,
which change the card's address while the link is up;
ask it only if question three answered one of those.

- One boot later (recommended):
  the first boot's `/etc/iwd/main.conf` says `disabled`,
  and one boot later the second file says the option from question three and iwd is restarted.
  Stores two versions of one file,
  of which the second stays for good.
  Gives up one extra step and one restart on a running link.
  Example:
  the switch's own boot keeps the address the router has in its table today,
  and the connection after it is the one that looks like a new device.
  If the restart does not bring the link back,
  the way back is the first file again and a restart:
  `install -D -m 0644 /root/iwd-alone/main.conf /etc/iwd/main.conf` then `systemctl restart iwd.service`,
  which is what the page's "AddressRandomization by network,
  once the link has held" already runs in the other direction.
- On the first boot:
  the same final file from the start.
  Stores one version.
  Gives up today's router-side behaviour on the day the daemon changes,
  and puts a driver-dependent address change on the same boot as the daemon change
  (iwd's own comment:
  a change that loses a race "would result in a failed connection").
  Example:
  the first connection under iwd arrives as a new device,
  and if the address change fails the connection fails,
  on the one boot where the return path is also new.

Ranking:
one boot later > the first boot,
because the switch's boot then changes one thing at a time,
and the address change lands on a boot that has already come up once under the new daemon.

### Question four: whether the packages go in the same week

- After the first boot has held,
  and then a week (recommended):
  the switch's first moment now,
  the second moment in "The second moment" a week later,
  with the package files copied before the removal.
  Stores the copies (see "The second moment" for the five files and their measured size)
  for a week and then for the way back's lifetime.
  Gives up nothing but a week of carrying a masked NetworkManager and its packages.
  Example:
  iwd fails on the third boot of the week,
  the guard puts NetworkManager back with its packages still installed,
  and the reinstall from the copies is not needed at all.
- In the same boot:
  both moments in one go.
  Stores the same files.
  Gives up the chance to see the first boot fail with the packages still installed,
  which is the shortest way back there is:
  a week in which nothing fails is the only thing that makes the copies the last resort rather than the first.
  Example:
  the first boot under iwd fails,
  and the way back has to reinstall NetworkManager from the copies before it can start it,
  which is a step longer than it would have been a week earlier.
- Never:
  the direction's "no NetworkManager" is not reached,
  and the machine carries a masked NetworkManager indefinitely.
  Example:
  `pacman --query networkmanager` still answers after a year.

Ranking:
after a week > in the same boot > never,
because a week makes the copied files a fallback rather than the only path,
the same boot still has a way back but a longer one,
and never leaves the direction unmet.

If the owner picks "in the same boot",
the copies,
the removal and the way back's reinstall step happen in one evening,
and the third rehearsal's second arm is skipped.

### Question five: whether the passphrase lives in two files

- Keep NetworkManager's connection file (recommended):
  `/etc/NetworkManager/system-connections/` keeps the owner's own definition,
  root-owned and mode 0600.
  Stores a second copy of the same passphrase.
  Gives up the single-copy property of the move.
  Example:
  after a way back,
  the Wi-Fi comes back with the powersave setting,
  the IPv6 mode and every other value the owner ever set,
  because the file was never touched.
- Delete it,
  at the second moment:
  one copy,
  in iwd's store.
  Gives up the faithful return:
  the way back would have to write a fresh connection from iwd's file,
  and everything the original carried besides the name and the passphrase would be gone.

Ranking:
keep it > delete it,
because a guard that fires unattended should restore the connection the owner actually has,
and two root-only copies of one secret add no new exposure,
only a second place to look.

If the owner picks deletion,
one step joins the second moment:
`rm` of that one file at its literal path.
The path is the connection's name and not the network's,
which the earlier draft got wrong:
NetworkManager names the file after the connection,
so the session reads it the way the mover does,
with `nmcli --escape no --terse --fields TYPE,NAME connection show`,
and adds the `.nmconnection` suffix.

### Question six: whether iwd's profile is enforced

- Leave it in complain mode (recommended for now):
  no change;
  the profile logs what it would refuse and lets it through.
  Stores nothing.
  Gives up the profile's mediation,
  which today's state already gives up.
  Example:
  iwd writes a `/proc` setting the profile does not name,
  and the boot carries on with one line in the audit log.
- Enforce it,
  after the first rehearsal:
  flip `flags=(complain)` to `flags=(enforce)`,
  reload that one profile with `apparmor_parser --replace /etc/apparmor.d/iwd`,
  and put each needed rule in `/etc/apparmor.d/local/iwd`,
  which the profile already includes.
  Stores a local rules file and one changed line in the distribution's profile.
  Gives up the ability to adjust the profile without a denial to read first,
  and gives up a working boot if a rule iwd needs is missing while nobody is at the keyboard.
  Example:
  a missing rule for `addr_gen_mode` refuses one `/proc` write,
  iwd forms no link-local address,
  and the boot's link never comes up while nobody is at the keyboard.
  What it would have to cover,
  beyond what the profile allows today:
  `addr_gen_mode` and `disable_ipv6` under `/proc/sys/net/ipv6/conf/`,
  and a `dbus` rule for the resolver calls.

Ranking:
leave it > enforce it,
because switching the daemon and the profile in the same boot puts two unknown changes on one return path,
and the rehearsal that would find a missing rule is the first rehearsal,
which runs the profile only in complain mode unless it is repeated under enforcement.

If the owner picks enforcement,
the switch gains one step after the first boot has held,
and the first rehearsal gains a second arm with the profile enforcing.

### Question seven: how far "no NetworkManager" reaches

- Leave `libnm` and `lib32-libnm` installed (recommended):
  they are what `steam` and `proton-cachyos-slr` link against,
  and nothing else uses them once the packages are gone.
  Stores two libraries and their files.
  Gives up the complete absence of NetworkManager's code from the machine.
  Example:
  Steam starts as it does today with no library missing.
- Remove them too,
  after Steam:
  this needs `steam` and `proton-cachyos-slr` removed first,
  because `pacman` refuses to break their dependency.
  Stores nothing.
  Gives up Steam and Proton on this machine until something provides that library.
  Example:
  a game that launches today ends at start-up with a missing `libnm.so`.

Keeping `networkmanager-qt` as well,
for a later applet,
is not offered:
the framework exists to drive the daemon this change removes,
and a package whose purpose is gone invites it back.

Ranking:
leave them > remove after Steam,
because the two libraries cost nothing and break nothing,
and removing them costs Steam and Proton.

### Question eight: the owner's connectivity setting

`/etc/NetworkManager/conf.d/20-connectivity.conf` is the owner's own file from 2026-11-18:
it points NetworkManager's connectivity check at Cloudflare's empty response.

- Keep it where it is (recommended):
  nothing moves;
  the file is inert while `NetworkManager.service` is masked,
  and the way back's NetworkManager reads it again the moment it starts.
  Stores nothing new,
  changes nothing.
  Gives up nothing.
  Example:
  a way back that fires at 3 a.m. restores exactly the connectivity behaviour the owner chose.
- Move it aside:
  `install -D -m 0600` into `/var/lib/iwd-alone/20-connectivity.conf.moved-aside`,
  then remove the original.
  Stores a second copy for as long as the move lasts.
  Gives up nothing,
  and the way back puts it back.
  Example:
  a reader who lists `/etc/NetworkManager/conf.d/` finds nothing that configures a masked daemon.
- Delete it at the second moment:
  the file is gone and only NetworkManager's packaged default remains.
  Gives up the owner's choice:
  a restored NetworkManager would check the distribution's own address,
  not Cloudflare's.
  Example:
  after a way back,
  NetworkManager asks the distribution's own endpoint,
  and the answer the owner wanted is gone with the file.

Ranking:
keep it > move it aside > delete it,
because keeping it changes nothing and returns everything,
moving it aside changes one line of the switch for the same return,
and deleting it loses a setting the owner asked for and the way back cannot restore.

If the owner picks either of the other two,
one step joins the switch (see "Every command in order") and no other part of the page changes:
the way back already restores the file when it finds a moved-aside copy.

### Question nine: how many boots the way back watches

The words:
the guard counts the boots it has judged in `/var/lib/iwd-alone/boots-judged`,
and the **window** is the number it stops at.
A boot whose link fails inside the window ends with NetworkManager back and iwd masked;
outside it,
nothing is judged and an iwd that fails stays failed.

- Five boots (recommended):
  the guard judges each boot until five have been counted.
  Stores one small file.
  Gives up the guard from the sixth boot on:
  an iwd that fails then is mended by nothing,
  on a machine with no wired interface,
  and the way back by hand is the remedy.
  The count is reset by running the switch's command list,
  and the switch's list is now one that can be run again after a way back has fired,
  which the second gate read's finding 1 showed it could not.
  Example:
  a router that is off during one boot brings NetworkManager back;
  five years later,
  an update breaks iwd's association and nothing puts NetworkManager back,
  so the owner types `way-back --force` at the keyboard.
- One boot,
  the switch's own:
  the same file,
  with the window closing after the first boot.
  Stores the same small file.
  Gives up a second chance:
  a first boot that fails for a reason the owner can fix in one step (a passphrase typed wrong,
  a network out of range) ends with NetworkManager back for good.
  Example:
  a neighbour's router is briefly out of range on the switch's own boot,
  and the experiment ends there.
- Until the owner disarms it:
  the same file,
  with no window.
  Stores nothing that expires.
  Gives up the assurance that a boot months later cannot undo the move without anyone noticing.
  Example:
  a router that is slow after a power cut puts NetworkManager back for good,
  and the owner learns it by finding NetworkManager running.

Ranking:
five > one > until the owner disarms it,
because five covers the switch and its first days without arming a permanent surprise,
one leaves no room for a first-boot mistake that is cheap to fix,
and a permanent guard makes every later boot a judgement nobody asked for.

If the owner picks another number,
it is one line in `way-back` (`armed_boots`) and one sentence here.

### Question ten: what counts as the network being up, and how long it waits

- An IPv4 default route through the wireless device,
  waited for 90 s (recommended):
  both the waiter and the guard use that test,
  and neither looks at IPv6 or at name resolution.
  The guard begins its wait 30 s after boot,
  which is this design's figure and not a measurement:
  thirty seconds is early enough that a broken boot is mended before the owner reaches for a keyboard,
  and late enough that a healthy one usually has its route already
  (this machine's under NetworkManager arrives at 40.69 s,
  which the guard's own 90 s covers),
  and the veto on that figure is open like the others.
  Stores nothing.
  Gives up noticing an IPv6-only network or a resolver failure,
  and a working IPv4 link with no IPv6 is treated as a success.
  Example:
  on a network whose router advertises no IPv6,
  this machine is up and `network-online.target` is reached,
  and nothing reverts ten minutes later.
- An IPv4 or an IPv6 default route,
  whichever arrives,
  within 120 s:
  the same script with an `ip -6 route show default` alternative and a longer bound.
  Gives up the same-day clarity of the guard's decision,
  because an IPv6-only success is a state the rehearsal cannot produce on this machine,
  and a bound that fits both families is longer than a boot needs.
  Example:
  a network that hands out an IPv6 route and no IPv4 one counts as a success,
  and nothing on this machine has ever been able to show that case.
- An IPv4 default route within 60 s:
  the same script with a smaller margin over the 18.2 s this machine measured from NetworkManager.
  Gives up the margin:
  a slow DHCP server,
  a suspend on the way up,
  or a router that answers late ends in a way back that was not needed.
  Example:
  a router that answers the first DHCP request at 70 s puts NetworkManager back
  while the link was about to come up.

Ranking:
90 s IPv4 > 60 s IPv4 > IPv4 or IPv6,
because 90 s keeps the measured 18.2 s inside a margin that costs only a failed boot's length,
60 s buys a shorter failed boot at the price of reverting on a slow router,
and the two-family test buys an IPv6-only case this machine has never had at the price of a state neither
rehearsal nor way back can test.

What the owner is really being asked:
whether a boot with IPv4 and no IPv6 counts as a failure.
This design says no,
because iwd gives IPv6 ten seconds and then stops,
so the failure would be restored by a way back that has no better IPv6 than iwd does.

### Question eleven: which boot the switch happens at

- The first boot after the owner's yes,
  preceded by one boot on NetworkManager with the library fix
  (recommended):
  the baseline boot's journal is read,
  then the switch's commands run,
  then the machine reboots into iwd alone.
  Stores nothing by itself.
  Gives up one boot's time.
  Example:
  the baseline boot is where a reader first sees whether NetworkManager still logs
  "failure sending router solicitation",
  which the record's own "Open" item asks.
- A boot the owner names later:
  the same commands,
  run before a boot that suits the owner's own work.
  Gives up the freshness of the baseline readings,
  and leaves the switch pending indefinitely if nothing names a boot.
  Example:
  the owner names the weekend after a release,
  and the baseline's journal is a week old when the switch runs.
- The same evening's boot,
  without the baseline:
  the commands run and the machine reboots once.
  Gives up the one chance to see what NetworkManager does with the fix,
  so the way back's NetworkManager is an unknown,
  and the 18.2 s figure stays the old daemon's.
  Example:
  the machine reboots into iwd the same evening,
  and no journal on it ever shows the fixed library's first boot under NetworkManager.

- Right now,
  live,
  in this session:
  NetworkManager is stopped at the moment iwd starts,
  so no reboot is needed.
  Stores nothing by itself.
  Gives up the link for the length of an association and a DHCP exchange,
  ends every session that reaches the machine from outside,
  orphans a rental in flight,
  and tests a path no later boot uses,
  because the guard judges the boot after this one and this is not a boot.
  Example:
  the agent session that runs the switch ends with the link it was using.

Ranking:
the baseline boot first > a boot named later > no baseline > live,
because the baseline costs one boot and answers a question the record left open,
a boot named later costs nothing but time and leaves the readings older,
no baseline leaves the way back's own daemon unmeasured,
and live gives up the link,
every session on the machine,
and the guard's only test,
for a saving of one reboot.

### Question twelve: whether the first rehearsal is run

- Run it (recommended),
  before the switch:
  one module load as root,
  a container of the repository's base image,
  two network namespaces,
  iwd as a station and as an access point,
  and the checks in "First rehearsal".
  Stores nothing on this machine.
  Gives up a container's worth of scratch space,
  an hour of somebody's attention,
  and one `modprobe`.
  Example:
  it is the only place where a wrong `[Security]` group,
  a wrong file name,
  or a `/proc` write the profile forbids shows up before a boot depends on it.
- Skip it,
  and let the third rehearsal be the test:
  the switch's own boot is the first time anything runs.
  Gives up the chance to find those defects cheaply,
  and gives up the AppArmor audit lines that question six's enforcement option needs.
  Example:
  a wrong `[Security]` group is found by the machine coming up on NetworkManager after a failed boot,
  instead of by a container an hour before it.

Ranking:
run it > skip it,
because it is the only step that finds a broken network file before a boot,
and it is one module load.

If the owner picks skipping,
nothing else on the page changes;
the third rehearsal's first arm simply carries the whole risk.

### Question thirteen: what a fired way back leaves behind

The words:
when the guard finds that iwd brought no IPv4 route inside its bound,
it acts,
and what it leaves is this question.
This is one of the five the second gate read listed as decided in the text and never asked.

- iwd stays off until the owner turns it on again (recommended,
  and today's behaviour):
  the guard masks `iwd.service` and disables its own timer,
  and putting iwd alone back is the switch's list.
  Stores a mask on one unit.
  Gives up a second try after a cause that cleared by itself:
  the experiment ends at the first failed boot,
  whatever the cause.
  Example:
  a router that was off during one boot ends the move even though it is back at the next one,
  and the owner finds NetworkManager running and iwd masked.
- iwd is tried again at the next boot while the window lasts:
  the guard puts NetworkManager back for this boot only,
  leaves `iwd.service` enabled,
  and the next boot is judged again.
  Stores nothing beyond the count.
  Gives up a quiet machine:
  both daemons are enabled for every boot inside the window,
  so every such boot starts both and the guard has to stop one of them,
  which is the "NetworkManager unmasked with iwd enabled" answer in "The states,
  the lists and how each list ends".
  Example:
  after the router comes back,
  the next boot is on iwd alone again with nobody touching the machine.

Ranking:
iwd stays off > iwd is tried again,
because a guard that has just failed should leave one daemon in charge,
and trying again keeps two enabled and makes the guard choose at every boot inside the window.

If the owner picks the second option,
two things change in `way-back`:
it writes the progress marker,
masks nothing,
and re-enables the timer rather than disabling it,
and its first branch stays as it is.
The table gains one row,
and the page says so where the state is described.

## The gate read of 2026-11-30, finding by finding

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
The control in the same arm is what makes it a measurement (cell `c2-03`):
the same command with one copy taken away,
still offline,
returned 3 and installed nothing.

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
the new evidence folder keeps every cell's output in full,
the design's own files as they were installed,
and the fixture recipe;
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
Cell `c1-01`'s log holds the mover's whole output and no name is in it.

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
`tools/hwsim.c` line 296),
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

## The gate read of 2026-11-29, finding by finding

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
the copied set is five files that hold neither `wpa_supplicant` nor `libnma-*`,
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
the third rehearsal (a second arm that fires the way back on purpose before the packages go),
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
the baseline boot in "The moment";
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
  with the whole of each run's output in
  `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/the-lists-run-in-a-container-2026-11-30/`;
- the first revision's way-back runs,
  from eight states of the machine,
  in `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/way-back-run-in-a-container-2026-11-30/`;
- the mover's escaping,
  read back by ell's own parser in the same kind of container;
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
- no start of NetworkManager that hangs inside systemd:
  the branch that answers a start that never becomes active was run,
  and a start that wedges before systemd can say anything is left to the machine,
  where the check is `systemctl is-active NetworkManager.service` from a second terminal while the way back
  is in its 90 s poll;
- no browser render of the page itself:
  `pandoc --from=gfm --to=html5` is the render this repository asks for,
  and it was run over this file.

What **was** run,
and where it is written down:
every list,
from every start state and every interruption point,
in disposable containers of this repository's base image,
as the cells of "The states,
the lists and how each list ends",
with the whole output in the evidence folder named there;
the second moment,
the orphan clean-up,
the offline reinstall and its control;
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

- every question in "The questions left for the owner";
- the first rehearsal,
  which asks for one module load as root,
  and whose first open question is whether a radio created through generic netlink inside an unprivileged
  container's namespace appears there on this kernel;
- a second arm of the first rehearsal with `iwd.service` running the daemon,
  which is the only way the unit's sandbox is exercised;
- the link's absence during the switch's boot and during a way back:
  no figure is given here,
  and the second arm of the third rehearsal measures it;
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
  which the second arm of the third rehearsal measures.

## Sources

Every source below was read at the commit named in its link.
Every one of the iwd,
ell and kernel links was loaded in a browser on 2026-11-29,
and each anchor's line was compared with the same clone;
the check and its output are in this run's `keep/`.
The two `mac80211_hwsim` links point at `torvalds/linux` tag `v7.3`,
whose path under `drivers/net/wireless/virtual/` is the one the installed module sits under;
the distribution's own kernel tag was not fetched.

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
[iwd-hwsim-create-id]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#296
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
