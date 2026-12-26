# What mvm's own Google tunnel client does without gcloud

Status:
unapproved draft,
written by a Pi run on 2026-12-25,
not final.
Checked:
unit tests against a local stand-in tunnel server and the framework
sources it follows.
Open:
a real trial against Google's service,
a program
count for one `run-commit`,
and the timeout of a tunnel server that never
answers.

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
Each start loads the Python SDK.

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
  close code 4004 asks for a fresh connection,
  4003 means the port refused,
  handshake 401 or 403 means no permission.
- `surface/compute/start_iap_tunnel.py`:
  interface defaults to `nic0` when it
  connects before looking the instance up.

Google documents IAP TCP forwarding as a service,
not this frame layout.
The
layout is defined by the SDK source and by other open clients;
no open client
was compared here in the time available.

## Options ranked

1. **Our own small client in Node** (ranked first).
   Keeps:
   one Node process
   per tunnel instead of `python3 gcloud.py`,
   reusing gcloud's cached token
   and project configuration as the HTTPS reads do.
   Breaks when Google changes
   the frame layout or URLs:
   the client refuses an unknown tag or a missing
   handshake answer,
   prints one masked line and runs `gcloud` instead.
2. **One tunnel process shared by all connections to one machine** (second).
   Keeps one process per machine rather than per connection,
   but needs a
   local socket server multiplexing sessions inside one WebSocket process,
   and a protocol change breaks every connection through the shared process
   at once.
   More code for less benefit than option 1 in one hour.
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
- `src/backend/gcloud/iap-tunnel-websocket.ts`:
  small RFC 6455 client over
  `node:http`/`node:https`,
  preserving the handshake status so a refused token
  is named.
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
- `src/backend/gcloud/kept-ssh-connection-way.ts`:
  the IAP route's
  `ProxyCommand` runs the hidden command,
  except when `MVM_GCLOUD_COMMAND`
  names a stand-in gcloud,
  where the stand-in tunnel stays.

Evidence level:
the frame layout and URLs rest on the installed SDK source
lines named here;
the client's tests rest on a hand-written stand-in server
(`fixture.iap-tunnel-server.ts`),
never on Google's service.

## Tests run

`src/backend/gcloud/iap-tunnel.unit.test.ts` against the stand-in server:
data both ways and large,
a cut connection taken up again,
a refused token,
a server that never answers the connect,
a process fallback on one masked
line,
and the tunnel process killed.
Its last line printed `7 tests`.
