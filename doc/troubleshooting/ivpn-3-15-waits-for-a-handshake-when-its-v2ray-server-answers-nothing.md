# IVPN 3.15.15 waits for a handshake after its daily key rotation because its V2Ray server answers nothing

Written at 2026-12-02T03:35:58-05:00.
Brought up to date at 2026-12-02T04:53:10-05:00:
the tunnel connected again at 2026-12-02T03:40:54-05:00,
and the section "Verified workarounds" says what was measured about how.
The session had gone on reporting the tunnel as down for an hour after that,
from a reading it took before 03:40 and did not take again.
Unapproved and non-final:
written by the coordinating session from its own measurements of one night,
with no second reader.
Every address,
key,
server name and place is left out.

## Symptom

On 2026-12-02 at 01:38:02 the client rotated its WireGuard keys and reconnected by itself:

```text
[wgkeys] Updating WG keys...
[servc ] Reconnecting WireGuard connection with new credentials...
[servc ] Starting V2Ray...
[wg    ] Waiting for handshake ...
```

From then on `ivpn status` read `VPN : INITIALISED`,
and the client logged the wait once a minute.
The tunnel link's counters read zero bytes received since the link was made,
while it sent a handshake every five seconds:
592 bytes in 4 packets over 20 seconds.
The day before,
the same rotation had ended in `CONNECTED` at 01:38:01.

The client runs in its inverse split-tunnel mode with the block option (`splittun.sh start -inverse -inverse_block`).
So the programs routed through the VPN had no connection,
while this shell's traffic went out directly and worked.

## Root cause

The server that the client's local V2Ray proxy dials answered nothing from this line.
Why is not known:
the server may be down,
or the path to it may be closed.
The chain,
each step measured between 03:21 and 03:32:

- the tunnel's endpoint is a loopback address and a port of the client's own proxy
  (the client's `wg show`,
  from `/opt/ivpn/wireguard-tools/wg`);
- the proxy received the handshake:
  its log holds `proxy/dokodemo: processing connection from` and `accepted udp:` lines;
- the proxy dialled its server and failed:
  `transport/internet/quic: dialing QUIC to udp:<address>:<port>` 14 times,
  and `app/proxyman/outbound: failed to process outbound traffic` twice,
  in the first two minutes after a reconnect;
- the kernel's connection table,
  `/proc/net/nf_conntrack` read as root,
  held four flows from the proxy to the server's UDP port,
  each `[UNREPLIED]` and each with mark 51820.
  A flow stands in that table only after its first packet has passed this machine's firewall hooks,
  so the packets left and no reply came;
- the server answered no ping,
  4 sent and 0 received and later 3 sent and 0 received,
  and took no TCP connection on ports 443 and 80 within 5 seconds,
  while a control ping to `example.com` lost nothing;
- the route to the server leaves by the physical link.

This is not the cause recorded in
[the OpenSnitch record](opensnitch-drops-a-packet-it-can-name-no-process-for-while-its-ui-is-connected.md),
whose symptom is the same.
OpenSnitch's shipped rule "allow localhost connections" was still enabled in `/etc/opensnitchd/system-fw.json`
and stood first in the live `mangle_output` chain,
an allow-always rule for the proxy's binary exists,
and the daemon's default action is allow.

## Verification

Version under test:
IVPN 3.15.15,
from the client's own line `Connected client version: '3.15.15:CLI'`.

The checks that tell this state from OpenSnitch dropping the handshake.
Each prints an address unless it is masked,
so mask before the output goes anywhere.

```sh
# doc/troubleshooting/ivpn-3-15-waits-for-a-handshake-when-its-v2ray-server-answers-nothing.md
ivpn status | grep --extended-regexp '^\s*VPN\s*:'
cat /sys/class/net/<tunnel link>/statistics/rx_bytes
sudo journalctl --no-hostname --output=cat --unit='ivpn*' --since '<the reconnect>' \
  | grep --extended-regexp 'proxy/dokodemo|dialing QUIC|failed to process outbound'
sudo grep --extended-regexp 'dport=<the server port> ' /proc/net/nf_conntrack \
  | grep --only-matching --extended-regexp '\[UNREPLIED\]|\[ASSURED\]' | sort | uniq --count
ping -c 4 -W 2 <the server>
ping -c 3 -W 2 example.com
```

What worked that night:

- a ping to `example.com`,
  no loss;
- a download through this shell,
  17,325,612 bytes over the physical link;
- the client's own calls to its service
  (`Session status request: done` at 03:20:21).

What failed:

- the proxy's QUIC dial to its server;
- a ping to that server;
- TCP connections to that server on ports 443 and 80.

## Verified workarounds

One,
measured once:
`ivpn disconnect` and `ivpn connect -last`,
and then waiting.
Run at 2026-12-02T03:27:32-05:00 on the owner's word,
the connect reported nothing in its first 60 seconds,
and the state read `INITIALISED`.
The client's log shows what went on after that:

- from 03:00:00 to 03:27:00 it holds no line of the proxy dialing its server,
  while the client logged its wait for a handshake once a minute;
- from 03:27:00 to 03:41:00 it holds 92 such lines,
  about one every eight seconds,
  all to one server,
  the same at the start of that span as at its end;
- at 03:40:52 a dial got through,
  and at 03:40:54 the client logged `Connected` and `State: {CONNECTED`.

No setting was changed in that span:
the log holds the read of the connect settings the reconnect itself made and no write of one.
So the reconnect set the proxy dialing again,
and the dial got through thirteen minutes later,
when the server answered.
Why the server answered nothing for two hours,
and why it answered then,
is not known.
A reading taken at 2026-12-02T04:51-05:00 found `VPN : CONNECTED` and a handshake 76 seconds old.

Choosing another server,
or another obfuscation setting,
in the client was not tried:
those settings are the owner's.

## What does not work

- Rebooting the home router:
  the owner did,
  and the state was the same after it.
- Waiting without a reconnect:
  for the 27 minutes before the reconnect the client's log holds no dial of the proxy at all,
  so nothing was being tried.
- Judging the reconnect by its first minute:
  the connect waited 60 seconds,
  the state stayed `INITIALISED`,
  and the tunnel link received nothing,
  which the session took for a failure and reported as one.
- Reading `ip route get` to learn which link a program's traffic takes:
  in the inverse split-tunnel mode the lookup without a mark names the tunnel,
  while the traffic leaves by the physical link.

## Upstream filing decision

Nothing is filed.
The first constraint of the filing check asks whether the fault is upstream's,
and it does not hold:
a server that answers nothing is not shown to be the client's fault.
One behaviour may be the client's and was not examined:
it waited for a handshake for hours and tried no other server.
