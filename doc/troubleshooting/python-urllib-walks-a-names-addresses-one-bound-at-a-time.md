# Python 3.14's `socket.create_connection` tries a name's addresses one after another under one timeout, so a `urllib` download can spend a whole request bound on an address that answers nothing

Recorded 2026-11-29.
Unapproved and non-final:
the round that wrote it diagnosed the failure,
shipped the scheduler `connect_to_the_first_answering_address` and ran the control quoted here,
and nobody has reviewed it.

## Symptom

A program that downloads over `urllib` under one bound on the whole request ends at that bound having received nothing,
while the same URL answers another client on the same machine in a fraction of a second:
`curl` answers,
Node's `fetch` answers,
and Python's `urllib.request.urlopen` still runs when the caller's own bound ends it.

Measured on 2026-11-29 in this repository's gate:
the base image's download step fetches the pinned npm tarballs from `registry.npmjs.org` under a 60-second bound
(`package/git-policy/cli/native-test-base/browserslist-data-download.py`),
and the build ended at 2026-11-29T17:18:55-05:00 with

```text
caniuse-lite 1.0.30001820: no complete answer within 60 seconds
```

while the registry was answering.
On that host,
on that day:

- `curl --ipv4` to the registry reached HTTP 200 in 0.10 s,
  and `curl --ipv6` reached status 000 at an 8-second bound;
- the same inside a container:
  IPv4 200 in 0.14 s,
  IPv6 status 000 at 8 s;
- Python's `socket.getaddrinfo("registry.npmjs.org", 443)` answered twelve IPv6 addresses and then twelve IPv4 ones;
- `urllib.request.urlopen(..., timeout=15)` was still running when a 25-second bound ended it.

The host's own fault was found and fixed the same day (a missing IPv6 masquerade rule of the VPN client's split tunnel),
so the machine it was measured on no longer shows it.
A name whose first addresses never answer a connect is ordinary on a network that is not broken either,
which is why the step has to survive it rather than the host having to.

## Root cause

The chain,
each step at a line of CPython 3.14.10.
`Lib/socket.py`,
`Lib/http/client.py`,
`Lib/urllib/request.py`,
`Lib/asyncio/base_events.py` and
`Lib/asyncio/staggered.py` at tag `v3.14.10` are byte for byte the files the gate base image carries,
by `diff` against the image's copies on 2026-11-29.

1. `urllib.request.Request` is opened by a handler that builds the connection with
   `self.do_open(http.client.HTTPConnection, req)`.
2. `HTTPConnection.connect` makes the socket with `self._create_connection`
   ([`Lib/http/client.py` lines 1048 to 1052](https://github.com/python/cpython/blob/v3.14.10/Lib/http/client.py#L1048-L1052)):

   ```python
       def connect(self):
           """Connect to the host and port specified in __init__."""
           sys.audit("http.client.connect", self, self.host, self.port)
           self.sock = self._create_connection(
               (self.host,self.port), self.timeout, self.source_address)
   ```

3. `self._create_connection` is `socket.create_connection`,
   assigned in `HTTPConnection.__init__`,
   which walks `getaddrinfo`'s answers one at a time and waits for each with the caller's whole timeout
   ([`Lib/socket.py` lines 848 to 862](https://github.com/python/cpython/blob/v3.14.10/Lib/socket.py#L848-L862)):

   ```python
       host, port = address
       exceptions = []
       for res in getaddrinfo(host, port, 0, SOCK_STREAM):
           af, socktype, proto, canonname, sa = res
           sock = None
           try:
               sock = socket(af, socktype, proto)
               if timeout is not _GLOBAL_DEFAULT_TIMEOUT:
                   sock.settimeout(timeout)
               if source_address:
                   sock.bind(source_address)
               sock.connect(sa)
   ```

4. `sock.connect(sa)` on an address that answers nothing returns only when the kernel gives up on its own SYNs.
   Measured here on 2026-11-29:
   the connect failed with `ETIMEDOUT` 133.686 s after it started,
   which is longer than any bound worth keeping.

So the first IPv6 answer,
whose packets went nowhere,
took the whole 60-second bound,
and the twelve IPv4 answers behind it,
every one of which would have served the file,
were never tried.

The clients that answered both start the next address after a short wait of their own:
`curl` runs happy eyeballs by default and Node's `autoSelectFamily` follows RFC 8305,
whose recommended delay is 250 ms.
Measured on 2026-11-29,
one name with two addresses of which the first answers nothing and the second serves the file:

```text
curl: 200 in 0.201467 s, status 0
node fetch: 200 in 0.527 s, status 0
socket.create_connection reached 127.0.0.8 after 5.025 s, its whole 5 s timeout spent on the address that answers nothing
```

## Verification

Version under test:
`python --version` in `localhost/git-policy-native-test-base` prints `Python 3.14.10`,
and the five files of the tag `v3.14.10` that the root cause reads are byte for byte the image's.
The failure and the fix were measured with the step's own program,
not a stand-in,
in a container with no network:

```sh
# from the worktree root, in a capped scope; builds the control's image on the gate base and runs it
mise run //package/git-policy/cli:test:download-control -- --base-image <the gate base image>
```

The control (`package/git-policy/cli/native-test-base/browserslist-data-download-control.py`) gives each case a name in
the container's own `/etc/hosts`,
with `hosts: files` as the only backend,
and makes every address but the last one the name resolves to answer nothing:
a listener with `listen(0)` whose accept queue is filled and left filled,
after which the kernel drops the SYN of every further connect.
Before the step runs,
the control asks each of those addresses for a connection and prints that nothing answered it inside
its own one-second probe bound,
so a case that says "these addresses answer nothing" is held to it.

Patterns that answer cleanly (the green arm,
2026-11-29):

```text
--- answers-after-three-addresses-that-answer-nothing.test
    the name resolves to: 127.0.0.2, 127.0.0.3, 127.0.0.4, 127.0.0.8
    127.0.0.2 18080: answered nothing within 1.005 s
    127.0.0.3 18080: answered nothing within 1.005 s
    127.0.0.4 18080: answered nothing within 1.005 s
    127.0.0.8 18080: serving the case's answer
...
    the file arrived in 0.762 s, inside the 60 s the step holds a whole request to
--- answers-after-an-address-family-that-answers-nothing.test
    the name resolves to: ::1, 127.0.0.8
    ::1 18081: answered nothing within 1.005 s
    127.0.0.8 18081: serving the case's answer
...
    the file arrived in 0.256 s, inside the 60 s the step holds a whole request to
```

Patterns that fail,
on the step as it stood before the scheduler (the red arm,
2026-11-29):

```text
--- answers-after-three-addresses-that-answer-nothing.test
    the name resolves to: 127.0.0.2, 127.0.0.3, 127.0.0.4, 127.0.0.8
    127.0.0.2 18080: answered nothing within 1.002 s
    127.0.0.3 18080: answered nothing within 1.005 s
    127.0.0.4 18080: answered nothing within 1.005 s
    127.0.0.8 18080: serving the case's answer
    FINDING the step refused a name whose last address serves the file: caniuse-lite 1.0.30001820: no complete answer within 60 seconds
--- answers-after-an-address-family-that-answers-nothing.test
    the name resolves to: ::1, 127.0.0.8
    ::1 18081: answered nothing within 1.004 s
    127.0.0.8 18081: serving the case's answer
    FINDING the step refused a name whose last address serves the file: caniuse-lite 1.0.30001820: no complete answer within 60 seconds
```

The control's other five cases pass in both arms,
which is what keeps a fix from buying the reach at the price of a refusal:
a name no address of which answers still ends at the bound with the step's own sentence (60.001 s in both arms),
and a status other than 200,
a redirect,
a body past the reader's 64 MiB and other bytes than the lock pins each end with their own line.

## Verified workarounds

First,
the one this repository now uses.
It does not wait for upstream:
it gives `http.client` a connector of its own,
through the connection class's `_create_connection`,
and that connector is RFC 8305's scheduler.
Its addresses are interleaved by family,
one attempt starts every 250 ms while none has answered,
and the first to connect answers the request
(`connect_to_the_first_answering_address` in `package/git-policy/cli/native-test-base/browserslist-data-download.py`).
Both figures are RFC 8305's:
it asks that
["Whichever address family is first in the list should be followed by an address of the other address family"](https://www.rfc-editor.org/rfc/rfc8305.html#:~:text=followed%20by%20an%20address%20of%20the%20other%20address%20family)
(section 4),
and says
["One recommended value for a default delay is 250 milliseconds."](https://www.rfc-editor.org/rfc/rfc8305.html#:~:text=default%20delay%20is%20250%20milliseconds.)
(section 5).

Mechanism:
`getaddrinfo` once,
the addresses interleaved by family,
each attempt a non-blocking `connect_ex` watched by a `selectors` selector,
one new attempt per `CONNECTION_ATTEMPT_DELAY_SECONDS`,
and the first socket whose `SO_ERROR` is zero answering the request.

Tradeoffs:

- A name whose first address answers nothing now costs a quarter of a second per unanswering address,
  so a 60-second bound reaches an answering address only if it is within about 240 of them.
  The interleaving is what keeps that count small:
  the incident's name had twelve IPv6 addresses in a row,
  and each family now gets a turn every other attempt.
- Every attempt that has not answered stays in flight,
  so a name with many unanswering addresses holds up to that many sockets until one answers or the bound ends.
- No attempt has a deadline of its own,
  as RFC 8305 gives none and `asyncio.staggered_race` gives none
  ([`Lib/asyncio/staggered.py`](https://github.com/python/cpython/blob/v3.14.10/Lib/asyncio/staggered.py)),
  so a name no address of which answers still spends the whole request bound and speaks the same sentence.
  A per-attempt deadline would have to be a second shipped limit,
  and it would cut a slow but working address short.

Second,
`curl` in place of `urllib`,
which is what another image build in this repository does
(`package/zfs/request-to-openzfs-kernel-device/gate.Containerfile`).
`curl` runs happy eyeballs by default,
so it survives the same name.
Tradeoff:
`curl --location` follows a redirect,
and this repository's browserslist reader refuses one
(`package/browserslist/core-rust/src/fetch.rs`),
so a cache filled by a following `curl` can hold a body the reader would have refused.
A digest check after the download is what keeps that from being a change of trust,
and the step keeps its own refusals.

Third,
`asyncio`'s own happy eyeballs:
`loop.create_connection(..., happy_eyeballs_delay=0.25, interleave=1)` is the stdlib's RFC 8305 implementation
([`Lib/asyncio/base_events.py` lines 1136 to 1165](https://github.com/python/cpython/blob/v3.14.10/Lib/asyncio/base_events.py#L1136-L1165)),
and it is where a program that is already async should take this from.
Tradeoffs for a synchronous program:
the stdlib has no async HTTP client,
so reaching it means an async rewrite of the fetch,
or moving the connected socket out of a transport and into `http.client`,
and the second is undefined behaviour
(the transport keeps reading the socket it still owns).

## What does not work

- **A larger bound.**
  An address that answers nothing never answers:
  the kernel's own SYN retries took 133.686 s here,
  so any bound is a guess,
  and the reader's bound is the one the cache has to keep matching
  (`package/browserslist/core-rust/src/fetch.rs`).
- **A socket timeout.**
  `urlopen(..., timeout=15)` gives each address 15 s of its own,
  one after another and with or without a bound around the whole call,
  so twelve unanswering addresses cost three minutes:
  on the incident's host that call was still running at 25 s.
  A timeout short enough to fit inside one request bound is a second shipped limit and still serial.
- **`socket.setdefaulttimeout`:**
  the same per-attempt timeout,
  for every socket of the process.
- **`AI_ADDRCONFIG` and a family hint.**
  A family that is configured but goes nowhere counts as configured,
  so `AI_ADDRCONFIG` keeps the dead addresses.
  `family=AF_INET` throws away IPv6 on every network where it works,
  and a name with no A record then answers nothing at all.

## Upstream filing decision

Nothing is filed.
The six constraints,
walked on 2026-11-29:

1. **Is it upstream's fault?**
   It is upstream's documented behaviour,
   not a bug in the sense of code disagreeing with its documentation:
   `socket.create_connection` promises to try the addresses it is given,
   and says nothing about how long each may take.
   The behaviour is wrong for a caller with one bound on the whole request,
   which is a mismatch of promises,
   not a defect on CPython's side.
2. **Can upstream fix it?**
   Yes:
   the scheduler exists in `asyncio`,
   and `socket.create_connection` could take it.
   Whether it should is a semantic question for every caller.
3. **Are they supporting this use case?**
   Yes,
   through `asyncio`:
   `loop.create_connection` takes `happy_eyeballs_delay` and `interleave`,
   and the resolver's documentation points at it.
   The synchronous `socket.create_connection` is not where they offer it.
4. **Would the repo welcome our contribution?**
   Not checked in its contribution policy,
   because the decision this section records does not rest on it.
5. **Will they likely fix it?**
   No signal of a change:
   the searches this section records found no report asking for it,
   and CPython's own happy-eyeballs work is in `asyncio`.
6. **Have we prototyped a minimal fix?**
   Yes,
   in this repository and against this repository's client,
   which is where the mismatch costs something.

Searches,
run with `gh search` on 2026-11-29:
`gh search issues --repo python/cpython "happy eyeballs urllib"` and
`"create_connection multiple addresses timeout"` and `"socket.create_connection ipv6"` returned nothing;
`gh search prs --repo python/cpython "happy eyeballs"` returned asyncio work only,
among it the open `gh-162060` ("Close the winning socket when happy eyeballs is cancelled"),
which is about cancelling asyncio's racer and not about the synchronous connector.
`.out-of-scope/` holds no Python entry (`rg -l "python|urllib|cpython" .out-of-scope/` printed nothing).

Filing anything here would put a real person's account in front of maintainers over a behaviour they documented,
which is the case the upstream filing policy exists to stop.
No draft is kept,
because there is nothing to add to a tracker that has no such report.
