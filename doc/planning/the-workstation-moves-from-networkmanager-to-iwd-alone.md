# The workstation moves from NetworkManager to iwd alone: the rehearsal, the switch, and the way back

Status at 2026-11-30T02:43:01-05:00:
agent-written,
unapproved and non-final;
the owner declares completion,
part by part,
and nothing on this machine changes until then.
This is the second draft.
The first was written 2026-11-29T21:21:52-05:00,
and a gate read of it on the same day
(`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/gate-read-of-2026-11-29-a-second-pass-read.md`)
found seventeen things to answer.
Every one is answered here,
where it changed the page and where it did not,
in "The gate read of 2026-11-29,
finding by finding".
What changed most:
the way back now installs what the link needs before it takes anything away,
never masks this design's own units,
and was run to the end in a container from seven states;
the guard is armed for a stated number of boots
and records IPv6 instead of acting on it;
the passphrase mover escapes what iwd's file format requires
and was read back by iwd's own parser;
the first rehearsal's topology and its claims are corrected;
and the page now says what the library fix installed on 2026-11-29 changes.
What this page is:
the design of the rehearsal,
the switch and the way back
for the direction the owner chose,
written so that a person who knows none of this can decide from it,
and so that a reader who knows only that this machine reaches the world over Wi-Fi can follow every part of it.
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
[`src/crypto.c`, lines 524 to 546][iwd-passphrase-valid]) iwd writes it itself after a successful connection,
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
`iwctl station wlan0 disconnect` then `iwctl station wlan0 connect`,
two commands the owner has once iwd alone is in place.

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
  ([`tools/hwsim.c`, the create path at lines 1907 to 1960][iwd-hwsim-createradio]);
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
  each need in the same call;
  `--nointerface` exists too
  (`hwsim --help`,
  and `HWSIM_ATTR_NO_VIF` in [`tools/hwsim.c`, lines 1956 to 1958][iwd-hwsim-novif]) and is not used,
  because the rehearsal wants the interface;
  the radio is destroyed when the `hwsim` process that created it exits
  (`HWSIM_ATTR_DESTROY_RADIO_ON_CLOSE`,
  [line 1909][iwd-hwsim-destroy-on-close]),
  so each `hwsim` process is kept alive for the length of the rehearsal;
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
namespace on this kernel is the first thing the rehearsal must show and was not measured for this page;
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

### The rehearsal of the way back, run in a container on 2026-11-30

The way back is the one piece every other step depends on,
so it was run to its end before this page was revised.
It ran in two disposable containers of the repository's base image,
with the same `iwd`,
`networkmanager`,
`wpa_supplicant` and `ell` packages the machine has
(`iwd 3.12-2.1`,
`networkmanager 1.58.1-3`,
`wpa_supplicant 2:2.12-2.1`,
`ell 0.83-1.1`),
a real system service manager,
the design's own unit files in the places the switch puts them,
and the design's own `way-back` script at the byte the page prints.
What each state is and what each run printed is in
`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/way-back-run-in-a-container-2026-11-30/README.md`.
Eight states were run:

- iwd alone brought the link:
  the guard logs it,
  records the IPv6 state and changes nothing;
- iwd alone brought no IPv4 route,
  packages installed:
  NetworkManager comes back and iwd is masked;
- the second moment:
  NetworkManager and `wpa_supplicant` reinstalled from the copies with no network at all;
- the switch interrupted before its masks:
  the guard leaves both daemons alone;
- the way back interrupted after it handed the radio over:
  the next run finishes it;
- the way back interrupted before NetworkManager started:
  the next run starts it and finishes;
- the copies gone:
  the guard refuses,
  changes nothing,
  and leaves iwd running;
- NetworkManager cannot start:
  the guard puts iwd back and leaves NetworkManager disabled,
  so the next boot tries again.

What this rehearsal does **not** show:
that the real card comes back under NetworkManager,
that a real access point is joined after the way back,
and anything about the machine's own boot ordering.
Those belong to the second arm of the third rehearsal above.

### The ranking

First,
the simulated radios in a namespace;
second,
a rented machine;
third,
no rehearsal with the switch and its way back as the test.

The names are the rehearsal names above,
not a renumbering,
which the earlier draft mixed up.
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

Every step of the command list stops the list when it fails.
The earlier draft said "run these in this order" and nothing about a failure,
and that is a defect rather than a wording:
the list's safety rests on the secret mover succeeding before NetworkManager is masked,
so a list that carried on after a failed mover would mask the only working daemon,
leave iwd with no network file,
and hand the first boot to a guard whose way back had nothing to go back to.
The list below therefore runs under `set -eu` in one shell,
says what each step is for,
and reads its own result back before the next step starts.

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
So the switch does three things about it,
in this order:

- every unit file,
  the mover's run and the masks come first;
- `/etc/iwd/main.conf` and the network's file are written **last**,
  as the list's final steps;
- `systemctl mask --runtime iwd.service` is the last command of all.
  A runtime mask is a symlink in `/run/systemd/system`,
  which every start and every bus activation reads,
  and which is gone at the next boot;
  that boot is the one the switch is for,
  and there the persistent enablement takes over.
  A plain mask would also work here,
  because `iwd.service`'s own file is in `/usr/lib/systemd/system`
  (measured in a container:
  masking that unit succeeds,
  where masking a regular file under `/etc/systemd/system` is refused,
  which is finding 1),
  but a plain mask would outlive the boot and leave one more thing to undo by hand.

What a reader of the earlier draft would have found instead was "nothing here starts iwd",
which was true of the units it wrote and false of the machine.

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
# /etc/iwd/main.conf, after the first boot has held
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
# Waits for the wireless link and an IPv4 default route on it, then exits.
# The bound is the one "The bound and the measurement behind it" cites.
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
# The same ordering NetworkManager-wait-online.service carries, so the four units behind the target
# start after the link exists, not before it.
Wants=iwd.service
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
# time, and puts iwd back when NetworkManager cannot be brought back either, so no failure of this
# script leaves the machine with neither daemon running.  Runs from iwd-alone-way-back.timer, and can
# be run again by hand: every state it recognises is finished by the step it is in.
#
# Not `set -e`: every step after iwd is stopped must still run, and each one says in the journal what
# it did and what it could not do.  Every step before iwd is stopped leaves the machine as it was.
set -u

PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
export PATH

# How long the link is given before NetworkManager is put back, and how long NetworkManager is given
# to come up before iwd is started again.  Both are the bounds "The bound and the measurement behind
# it" describes.
ipv4_bound=90
networkmanager_bound=90

# How many boots this guard judges, counted from the switch's commands.  The count is under /var, not
# /run, so closing this window lasts across boots: a boot months later is never judged by it.
armed_boots=5

state=/var/lib/iwd-alone

install -d -m 0700 "$state" || echo "way-back: $state could not be created"

# A way back that already ran leaves iwd masked; an owner who turned iwd off leaves the same mark.
if [ "$(systemctl is-enabled iwd.service 2>&1)" = masked ]; then
	echo "way-back: iwd.service is masked, so iwd is not what should carry this boot; nothing to do"
	exit 0
fi

# Two states where NetworkManager already carries the link look alike and need opposite answers.  If
# iwd is still enabled, the switch was interrupted before its masks and the machine is on
# NetworkManager by design: leave both daemons alone.  If iwd is disabled, a way back was interrupted
# after handing the radio over: finish it, because a boot that starts both daemons has them fight for
# the one radio.
networkmanager_carries_link=false
if [ "$(systemctl is-active NetworkManager.service 2>&1)" = active ] &&
	ip -4 route show default | grep -q .; then
	networkmanager_carries_link=true
fi

if [ "$networkmanager_carries_link" = true ] &&
	[ "$(systemctl is-enabled iwd.service 2>&1)" = enabled ]; then
	echo "way-back: NetworkManager carries the link and iwd is still enabled, so the switch has not"
	echo "way-back: masked NetworkManager yet; this guard leaves both daemons alone"
	exit 0
fi

device=
for link in /sys/class/net/*; do
	if [ -e "$link/phy80211" ]; then
		device=${link##*/}
	fi
done

if [ "$networkmanager_carries_link" = false ]; then
	judged=$(cat "$state/boots-judged" 2>/dev/null || echo unknown)
	case $judged in
		'' | *[!0-9]*) judged=0 ;;
	esac
	if [ "$judged" -ge "$armed_boots" ]; then
		echo "way-back: this guard judged $judged boots and its window of $armed_boots is over; nothing to do."
		echo "way-back: to arm it again, remove $state/boots-judged and run the switch's commands once more."
		exit 0
	fi
	printf '%s\n' "$(( judged + 1 ))" >"$state/boots-judged" ||
		echo "way-back: $state/boots-judged could not be written"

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
	# stops listening for router advertisements for that connection, so a lost advertisement is not
	# something waiting longer can fix, and an IPv4-only network is not a failure of this link.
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

	# 1. The packages first, while iwd is still running: a failed reinstall changes nothing else.
	if ! command -v NetworkManager >/dev/null 2>&1; then
		echo "way-back: NetworkManager is not installed; installing it and the supplicant it needs"
		if ! pacman --upgrade --noconfirm \
			/var/cache/iwd-alone-way-back/networkmanager-*.pkg.tar.zst \
			/var/cache/iwd-alone-way-back/wpa_supplicant-*.pkg.tar.zst; then
			echo "way-back: the packages could not be installed, so iwd is left running and nothing else was touched"
			exit 3
		fi
		echo "way-back: NetworkManager and wpa_supplicant are installed again"
	fi

	# 2. NetworkManager's units ready to start, and a daemon-reload so the manager sees the units a
	# reinstall has just written.
	systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
		NetworkManager-dispatcher.service || echo "way-back: some NetworkManager units were not masked"
	systemctl enable NetworkManager.service NetworkManager-wait-online.service ||
		echo "way-back: some NetworkManager units were not enabled"
	systemctl daemon-reload || echo "way-back: daemon-reload failed"

	# 3. iwd out, NetworkManager in: the one order that hands the radio over without a step in which
	# neither daemon is running.
	systemctl disable iwd.service || echo "way-back: iwd.service was not disabled"
	systemctl stop iwd.service || echo "way-back: iwd.service was not stopped"
	systemctl start NetworkManager.service || echo "way-back: NetworkManager.service did not start"

	networkmanager_deadline=$(( $(cut -d. -f1 /proc/uptime) + networkmanager_bound ))
	while [ "$(cut -d. -f1 /proc/uptime)" -lt "$networkmanager_deadline" ]; do
		if [ "$(systemctl is-active NetworkManager.service 2>&1)" = active ]; then
			break
		fi
		sleep 2
	done

	if [ "$(systemctl is-active NetworkManager.service 2>&1)" != active ]; then
		echo "way-back: NetworkManager did not become active, so iwd is put back: the machine keeps a daemon it had"
		systemctl unmask iwd.service || echo "way-back: iwd.service was not unmasked"
		systemctl enable iwd.service || echo "way-back: iwd.service was not enabled"
		systemctl start iwd.service || echo "way-back: iwd.service did not start again"
		systemctl disable NetworkManager.service || echo "way-back: NetworkManager.service was not disabled again"
		exit 4
	fi
fi

# 4. The rest of the way back, which is also what finishes a way back that was interrupted after
# NetworkManager came up.  iwd-wait-online.service is this design's own regular file under
# /etc/systemd/system, and `systemctl mask` refuses a regular file there (`Failed to mask unit:
# File '...' already exists`, measured on systemd 262.2), so this unit is disabled, never masked.
# With iwd.service masked it starts nothing anyway: it only wants iwd.service.
systemctl mask iwd.service || echo "way-back: iwd.service was not masked"
systemctl disable iwd-wait-online.service || echo "way-back: iwd-wait-online.service was not disabled"
systemctl disable --now iwd-alone-way-back.timer || echo "way-back: this guard's timer was not disabled"

# 5. The owner's connectivity setting, in case the switch moved it aside instead of leaving it in
# place; it is read again only when NetworkManager starts.
if [ -e "$state/20-connectivity.conf.moved-aside" ]; then
	install -D -m 0644 "$state/20-connectivity.conf.moved-aside" \
		/etc/NetworkManager/conf.d/20-connectivity.conf &&
		echo "way-back: the owner's connectivity setting is back where NetworkManager reads it"
fi

printf 'reverted; %s\n' "${fail:-a way back was already under way}" >"$state/reverted"
echo "way-back: NetworkManager is carrying the machine and iwd is masked; the way back is complete"
exit 0
```

```ini
# /etc/systemd/system/iwd-alone-way-back.service
[Unit]
Description=Put NetworkManager back when iwd alone brings no IPv4 route in time
After=iwd.service
# No DefaultDependencies change: the unit is started by its timer, never by a job that waits for it.

[Service]
Type=oneshot
ExecStart=/usr/local/lib/iwd-alone/way-back
# The script waits 90 s for the link, 90 s for NetworkManager and then installs two packages, which
# needs room for pacman and the hooks it runs; this ends a wedged run instead of leaving it.
TimeoutStartSec=300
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
# Reads the one Wi-Fi connection's name, passphrase and hidden flag from NetworkManager's own reading
# of its store (`nmcli`), and writes iwd's own file for that network.  Prints neither value.  Run once,
# as root, before the reboot.
#
# iwd's file holds the passphrase in clear text, so the mode, the owner and the leaving behind of
# nothing else are part of what this writes (iwd.network(5), and "A WPA3 network's stored file").
set -eu

LC_ALL=C
export LC_ALL

if [ "$(id -u)" -ne 0 ]; then
	echo "run me as root" >&2
	exit 1
fi

# The type comes first so the name's own colons cannot be mistaken for the separator; --escape no
# keeps nmcli from backslash-escaping that name, which would then not be the name nmcli reads back.
connections=$(nmcli --escape no --terse --fields TYPE,NAME connection show |
	grep '^802-11-wireless:' || true)
if [ "$(printf '%s\n' "$connections" | grep -c .)" -ne 1 ]; then
	echo "expected exactly one Wi-Fi connection in NetworkManager's store" >&2
	exit 1
fi
connection=${connections#802-11-wireless:}

# Whether NetworkManager can hand the passphrase over without a prompt.  A key it keeps agent-owned
# is not readable here, and writing an empty file for it would look like success.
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
# server in the network's own file, and a wrong translation would leave the machine without an
# address.  Both are automatic on this machine today, so the check costs nothing and refuses loudly
# rather than writing a file iwd would read as automatic.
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

# iwd's file name: the name verbatim when it holds only letters, digits, spaces, underscores and
# minus signs, otherwise an equals sign and the name's lower-case hex (iwd.network(5), NAMING).
case $ssid in
	*[!A-Za-z0-9\ _-]*) base="=$(printf '%s' "$ssid" | od -An -tx1 | tr -d ' \n')" ;;
	*) base=$ssid ;;
esac
target="/var/lib/iwd/$base.psk"

# The two characters of a printable passphrase that iwd's file format needs escaped: a backslash, and
# a first space, which would otherwise be read as the whitespace before the value.  ell reads `\\` as
# one backslash and `\s` as one space, and any other backslash pair makes the whole value unreadable
# (ell 0.83, ell/settings.c, unescape_value; iwd.network(5), FILE FORMAT).
escaped=$(printf '%s' "$passphrase" | sed -e 's/\\/\\\\/g')
case $escaped in
	' '*) escaped="\\s${escaped# }" ;;
esac

install -d -m 0700 /var/lib/iwd
# One literal temporary name, removed first so a run that died earlier leaves nothing behind.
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

echo "wrote iwd's network file for the one Wi-Fi connection, owned by root, mode 0600."
echo "neither the network's name nor its passphrase was printed; 'ls -l /var/lib/iwd' shows the name of the file."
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
in this order,
in one shell that stops at the first failure (`set -eu`),
before the reboot.
The files in "Every file,
with its whole content" are written first,
into `/root/iwd-alone`,
which is root's own and mode 0700;
nothing of them is read from a folder that expires.
Each step says what it is for,
and each reads its own result back before the next one starts.

```sh
#!/bin/sh
# Run as root.  Every line stops the list when it fails: nothing after a failed step can undo it,
# and the step most able to do damage is the one that masks NetworkManager.
set -eu

# 0. The state folder the guard counts its boots in, and a count that starts from this switch, so a
#    re-run of this list re-arms a guard whose window had closed.
install -d -m 0700 /var/lib/iwd-alone
rm -f /var/lib/iwd-alone/boots-judged /var/lib/iwd-alone/reverted

# 1. The three programs the units run, and the three unit files.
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

# 2. The secret, from NetworkManager's own reading of its store into iwd's file, printed nowhere.
#    This runs before anything is masked, so a refusal here leaves the machine exactly as it was.
/usr/local/lib/iwd-alone/move-secret

# 3. Name resolution stops being NetworkManager's file and becomes the resolver's own stub link.
#    Both stacks hand their servers to the same resolver, so this link is right in either direction.
ln -sfn /run/systemd/resolve/stub-resolv.conf /etc/resolv.conf

# 4. NetworkManager's service, its waiter and its dispatcher out of the way; iwd's units in.
systemctl mask NetworkManager.service
systemctl mask NetworkManager-wait-online.service
systemctl mask NetworkManager-dispatcher.service
systemctl enable iwd.service
systemctl enable iwd-wait-online.service
systemctl enable iwd-alone-way-back.timer

# 5. iwd's configuration file, last of the files, so nothing between here and the reboot can ask iwd
#    to configure an address it has no file for.  AddressRandomization is disabled for this boot;
#    "AddressRandomization by network, once the link has held" installs the other one after it.
install -D -m 0644 /root/iwd-alone/main.conf /etc/iwd/main.conf

# 6. The one thing that could still start iwd before the reboot: a client asking the system bus for
#    net.connman.iwd.  This mask lives in /run, is refused to starts and to bus activation, and is gone
#    at the reboot this list ends with.
systemctl mask --runtime iwd.service

# 7. Nothing restarts now.  Read back what the manager thinks, and stop if any of it is not what the
#    next boot needs.
systemctl --no-pager --full status iwd.service NetworkManager.service iwd-wait-online.service \
	iwd-alone-way-back.timer
for unit in NetworkManager.service NetworkManager-wait-online.service NetworkManager-dispatcher.service; do
	[ "$(systemctl is-enabled "$unit")" = masked ] || { echo "$unit is not masked" >&2; exit 1; }
done
for unit in iwd-wait-online.service iwd-alone-way-back.timer; do
	[ "$(systemctl is-enabled "$unit")" = enabled ] || { echo "$unit is not enabled" >&2; exit 1; }
done
# iwd.service is enabled and masked at the same time, so it is checked by its two links rather than by
# is-enabled, which reports the runtime mask.
[ -L /etc/systemd/system/multi-user.target.wants/iwd.service ] ||
	{ echo "iwd.service is not enabled for the next boot" >&2; exit 1; }
[ -L /run/systemd/system/iwd.service ] ||
	{ echo "iwd.service is not masked for this boot" >&2; exit 1; }
ls -l /var/lib/iwd/*.psk
```

The owner's connectivity file is not touched by any step above,
because the design keeps it;
if the owner picks another option of Question eight,
one step is added where the file is moved aside
(`install -D -m 0600 /etc/NetworkManager/conf.d/20-connectivity.conf /var/lib/iwd-alone/20-connectivity.conf.moved-aside`
followed by `rm /etc/NetworkManager/conf.d/20-connectivity.conf`),
and the way back already puts it back.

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
  the copies of the two packages a link needs under `/var/cache/iwd-alone-way-back/`,
  7.0 MiB measured (see "The second moment").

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
with its whole content";
what it does,
in the order it does it:

1. It stops at once if `iwd.service` is masked,
   because a masked iwd means this is not a boot iwd should carry,
   whichever way that came about.
2. It works out whether NetworkManager already carries a default route,
   and answers two states that look alike differently:
   if iwd is still enabled,
   the switch was interrupted before its masks and both daemons are left alone;
   if iwd is disabled,
   a way back was interrupted after it handed the radio over,
   and the rest of it is finished (step 6 below).
3. It counts the boot in `/var/lib/iwd-alone/boots-judged` and stops when the count is past the window,
   which is "Question nine:
   how many boots the way back watches".
   The count is under `/var`,
   so the window lasts across boots;
   the earlier draft kept its stamp in `/run`,
   which meant every boot was judged for ever.
4. It finds the wireless device by `phy80211` and gives it 90 s for a carrier and an IPv4 default route.
5. It writes what IPv6 did as one journal line and **never acts on it**:
   iwd's library gives the IPv6 family ten seconds and then stops listening for router advertisements for
   that connection (see "Router advertisements,
   the IPv6 address,
   and DHCPv6"),
   so waiting longer cannot help,
   and an IPv4-only network is not a failure of this link.
   The earlier draft waited 600 s for an IPv6 route and reverted when it did not arrive,
   which would have stopped a working link ten minutes into a working boot;
   "Question ten:
   what counts as the network being up" is where that choice belongs,
   and it is the owner's,
   not this page's.
6. If the link failed,
   it puts NetworkManager back in an order chosen so that no failure leaves the machine with neither daemon,
   and so that nothing is taken away before what replaces it is there:
   - the packages first,
     while iwd is still running:
     `pacman --upgrade` of the two copied files.
     If that fails,
     it says so,
     exits with status 3 and **touches nothing else**,
     so the machine keeps the iwd it had and the next boot tries again (the marker is not written).
   - then NetworkManager's units are unmasked and enabled (no start yet) and `daemon-reload` runs,
     so the manager sees the unit files a reinstall has just written.
   - then iwd is disabled and stopped,
     and NetworkManager is started **immediately after**,
     which is the one order that hands the radio over without a step in which neither daemon runs.
   - if NetworkManager does not become active within 90 s,
     iwd is unmasked,
     enabled and started again,
     and NetworkManager is disabled again:
     the machine ends with a daemon it had.
     That state is "The state where NetworkManager cannot start" in the evidence folder named under
     "The rehearsal of the way back",
     and it is why a failed way back cannot leave the machine with no network.
7. It completes the way back:
   `systemctl mask iwd.service`,
   `systemctl disable iwd-wait-online.service`,
   `systemctl disable --now iwd-alone-way-back.timer`,
   and it puts the owner's connectivity file back if the switch moved it aside.
   It writes `/var/lib/iwd-alone/reverted` and one line to the journal.
   Every step writes its own line whether it worked or not,
   so a pass that stopped halfway says where.

The one unit it never masks is `iwd-wait-online.service`,
and that is finding 1:
the switch installs that unit as a regular file in `/etc/systemd/system`,
`systemctl mask` refuses a regular file there,
and a `set -e` script that called it after masking iwd and
before starting NetworkManager would leave the machine with no network stack at all.
It is disabled instead,
and with `iwd.service` masked it starts nothing anyway,
because it only wants `iwd.service`.
Measured on systemd 262.2 in a container:
`systemctl mask iwd.service` (a file in `/usr/lib/systemd/system`) succeeds,
`systemctl mask iwd-wait-online.service` (the design's regular file in `/etc/systemd/system`) fails with
`Failed to mask unit: File '/etc/systemd/system/iwd-wait-online.service' already exists`,
and `systemctl mask --force` fails the same way.

The other thing it never did and still does not do is tell the owner.
The journal carries it,
`systemctl status iwd.service` shows the unit masked,
and `iwctl` finds no station.
A desktop notification would need a session that may not exist at that moment.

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

### The bound and the measurement behind it

The bound is 90 s from the moment the timer fires,
for the carrier and the IPv4 default route,
and it is the only bound that decides anything.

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
and not before,
and after the second arm of the third rehearsal has shown the way back on this machine while the packages
are still installed.

What is copied changed with finding 2,
and the reason is worth stating plainly.
The earlier draft copied five files:
`networkmanager`,
`networkmanager-qt`,
`plasma-nm` and the two openvpn plugins,
and `pacman --upgrade` of those five was the way back's reinstall.
Three of the five cannot give a link,
and the two that can were not both in the list:
`pacman --query --info networkmanager` lists `wpa_supplicant` among `Depends On`,
and the transaction held neither `wpa_supplicant` nor `libnma-gtk4`/`libnma-common`,
so with the link down it would have failed on a missing dependency and installed nothing.
The list is now what a link needs,
and nothing else:


```sh
# The two package files the way back reinstalls, copied out of pacman's cache first.  Together they are
# 7.0 MiB, measured with `du -ch --total` over the two.
install -d -m 0755 /var/cache/iwd-alone-way-back
cp /var/cache/pacman/pkg/networkmanager-1.58.1-3-x86_64.pkg.tar.zst \
	/var/cache/iwd-alone-way-back/
cp /var/cache/pacman/pkg/wpa_supplicant-2:2.12-2.1-x86_64_v4.pkg.tar.zst \
	/var/cache/iwd-alone-way-back/
du -ch --total /var/cache/iwd-alone-way-back/*.pkg.tar.zst | tail -1

# stage one: the six packages nothing else needs, measured with pacman --remove --print
pacman --remove plasma-nm networkmanager-qt networkmanager-openvpn \
	networkmanager-vpn-plugin-openvpn libnma-gtk4 libnma-common

# stage two: the daemon and the supplicant only it used
pacman --remove networkmanager wpa_supplicant
```

`wpa_supplicant` is the only dependency the removal takes that NetworkManager needs,
which is why two files are enough:
every other name in `Depends On` stays installed with `libnm`.
The applet,
the framework and the two openvpn plugins are **not** copied,
because none of them is needed to get a network back,
and including them is what made the earlier transaction fail.
They come back afterwards,
with the network already up,
from the repositories:
`pacman --sync plasma-nm networkmanager-qt networkmanager-openvpn networkmanager-vpn-plugin-openvpn`,
which needs nothing this design keeps.

That the two-file reinstall works with no network at all was run,
not argued:
in a container with the same packages,
NetworkManager and `wpa_supplicant` were removed,
the container's only interface was taken down,
and the design's own way-back script installed both files from the copies and brought NetworkManager up.
The control in the same run is the finding:
`pacman --upgrade` of `networkmanager` alone,
with the supplicant neither installed nor in a cache to hand,
ended in `error: failed retrieving file 'wpa_supplicant-...pkg.tar.zst' ... Could not resolve host`
and installed nothing.
Both runs,
with their whole output,
are in the evidence folder named under "The rehearsal of the way back".

What the second moment costs,
and what it does not:
the owner's own connection definition in `/etc/NetworkManager/system-connections/` stays,
because `pacman --remove` leaves files it does not own,
so the restored NetworkManager reads it exactly as it did before;
and what the way back cannot restore is the applet and the plugins,
which the owner reinstalls with the network up.

One claim of the earlier draft is withdrawn here:
it said a week of iwd alone "proves the return path while the packages are still installed".
A week in which nothing fails proves only that iwd holds.
The return path is shown by the second arm of the third rehearsal and by the container run above;
the week is there so that a failure happens before the copies are the only thing left,
not to prove anything by itself.

### Undoing the move by hand later

If the owner wants NetworkManager back for good,
the way back's own steps are the ones to run,
and then the files this design added are removed:

```sh
# The way back's own steps, in its order: the link first, then iwd out of the way.  iwd-wait-online is
# disabled rather than masked, because its unit file is a regular file in /etc/systemd/system and
# systemctl mask refuses one of those (the whole of finding 1).
systemctl unmask NetworkManager.service NetworkManager-wait-online.service \
	NetworkManager-dispatcher.service
systemctl enable NetworkManager.service NetworkManager-wait-online.service
systemctl disable --now iwd.service
systemctl start NetworkManager.service
systemctl mask iwd.service
systemctl disable iwd-wait-online.service
systemctl disable --now iwd-alone-way-back.timer
# Then the files this design added, by their literal paths.  The network's file is the one whose name
# `ls /var/lib/iwd` shows.
rm /usr/local/lib/iwd-alone/way-back
rm /usr/local/lib/iwd-alone/wait-online
rm /usr/local/lib/iwd-alone/move-secret
rm /etc/systemd/system/iwd-wait-online.service
rm /etc/systemd/system/iwd-alone-way-back.service
rm /etc/systemd/system/iwd-alone-way-back.timer
rm /etc/iwd/main.conf
systemctl daemon-reload
# The network's own file is the one deletion this list cannot spell out: its name is the network's,
# and this page keeps network names out of itself.  Print it and remove that one path.
ls /var/lib/iwd/*.psk
```

`/var/lib/iwd-alone/`,
which holds the guard's count and its marker,
can go as well
(`rm /var/lib/iwd-alone/boots-judged` and `rm /var/lib/iwd-alone/reverted`),
and so can the copies
(`rm /var/cache/iwd-alone-way-back/*.pkg.tar.zst`).

`/etc/resolv.conf` needs no hand work either:
the link to the resolver's stub is what answers in both stacks.
The passphrase needs no hand work in that direction,
because NetworkManager's own copy was never deleted.
The iwd file is the one that has to go,
and its name is the one `ls /var/lib/iwd` prints.

If the owner wants iwd alone again after a way back has fired,
the commands in "Every command in order" are the ones to run once more,
minus the secret mover,
whose file is still there;
their first step removes the guard's count,
which is what re-arms it,
and the runtime mask they end with lasts only until the reboot.
The passphrase needs no hand work in that direction either,
because NetworkManager's own copy was never deleted.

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

The earlier draft had seven questions and settled six things in its text instead of asking.
Those six are questions eight to twelve here,
and the two decisions that were buried in an option's text are now written out:
the waiter's IPv4-only rule and its 90 s bound (question ten),
and the first boot's address randomization (question three).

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

If the owner picks `resolvconf`,
the switch's step 3 changes from the stub link to nothing,
and the way back's note that "the link answers in both stacks" becomes the `resolvconf` writer's own file;
if `none`,
step 3 is dropped and the page's loss in "The name-resolution handoff" becomes the owner's.

### Question two: what stands behind `network-online.target`

- One new waiter (recommended):
  `iwd-wait-online.service`,
  wanted by and ordered before `network-online.target` exactly as NetworkManager's waiter was,
  running a five-line script that waits for the wireless device's carrier and an IPv4 default route.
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

- The permanent address on the first boot,
  then a different address per network once the link has held
  (recommended):
  the first boot's `/etc/iwd/main.conf` says `AddressRandomization=disabled`,
  and one boot later the other file says `network`,
  which derives an address from the network's name and the card's permanent address,
  the same one on every later connection to that network.
  Stores two versions of one file,
  of which the second stays for good.
  Gives up the card's stability across a card change (a replaced card means a new address on every network),
  and gives up the permanent address's stability on the first boot only.
  Example:
  the router's lease table keeps the address it has today on the switch's own boot,
  and on the connection after it the router sees a new device with a new IPv4 lease.
- `network` from the first boot:
  the same file,
  `network`,
  from the start.
  Stores one file version.
  Gives up the first day's stability,
  and puts a driver-dependent address change on the same boot as the daemon change (iwd's own comment:
  a change that loses a race "would result in a failed connection").
  Example:
  on that boot the router hands out a new lease,
  and any DHCP reservation or port forward keyed on the address it has today stops matching,
  on a boot whose link also has to come up for the first time under a new daemon.
- `disabled` for good:
  the card's permanent address,
  and an EUI-64 IPv6 address that carries it.
  Stores one file version.
  Gives up the hiding of the hardware address from the access point and from every peer on the link,
  which today's stable-privacy IPv6 identifier does hide.
  Example:
  a shop or hotel network can follow the machine from visit to visit by the address alone.
- `once`:
  one random address per iwd start or per hardware appearance.
  Stores nothing.
  Gives up stability across reboots and across reconnects,
  so a DHCP reservation is never right for long,
  and the address change still lands on the first boot.
  Example:
  a reservation made today stops matching after any reboot.

Ranking:
the two-step file > `network` from the first boot > `disabled` > `once`,
because the two-step keeps today's router-side behaviour on the day the daemon changes and moves the privacy
gain to a boot that has already come up once,
`network` from the first boot buys the same privacy change with a new device and an untested address change
on the riskiest boot,
`disabled` costs the hardware address but keeps everything stable,
and `once` costs both stability and the reservation's usefulness.

What this does **not** ask,
and the owner may want to say anyway:
whether the router holds a reservation,
an access list or a port forward keyed on the address the machine has today.
 Nothing on the page can read that;
if one exists,
the two-step file is the option that keeps it working on the switch's own boot.

### Question four: whether the packages go in the same week

- After the first boot has held,
  and then a week (recommended):
  the switch's first moment now,
  the second moment in "The second moment" a week later,
  with the two package files copied before the removal.
  Stores 7.0 MiB of package files for a week and then for the way back's lifetime.
  Gives up nothing but a week of carrying two masked daemons.
- In the same boot:
  both moments in one go.
  Stores the same two files.
  Gives up the chance to see the first boot fail with the packages still installed,
  which is the shortest way back there is:
  a week in which nothing fails is the only thing that makes the copies the last resort rather than the first.
- Never:
  the direction's "no NetworkManager" is not reached,
  and the machine carries a masked daemon indefinitely.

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
`rm` of that one file at its literal path,
which the session reads from `nmcli --get-values 802-11-wireless.ssid` rather than guessing.

### Question six: whether iwd's profile is enforced

- Leave it in complain mode (recommended for now):
  no change;
  the profile logs what it would refuse and lets it through.
  Stores nothing.
  Gives up the profile's mediation,
  which today's state already gives up.
- Enforce it,
  after the first rehearsal:
  flip `flags=(complain)` to `flags=(enforce)`,
  reload that one profile with `apparmor_parser --replace /etc/apparmor.d/iwd`,
  and put each needed rule in `/etc/apparmor.d/local/iwd`,
  which the profile already includes.
  Stores a local rules file and one changed line in the distribution's profile.
  Gives up the ability to adjust the profile without a denial to read first,
  and gives up a working boot if a rule iwd needs is missing while nobody is at the keyboard.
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

Ranking:
keep it > move it aside > delete it,
because keeping it changes nothing and returns everything,
moving it aside changes one line of the switch for the same return,
and deleting it loses a setting the owner asked for and the way back cannot restore.

If the owner picks either of the other two,
one step joins the switch (see "Every command in order") and no other part of the page changes:
the way back already restores the file when it finds a moved-aside copy.

### Question nine: how many boots the way back watches

- Five boots (recommended):
  the guard counts its boots in `/var/lib/iwd-alone/boots-judged` and stops judging after the fifth,
  logging that its window is over.
  Stores one small file.
  Gives up nothing;
  the count is reset by re-running the switch's commands.
  Example:
  a power cut at 3 a.m. in which the router comes up after the machine spends one of the five and reverts;
  four boots later nothing is judged any more,
  so a router that is off in a year's time does not quietly put NetworkManager back.
- One boot,
  the switch's own:
  the same file,
  with the window closing after the first boot.
  Gives up a second chance:
  a first boot that fails for a reason the owner can fix in one step (a passphrase typed wrong,
  a network out of range) ends with NetworkManager back for good.
- Until the owner disarms it:
  the same file,
  with no window.
  Stores nothing that expires.
  Gives up the guarantee that a boot months later cannot undo the move without anyone noticing.

Ranking:
five > one > until the owner disarms it,
because five covers the switch and its first days without arming a permanent surprise,
one leaves no room for a first-boot mistake that is cheap to fix,
and a permanent guard makes every later boot a judgement nobody asked for.

If the owner picks another number,
it is one line in `way-back` (`armed_boots`),
and one sentence on the page.

### Question ten: what counts as the network being up, and how long it waits

- An IPv4 default route through the wireless device,
  waited for 90 s (recommended):
  both the waiter and the guard use that test,
  and neither looks at IPv6 or at name resolution.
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
- An IPv4 default route within 60 s:
  the same script with a smaller margin over the 18.2 s this machine measured from NetworkManager.
  Gives up the margin:
  a slow DHCP server,
  a suspend on the way up,
  or a router that answers late ends in a way back that was not needed.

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
- The same evening's boot,
  without the baseline:
  the commands run and the machine reboots once.
  Gives up the one chance to see what NetworkManager does with the fix,
  so the way back's NetworkManager is an unknown,
  and the 18.2 s figure stays the old daemon's.

Ranking:
the baseline boot first > a boot named later > no baseline,
because the baseline costs one boot and answers a question the record left open,
a boot named later costs nothing but time and leaves the readings older,
and no baseline leaves the way back's own daemon unmeasured.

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

Ranking:
run it > skip it,
because it is the only step that finds a broken network file before a boot,
and it is one module load.

If the owner picks skipping,
nothing else on the page changes;
the third rehearsal's first arm simply carries the whole risk.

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
which answered `sa` for the key management,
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
- the package files the way back would reinstall:
  `du -ch --total` over the two,
  7.0 MiB;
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
- the way back,
  in containers,
  from seven states of the machine,
  with its whole output kept in
  `doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone-evidence/way-back-run-in-a-container-2026-11-30/README.md`,
  and the mover's escaping,
  read back by ell's own parser in the same kind of container;
- every citation anchor:
  loaded in `agent-browser` against `kernel.googlesource.com` by the round that wrote the first draft,
  37 anchors,
  each line compared with the clone,
  no mismatch;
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
  the two containers were the only service managers touched,
  and they are gone;
- no browser render of the page itself:
  `pandoc --from=gfm --to=html5` is the render this repository asks for,
  and it was run over this file.

What **was** run,
and where it is written down:
the way back in two disposable containers,
from seven states (the evidence folder named above),
the two mask runs that settle finding 1,
the offline reinstall and its control,
and the mover's escaping read back by ell's own parser.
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
  which asks for a second rehearsal pass if it is ever wanted.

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
[iwd-hwsim-createradio]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#1960
[iwd-v4-only-notify]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netconfig.c#675
[iwd-resolve-ready]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#180
[iwd-resolve-watch]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/resolve.c#332
[iwd-psk-direction]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/network.c#654
[iwd-enokey]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/network.c#655
[iwd-passphrase-valid]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/crypto.c#524
[iwd-mac-change]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/netdev.c#3783
[iwd-hwsim-novif]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#1956
[iwd-hwsim-destroy-on-close]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/tools/hwsim.c#1909
[iwd-ap-psk]: https://kernel.googlesource.com/pub/scm/network/wireless/iwd/+/d003d0e593323b3de427f01284ede81ba61e9dcc/src/iwd.ap.rst#93
[ell-ra-timeout]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#736
[ell-v6-failure]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#184
[ell-icmp6-stop]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/icmp6.c#638
[ell-addr-gen-mode]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#1956
[ell-restore-v6-settings]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/netconfig.c#2165
[ell-unescape]: https://kernel.googlesource.com/pub/scm/libs/ell/ell/+/002b32d7c091993c5036956bf92d2444aca1c799/ell/settings.c#175
[hwsim-netns]: https://kernel.googlesource.com/pub/scm/linux/kernel/git/torvalds/linux/+/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/net/wireless/virtual/mac80211_hwsim_main.c#5715
