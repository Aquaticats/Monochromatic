# IVPN 3.15.15 on Linux offers no DNS-over-TLS, so Cloudflare DoT comes from systemd-resolved upgrading IVPN's plain servers

IVPN's Linux client can hand its tunnel link a plain DNS server or a DNS-over-HTTPS one through its own `dnscrypt-proxy`,
never DNS-over-TLS.
On 2026-12-14 the owner asked for this machine's DNS to use Cloudflare over DNS-over-TLS (DoT) and to persist.
The working setup is a strict global DoT drop-in for `systemd-resolved`
plus IVPN's DNS set to plain `1.1.1.1` and `1.0.0.1`,
which the tunnel link then speaks DoT to because it inherits the global mode.

## Symptom

Before the change,
`resolvectl status` showed `-DNSOverTLS` on `Global` and on every link,
and IVPN's tunnel link held the catch-all route:

```text
Link <n> (<tunnel link>)
         Protocols: +DefaultRoute +LLMNR +mDNS -DNSOverTLS DNSSEC=no/unsupported
       DNS Servers: 127.0.0.1
        DNS Domain: ~.
```

`127.0.0.1:53` was IVPN's `dnscrypt-proxy` (`ss --processes` named it),
whose generated `/etc/opt/ivpn/mutable/dnscrypt-proxy-127_0_0_1.toml` held one static server,
`svr_1_1_1_1_DoH` for `cloudflare-dns.com`.
`ivpn status` printed `DNS : 1.1.1.1 (DoH https://cloudflare-dns.com/dns-query)`,
the setting the owner chose on 2026-11-28 while restoring lookups
([the lookup outage record](ivpn-3-15-inverse-split-tunnel-overrides-wireguard.md)).
So names reached Cloudflare over DNS-over-HTTPS,
not DNS-over-TLS,
and names under the Wi-Fi link's `lan` search domain went to the router in plaintext.

`ivpn dns -h` lists `-doh URI` and no DoT option.

## Root cause

### IVPN's Linux command line has no DoT flag

IVPN's settings model does have a DoT type
([`daemon/service/dns/dns_settings.go:34-38`](https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/service/dns/dns_settings.go#L34-L38)):

```go
const (
	EncryptionNone         DnsEncryption = 0
	EncryptionDnsOverTls   DnsEncryption = 1
	EncryptionDnsOverHttps DnsEncryption = 2
)
```

The saved connection parameters use that number:
before the change `LastConnectionParams.ManualDNS` in `/etc/opt/ivpn/mutable/settings.json` held
`{"Address": "1.1.1.1", "Encryption": 2, "Template": "https://cloudflare-dns.com/dns-query"}`.
The command line registers its `-dot` flag only when the platform reports DoT support
(`cli/commands/dns.go:111-113`),
and the platform answer is a constant
([`cli/cliplatform/cliplatform.go:36-41`](https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/cli/cliplatform/cliplatform.go#L36-L41)):

```go
func IsDnsOverHttpsSupported() bool {
	return true
}
func IsDnsOverTlsSupported() bool {
	return false
}
```

### IVPN publishes a catch-all link and sets no DoT mode on it

With `systemd-resolved` present,
IVPN sets its link's route,
default-route flag and servers with `resolvectl`,
and nothing else
([`daemon/service/dns/dns_linux_resolvectl.go:128-145`](https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/service/dns/dns_linux_resolvectl.go#L128-L145)):

```go
	err = shell.Exec(log, binPath, "domain", localInterfaceName, "~.")
	if err != nil {
		return DnsSettings{}, rctl_error(err)
	}
	err = shell.Exec(log, binPath, "default-route", localInterfaceName, "true")
	if err != nil {
		return DnsSettings{}, rctl_error(err)
	}

	args := []string{"dns", localInterfaceName}
	for _, svr := range dnsCfg.Servers {
		args = append(args, svr.Address)
	}
	err = shell.Exec(log, binPath, args...)
```

The link's DoT mode stays unset,
so it inherits the global one
([the inheritance rule, step 2](systemd-resolved-dns-over-tls-vpn-timeout.md#step-2-strict-dns-over-tls-is-effective-on-the-vpn-link)).
The resolver's saved link state agreed:
`/run/systemd/resolve/netif/<n>` for the tunnel link held `SERVERS=`,
`DOMAINS=~.` and `DEFAULT_ROUTE=yes`,
and no DoT line.

### The inherited strict mode turns IVPN's plain servers into DoT servers

Once the global setting is `DNSOverTLS=yes`,
the tunnel link's scope speaks DoT to whatever server IVPN names.
IVPN passes bare addresses,
and for a server with no name `systemd-resolved` checks the certificate against the address itself
([`src/resolve/resolved-dnstls.c:109-118`](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/resolve/resolved-dnstls.c#L109-L118)):

```c
                if (server->server_name) {
                        sym_X509_VERIFY_PARAM_set_hostflags(v, X509_CHECK_FLAG_NO_PARTIAL_WILDCARDS);
                        if (sym_X509_VERIFY_PARAM_set1_host(v, server->server_name, 0) == 0)
                                return -ECONNREFUSED;
                } else {
                        const unsigned char *ip;
                        ip = server->family == AF_INET ? (const unsigned char*) &server->address.in.s_addr : server->address.in6.s6_addr;
                        if (sym_X509_VERIFY_PARAM_set1_ip(v, ip, FAMILY_ADDRESS_SIZE(server->family)) == 0)
                                return -ECONNREFUSED;
                }
```

So with IVPN set to plain `1.1.1.1`,
the tunnel link asks Cloudflare over TLS on port 853 and checks Cloudflare's certificate for that address.
With IVPN on DoH,
the link's server is `127.0.0.1`,
where `dnscrypt-proxy` listens on port 53 only.

### IVPN does not fight the change

IVPN's check that the link still holds its configuration matches the server list and the `~.` domain,
not the DoT mode
([`daemon/service/dns/dns_linux_resolvectl.go:304-317`](https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/daemon/service/dns/dns_linux_resolvectl.go#L304-L317)):

```go
	svrsLineRegexp := strings.Builder{}
	for _, svr := range manualDNS.Servers {
		svrsLineRegexp.WriteString(fmt.Sprintf("[ \t]*%s[ \t\n\r]+", svr.Address))
	}
	regExpCurDns, err := regexp.Compile(fmt.Sprintf("(?i)[ \t\n\r]+DNS Servers:%s", svrsLineRegexp.String()))
	if err != nil {
		return false, err
	}
	regExpDnsDomain, err := regexp.Compile(`(?i)[ \t\n\r]+DNS Domain:[ \t]*~\.`)
	if err != nil {
		return false, err
	}

	return regExpCurDns.MatchString(outText) && regExpDnsDomain.MatchString(outText), nil
```

## Verification

Measured on 2026-12-14 between 20:00 and 20:07 (-05:00) on CachyOS with kernel `7.3.8-1-cachyos`,
`systemd 262.2-1` (source tag `v262.2`) and `ivpn 3.15.15-1` (source tag `v3.15.15`),
with IVPN connected in inverse split-tunnel mode and the Wi-Fi link configured by iwd.
The source links in section `Verification` are pinned to the commits those tags name.
Session logs are under `~/temp/agent/cloudflare-dns-over-tls-setup-2026-12-14/keep/`,
which expires;
this section holds what they showed.

### Harness

```sh
resolvectl status
sudo systemctl kill --signal=SIGUSR1 systemd-resolved
journalctl --unit=systemd-resolved --since=-1min --output=cat | rg 'Scope protocol=dns|^\[Server|Verified feature level'
sudo resolvectl flush-caches
resolvectl query example.net
sudo ss --tcp --numeric --processes state established '( dport = :853 )'
ivpn status
```

To see which interface DNS leaves on,
load a counting-only table that accepts everything
(through standard input:
the `nft` AppArmor profile refused to read a file under a mode-0700 home until 2026-12-14,
see [the AppArmor record](cachyos-apparmor-enforcement-workload-tuning.md)),
run lookups,
then delete it:

```sh
sudo nft --file - <<'EOF'
table inet dns_transport_check {
  chain postrouting_count {
    type filter hook postrouting priority 300; policy accept;
    oifname "<Wi-Fi link>" meta l4proto { tcp, udp } th dport 53 counter
    oifname "<tunnel link>" meta l4proto { tcp, udp } th dport 53 counter
    oifname "<Wi-Fi link>" tcp dport 853 counter
    oifname "<tunnel link>" tcp dport 853 counter
  }
}
EOF
sudo nft list table inet dns_transport_check
sudo nft delete table inet dns_transport_check
```

`nft reset counters` does not reset these anonymous rule counters,
so read the increments between listings.
Counting happens at `postrouting`,
after IVPN's mark has rerouted a packet,
so the interface is the one the packet leaves on.

### What the change produced

- `Global` showed `+DNSOverTLS`,
  `DNS Servers: 1.1.1.1#cloudflare-dns.com 1.0.0.1#cloudflare-dns.com` and `DNS Domain: ~.`;
  both links showed `+DNSOverTLS`.
- `systemctl reload systemd-resolved` (not a restart) applied the drop-in:
  the journal printed `Config file reloaded.`,
  and both links kept the servers iwd and IVPN had given them.
- After `ivpn dns 1.1.1.1` and `ivpn dns -add 1.0.0.1`,
  the journal printed `<tunnel link>: Bus client set DNS server list to: 1.1.1.1, 1.0.0.1`,
  `ivpn status` printed `DNS : 1.1.1.1, 1.0.0.1`,
  the `dnscrypt-proxy` process was gone,
  and `LastConnectionParams.ManualDNS` held both addresses with `"Encryption": 0`.
- The state dump listed `DNSOverTLS=yes` on all three DNS scopes (global,
  tunnel link and Wi-Fi link),
  and `Verified feature level: TLS+EDNS0` for `1.1.1.1#cloudflare-dns.com` and for the tunnel link's `1.1.1.1`.
- Two established TCP connections to `1.1.1.1:853` belonged to `systemd-resolve`.
- Every `resolvectl query` printed `Data was acquired via local or encrypted transport: yes`.
- Counters from a freshly loaded table (every row read 0 first),
  across five uncached `resolvectl query` calls,
  one `getent ahosts`,
  one `dig @127.0.0.53`,
  a `lan` name and a single-label name:
  port 853 on the Wi-Fi link counted 153 packets;
  port 53 counted 0 on the Wi-Fi link,
  0 on the tunnel link,
  and 0 on any interface other than loopback.
  Port 853 on the tunnel link stayed at 0:
  DoT leaves on the Wi-Fi link,
  outside the tunnel,
  because `systemd-resolved` is not in IVPN's split-tunnel `net_cls` group and IVPN's inverse mode marks it.
  The DoH traffic before the change came from `dnscrypt-proxy` in the same root group;
  that is read from `/proc/<pid>/cgroup`,
  not counted.

### Positive controls

- After the lookups,
  `dig @1.1.1.1 example.org` sent one plaintext port-53 packet,
  and both the tunnel link's row and the any-interface row moved from 0 to 1,
  so the any-interface row can see a plaintext query wherever it leaves.
- `dig @<router> example.org` got no reply after the IVPN change and moved no counter:
  the packet stopped before `postrouting`.
  The same query had answered before IVPN's DNS changed.
  `ivpn status` prints `Non-IVPN DNS : Blocked`;
  that this is the drop was not traced.
  So the Wi-Fi link's own row has no passing control;
  the any-interface row,
  which has one,
  covers it.
- An earlier run reused one table across listings,
  and `nft reset counters` did not zero its anonymous rule counters;
  the fresh table replaced that reading.

### Works

- `resolvectl query` for `example.com`,
  `github.com`,
  `wikipedia.org`,
  `kernel.org`,
  `archlinux.org`,
  `debian.org`,
  `rust-lang.org` and `python.org`,
  answered through the tunnel link's scope;
  `AAAA` records came back over the IPv4 servers.
- A name that does not exist answered `does not have any RR of the requested type` without delay.
- `getent ahosts` and `dig @127.0.0.53` through the stub.

### Fails

- Names under the Wi-Fi link's `lan` search domain
  (the owner accepted this loss on 2026-12-14,
  answering "Accept the loss"):
  `resolvectl query --interface=<Wi-Fi link> no-such-host-check-20261214.lan` ended with
  `All attempts to contact name servers or networks failed`,
  because the router speaks no DoT
  (`openssl s_client -connect <router>:853` ended with `Connection refused`).
- Single-label names,
  which the `lan` search domain would have sent to the router,
  failed the same way;
  `getent hosts` exited 2.
- Names mDNS answers still resolve:
  a reverse lookup of the router's address on the Wi-Fi link came back over `mDNS/IPv4`.
  Nothing in `~/.ssh/config` uses `.lan`;
  its hosts use `.local`,
  which mDNS answers.
- IPv6 servers:
  `openssl s_client -connect [2606:4700:4700::1111]:853` and an IPv6 `curl` to two unrelated hosts all failed with
  `connect:errno=13` (`EACCES`) on 2026-12-14,
  so the drop-in lists IPv4 servers only.
  That IPv6 failure is a separate incident and was not investigated.

### IVPN disconnect and reconnect

Run at 2026-12-14T20:28:37-05:00 on the owner's answer "Reconnect now",
with `ivpn disconnect` and then `ivpn connect -last`
(the saved parameters,
plain `1.1.1.1` and `1.0.0.1` included).
Firefox,
qBittorrent and KeePassXC's browser proxy,
which ride the tunnel,
lost it for under a second;
the split-tunnel group held the same number of processes afterwards.

- While disconnected,
  `resolvectl status` listed only `Global` and the Wi-Fi link,
  both `+DNSOverTLS`;
  lookups answered,
  and a fresh counting table read 9 packets on port 853 of the Wi-Fi link and 0 on port 53 anywhere.
- After the reconnect,
  IVPN made a new tunnel link holding `DNS Servers: 1.1.1.1 1.0.0.1` and `DNS Domain: ~.`;
  `resolvectl dnsovertls` printed `yes` for `Global` and both links;
  the state dump listed `DNSOverTLS=yes` on all three DNS scopes;
  two connections to `1.1.1.1:853` belonged to `systemd-resolve`;
  a fresh counting table read 34 packets on port 853 of the Wi-Fi link and 0 on port 53 anywhere;
  no `dnscrypt-proxy` process ran.
- The first two lookups after the reconnect took 5.15 s and 3.10 s by the resolver's own report,
  and the tunnel link's current server had moved from `1.1.1.1` to `1.0.0.1`.
  About 30 seconds later six uncached lookups took 12 to 35 ms,
  the range seen before the change,
  and the current server was `1.1.1.1` again.
  Why the first lookups waited was not traced.

### Not tested

- A reboot:
  the drop-in lives in `/etc/systemd/resolved.conf.d/`,
  which the resolver reads at start.

## Verified workarounds

### Strict global DoT plus plain Cloudflare servers in IVPN (applied)

```ini
# /etc/systemd/resolved.conf.d/cloudflare-dns-over-tls.conf
[Resolve]
DNS=1.1.1.1#cloudflare-dns.com 1.0.0.1#cloudflare-dns.com
DNSOverTLS=yes
Domains=~.
```

The installed file carries a comment block in section `Strict global DoT plus plain Cloudflare servers in IVPN (applied)` `[Resolve]` explaining each line and pointing here.

```sh
sudo install --mode=0644 --owner=root --group=root -D cloudflare-dns-over-tls.conf /etc/systemd/resolved.conf.d/cloudflare-dns-over-tls.conf
sudo systemctl reload systemd-resolved
ivpn dns 1.1.1.1
ivpn dns -add 1.0.0.1
```

Reload rather than restart:
iwd does not send the Wi-Fi link's servers again when the resolver restarts
([the iwd switch design, "A resolver that restarts and is told nothing"](../planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md)).

Tradeoffs:

- Strict mode never falls back to plaintext:
  on a network that blocks TCP port 853 no name resolves until the drop-in is removed.
  Captive-portal sign-in pages need the restore first.
- Names under the router's `lan` domain stop resolving.
- IVPN's own setting is now plain DNS.
  If the global drop-in were removed while IVPN stays connected,
  the tunnel link would send plaintext port-53 queries to Cloudflare,
  through the tunnel (IVPN returns port-53 packets before its mark rule).
- DoT to Cloudflare leaves on the Wi-Fi link,
  outside the tunnel,
  as the DoH traffic did before;
  the network sees TLS connections to `1.1.1.1:853`,
  not the names.

Restore to the state before 2026-12-14:

```sh
sudo rm /etc/systemd/resolved.conf.d/cloudflare-dns-over-tls.conf
ivpn dns -doh https://cloudflare-dns.com/dns-query 1.1.1.1
sudo systemctl reload systemd-resolved
```

## What does not work

- `ivpn dns -dot`:
  the Linux command line never registers the flag
  ([`cliplatform.go:36-41`](https://github.com/ivpn/desktop-app/blob/f8b82c6ae8b8a2adc7e6f674b0212bc824d15f54/cli/cliplatform/cliplatform.go#L36-L41)).
- Keeping IVPN on DoH under the global DoT drop-in:
  the tunnel link then names `127.0.0.1`,
  which has no DoT listener.
  In the minute this state existed,
  a lookup still answered through the tunnel link's scope in under 20 ms,
  which strict DoT to `127.0.0.1:853` cannot explain;
  how it answered was not traced,
  so this state was not kept.
- `DNSOverTLS=opportunistic`:
  it lets a server that refuses TLS answer in plaintext,
  which is not the DoT the owner asked for.
- `systemctl restart systemd-resolved`:
  under iwd alone the Wi-Fi link loses its servers until the next connection.
- Listing Cloudflare's IPv6 addresses in `DNS=`:
  IPv6 connects from this machine failed with `EACCES` on 2026-12-14.

## Upstream filing decision

`.out-of-scope/` holds no entry for IVPN or `systemd-resolved` (checked 2026-12-14).

1.  Is it really upstream's fault?
    No.
    `IsDnsOverTlsSupported` returns a constant `false` on Linux,
    a stated platform limit rather than a defect,
    and `systemd-resolved` behaves as its manual describes.
2.  Can upstream fix it?
    Not assessed:
    there is no defect to fix.
3.  Are they supporting this use case?
    DoT is a supported setting on other platforms (`daemon/service/dns/dns_windows.go` matched a code search for
    `EncryptionDnsOverTls`);
    on Linux the client says it is not.
4.  Would the repository welcome a contribution?
    Not checked,
    because constraint 1 fails.
5.  Will they likely fix it?
    Not checked.
6.  Prototype:
    none,
    because there is no defect.

Nothing to file.
A feature request for Linux DoT would carry the poster's account in front of strangers for a need this machine
already meets through `systemd-resolved`;
whether to ask is the poster's decision,
and the owner handles IVPN's side.
