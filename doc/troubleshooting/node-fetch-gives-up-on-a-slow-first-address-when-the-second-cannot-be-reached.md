# Node 26.15.1 `fetch` gives up after 500 ms on a slow first address when the second address cannot be reached

Recorded 2027-01-01.
**Written by Claude**,
unapproved and non-final:
the page records the diagnosis and the harness runs in section Verification,
nothing was reviewed,
and nothing was filed upstream.

## Symptom

Three of eight runs of [`.github/workflows/pnpr-publish.yml`](../../.github/workflows/pnpr-publish.yml)
ended red on 2027-01-01 in the step "Find the versions the registry lacks" (runs 53196037717,
53181661600,
53179067546).
The step ran `node package/config/pnpr/src/plan-publish.ts`,
which calls `fetch`,
and ended with:

```text
// .github/workflows/pnpr-publish.yml step, run 53196037717, addresses masked, stack frames omitted
[TypeError: fetch failed] {
  [cause]: ConnectTimeoutError: Connect Timeout Error (attempted addresses: <IPv4>:443, <IPv6>, timeout: 10000ms)
...
    cause: AggregateError [ETIMEDOUT]:
...
      [errors]: [
        Error: connect ETIMEDOUT <IPv4>:443
...
        Error: connect ENETUNREACH <IPv6> - Local (<IPv6>)
```

The log of run 53196037717 shows the step started at `.391Z` and failed at `.614Z`,
1.2 s later,
although the message names `timeout: 10000ms`.
The failure is `TypeError: fetch failed` with `ConnectTimeoutError` (`UND_ERR_CONNECT_TIMEOUT`),
whose cause is `AggregateError [ETIMEDOUT]` with one `ETIMEDOUT` error for the IPv4 address
and one `ENETUNREACH` error for the IPv6 address.

The trigger is a name with more than one address where the first address answers slowly,
here slower than 500 ms,
and the second address fails immediately with `ENETUNREACH`.
A reading that the ten seconds was the time the step waited is wrong:
the step took 1.2 s,
and the ten seconds is undici's configured connect timeout printed in its wrapper message.

## Root cause

1. The bound of one attempt is 500 ms.
   `lib/net.js:160` reads the option value,
   [`lib/net.js:159-160`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L159-L160):

   ```js
   // lib/net.js:159-160
   let autoSelectFamilyDefault = getOptionValue('--network-family-autoselection');
   let autoSelectFamilyAttemptTimeoutDefault = getOptionValue('--network-family-autoselection-attempt-timeout');
   ```

   and `src/node_options.h:193` sets the initial value to 500,
   [`src/node_options.h:193`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/src/node_options.h#L193):

   ```cpp
   // src/node_options.h:193
     uint64_t network_family_autoselection_attempt_timeout = 500;
   ```

   The CLI option is defined with `kAllowedInEnvvar` at
   [`src/node_options.cc:744-748`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/src/node_options.cc#L744-L748),
   so `NODE_OPTIONS` can carry it.
   Node's changelog for v25.2.0 lists at
   [`doc/changelogs/CHANGELOG_V25.md:1091-1100`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/changelogs/CHANGELOG_V25.md#L1091-L1100):
   commit `506b79e888` and PR #60334,
   titled `net: increase network family autoselection timeout to 500ms`.

2. `fetch` reaches `net.connect` through undici's `buildConnector`,
   which passes its options to `tls.connect` or `net.connect`
   ([`deps/undici/undici.js:5869-5900`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5869-L5900)).
   With `autoSelectFamily` true,
   the default
   ([`doc/api/net.md:1333-1350`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/net.md#L1333-L1350)),
   `lookupAndConnect` asks `dns.lookup` for all addresses
   ([`lib/net.js:1823-1843`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1823-L1843))
   and `lookupAndConnectMultiple` keeps each address once,
   with the family of the first valid answer first and the families alternating
   ([`lib/net.js:1899-1922`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1899-L1922),
   [`lib/net.js:1944-1953`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1944-L1953)):

   ```js
   // lib/net.js:1900-1901, 1918-1920
   // The first valid address determines which group has preference on the
   // alternate family sorting which happens later.
   // Only try an address once
   if (!ArrayPrototypeIncludes(validIps[destination], ip)) {
   ```

3. `internalConnectMultiple` starts an address and sets the attempt timer only while another address remains,
   [`lib/net.js:1573-1578`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1573-L1578):

   ```js
   // lib/net.js:1573-1578
   if (current < context.addresses.length - 1) {
     debug('connect/multiple: setting the attempt timeout to %d ms', context.timeout);

     // If the attempt has not returned an error, start the connection timer
     context[kTimeout] = setTimeout(internalConnectMultipleTimeout, context.timeout, context, req, self._handle);
   }
   ```

   The last address gets no attempt timer because the condition excludes its index;
   it waits for the kernel's own connect result.
   When a timer fires,
   `internalConnectMultipleTimeout` records `UV_ETIMEDOUT`,
   closes that handle,
   and moves to the next address,
   [`lib/net.js:2180-2192`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L2180-L2192):

   ```js
   // lib/net.js:2180-2192
   function internalConnectMultipleTimeout(context, req, handle) {
     debug('connect/multiple: connection to %s:%s timed out', req.address, req.port);
     context.socket.emit('connectionAttemptTimeout', req.address, req.port, req.addressType);

     req.oncomplete = undefined;
     ArrayPrototypePush(context.errors, createConnectionError(req, UV_ETIMEDOUT));
     handle.close();

     // Try the next address, unless we were aborted
     if (context.socket.connecting) {
       internalConnectMultiple(context);
     }
   }
   ```

   A connection that times out but completes later is closed and ignored
   ([`lib/net.js:2145-2149`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L2145-L2149)).
   When every address has been tried and errors remain,
   the socket is destroyed with `NodeAggregateError`
   ([`lib/net.js:1486-1495`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1486-L1495)).
   In the CI runs the IPv4 attempt timed out at 500 ms and the last IPv6 attempt returned `ENETUNREACH`.

4. Undici changes the error into `ConnectTimeoutError`.
   When the cause is an `AggregateError` with `ETIMEDOUT`
   ([`deps/undici/undici.js:5955-5969`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5955-L5969)),
   `maybeNormalizeConnectError` builds the message with its own `opts.timeout`:

   ```js
   // deps/undici/undici.js:5957, 5963-5965
   let message = "Connect Timeout Error";
   ...
   message += ` timeout: ${opts.timeout}ms)`;
   const wrapped = new ConnectTimeoutError(message);
   wrapped.cause = err;
   ```

   `opts.timeout` defaults to `1e4` at
   [`deps/undici/undici.js:5875`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5875),
   so the message says `10000ms` even though `net` rejected at the 500 ms attempt timeout.
   Undici also sets its own timer for that timeout
   ([`deps/undici/undici.js:5935-5950`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5935-L5950),
   [`deps/undici/undici.js:2260-2287`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L2260-L2287)),
   but the stack in the CI log is `maybeNormalizeConnectError`,
   not that timer.

5. Node's documentation describes the cutoff but does not warn about a slow first address.
   [`doc/api/net.md:1333-1350`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/net.md#L1333-L1350)
   says each attempt "but the last one" gets the timeout.
   The CLI pages for
   [`--network-family-autoselection-attempt-timeout`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/cli.md#L2216-L2225)
   and
   [`--no-network-family-autoselection`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/cli.md#L2390-L2403)
   describe the settings.
   The same page disagrees with itself:
   [`doc/api/net.md:2366-2392`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/net.md#L2366-L2392)
   says the initial default is `500`,
   while [`doc/api/net.md:2366-2392`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/net.md#L2366-L2392)
   still says `250`.

6. `fetch` does not start the slow address again.
   `context.current` only advances
   ([`lib/net.js:1477-1499`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1477-L1499)),
   each address is kept once,
   and a late completion is closed and ignored
   ([`lib/net.js:2145-2149`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L2145-L2149)).
   Undici's connector calls its callback once on the socket error and has no retry
   ([`deps/undici/undici.js:5935-5950`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5935-L5950)).
   Measured with `fetch` against the harness in section Verification,
   one failing call emitted `attempt 4, timeout 4, attempt 6`,
   and a second call emitted the same,
   with no second attempt to family 4.

## Verification

Version under test:
Node v26.15.1 (tag v26.15.1,
commit `941629326e97614302fbb7094fc4881da338ca26`);
`node --version` printed `v26.15.1`,
and `node -e "console.log(require('node:net').getDefaultAutoSelectFamilyAttemptTimeout())"` printed `500`.
Every Node source link in this page uses that commit.

The harness uses a local HTTP/TCP server in a private network namespace with `tc netem delay 300ms` on loopback,
so the first address takes about 600 ms to connect and the second address,
`2001:db8::1`,
has no route.
Save it as `slow-first.test.ts`:

```ts
// slow-first.test.ts
import dns from 'node:dns';
import http from 'node:http';
import { connect } from 'node:net';

const NAME = 'slow-first.test';
const FIRST = { address: '127.0.0.1', family: 4 };
const SECOND = { address: '2001:db8::1', family: 6 };
const lookup = (_name, options, back) =>
  options?.all ? back(null, [FIRST, SECOND]) : back(null, FIRST.address, FIRST.family);

dns.lookup = lookup;

const server = http.createServer((_request, response) => response.end('ok'));
await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
const port = server.address().port;

for (const bound of [10, 500, 10000]) {
  const began = performance.now();
  const outcome = await new Promise((resolve) => {
    const socket = connect({
      host: NAME,
      port,
      autoSelectFamily: true,
      autoSelectFamilyAttemptTimeout: bound,
      lookup,
    });
    socket.once('connect', () => {
      socket.destroy();
      resolve('connected');
    });
    socket.once('error', (error) => {
      resolve(`failed ${error.code} [${(error.errors ?? []).map((one) => one.code).join(', ')}]`);
    });
  });
  console.log(`connect bound ${bound} ms: ${outcome} after ${Math.round(performance.now() - began)} ms`);
}

const began = performance.now();
try {
  const response = await fetch(`http://${NAME}:${port}/`);
  await response.text();
  console.log(`fetch: connected after ${Math.round(performance.now() - began)} ms`);
} catch (error) {
  const cause = error.cause;
  console.log(
    `fetch: failed ${cause?.name} after ${Math.round(performance.now() - began)} ms; `
    + `cause ${cause?.cause?.code} [${(cause?.cause?.errors ?? []).map((one) => one.code).join(', ')}]`,
  );
}
server.close();
```

Run it in a capped scope with the private namespace,
first with the default 500 ms bound (red):

```sh
# from the worktree root, harness file in the current directory
unshare --user --map-root-user --net -- sh -c '
  ip link set lo up
  tc qdisc add dev lo root netem delay 300ms
  timeout 20 node slow-first.test.ts
'
```

Output:

```text
connect bound 10 ms: failed ETIMEDOUT [ETIMEDOUT, ENETUNREACH] after 14 ms
connect bound 500 ms: failed ETIMEDOUT [ETIMEDOUT, ENETUNREACH] after 503 ms
connect bound 10000 ms: connected after 601 ms
fetch: failed ConnectTimeoutError after 505 ms; cause ETIMEDOUT [ETIMEDOUT, ENETUNREACH]
```

Then with the workflow's option (green):

```sh
# same private namespace and netem delay
NODE_OPTIONS=--network-family-autoselection-attempt-timeout=10000 timeout 20 node slow-first.test.ts
```

Output:

```text
connect bound 10 ms: failed ETIMEDOUT [ETIMEDOUT, ENETUNREACH] after 14 ms
connect bound 500 ms: failed ETIMEDOUT [ETIMEDOUT, ENETUNREACH] after 503 ms
connect bound 10000 ms: connected after 601 ms
fetch: connected after 1212 ms
```

## Verified workarounds

### `NODE_OPTIONS: --network-family-autoselection-attempt-timeout=10000`

The workflow carries this on the plan step and the publish step
(commit `6096aa5eb5d`,
merged into `main` in `50a04989d51`).
`NODE_OPTIONS` reaches child `npm` processes too,
because the option is allowed in the environment
([`src/node_options.cc:744-748`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/src/node_options.cc#L744-L748)).
The green harness run in section Verification shows `fetch` connecting after 1212 ms.

Tradeoffs:
a dead first address delays failover up to the bound,
so raising the bound delays a fallback to a working second address.
Undici's connector also has its own 10 s timer for the same socket
([`deps/undici/undici.js:5875`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5875),
[`deps/undici/undici.js:2260-2287`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L2260-L2287)),
so the two 10 s timers race and a 10 s attempt bound does not guarantee a hung first address fails over.

### `net.setDefaultAutoSelectFamilyAttemptTimeout(10000)`

Call it before the first connection in the process:

```ts
// harness-set-default.test.ts, before fetch
net.setDefaultAutoSelectFamilyAttemptTimeout(10000);
```

`lib/net.js:277-285` validates a positive int32 and clamps values below 10 to 10
([`lib/net.js:273-285`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L273-L285)).
Measured in the same netem harness:
`before: 500`,
`after: 10000`,
and `fetch: connected after 1213 ms`.

Tradeoffs:
the default is process-wide,
so it affects every later socket in that process,
and it does not reach child processes such as the `npm` run in the publish step;
the workflow's `NODE_OPTIONS` does.
The same dead-address wait as the option applies.

### `--no-network-family-autoselection`

With autoselection disabled,
`lookupAndConnect` takes the single-address path,
calling `lookup` without `all` and starting one `internalConnect`
([`lib/net.js:1845-1874`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1845-L1874)).
In the netem harness,
`fetch` with this flag connected after 1213 ms because the first address eventually answered
and no attempt bound fired.
In a fallback probe where the first lookup address was unreachable and the second was the local server,
autoselection on connected after 605 ms,
while autoselection off failed with `ENETUNREACH` after 17 ms.

Tradeoffs:
this gives up the fallback to the second address entirely;
a dead first address fails without trying the others,
and a slow first address waits for the kernel's own timeout rather than switching.

### `--dns-result-order=ipv4first`

This changes the default order of `dns.lookup` results
([`doc/api/cli.md:1147-1172`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/cli.md#L1147-L1172)).
`lookupAndConnectMultiple` still alternates families from the first valid address
([`lib/net.js:1899-1922`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1899-L1922))
and still gives every address except the last the attempt bound
([`lib/net.js:1573-1578`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/net.js#L1573-L1578)).
In the CI error the attempted addresses already start with IPv4,
so this flag would not have changed that run's order.
The harness's lookup returns a fixed order,
so it did not exercise this flag.

Tradeoffs:
it changes address preference globally,
and it does not raise the bound for an address that is already first and slow.

### Repeating the request

`fetch` does not retry the slow address itself:
the measured failing call emitted `attempt 4, timeout 4, attempt 6`,
and a second call did the same.
Repeating the call starts a new socket and tries the same address order with the same bound.

Tradeoffs:
a consistently slow first address fails again,
and a retry of a non-idempotent request can repeat its side effects;
a transient slow answer may succeed on the next call.

## What does not work

- Treating `timeout: 10000ms` as the time waited:
  it is undici's `opts.timeout` in the wrapper
  ([`deps/undici/undici.js:5875`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5875),
  [`deps/undici/undici.js:5963`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/deps/undici/undici.js#L5955-L5969)),
  while the step took 1.2 s.
- `--dns-result-order=ipv4first` as a fix for this failure:
  IPv4 was already first in the CI attempt list,
  and the 500 ms attempt bound still applies to it.
- Relying on `fetch` to try the slow address again:
  each address is tried once and a late completion is closed and ignored.
- `--no-network-family-autoselection` as a general fix:
  it removes fallback to other addresses,
  as the `ENETUNREACH` result at 17 ms shows.

## Upstream filing decision

Constraint 1 fails:
the 500 ms cutoff is Node's documented `autoSelectFamily` behavior
([`doc/api/net.md:1333-1350`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/net.md#L1333-L1350))
and was deliberately raised to 500 ms in v25.2.0
([`doc/changelogs/CHANGELOG_V25.md:1091-1100`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/changelogs/CHANGELOG_V25.md#L1091-L1100)),
while the setter documentation still says 250
([`doc/api/net.md:2366-2392`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/net.md#L2366-L2392)),
so a slow first address timing out is Node's intended behavior,
not an upstream defect;
the `timeout: 10000ms` text is undici's wrapper wording.
Nothing was filed by anyone,
no project was contacted,
and no one is asked to file.
`.out-of-scope/` has no Node entry.
Filing would put the poster's account in front of strangers,
and trust or blocklist systems exist that can follow a person across projects,
so it is the poster's decision.
