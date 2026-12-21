# Which executable sent a queued packet?

## Finding on 2026-12-20T20:18:48-05:00

The owner said "Do it" about the executable attribution test in the
[interactive firewall investigation][plan].
Codex ran an NFQUEUE listener and read-only eBPF observations in a disposable VM.
The result supports **keeping the patched OpenSnitch on the workstation**.
There is a viable way to associate a queued packet with executable metadata on this guest.
It requires more than a userspace lookup of a socket owner.
It also needs a safe unknown result for packets and paths with insufficient evidence.

The strongest counterexample was a UDP sender that inherited a socket and exited.
The parent was the only remaining descriptor holder.
The control deliberately assigned the parent an allow rule and the sender a reject rule.
Choosing the only live holder would have allowed the wrong program.
Observing the executable at queue time selected reject and the receiver got no datagram.

## What the experiment measured

Codex created `nfqueue-senders-20261220` with the local libvirt backend of `mvm`,
two virtual CPUs and 3 GiB.
The guest ran Ubuntu 24.04.5,
kernel `6.8.0-147-generic`,
`libbpf-dev` 1.3.0,
Clang 18 and `libnetfilter-queue` 1.0.5.
The host ran CachyOS kernel `7.3.9-2-cachyos`.
No probe was attached to the host kernel.

A private listener handled only IPv4 loopback traffic from the test clients.
A separate driver recorded the program it launched,
its PID and the intended action before evaluating attribution.
It matched a live TCP or UDP socket in `/proc/net` by port,
then checked which processes held descriptors to the inode.
An independent receiving socket checked whether an allowed datagram arrived.
This is a fixture for distinguishing senders,
not a full implementation of a socket lookup across namespaces.

### Control and observations

- The live TCP and UDP clients had one matching holder each.
  The kernel observation matched the known sending PID and executable inode.
- After a one-shot UDP client exited,
  there was no descriptor holder.
  After a different sender replaced its executable,
  the same PID identified `sleep` by lookup time.
  Both queue-time observations still named the original executable inode.
- The child using an inherited UDP socket had exited when the process scan returned only its parent.
  With two children still holding the same socket,
  the scan returned both children and their parent for each packet.
  The observations distinguished the two sends.
- The original SYN had a user task.
  On the retransmission the kernel observation returned PID zero and inode zero.
  The live client still held the socket.
  A timer can send a packet in a different context.
  A new program rule based on that context would be wrong.
- A hard link with a different name shared the executable inode.
  The inode lookup correctly left this unresolved.
  Adding directory and name information distinguished the known links.
  A same-named link under a different,
  unindexed directory stayed unknown.

The kernel observer recorded a task and executable at the instant of queueing.
That instant need not be the send call.
Matching the current task is evidence only on the synchronous flows exercised.
Treat timer traffic,
kernel traffic and deferred processing separately.

## Replay against rule decisions

Codex copied only the relevant fields of the Git,
Git HTTPS,
SSH and file transfer rules into a disposable rule directory.
The real `wg-quicker opensnitch-rules answer` command read that directory.
At TCP port 443,
the precedence exception allowed Git.
At TCP and UDP port 18082 the rule model rejected Git and allowed SSH,
SCP and rsync.
The file transfer rule was `^/usr/bin/(?:scp|sftp|rsync)$`.
See [the repository's existing rule model][walk].

The guest used the recorded UDP actions as expected results.
Its own test programs represented those subjects.
It did not run Git or SCP on the wire.
A reject was simulated as a drop,
so the test establishes delivery or non-delivery and does not validate active rejection.
It did not port the entire policy store.

- The initial inode lookup identified the expected action in 6 of 7 UDP cases and returned one unknown.
- The extended lookup used a known device,
  executable inode,
  parent directory inode,
  mount namespace and file name.
  On the expanded set it got 11 decisions right,
  0 wrong and 1 unknown out of 12.
  The fixture delivered 4 allows and withheld 7 rejects and the unknown.
  It included four successive alternating sends over a single socket,
  two senders held at once,
  both known hard-link names and the unindexed name.
- The test for the unindexed name initially failed with `KeyError: 'extra/fixture-v1'`.
  The expected identity had incorrectly been looked up in the candidate's own index.
  The corrected harness read the launched file's identity independently and the case returned unknown.

This is a controlled vocabulary of executable identities.
The guest did not prove that every observed directory corresponds to the path the user intended,
or that an arbitrary versioned path can be reconstructed from the inode.
Bind mounts,
renames,
deleted binaries,
namespace changes and paths longer than the observed name field need separate treatment.

## How to associate the kernel observation with the verdict

The first observer recorded the protocol and ports of the fixture traffic at `nf_queue`.
With fixed loopback addresses,
the extra IPv4 identification field initially distinguished two packets from the same socket.
That was an accidental property of the samples.

Codex ran a control on the same socket with two different sender programs.
At the default setting,
the two IPv4 IDs were 31661 and 31662.
With the guest's `IP_MTU_DISCOVER` set to `IP_PMTUDISC_DO`,
both IDs were zero.
Both packets then had the same addresses,
protocol,
ports and IP ID.
Each matched both senders.
A timing guess could choose the wrong one.

The second observer instead read the NFQUEUE message header at `nfnetlink_unicast`.
The kernel header `/usr/include/linux/netfilter/nfnetlink_queue.h:17-21` defines `packet_id`
as unique in its queue.
The probe checked the message type,
address family,
queue number,
output hook and expected packet header before recording metadata.
It read no application payload.
The test matched on queue number,
listener netlink port ID,
output hook and packet ID.

- Queue 42 gave the simultaneous packets IDs 26 and 27 even though both IPv4 IDs were zero.
  The listener answered them in reverse order.
  The two decisions were reject and allow,
  both as expected.
  The complete 12-case UDP replay still produced 11 correct,
  0 incorrect and 1 unknown.
- On consecutive listener starts the kernel assigned packet ID 1 twice.
  Looking up that number alone found both senders.
  Scoping to the listener port returned one correct record on each start.
  The port IDs were 25001 and 25008.
  The queue had zero pending packets and reported zero kernel and userspace drops at both ends.

The probe was an experiment on one kernel and a fixed message layout.
It was not a stable API contract.
Port IDs can be reused,
so a real design also needs a listener generation,
a single namespace per lookup,
expiry,
bounded storage and explicit handling of duplicate or missing events.
A verdict must wait for an unambiguous match or take a defined fallback.
The test used a ring of 16,384 bytes,
a 64-byte file-name field and bounded waits in the fixture.
These values are not recommendations for production.
A guest queue counter cannot detect loss in the separate observation ring.

## Inherited TCP and version changes on 2026-12-20T20:29:58-05:00

The [guest recovery record][recovery] explains how the TCP control ran in an isolated copy of the second guest.
It used the same packet ID observer and listener on the same kernel.
The driver recorded the expected sender,
then required an unambiguous match using file and directory identity,
name and namespace.

- With its own socket,
  the allowed child was the only holder and the connection arrived.
- For inherited TCP the driver passed an unconnected socket to each child before the child connected.
  Both parent and child held it.
  The observer picked the child in both trials.
  The program representing Git on TCP port 18080 was rejected and the transfer client was allowed.
  The receiver confirmed both results.
- A separate path-pattern fixture used a fixed test directory and the expression `fixture-v[0-9]+`
  with a whole-string match.
  After indexing each new binary,
  versions two and three matched at distinct inodes.
  The near miss `fixture-v3.other` returned unknown.
  This tests matching after a refresh.
  It does not establish automatic discovery of new versions.

The receiving socket confirmed all six expected outcomes.
The final queue read zero pending packets and zero drops.
The path test used a synthetic expression,
not the complete OpenSnitch regular expression engine.

## Implications for the design

**Userspace can decide the rule.
It cannot reliably infer the sending executable from the last holder.**
For centrally managed services,
keep the systemd slice strategy the [guest test][plan] demonstrated.
For arbitrary executable patterns,
the more promising design pairs a queue listener with a narrowly scoped kernel observer.
That adds deployment,
kernel compatibility and identity validation work to the small daemon proposal.

- On a fresh flow,
  match only a unique,
  timely observation from the current listener lifetime.
  Expire decision state when the listener changes.
  Never persist a program rule for a missing or ambiguous identity.
- On a retransmission,
  require evidence of the same still-live connection before reusing its decision.
  A source port alone cannot identify that connection.
  UDP must accommodate different processes using one socket.
- Show the executable and which rule decided the request only when identity is known.
  Otherwise display the destination and the reason identity is uncertain.
  Keep permanent program actions disabled.
  Whether to deny or ask once in this state is a policy choice.

No production engine was built or approved.
The evidence does not cover IPv6,
real cross-namespace senders,
PID or listener port recycling,
a live upgrade under traffic,
fragmentation,
offloaded or deferred output,
loss or reordering under load,
or the direct kernel probe's compatibility with the workstation kernel.
The guest fixtures were intentionally bounded and used no workstation firewall changes.

Codex performed the measurements,
checked the expected sender against each observation,
and stopped the guests.
The Pi run `sender-identity-coverage-and-guest-result-checklist-2026-12-20`
derived the negative control from the [prior attribution incident][prior].
The owner authorized investigation.
No acceptance of the resulting design is recorded.

[plan]: systemd-nftables-and-an-interactive-nfqueue-firewall.md
[walk]: ../../package/wg/cli-quicker/README.md#rule-walk-and-conditions
[prior]: ../troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
[recovery]: ../troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md
