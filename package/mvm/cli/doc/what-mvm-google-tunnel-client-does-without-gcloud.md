# What mvm's own Google tunnel client does without gcloud

Status:
unapproved draft,
written by a Pi run on 2026-12-25,
updated by a Pi run on 2026-12-26,
not final.
Checked:
unit tests against a local stand-in tunnel server,
one real trial
against Google's service through the `ws` library,
the installed SDK
sources it follows,
and five real machines for the lookup bound.
Open:
the 100 MB each-way timing,
the
program count for one `run-commit`,
and linter findings on the new files.

## What is wrong

Every kept SSH connection to a Google Cloud machine starts
`gcloud compute start-iap-tunnel --listen-on-stdin` as OpenSSH's
`ProxyCommand`,
one Python process per connection
(`src/backend/gcloud/kept-ssh-connection-way.ts`,
`run-commit-detached-connection.ts`,
`ssh.ts`,
`scp.ts`).
On 2026-12-25 at 19:57 this computer had a load of 78 with half its time
waiting for the disk,
and five of the ten busiest processes were `gcloud.py`.

## How Google's tunnel works

Read from the installed Google Cloud SDK 596.0.1 source:

- `/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/iap_tunnel_websocket_utils.py`:
  a WebSocket to `wss://tunnel.cloudproxy.app/v4/connect` with query
  `project`,
  `port`,
  `newWebsocket=True`,
  `zone`,
  `instance`,
  `interface`,
  subprotocol `relay.tunnel.cloudproxy.app`;
  reconnect at `/v4/reconnect`
  with `sid`,
  `ack`,
  `newWebsocket=True`,
  `zone`.
- `/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/iap_tunnel_websocket.py`:
  binary frames with a big-endian tag.
  `0x0001` connect answer carrying a
  session id,
  `0x0004` data with a 32-bit length and at most 16384 bytes,
  `0x0007` cumulative received-byte ack,
  `0x0002` reconnect answer with the
  server's confirmed sent-byte count.
  Unconfirmed data is sent again after
  reconnect;
  acknowledgements are sent after more than two maximum frames.
- `iap_tunnel_websocket_helper.py`:
  header `Authorization: Bearer <token>`,
  `Origin: bot:iap-tunneler`,
  close code 4003 means the backend refused,
  4004 asks for reauthentication and is resumable,
  close 4033 means not
  authorized.
- `surface/compute/start_iap_tunnel.py`:
  interface defaults to `nic0` when it
  connects before looking the instance up.

Google documents IAP TCP forwarding as a service,
not this frame layout.
The
layout is defined by the SDK source and other open clients;
no other open
client was compared here.

## Options ranked

1. **Our own small client in Node** (ranked first).
   Keeps:
   one Node process
   per tunnel instead of `python3 gcloud.py`,
   reusing gcloud's cached token
   and configuration as the HTTPS reads do.
   Breaks when Google changes the
   frame layout or URLs:
   the client refuses an unknown tag or a missing
   handshake answer,
   prints one masked line and runs `gcloud` instead.
2. **One tunnel process shared by all connections to one machine** (second).
   Keeps one process per machine rather than per connection,
   but needs a
   local socket server multiplexing sessions inside one WebSocket process,
   and a protocol change breaks every connection through it at once.
3. **gcloud as today** (third).
   Keeps Google's own code,
   breaks never,
   costs
   one Python program per connection and the measured load above.

Ranking:
1 > 2 > 3,
because option 1 removes the Python start from every
tunnel with the smallest code,
option 2 saves only the second tunnel's start
at the price of a multiplexer and a single point of failure,
and option 3 is
the measured problem.

## What is built

- `src/backend/gcloud/iap-tunnel-protocol.ts`:
  URLs and frames.
- `src/backend/gcloud/iap-tunnel-queue.ts`:
  queued and unconfirmed bytes.
- `src/backend/gcloud/iap-tunnel-websocket.ts`:
  `ws` connection,
  handshake
  status from `unexpected-response`,
  headers,
  origin and subprotocol.
- `src/backend/gcloud/iap-tunnel.ts`:
  connect,
  data both ways,
  acks,
  reconnect
  resuming at the server's count and resending unconfirmed bytes.
- `src/backend/gcloud/iap-tunnel-process.ts`:
  the hidden
  `mvm --internal-iap-tunnel` ProxyCommand command.
  On a refused handshake,
  protocol error or unanswered connect it writes one masked line
  `mvm's own IAP tunnel could not connect (<reason>), so gcloud makes it`
  and runs `gcloud compute start-iap-tunnel --listen-on-stdin` on the same
  streams.
  A connection that stood and broke is reconnected for a bounded
  time,
  then ends as gcloud's does;
  it never falls back mid-stream.
- `src/backend/gcloud/kept-ssh-connection-way.ts`:
  the IAP route's
  `ProxyCommand` runs the hidden command through `scriptOfTheMvmCommand()`,
  except when `MVM_GCLOUD_COMMAND` names a stand-in gcloud or no mvm script
  answers,
  where gcloud's tunnel stays.
  The kept opener logs the fallback line
  as a warning when it appears in its standard error.

Evidence level:
frame layout and URLs rest on the installed SDK source;
the
real trial below rests on real invocations against one rented machine;
unit
tests rest on a hand-written stand-in server (`fixture.iap-tunnel-server.ts`),
never on Google's service.

## Close codes on a fresh machine

Google's IAP troubleshooting FAQ
(`https://cloud.google.com/iap/docs/faq`,
error codes)
lists `4047` as an instance that does not exist or is stopped,
`4003` as a connection or firewall problem,
`4010` as the destination closing the connection,
and `4033` as permissions,
existence or VM state.
The installed SDK 596.0.1 raises both `4047` and `4003` from the first connect
(`/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/iap_tunnel_websocket.py:555-568`),
adding only a port hint for `4003` at line 564,
and never asks again there;
its reconnect retries (`iap_tunnel_websocket.py:243-270`)
start after a tunnel stood,
and only close code `4004` is called resumable
(`iap_tunnel_websocket_helper.py:191-199`).

On five real machines
(`gcloud compute instances create` in `us-east1-b`,
measured 2026-12-26T21:10-05:00),
IAP closed the connect with `4047: Failed to lookup instance` for
23741,
17839,
23166,
20752 and 23317 ms after the create returned,
then stopped;
the first non-4047 answer was `4003` on four and an open tunnel on one
(one run's output did not name the non-4047 answer).
mvm's own tunnel now asks again every 1 s for up to 60 s over all asks when the
connect closes with `4047` (2.5 times the longest measured wait),
says nothing unless the bound is reached,
and then exits nonzero with the masked reason without starting `gcloud`.
Other failures still fall back to `gcloud` on one line.
The kept connection's 120-second wait passes its remaining time into the tunnel
and ends the opener at it,
so the two waits do not add up.
`MVM_GCLOUD_IAP_NOT_KNOWN_PAUSE_MS` and
`MVM_GCLOUD_IAP_NOT_KNOWN_BOUND_MS` override the pause and bound.

## What the real service answered on 2026-12-25

- Connect answer SID frame tag `0x0001` with a 354-byte SID,
  then the SSH
  banner in a `0x0004` DATA frame of 43 bytes;
  our ack `0x0007` was accepted.
- A cut connection (a local TLS relay terminated both sockets after the first
  DATA frame) reconnected at `/v4/reconnect?sid=...&ack=0`;
  Google answered
  tag `0x0002` with confirmed bytes 0 and the tunnel stayed open.
- A wrong bearer token opened the WebSocket and then closed with code 4033
  reason "not authorized";
  no HTTP 401 was observed.
- A port nothing listens on stayed silent on the WebSocket for about 30 s and
  then closed with code 4003 reason "failed to connect to backend".
- Close code 4004 was not triggered in this trial.

First answer through `mvm exec`,
three alternating runs with the kept
connection ended between runs:
gcloud 12338,
13354,
16675 ms;
mvm's tunnel
6792,
7649,
8176 ms. The 100 MB each-way timing was not run.

Fallback line seen on a real `mvm exec` with the tunnel pointed at a dead
local address:
`[warn] ... [runOnGcloudMachine] mvm's own IAP tunnel could not
connect (the tunnel handshake failed (the tunnel connection failed: connect
ECONNREFUSED 127.0.0.1:9)), so gcloud makes it`.

## Tests

`src/backend/gcloud/iap-tunnel.unit.test.ts` against the stand-in server:
frames and URLs,
data both ways and large,
a cut connection taken up again,
a refused token,
a server that never answers the connect,
process fallback on
one masked line,
and the tunnel process killed.
Its last line printed
`7 tests`.
