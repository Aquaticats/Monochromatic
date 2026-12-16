# OpenSnitch 1.8.0.r224 drops a packet it can name no process for while its UI is connected, and takes a WireGuard tunnel's handshake with it

Status at 2026-11-29T18:12:37-05:00:
agent-written from one incident on a CachyOS desktop;
not reviewed and not approved by the owner.
The workarounds were chosen by the owner where this record says so.
Everything marked "read and not run" was read in source only.
The measurements of the host are the coordinating session's,
taken on 2026-11-29 and quoted here as measurements.
This record's own additions are the source reading at OpenSnitch's installed commit,
the object and kernel readings in section `OpenSnitch 1.8.0.r224 drops a packet it can name no process for while its UI is connected, and takes a WireGuard tunnel's handshake with it`,
and the prototype with its harness.

## Symptom

IVPN 3.15.15 with a WireGuard tunnel through its own local V2Ray proxy sat at `INITIALISED` all day:

```text
VPN : INITIALISED
[wg    ] Waiting for handshake ...
```

The tunnel link's counters read zero bytes received since the link was made,
while the client sent a handshake every five seconds.
The proxy was working:
a one-byte datagram sent to the proxy's port was logged by the proxy,
which dialled its server and tunnelled the request 0.3 s later,
and the server answered ping and TCP.
`wg show` put the peer's endpoint on a loopback address and on a port of the client's own V2Ray proxy.

OpenSnitch's UI was running.
Its daemon config read `DefaultAction` `allow`,
`InterceptUnknown` `false`,
`ProcMonitorMethod` `ebpf`,
`Firewall` `nftables`,
unchanged since 2026-11-18.

The packets reached one netfilter step and stopped there.
A trace-only rule in a table of the session's own set `nftrace` on packets to the proxy's port,
and every traced packet's journey ended at:

```text
inet opensnitch mangle_output rule meta l4proto != tcp ct state related,new queue flags bypass to 0 (verdict queue)
```

Nothing followed the queue step:
no filter chain,
no postrouting.
The packet given to the daemon was never given back.

## Root cause

### The chain the daemon walks

The interception rule queues every new non-TCP packet.
The queue hands it to `onPacket` in the daemon ([daemon/main.go:409-413][os-main]):

```go
	con := conman.Parse(packet, uiClient.InterceptUnknown())
	if con == nil {
		applyDefaultAction(&packet, nil)
		return
	}
```

`conman.Parse` returns nil when it cannot name a process.
For a connection nothing was found for,
`procmon.FindProcess(pid, showUnknownCons)` returns nil unless `InterceptUnknown` is on and the packet carries no pid,
and `Parse` then returns an error ([daemon/conman/connection.go:167-171][os-conman],
[daemon/procmon/parse.go:95-98][os-parse]):

```go
	if c.Process == nil {
		if c.Process = procmon.FindProcess(pid, showUnknownCons); c.Process == nil {
			return nil, fmt.Errorf("Could not find process by its pid %d for: %s", pid, c)
		}
	}
```

So the packet lands in `applyDefaultAction` with no rule read at all ([daemon/main.go:431-441][os-main-action]):

```go
func applyDefaultAction(packet *netfilter.Packet, con *conman.Connection) {
	log.Trace("Applying DefaultAction (%s) on %s", uiClient.DefaultAction(), con)
	if uiClient.DefaultAction() == rule.Allow {
		packet.SetVerdictAndMark(netfilter.NF_ACCEPT, packet.Mark)
		return
	}
	if uiClient.DefaultAction() == rule.Reject && con != nil {
		netlink.KillSocket(con.Protocol, con.SrcIP, con.SrcPort, con.DstIP, con.DstPort)
	}
	packet.SetVerdict(netfilter.NF_DROP)
}
```

`DefaultAction` is not the configured action while the UI is connected ([daemon/ui/client.go:146-158][os-default-action]):

```go
func (c *Client) DefaultAction() rule.Action {
	isConnected := c.Connected()

	c.RLock()
	defer c.RUnlock()

	if isConnected {
		return clientConnectedRule.Action
	}

	return clientDisconnectedRule.Action
}
```

and that rule is a hardcoded deny ([daemon/ui/client.go:31-34][os-rules]):

```go
	clientDisconnectedRule = rule.Create("ui.client.disconnected", "", true, false, false, rule.Allow, rule.Once, dummyOperator)
	// While the GUI is connected, deny by default everything until the user takes an action.
	clientConnectedRule = rule.Create("ui.client.connected", "", true, false, false, rule.Deny, rule.Once, dummyOperator)
```

The configuration sets only the disconnected rule,
and the line that would set the connected one is commented out ([daemon/ui/config_utils.go:178-183][os-config-utils]):

```go
	if newConfig.DefaultAction != "" {
		clientDisconnectedRule.Action = rule.Action(newConfig.DefaultAction)
		clientErrorRule.Action = rule.Action(newConfig.DefaultAction)
		// TODO: reconfigure connected rule if changed, but not save it to disk.
		//clientConnectedRule.Action = rule.Action(newConfig.DefaultAction)
	}
```

With the UI connected and `DefaultAction` `allow` in the file,
a packet the daemon cannot attribute is dropped before any rule is looked at.
The owner's rule `000-allow-localhost` is never consulted for it,
and neither is the rule OpenSnitch itself ships for loopback ([daemon/data/system-fw.json:152-174][os-sysfw-localhost],
shipped `"Enabled": false`):

```json
              "Enabled": false,
              "Position": "0",
              "Description": "allow localhost connections",
```

That is the whole of the drop.
A packet with a process behind it is unaffected:
`acceptOrDeny` reads the rules for it,
and the same loopback rule would have matched.

### Where the coordinator's reading stopped, and one reading that was wrong

Every source reading in the coordinating session's evidence held against the code,
line for line,
with two off-by-one ranges that matter to nobody:
`daemon/main.go:408-413` is the range around the quoted pair,
which starts at 409,
and `daemon/ui/config_utils.go:178-183` ends at 182 with the TODO comment,
183 being `}`.
The readings of `find.go`,
of `clientDisconnectedRule`,
and of `connection.go` are exact.

The one reading that was wrong is an inference,
and it is the one this record had to settle:

> The probe `kprobe__iptunnel_xmit` is loaded (`bpftool prog list`),
> and it is the one that should record a tunnel's own packets.

A program in `bpftool prog list` is a program that was *loaded*,
not one that attached or that works.
The daemon attaches each probe with `link.Kprobe`,
and a failed attach is a warning and nothing else ([daemon/procmon/ebpf/ebpf.go:175-179][os-ebpf-attach]):

```go
	kp, err = link.Kprobe("iptunnel_xmit", ebpfMod.KProbeIPtunnelXmit, nil)
	if err != nil {
		log.Warning("opening kprobe: %s", err)
	}
	hooks = append(hooks, kp)
```

So "the probe is loaded" says nothing about whether the map ever receives a key from it.
That was where the session's evidence stopped,
and section `Why the probe holds no record of the tunnel's handshake` carries it on.

### Why the probe holds no record of the tunnel's handshake

#### The probe, and what it is meant to do

The probe is a kprobe on the kernel's IPv4 tunnel transmit function ([ebpf_prog/opensnitch.c:546-598][os-probe]):

```c
SEC("kprobe/iptunnel_xmit")
int kprobe__iptunnel_xmit(struct pt_regs *ctx)
{
    struct sk_buff *skb = (struct sk_buff *)PT_REGS_PARM3(ctx);
    u32 src = (u32)PT_REGS_PARM4(ctx);
    u32 dst = 0;
    u16 sport = 0;
    ...
    u16 pkt_hdr = 0;
    bpf_probe_read(&pkt_hdr, sizeof(pkt_hdr), &skb->transport_header);
    ...
    unsigned char *head;
    struct udphdr *udph;
    ...
    bpf_probe_read(&head, sizeof(head), &skb->head);
    udph = (struct udphdr *)(head + pkt_hdr);
    bpf_probe_read(&sport, sizeof(sport), &udph->source);
    bpf_probe_read(&udp_key.dport, sizeof(udp_key.dport), &udph->dest);
```

It names the packet's four key fields from two places:
the source and destination address from the function's fourth and fifth arguments,
and the two ports from the UDP header it finds at `skb->head + skb->transport_header`.
It writes them into `udpMap` under a packed 12-byte key ([ebpf_prog/opensnitch.c:41-52][os-probe-key]):

```c
struct udp_key_t {
    u16 sport;
    u32 daddr;
    u16 dport;
    u32 saddr;
} __attribute__((packed));
```

The daemon builds the same 12 bytes from the netfilter packet ([daemon/procmon/ebpf/find.go:85-96][os-ebpf-key]):

```go
		key = make([]byte, 12)
		copy(key[2:6], dstIP)
		binary.BigEndian.PutUint16(key[6:8], uint16(dstPort))
		copy(key[8:12], srcIP)
	...
	hostByteOrder.PutUint16(key[0:2], uint16(srcPort))
```

The encodings agree field by field,
including the byte orders:
the source port is written in host order on both sides,
the destination port in network order on both sides,
and the two addresses in the byte order a `net.IP` holds.
So the key the probe is written to produce is the key the daemon looks up.
The probe's own upstream test reads the destination port back with `ntohs` for the same reason ([daemon/procmon/ebpf/ebpf_test.go:1076][os-test]).

#### What the kernel's own tree says about the send path

The tunnel's handshake leaves through `send4` in `drivers/net/wireguard/socket.c` at the tag `v7.3`,
and it calls exactly the function the probe hooks ([drivers/net/wireguard/socket.c:84-88][wg-send4]):

```c
	skb->ignore_df = 1;
	udp_tunnel_xmit_skb(rt, sock, skb, fl.saddr, fl.daddr, ds,
			    ip4_dst_hoplimit(&rt->dst), 0, fl.fl4_sport,
			    fl.fl4_dport, false, false, 0);
```

`udp_tunnel_xmit_skb` builds the UDP header and then calls `iptunnel_xmit` ([net/ipv4/udp_tunnel_core.c:168-189][udp-tunnel]):

```c
	__skb_push(skb, sizeof(*uh));
	skb_reset_transport_header(skb);
	uh = udp_hdr(skb);
	...
	iptunnel_xmit(sk, rt, skb, src, dst, IPPROTO_UDP, tos, ttl, df, xnet,
		      ipcb_flags);
```

and `iptunnel_xmit` is an ordinary exported function,
not an inlined fragment ([net/ipv4/ip_tunnel_core.c:50-54][iptunnel]):

```c
void iptunnel_xmit(struct sock *sk, struct rtable *rt, struct sk_buff *skb,
		   __be32 src, __be32 dst, __u8 proto,
		   __u8 tos, __u8 ttl, __be16 df, bool xnet,
		   u16 ipcb_flags)
```

Argument positions three,
four and five are `skb`,
`src` and `dst`,
which is what the probe reads.
There is no early return for a loopback destination,
and the destination address never changes the path.
Those three files are byte-identical between the stable tags `v7.3.5` and `v7.3.6`,
which `diff -q` of each file fetched from both tags prints nothing for,
so the module built against 7.3.5 headers was compiled against the same signature it meets at run time.

The candidates "the function is not on the path of a send to a loopback endpoint" and "its arguments changed between the kernel the module was built against and the one that runs" are therefore both answered no,
from source.

#### The fields the probe reads did change

The probe reads two fields out of `struct sk_buff`,
and it reads them at fixed offsets baked in by the kernel headers it was compiled against.
In the installed object those offsets are readable as plain instructions.
`llvm-objdump --disassemble` of `/usr/lib/opensnitchd/ebpf/opensnitch.o`,
for `kprobe__iptunnel_xmit`,
shows the sk_buff pointer taken from `dx`,
which is the third argument,
and then these three steps:

```text
r3 = r6 ; r3 += 0xb6 ; r2 = 0x2 ; call 0x4      // read u16 at skb + 182
r6 += 0xc8 ; r3 = r6 ; r2 = 0x8 ; call 0x4      // read pointer at skb + 200
w1 = *(u16 *)(r10 - 0x3a) ; r6 += r1            // head + that u16
```

So the object was compiled with `offsetof(struct sk_buff, transport_header)` at 182,
and `offsetof(struct sk_buff, head)` at 200.

The running kernel's own type information puts the first of those at 178:

```text
$ pahole -C sk_buff /sys/kernel/btf/vmlinux
			__be16     protocol;             /*   176     2 */
			__u16      transport_header;     /*   178     2 */
			__u16      network_header;       /*   180     2 */
			__u16      mac_header;           /*   182     2 */
			struct kcov_common_handle_id kcov_handle; /*   184     0 */
...
	unsigned char *            head;                 /*   200     8 */
```

The running kernel puts `mac_header` exactly where the object looks for `transport_header`.
The header text accounts for the four bytes.
In `v7.3.5` the `headers` group carried `u16 alloc_cpu` before the checksum union,
and therefore before the three header offsets ([include/linux/skbuff.h:1039 at v7.3.5][skbuff-735]):

```c
	u16			alloc_cpu;

	union {
		__wsum		csum;
```

`v7.3.6` moved that field to the end of the group,
after `kcov_handle` ([include/linux/skbuff.h:1089 at v7.3.6][skbuff-736],
[include/linux/skbuff.h:1081 at v7.3.6][skbuff-736-th]):

```c
	__u16			transport_header;
	__u16			network_header;
	__u16			mac_header;

	struct kcov_common_handle_id kcov_handle;

	); /* end headers group */

	u16			alloc_cpu;
```

Everything after the group stays put,
which is why `head` is at 200 in both,
and only the three header offsets moved,
by four bytes,
to their new homes.

The consequence for this packet is that `pkt_hdr` receives `mac_header`,
not `transport_header`.
`wg_socket_send_buffer_to_peer` makes the skb with `alloc_skb` ([drivers/net/wireguard/socket.c:188-200][wg-sendbuf]),
and `__alloc_skb` initialises both header offsets to all ones ([net/core/skbuff.c:404-405][skb-alloc]):

```c
	skb->mac_header = (typeof(skb->mac_header))~0U;
	skb->transport_header = (typeof(skb->transport_header))~0U;
```

so `pkt_hdr` is 65535,
and the probe computes `skb->head + 65535`,
64 KiB past the packet's buffer.
The two reads from that address either fail,
leaving the zeroed source and destination ports at zero,
or succeed on whatever lives there.
Either way the key carries ports that are not the packet's.

That is why the map held no entry for the proxy's port.
It also explains what the coordinator's three dumps of `udpMap` would have shown if it had looked for it:
an entry with both port fields zero and the tunnel's two loopback addresses,
a key no packet can ever match.
The daemon's two fallbacks cannot rescue such a key:
one zeroes the source address,
the other swaps the two addresses ([daemon/procmon/ebpf/find.go:113-145][os-ebpf-fallback]),
and neither rewrites a port.

So,
of the four answers a probe that records nothing could have:
the function is on the path of a send to a loopback endpoint;
its arguments are unchanged between the kernel the module was built against and the one that runs;
and the key the probe writes is not the key the daemon looks up,
because the struct field offsets the probe carries are four bytes stale.
Nothing in this section rests on a command that was not run,
and none of it needed root.

#### A second, smaller detail of the same probe

The probe also swaps the source port from network to host order by hand,
which the object compiles to a byte-swap instruction,
while the destination port is stored exactly as the header holds it.
That asymmetry is what the daemon expects,
as the key paragraph in section `A second, smaller detail of the same probe` shows,
so it is not a defect.
It is recorded because it makes the two port fields of a dumped key look inconsistent when they are not:
the bytes at offset 0 and 1 are host order,
the bytes at offset 6 and 7 are network order.

### The one command that settles what source cannot

Source cannot say what is in the running kernel's map,
and one command answers it:

```sh
# run on the host, while the tunnel is retransmitting its handshake
sudo bpftool --json map dump name udpMap | jq '.[] | select(.key[0]==0 and .key[1]==0 and .key[6]==0 and .key[7]==0)'
```

The key is the packed 12 bytes above:
source port in bytes 0 and 1 in host order,
destination address in 2 to 5,
destination port in bytes 6 and 7 in network order,
source address in 8 to 11.
A hit with both port fields zero and the tunnel's loopback addresses confirms the diagnosis above.
An empty answer moves the question to the other candidate source cannot decide,
which is whether the probe attached and executes at all,
and one more command answers that:
with `kernel.bpf_stats_enabled` set,
`bpftool prog show name kprobe__iptunnel_xmit` reports `run_cnt`,
which rises only if the program runs.

### What the host answered, 2026-11-29T18:28:50-05:00

Run by the coordinating session with `sudo`,
after the round that wrote this record ended,
with the tunnel connected through the shipped loopback rule and sending its keepalives.
Every answer is a count or a field's offset;
no address,
port or key was printed.

- The first command's shape answered empty:
  of the map's 62 entries,
  none had both port fields zero,
  and none was keyed by the tunnel's real source port and the proxy's real port,
  which is the key the daemon looks up.
  A second read thirty seconds later,
  of 262 entries,
  found none keyed by the real source port with any destination port,
  and none keyed by the real destination port with any source port.
- So the second command decided it.
  `bpftool perf list` names the program as attached:
  `prog_id 74 kprobe func iptunnel_xmit offset 0`.
  With `kernel.bpf_stats_enabled` set for 32 seconds and then put back to 0,
  the tunnel link sent 2 packets (`/sys/class/net/<tunnel link>/statistics/tx_packets`)
  and `run_cnt` of `kprobe__iptunnel_xmit` rose by 2;
  `kprobe__udp_sendmsg` rose by 140 in the same seconds.
- `pahole -C sk_buff /sys/kernel/btf/vmlinux` on the running `7.3.6-3-cachyos`:
  `transport_header` at offset 178,
  `mac_header` at 182,
  `alloc_cpu` at 184.

So the probe is attached and runs once for every packet the tunnel sends,
and it writes no key under either of the packet's ports:
it reads the field at offset 182,
which the running kernel gives to `mac_header`,
and the key it writes carries whatever lies where that offset points.
That is the third candidate of "Why the probe holds no record of the tunnel's handshake",
measured,
and it rules out the one source could not:
the program does run.
What was not read is the key the probe does write,
since telling it from the map's other entries needs the ports it wrote,
which are not the packet's.

## Verification

### Versions under test

- IVPN `3.15.15`,
  commit `89f05c740114410b52d9c707161dd710929d33d2`,
  protocol `WireGuard (V2Ray: VMESS/QUIC)`.
- OpenSnitch:
  `opensnitch-git 1.8.0.r224.a1353848-1` and `opensnitch-ebpf-module-git 1.8.0.r224.a1353848-1`,
  both installed 2026-11-18T12:38:18-05:00.
  `opensnitchd -version` prints `1.9.0`.
  The commit is `a1353848ba1b660320e90cefea782c3fba272c00`,
  committed 2026-07-27T01:33:38+02:00,
  subject `ui: fixed crash calling undefined variable`,
  which `git log --format='%H %cI %s' -1` prints in a clone at that commit.
  The module files under `/usr/lib/opensnitchd/ebpf/` are dated 2026-11-18 12:34.
- Kernel `7.3.6-3-cachyos`,
  installed 2026-11-27T14:07:11-05:00.
  The kernel whose headers the module was built against was `7.3.5-1`.
- The kernel source cited here is `torvalds/linux` at the tag `v7.3`,
  which resolves to commit `c03c1a14507dfaf8b856c2608f9ac216021fc222`,
  and `gregkh/linux` at the stable tags `v7.3.5` and `v7.3.6`,
  which resolve to `753f54c32085b30df045344d0bae91433864dd96` and `85d16ac9f18cce70f9eed48301ab2f4e293ade9f`,
  for the one header that moved.
- The running kernel's struct offsets are read from `/sys/kernel/btf/vmlinux` with `pahole -C sk_buff`.
- The object's offsets are read from the installed `/usr/lib/opensnitchd/ebpf/opensnitch.o` with `llvm-objdump --disassemble`.

### Read-only checks that tell this state from a VPN server that does not answer

A night on which the server did not answer,
with the checks that showed it,
is in [the record of 2026-12-02](ivpn-3-15-waits-for-a-handshake-when-its-v2ray-server-answers-nothing.md).

Each of these is from a measurement of the coordinating session's unless it says otherwise,
and none of them changes anything on the machine.

- The tunnel's own counters,
  `/sys/class/net/<tunnel link>/statistics/rx_bytes`:
  zero received since the link was made,
  while `tx_bytes` kept rising.
  A server that does not answer shows the same shape,
  so this one alone proves nothing.
- `ivpn status` and the client's log:
  `VPN : INITIALISED` with `[wg    ] Waiting for handshake ...` once a minute.
- The proxy,
  independently of the tunnel:
  a one-byte datagram to the proxy's port was logged by the proxy as `proxy/dokodemo: processing connection from`,
  which dialled its server (`transport/internet/quic: dialing QUIC`) and tunnelled the request 0.3 s later.
  The same datagram,
  sent by a process with `SO_MARK 0xca6c`,
  was logged the same way.
  This separates "the proxy and the server are fine" from "the tunnel cannot reach the proxy".
- The packet's fate,
  with a trace-only nftables table of one's own,
  `inet agent_trace_probe`,
  removed after 13 s:
  every traced packet to the proxy's port ended at OpenSnitch's `mangle_output` queue rule,
  and nothing followed it.
  This is the check that discriminates:
  the packet was not dropped by a filter chain,
  it never came back from the queue.
- OpenSnitch's own map on the same host,
  three reads of `udpMap` three seconds apart,
  parsed by key:
  189 to 190 entries,
  165 to 166 of them to a loopback address,
  none to the proxy's port.
- The same test with the shipped rule enabled,
  described under "Verified workarounds":
  a fresh connection passed.

### Catalogue: what passes

- Ordinary loopback traffic from a program,
  with the UI connected:
  the daemon attributes it through `kprobe__udp_sendmsg` or `kprobe__inet_dgram_connect`,
  reads the rules,
  and the owner's `000-allow-localhost` allows it.
  Measured:
  the proxy's own sockets appear in `udpMap`.
  Source reading:
  the probes at [ebpf_prog/opensnitch.c:232-283][os-probe-sendmsg] and in the block after it.
- A packet the daemon can attribute,
  with any `DefaultAction`:
  `acceptOrDeny` walks the rules,
  and the default action only applies when nothing matched.
  Source reading.
- A packet the daemon cannot attribute while its UI is *not* connected:
  it follows the configured `DefaultAction`,
  which is `allow` on this host.
  Source reading of `DefaultAction` and `applyDefaultAction`.
- A packet to `127.0.0.0/8` with the shipped rule enabled,
  UI connected or not:
  the rule sits ahead of the queue rule in the live `mangle_output` chain and accepts it.
  Measured:
  the chain read three seconds after the rule was enabled,
  and a fresh connection that passed two seconds later.
- ICMP echo,
  echo-reply and destination-unreachable,
  IPv4 and IPv6:
  the two rules that ship enabled sit in the same place.
  Source reading of [daemon/data/system-fw.json:175-216][os-sysfw-icmp],
  and measured in the live chain.

### Catalogue: what is dropped

- A packet with no attributable process,
  whatever `DefaultAction` says in the file,
  while the UI is connected:
  dropped before any rule is read.
  Source reading,
  and measured as the incident.
- A WireGuard handshake sent to a loopback endpoint on this host,
  before the eBPF module is rebuilt:
  no map entry,
  so it lands in the first item.
  Measured,
  and explained from source above.
- A packet the daemon cannot attribute,
  with `InterceptUnknown` `false` and the UI connected,
  whose own port the user later allows in a rule:
  still dropped,
  because the rule is only consulted for a connection that exists.
  Source reading.
- Nothing else:
  with the shipped loopback rule enabled,
  the same handshake and the tunnel behind it pass.

## Verified workarounds

### Enable OpenSnitch's own shipped rule for loopback, which is the owner's choice and ran

OpenSnitch ships,
disabled,
a rule named "allow localhost connections" in the `mangle_output` chain of its own firewall file ([daemon/data/system-fw.json:152-174][os-sysfw-localhost]):

```json
              "Enabled": false,
              "Position": "0",
              "Description": "allow localhost connections",
              "Expressions": [
                { "Statement": { "Op": "==", "Name": "ip",
                    "Values": [ { "Key": "daddr", "Value": "127.0.0.0-127.255.255.255" } ] } },
              "Target": "accept",
```

Turning that one field to `true` and letting the daemon reload its firewall puts `ip daddr 127.0.0.0-127.255.255.255 accept` ahead of the queue rule,
with no restart.
On this host it was done at 2026-11-29T17:59:44-05:00,
`diff` against the kept copy showing that one field,
and the live chain three seconds later read,
in order:
the loopback accept,
the two ICMP rules,
the session's own temporary test rule,
then the two queue rules.
The session's test rule was then deleted,
none was left,
and `ivpn connect -last` answered `VPN : CONNECTED` with `Connected : 2026-11-29 18:00:03 -0500 EST`,
two seconds after it was asked,
on a proxy port other than the one the test rule had named,
with bytes received by the tunnel link.

Trade-offs:

- Loopback connections stop appearing in OpenSnitch's event list,
  so a program's loopback traffic is no longer visible there,
  and no per-program rule applies to it.
- OpenSnitch's deny rules no longer apply to loopback.
  They already lost to the owner's `000-allow-localhost` for these packets,
  so nothing that worked stops working.
- It is IPv4-only:
  the rule matches `ip daddr`,
  so a tunnel to an IPv6 loopback endpoint would not be covered.
  The same file ships an IPv6-blind "Exclude WireGuard VPN from being intercepted" rule for `udp dport 51820` ([daemon/data/system-fw.json:217-238][os-sysfw-wg]),
  which this record does not recommend:
  it exempts one port for every program and every destination.
- Undo:
  put back the kept copy `/etc/opensnitchd/system-fw.json.before-allow-localhost-was-enabled-2026-11-29`,
  which differs in one field,
  and let the daemon reload.
- It does not repair attribution:
  `udpMap` still holds no usable key for a kernel-owned socket,
  so anything the daemon learns about such a connection stays wrong.
  It only stops the packets this rule matches from reaching the queue.

### Rebuild the eBPF module against the running kernel's headers, run on 2026-11-29T18:39:48-05:00

The stale offsets come from a module built against 7.3.5 headers and loaded on 7.3.6.
Rebuilding `opensnitch-ebpf-module-git` through its AUR recipe after each kernel upgrade recompiles the probe against the running kernel's headers,
which moves its `transport_header` read to the offset that kernel uses.
The earlier record of that recipe already says the module needs a rebuild after every kernel update ([the module record](opensnitch-ebpf-module-clang-23-needs-llvm-22.md)).
Whoever looks for a helper that does that rebuild finds none:
[the helper record](shelly-3-4-2-no-rebuild-of-a-aur-package-whose-recipe-compiles-against-kernel-headers.md).

The owner chose it on 2026-11-29
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"OpenSnitch's kernel module is rebuilt for the running kernel"),
and the coordinating session ran it on the host after the round that wrote this record had ended.

What ran,
in the local recipe's folder and then with `sudo`:

```sh
# the make dependency the first build installed had been removed as an orphan on 2026-11-21
sudo pacman --sync --needed --asdeps --noconfirm bc
# --cleanbuild: the folder still held the objects of 2026-11-18
makepkg --cleanbuild --force --nocolor --noconfirm
sudo pacman --upgrade --noconfirm opensnitch-ebpf-module-git-1.8.0.r224.a1353848-1-x86_64.pkg.tar.zst
sudo systemctl restart opensnitchd.service
```

What it showed:

- The new package's `.BUILDINFO` names `linux-cachyos-headers-7.3.6-3`,
  where the old one's named `linux-cachyos-headers-7.3.5-1`.
  The version string is the same,
  `1.8.0.r224.a1353848-1`.
- Disassembled with LLVM 22's `llvm-objdump`,
  every `kprobe`,
  `kretprobe` and `tracepoint` section of the three objects is instruction for instruction the same in the old and the new build,
  but one:
  in `kprobe/iptunnel_xmit` of `opensnitch.o`,
  `r3 += 0xb6` became `r3 += 0xb2`,
  which is 182 becoming 178.
- After the restart the probe's map was dumped every 3 s for 105 s.
  34 of 35 dumps held an entry under the tunnel's real source and destination ports between loopback addresses,
  the first after 6 s,
  while the tunnel link sent 8 packets.
  Before the rebuild no dump held one ("What the host answered").
- The VPN stayed `CONNECTED`.
  A digest of every chain the VPN client owns,
  IPv4 and IPv6,
  was the same before the restart,
  after it,
  and two minutes later.
  The head of `inet opensnitch mangle_output` is still the shipped loopback rule.
- `bpftool perf list` named 28 attached probes before the restart and 29 after.
  The one more is `kprobe func udp_tunnel6_xmit_skb`.
  Why it was not attached since boot is not established:
  the daemon's log file holds no line naming it,
  and `wireguard`,
  `udp_tunnel` and `ip6_udp_tunnel` are loaded now.
  A guess,
  labelled so:
  the function's module was not loaded yet when the daemon started at boot.

Trade-offs:

- It needs the running kernel's headers present,
  so it cannot be done between a kernel upgrade and its reboot.
- It needs the LLVM 22 build path that record documents,
  and the recipe's make dependencies installed:
  `makepkg` without `--syncdeps` ended 8 on a missing `bc`.
- Without `--cleanbuild` the recipe's folder still holds the last build's objects.
  Whether `make` would have reused them was not tested;
  the clean build removes the question.
- The rebuilt package carries the version of the stale one,
  so nothing that compares versions tells the two apart,
  and nothing on this machine rebuilds it when the kernel changes.
  `rebuild-detector`'s `checkrebuild` named no package while the object was stale.
- For the seconds of the restart the daemon intercepts nothing,
  and its UI reconnects.
- The old package file is kept as
  `~/aur/packages-kept-for-rollback/opensnitch-ebpf-module-git-1.8.0.r224.a1353848-1-x86_64.built-2026-11-18-against-linux-cachyos-headers-7.3.5-1.pkg.tar.zst`.
  Undo:
  `sudo pacman --upgrade` that file and restart the daemon,
  which puts the stale probe back.

Not shown:
a VPN connection made with the shipped loopback rule switched off,
which the owner's choice keeps on,
and a connection made at boot.

### `InterceptUnknown`, read and not run

Setting `InterceptUnknown` to `true` makes `procmon.FindProcess` return an empty process for a packet with no pid,
so `conman.Parse` returns a connection instead of nil,
the daemon asks the UI,
and the rules are consulted ([daemon/procmon/parse.go:95-98][os-parse]).

Trade-offs:

- Every connection with no process becomes a question to the user,
  which is what the setting is for and why this record did not turn it on:
  on a machine with tunnels,
  kernel sockets and container traffic,
  that is a stream of popups.
- It needs the UI to answer:
  with no UI attached the configured action applies,
  and the answer is "until restart" by default,
  which the maintainer has called out as awkward ([opensnitch#687][os-687]).
- It changes the answer for every unattributable packet on the machine,
  not only the ones this record is about.

### A rule for one port, which the session used and the next connection outlives

The session inserted,
and later removed,
a rule naming the proxy's port:

```sh
sudo nft insert rule inet opensnitch mangle_output oifname "lo" \
  ip daddr <loopback> udp dport <the proxy's port> counter accept comment '"one port"'
```

It worked:
`rx 0` before,
`rx 92` four seconds later,
and `Connected : 2026-11-29 17:55:07 -0500 EST`.

Trade-offs:

- The client picks the proxy's port anew at each connection,
  so the rule covers one connection out of the gate and nothing after a reconnect.
  Measured:
  after the removal,
  the proxy's port was a different one.
- It names one address and one port,
  so it is narrower than the shipped rule and just as blind to anything else.

## What does not work

- **A server that does not answer.**
  Ruled out by measurement:
  the proxy logged the tunnel's port being addressed,
  dialled its server,
  and the server answered ping and TCP;
  the packets never left the machine's output path.
- **The packet's mark.**
  Ruled out by measurement:
  a datagram sent with `SO_MARK 0xca6c`,
  the mark the tunnel's own packets carry,
  reached the proxy the same way and was logged by it.
- **IPv6.**
  Ruled out by measurement:
  the proxy's server address is IPv4,
  and the tunnel's endpoint is IPv4 loopback.
- **The VPN client's own firewall chains.**
  Ruled out by measurement:
  their counters showed loopback traffic accepted and no drop rule counting.
- **The eBPF map being full.**
  Ruled out by measurement:
  `udpMap` held 101 to 190 of 12,003 entries,
  and the entry limit is `MAPSIZE+3` ([ebpf_prog/opensnitch.c:92-97][os-map]).
- **Trusting that a loaded probe records.**
  Ruled out by source and by the object:
  a loaded program proves nothing about attachment,
  and this object reads `mac_header` when it means `transport_header`.
- **Trusting `bpftool prog list` as evidence of attachment.**
  Not tried,
  and recommended against:
  `bpftool perf list` reports the perf-event kprobes the daemon actually attached.
- **A rule for the tunnel's own port instead of the proxy's.**
  Not tried.
  It would name the WireGuard port on the interface,
  not the loopback destination,
  so it would sit after the queue rule for this traffic and never be reached.
- **Editing the map by hand or turning off the queue rule.**
  Not tried and not recommended:
  both move the failure to every other program on the machine.
- **Filing this upstream without the prototype.**
  The prototype exists,
  below;
  filing is still the owner's decision.

## Upstream filing decision

Nothing was filed,
commented or posted.
This section is the audit trail the skill asks for,
and its searches are the ones this record ran on 2026-11-29 between 18:12 and 18:20 (-05:00) against `evilsocket/opensnitch` at commit `a1353848`.

### Out-of-scope list and duplicate search

`.out-of-scope/` in this repository was read on 2026-11-29.
None of its eleven entries covers OpenSnitch,
eBPF,
nftables or WireGuard.

The tracker was searched with `gh search issues` and `gh search prs`,
`--state open` and `--state closed` separately,
`--limit 100`,
with terms drawn from the symptom and the cause:

- `iptunnel_xmit`:
  1 open,
  12 closed.
  The open one is #1010,
  about network namespaces,
  not this.
- `InterceptUnknown`:
  3 open,
  21 closed.
- `unknown connection`:
  0 open,
  10 closed.
- `DefaultAction`:
  15 open,
  and the closed search returned the limit.
- `wireguard`:
  3 open,
  16 closed.
- `applyDefaultAction`:
  0 open and 0 closed,
  as an issue and as a pull request.

Four of those were read in full,
because they are the same ground:

- [#454][os-454] is closed.
  It was opened 2021-07-10 for a WireGuard VPN that OpenSnitch blocked silently.
  The reporter's workaround was to tick "Intercept Unknown Connections" and allow the VPN's port.
  That is this record's symptom,
  five years earlier,
  and it is what the `iptunnel_xmit` probe was added for ([PR 513][os-513]).
  It closed on the workaround:
  nobody asked why the map held no entry,
  because the workaround satisfied the reporters.
- [#687][os-687] is closed.
  It was opened 2022-07-02 for a configuration whose `DefaultAction` did nothing.
  A collaborator answered that `default-config.json` `DefaultAction` is only used when the GUI is not connected.
  So the hardcoded deny is a stated design,
  not an oversight,
  and the draft in section `Out-of-scope list and duplicate search` has to argue for narrowing it rather than presenting it as a bug.
- [#500][os-500] is closed.
  It was opened 2021-09-11 for ICMP echo packets dropped while the GUI was running,
  the same asymmetry from the other side,
  resolved by the shipped ICMP rules.
  It is the precedent for this record's remedy:
  the fix upstream shipped for that class was a firewall rule ahead of the queue.
- [#1246][os-1246] is closed.
  It was opened 2024-12-27 for a packet dropped with no event in the GUI.
  That is the same user-facing shape,
  a different protocol,
  and a different attribution path.

Nothing in those threads states the struct-offset cause,
and no thread names a stale `struct sk_buff` offset or the `alloc_cpu` move.

### Work in progress

Checked on 2026-11-29 at 18:19 (-05:00):

- `gh pr list --state open --limit 100` returned 46 open pull requests,
  and none of their titles names this path.
- `gh search prs` for `iptunnel_xmit`,
  `InterceptUnknown`,
  `applyDefaultAction` and `wireguard`,
  open and closed,
  returned no open result.
  Its closed ones are PR 342,
  a process cache from 2021,
  PR 740,
  a wrong wireguard protocol in the system firewall from 2022,
  and PR 513,
  the commit that added the tunnel probes in 2021.
- Recent commits touching the files this record names,
  from `gh api repos/evilsocket/opensnitch/commits`:
  `ebpf_prog/opensnitch.c` last changed 2025-05-04,
  in `56b2d28b`,
  for IPv6 tunnels;
  `daemon/main.go` last changed 2026-07-06,
  in `8bd8f59f`,
  for a format-string error;
  `daemon/ui/client.go` last changed 2025-12-11,
  in `481dc1cd`,
  for empty stats to the GUI;
  `daemon/procmon/ebpf/find.go` last changed 2025-04-27,
  in `568d6952`,
  for a connection UID.
  There is no maintainer churn in this path,
  and no claim of work on it in any of the threads read.

### Trust and blocklist search

On 2026-11-29,
against `a1353848`:
the root tree holds no `CONTRIBUTING`,
`VOUCHED` or similar file;
`.github` holds `FUNDING.yml`,
`ISSUE_TEMPLATE` and the workflows directory,
and nothing else;
`gh search code --repo evilsocket/opensnitch vouch` returned nothing;
the bug report template asks for version,
OS,
OS version,
window manager,
kernel version,
reproduction steps and expected behaviour,
and asks the reporter to read the wiki's FAQ and known-problems pages first.
No AI-assistance policy was found.
Check the live repository again on the day of any posting.

### The six constraints

1.  **Is it really upstream's fault?**
    Two answers,
    and the second is the one that holds.
    The drop of a packet with no process while the UI is connected is a stated design ([#687][os-687]),
    so it is not a defect in itself.
    What is a defect is that such a packet is also dropped when the user's own configuration and OpenSnitch's own shipped rule would both allow it,
    and that nothing in the GUI or the log says so.
    The stale struct offset is upstream's without qualification:
    the probe reads a kernel struct at a compile-time offset with no CO-RE relocation,
    so a stable-series field move turns it silently into a read of a neighbouring field.
2.  **Can upstream fix it?**
    Yes,
    both parts,
    and the fix is small.
    The decision belongs in `applyDefaultAction`.
    The offset belongs in the probe's read,
    which can be a CO-RE relocation or a kernel helper that reports the tuple.
    Neither is architectural.
3.  **Are they supporting this use case?**
    Yes.
    The repository ships the loopback rule this incident was fixed with,
    ships a WireGuard exemption rule,
    and added the tunnel probes for exactly this class ([PR 513][os-513]).
4.  **Would the repo welcome our contribution?**
    No rule against it was found:
    no contributing file,
    no pull request template,
    no trust list,
    no AI policy,
    as the search above records.
    The issue template exists and is followed by the draft.
    Absence of a policy is not a welcome,
    and it is not a refusal.
5.  **Will they likely fix it?**
    Unknown,
    which does not fail the constraint.
    #454 closed on a workaround,
    #687's answer treats the connected default as settled,
    and no maintainer has touched this path since 2026-07-06.
    The draft argues for narrowing a stated design,
    so it may well be declined.
6.  **Is there a prototype?**
    Yes,
    below,
    with a harness that needs no root,
    and it was run before and after the patch.

### The prototype and its harness

A disposable clone of `evilsocket/opensnitch` at `a1353848` was made for this,
with its `origin` verified and its push URL disabled,
and two files changed.
The full diff,
including the harness,
is beside this record as [opensnitch-drops-a-packet-it-can-name-no-process-for-while-its-ui-is-connected.patch][patch].

The fix moves the decision for a connection that cannot be shown to the user onto the configured action,
and adds the getter that reads it:

```go
func applyDefaultAction(packet *netfilter.Packet, con *conman.Connection) {
	action := uiClient.DefaultAction()
	if con == nil {
		// A connection with no process is never sent to the UI: no alert is queued
		// for it, so the deny-while-connected default can only drop it silently, and
		// no rule (the shipped "allow localhost connections" rule included) is read.
		action = uiClient.ConfiguredDefaultAction()
	}
```

The harness is a Go test in the daemon's own package.
It needs no root:
the UI side is a gRPC server on a unix socket in the test's temporary directory,
and the packet's verdict channel,
which the netfilter queue normally supplies,
is injected so that the unmodified `applyDefaultAction` can be called and its verdict read back.
One run against the unpatched tree:

```text
=== RUN   TestUnknownConnectionIsNotDroppedWhileUIisConnected
    unknownconn_decision_test.go:117: a packet with no process, with DefaultAction allow, got verdict 0, want 1 (NF_ACCEPT)
--- FAIL: TestUnknownConnectionIsNotDroppedWhileUIisConnected (0.01s)
FAIL	github.com/evilsocket/opensnitch/daemon	0.023s
```

The same test file against the patched tree:

```text
=== RUN   TestUnknownConnectionIsNotDroppedWhileUIisConnected
--- PASS: TestUnknownConnectionIsNotDroppedWhileUIisConnected (0.01s)
PASS	github.com/evilsocket/opensnitch/daemon	0.023s
```

Both were run with `go test -run TestUnknownConnectionIsNotDroppedWhileUIisConnected -count=1 -v ./` in the `daemon` directory of the clone,
after `protoc` generated `daemon/ui/protocol` from `proto/ui.proto` with the repository's own `proto/Makefile` command.
The daemon builds and links the rest of the package unchanged.
Every privileged call the test's client makes at start-up,
to nftables,
to the eBPF module and to the netlink process monitor,
is refused by the kernel and does not affect the case,
which is why the test needs no root.

This is a prototype,
not a considered patch.
Narrowing "deny until the user answers" is a design decision upstream stated in [#687][os-687],
so the draft in section `The prototype and its harness` asks for it rather than claiming it.

### Risk to the poster

Filing is the poster's decision,
and this record makes no recommendation to file.
Some repositories run trust or blocklist systems that close or lock reports from unvouched accounts,
and a denouncement can follow a person to other projects.
An agent-written report that a maintainer judges low-effort is the case those systems exist for,
and this repository could not be checked for one beyond the search above:
no `CONTRIBUTING`,
no `VOUCHED` and no `vouch` match at `a1353848`,
and the live repository must be checked again on the day.
The draft also quotes this host's incident,
which is the owner's account of their own network:
mask every address and port before posting,
and note that the post carries the poster's name to strangers.

### Readiness check

1.  Latest release and other maintained lines:
    only `a1353848` was read and run,
    and the object and kernel readings are of this host.
    `v1.8.0` (`b404c4c6`) and the current default branch were not compiled or run.
    Not run.
2.  Prior art:
    #454,
    #687,
    #500 and #1246 were read in full.
    Merged and closed pull requests were searched by the terms above,
    and PR 513 only by its subject.
    Read in part.
3.  Intake:
    the bug report template was read,
    and the draft in section `Readiness check` carries its fields in its order.
    Done,
    and the fields only the poster can answer are listed outside the fenced block.
4.  Automation:
    `.github/workflows` was not read,
    so what a new issue triggers is not recorded here.
    Not run.
5.  Day-of re-check:
    not run.
    The searches above are dated 2026-11-29 only.
6.  The draft's reproduction run exactly as written:
    the harness was run in this round,
    but not from a cleaned clone with the draft's own steps.
    Not run as the draft writes them.
7.  A reproduction repository with a CI workflow:
    not made.
8.  Verdict:
    no recommendation to file.

### Draft issue

Field values only the poster can answer:
the OpenSnitch version and distribution they observed it on,
and their kernel version,
if they want to report their own incident rather than the source-level finding.
This draft reports the finding,
which the poster can state without them.
It is marked do not file as-is:
no reviewer has read it,
and constraint 5 may well be a no.

~~~md
# OpenSnitch drops a packet it can name no process for while its UI is connected

Labels: bug

## Describe the bug:

A packet that `conman.Parse` cannot attribute to a process is dropped while the GUI is connected,
before any rule is read.
The connected default action is a hardcoded `rule.Deny` in `daemon/ui/client.go:31-34`.
`DefaultAction` only applies while the GUI is disconnected,
as `daemon/main.go:431-441` with `daemon/ui/client.go:146-158` shows,
and `daemon/ui/config_utils.go:178-183` sets the disconnected rule only,
with the connected one commented out under a `TODO`.

For a connection with no process there is no alert and no question,
so that deny can never be answered:
the packet is dropped silently,
and rules that would match it are never consulted,
including the `allow localhost connections` rule this repository ships in `daemon/data/system-fw.json`.
`kprobe__iptunnel_xmit` is meant to give such connections a process,
so this shows up as tunnelled traffic and kernel-socket traffic disappearing whenever the GUI runs.

The same probe also reads `struct sk_buff` at compile-time offsets,
as `ebpf_prog/opensnitch.c:546-598` shows in
`bpf_probe_read(&pkt_hdr, sizeof(pkt_hdr), &skb->transport_header)`,
with no CO-RE relocation.
`u16 alloc_cpu` moved inside the `headers` group between v7.3.5 and v7.3.6,
from before the checksum union to after `kcov_handle`,
which moved `transport_header` from offset 182 to 178.
An object built against 7.3.5 headers and loaded on 7.3.6 reads `mac_header` instead,
so `head + pkt_hdr` points 64 KiB past the buffer,
the source and destination ports in the map key are zero,
and no lookup can ever match.
The module then records nothing for any tunnel packet,
and every such packet falls into the silent drop above.

OpenSnitch version: 1.8.0.r224.a1353848, the AUR `opensnitch-git` and `opensnitch-ebpf-module-git` packages,
with `opensnitchd -version` reporting 1.9.0
OS: Arch-family, kernel 7.3.6, with the module built against 7.3.5 headers
Window manager: any, since what matters is that the GUI process is connected

## To Reproduce:

1.  Configure `DefaultAction` `allow`, `InterceptUnknown` `false` and `ProcMonitorMethod` `ebpf`,
    and start the GUI so the daemon reports itself connected.
2.  Send a packet the eBPF map has no entry for.
    The simplest is a userspace UDP tunnel,
    or a WireGuard tunnel whose endpoint is reachable,
    with the module's `iptunnel_xmit` probe carrying stale offsets.
    To see the second half alone,
    run `bpftool --json map dump name udpMap` after a tunnel send
    and look for an entry whose two port fields are zero.
3.  The packet never reaches the peer,
    and the GUI shows no event for it.

## Expected behavior

A connection the GUI can never be shown should follow the configured `DefaultAction`,
or the rules should be consulted for it,
rather than being dropped silently with no rule read and no event.

## Suggested fix

`daemon/main.go:431`: choose the action from `uiClient.DefaultAction()` only when there is a connection
to ask about,
and read the configured action otherwise:

```go
func applyDefaultAction(packet *netfilter.Packet, con *conman.Connection) {
	action := uiClient.DefaultAction()
	if con == nil {
		// A connection with no process is never sent to the UI: no alert is queued
		// for it, so the deny-while-connected default can only drop it silently, and
		// no rule (the shipped "allow localhost connections" rule included) is read.
		action = uiClient.ConfiguredDefaultAction()
	}
```

Separately, replace the raw `struct sk_buff` field reads in `ebpf_prog/opensnitch.c` with CO-RE relocations
(`BPF_CORE_READ` and `bpf_core_field_offset`),
so a stable-series field move cannot turn the probe into a read of another field.

A prototype of the first part, with a test that fails before it and passes after, is ready,
and I can open a pull request with it.
~~~

The draft's own reproduction is the harness in the patch beside this record,
run with `go test` in the clone's `daemon` directory.
It is not a clean-machine reproduction,
which is what the readiness check's items 6 and 7 record as missing.

[os-main]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L409-L413
[os-main-action]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/main.go#L431-L441
[os-default-action]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/ui/client.go#L146-L158
[os-rules]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/ui/client.go#L31-L34
[os-config-utils]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/ui/config_utils.go#L178-L183
[os-conman]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/conman/connection.go#L167-L171
[os-parse]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/parse.go#L95-L98
[os-ebpf-key]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L85-L96
[os-ebpf-fallback]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/find.go#L113-L145
[os-ebpf-attach]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/ebpf.go#L175-L179
[os-probe]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch.c#L546-L598
[os-probe-key]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch.c#L41-L52
[os-probe-sendmsg]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch.c#L232-L283
[os-map]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/ebpf_prog/opensnitch.c#L92-L97
[os-test]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/procmon/ebpf/ebpf_test.go#L1076
[os-sysfw-localhost]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/data/system-fw.json#L152-L174
[os-sysfw-wg]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/data/system-fw.json#L217-L238
[os-sysfw-icmp]: https://github.com/evilsocket/opensnitch/blob/a1353848ba1b660320e90cefea782c3fba272c00/daemon/data/system-fw.json#L175-L216
[os-454]: https://github.com/evilsocket/opensnitch/issues/454
[os-500]: https://github.com/evilsocket/opensnitch/issues/500
[os-687]: https://github.com/evilsocket/opensnitch/issues/687
[os-1246]: https://github.com/evilsocket/opensnitch/issues/1246
[os-513]: https://github.com/evilsocket/opensnitch/pull/513
[wg-send4]: https://github.com/torvalds/linux/blob/v7.3/drivers/net/wireguard/socket.c#L84-L88
[wg-sendbuf]: https://github.com/torvalds/linux/blob/v7.3/drivers/net/wireguard/socket.c#L188-L200
[udp-tunnel]: https://github.com/torvalds/linux/blob/v7.3/net/ipv4/udp_tunnel_core.c#L168-L189
[iptunnel]: https://github.com/torvalds/linux/blob/v7.3/net/ipv4/ip_tunnel_core.c#L50-L54
[skb-alloc]: https://github.com/torvalds/linux/blob/v7.3/net/core/skbuff.c#L404-L405
[skbuff-735]: https://github.com/gregkh/linux/blob/v7.3.5/include/linux/skbuff.h#L1039
[skbuff-736]: https://github.com/gregkh/linux/blob/v7.3.6/include/linux/skbuff.h#L1089
[skbuff-736-th]: https://github.com/gregkh/linux/blob/v7.3.6/include/linux/skbuff.h#L1081
[patch]: opensnitch-drops-a-packet-it-can-name-no-process-for-while-its-ui-is-connected.patch
