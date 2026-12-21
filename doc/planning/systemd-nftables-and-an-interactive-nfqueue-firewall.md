# Can a small interactive firewall keep path patterns?

## Result on 2026-12-20T19:38:44-05:00

**Yes for the decision and prompt loop.
Executable identity is the unresolved part.**
A test service in a disposable `mvm` guest returned independent packet decisions,
survived a listener restart through systemd and matched a real executable path against a regular expression.
The same approach could not recover a UDP sender that had already exited.
A socket owner,
the process currently holding a descriptor and the process which sent the data can be different.

The request was "Also investigate systemd + nftables + NFQUEUE + a small userspace decision daemon + interactive UX."
The [decision to keep OpenSnitch][decision] rules out Colony for lack of path patterns.
No alternative was adopted.
The [OpenSnitch fix][memory] is running.
This investigation changed no workstation rules,
service or desktop settings.

**My recommendation is to keep the patched daemon in service.**
If this investigation continues,
test sender identification against recorded decisions before implementing a desktop client.
One wrong program name can turn a remembered answer into a rule for the wrong executable.
The guest already demonstrated the less uncertain parts.

## Proposed split of responsibilities

1.  A systemd oneshot unit loads an owned nftables table before the ordinary network comes up.
    Leave the table loaded independently of the decision service.
    Preserve input and forward default drops,
    local traffic exceptions,
    VPN policy and traffic for which no application exists.
    Carry forward the workstation's `network-pre.target` ordering and check the actual boot transaction.
    Validate a replacement ruleset and apply the changes in one nftables transaction.
    Never flush unrelated tables.
2.  In a dedicated output chain,
    decide explicit system policy first.
    Use `NFTSet=` where identity really is a managed unit.
    Queue the remaining relevant connection attempts through NFQUEUE,
    the kernel interface that holds a packet while userspace decides.
    An accept returns to the next base chain.
    Place any mandatory subsequent check in that chain.
    Do not assume a rule after the queue in the same chain will run.
3.  A supervised service owns the queue socket.
    Read only the headers and metadata needed for a verdict.
    Evaluate compiled rules against an identity of known quality.
    Keep the kernel reader responsive while decisions are outstanding.
    Limit work by live flows and deadlines,
    with no per-exec ancestry walk.
    The test used `CAP_NET_ADMIN` and Unix and netlink sockets.
    Cross-user process resolution,
    persistent rule writes and optional kernel instrumentation are separate privilege questions.
4.  The desktop process runs as the session user.
    It displays a request and returns an answer for that request over authenticated local IPC.
    A notification opens the pending list.
    Only the service may issue verdicts.
    Check the caller's credentials and active session,
    validate its authority over that request and require separate authorization for permanent policy changes.
    No desktop user receives a general firewall command interface.

The queue cannot cheaply classify all packets through a human prompt.
Once a connection is decided,
use a flow decision with explicit expiry.
Test UDP flow reuse,
TCP retransmission and policy reload separately.
Do not assign a packet mark until its interaction with IVPN and WireGuard is measured.
On the workstation,
`nft --stateless --json list ruleset` showed multiple output chains at priorities `-150` and `0`.
OpenSnitch shares those priorities.
Guest priorities are fixtures.

## Evidence from the guest

Codex created `nfqueue-policy-20261220` with `mvm --backend libvirt create --image ubuntu --vcpus 2 --memory 2`.
The initial domain exited with libvirt reporting `shut off (crashed)`.
The cause was not established.
After starting the same domain and confirming its guest agent responded,
`mvm --backend libvirt exec` ran the checks in Ubuntu 24.04.5,
kernel `6.8.0-147-generic`,
systemd 255,
nftables 1.0.9 and `libnetfilter-queue1` 1.0.5.
The workstation has kernel `7.3.9-2-cachyos`,
systemd 262,
nftables 1.1.7 and `libnetfilter_queue` 1.0.5.
The guest used IPv4 loopback to isolate test traffic.
Real loopback traffic on the workstation has a separate exemption.

### Test layout

The transient rules unit used `Type=oneshot` and `RemainAfterExit=yes`.
The listener ran as a separate system service with `Restart=on-failure`.
A C callback read the packet ID,
socket UID and transport ports.
A scripted Python peer exchanged request IDs and answers over a Unix `SOCK_SEQPACKET` socket.
Only the private fixture could answer.
An independent receiving socket established delivery.
The script supplied user choices.
No graphical desktop or production authorization protocol ran.

The fixture deliberately limited the kernel queue to two packets to force overflow with a third datagram.
It copied up to 96 bytes for the test headers.
Neither limit is a production recommendation.
The test used queue 42 and only the dedicated loopback ports listed here.

### Outcomes

- **One outstanding prompt did not block other verdicts.**
  The receiver on TCP port 18080 accepted the second connection while the first still waited.
  Dropping the first request left the receiver with no second arrival.
  For UDP port 18082 the receiver got precisely the allowed second datagram.
- **One packet is not one question.**
  An initial TCP deny left a retransmission pending under a new packet ID.
  The script mistook that stale event for the next request and failed its owner check.
  The corrected script grouped retries within the lifetime of the same test client and tuple.
  Allow once delivered a connection.
  Deny once and an unanswered prompt each covered a retry without a second question.
  Queue depth ended at zero in every case.
  A tuple alone is unsafe across port reuse.
- **A later base chain still has authority.**
  A userspace accept for TCP port 18081 was followed by one counted drop at priority 0.
  For UDP,
  placing a drop after the queue in the same chain counted zero and delivered the datagram.
  Placing it in the later chain counted one drop and prevented delivery.
- **Failure modes differ.**
  With the ordinary queue rule and no listener,
  a new datagram did not arrive.
  With `queue flags bypass` and no listener,
  it arrived.
  In both cases with a live listener and two held datagrams,
  the third was lost and the kernel queue drop counter increased by one.
  The independent queue flag `NFQA_CFG_F_FAIL_OPEN` was not enabled.
- **Process death and UI loss need separate handling.**
  Killing the guest listener with a decision outstanding lost the held packet.
  New traffic during restart did not arrive under the strict rule.
  The table persisted.
  A new request succeeded after systemd restarted the service and IDs began again at one.
  Disconnecting the scripted peer while the listener stayed up left one packet pending at the sample.
  The service needs its own expiry and an identifier unique to each listener lifetime.
- **A path match worked for a live TCP client.**
  A pending socket in `SYN_SENT` matched one inode in `/proc/net/tcp`.
  Resolving the matching descriptor found the independently launched client's PID and `/usr/bin/python3.12`.
  The fixture's versioned Python path expression matched.
  The scan of every descriptor was a diagnostic control only.
- **A short-lived UDP client did not leave a path to look up.**
  A client running as `nobody` sent a datagram and closed its socket.
  The queued message carried UID 65534.
  There were zero matches for its source port in `/proc/net/udp` after the sender exited.
  The live TCP positive control makes the distinction observable.
  No process-specific allow should be inferred from that UID.

### A useful systemd capability

The same Python client under the same user delivered a datagram from `system.slice`,
was denied in `labapp.slice`,
then delivered again from `system.slice`.
The receiving socket on port 18083 and nftables counters agreed.
The guest chose the managed slice using `socket cgroupv2 level 1`.

Recreating the slice changed its cgroup ID from 5132 to 6130.
The static rule still displayed 5132.
The datagram arrived until the rule was reloaded.
A pre-created set of type `cgroupsv2` and `NFTSet=cgroup:ip:app_identity:tracked` in the slice fixed this.
The set contained the slice on both starts,
was empty after each stop,
and the rule counted both drops even as the ID changed from 6373 to 6519.
`systemd.resource-control(5)` under `NFTSet=` says set maintenance errors are ignored.
Check actual membership and preserve populated sets across reloads.
This mechanism matches units,
including unrelated executables in the same unit.

Codex stopped the guest service,
verified the table remained,
destroyed the VM and checked `mvm --backend libvirt list --prefix nfqueue-policy-`.
It returned no matching machine.
No test rule or listener was installed on the workstation.

## How to identify the program

The installed Linux headers enumerate `NFQA_UID`,
`NFQA_GID`,
`NFQA_SECCTX` and `NFQA_CGROUP_CLASSID`
(`/usr/include/linux/netfilter/nfnetlink_queue.h:41-69`).
Those attributes supply no executable path or process ID.
The cgroup class ID belongs to `net_cls`.
The workstation also runs a separate cgroup v2 hierarchy and uses `net_cls` for IVPN.
Reading a class ID as a systemd unit would mix them up.

For executable path policy,
rank the methods by coverage of real senders.

1.  **Socket-time identity with a bounded lookup** has the best potential for short-lived programs.
    Investigate a narrow kernel event source that records the sender at connect or send time,
    then correlates that event with the right queued flow.
    This would add a kernel component and a requirement to verify the correlation under reuse,
    concurrent sends and executable changes.
    Neither an applicable socket identifier in the queued message nor that correlation was demonstrated here.
    A socket cookie captured on one side alone is insufficient.
2.  **Socket diagnostics plus process lookup** is the simpler path for a still-open,
    uniquely owned socket.
    A targeted lookup can supply the inode.
    Verify the process start time,
    descriptor and executable before accepting a result.
    Treat multiple owners,
    disappeared sockets,
    a changed executable or an unresolved namespace as uncertain.
    This approach loses senders that exit,
    which the UDP test demonstrated.
3.  **Managed units alone** are useful where the policy concerns a whole service.
    They give no distinct path for each executable in a shared unit.
    This is why they rank behind socket lookup for desktop programs,
    even though the slice test worked before a userspace verdict was needed.

For a shared or passed socket,
the process holding a file descriptor may not have sent the packet.
A detached transport helper can be the only visible program.
The [existing attribution incident][attribution] and
[WireGuard record][wireguard] have examples where the apparent program is wrong or absent.
An unknown sender must be a visible state.
Never remember a program rule based on an inferred parent or the last process seen for a port.

## Rules and workflow

The [rule inventory][audit] found executable expressions in 93 of 215 enabled files.
It also found host and command constraints in compound rules.
Preserve case sensitivity,
regular expression behavior,
conjunctions,
IP networks,
ports,
protocols and action ordering.
Use a bounded-time pattern implementation and compare real decisions before translating the store.
A network packet does not establish the hostname the program intended.
DNS observations can label a destination,
but shared addresses and missing lookups must not silently widen a host rule.

[The existing rule walk][walk] sorts by the rule's JSON name,
returns immediately for a matching precedence rule,
deny or reject,
and otherwise keeps the last match.
For example,
an early precedence allow for Git on port 443 can beat a general Git reject.
A plain early allow would lose.
Compare the engine with [the rule tests][rule-tests].
If the model cannot decide,
check the daemon.
Keep the [endpoint updates][endpoints] and [toolchain updates][toolchain].
Both feed rules into OpenSnitch.
Neither implements the full packet decision.

The current configuration has `DefaultAction=allow`,
`DefaultDuration=once`,
`InterceptUnknown=false` and `FwOptions.QueueBypass=true`.
The UI's `global/default_timeout` is 30 in `~/.config/opensnitch/settings.conf`.
The connected but busy client is different from a disconnected client.
At OpenSnitch `a1353848`,
`daemon/main.go:444-459` delegates both cases to the default action.
`daemon/ui/client.go:31-34,147-157` distinguishes the connected deny from the disconnected allow.
A new policy must decide each case explicitly.
The test timeout was an experimental deny once.
It was not a change to the host defaults.

## Proposed interaction

The example is a mock request with a documentation-only address.

```text
# Proposed prompt for a desktop session
Python is asking to connect                              Waiting for an answer
/usr/bin/python3.12                                      Executable verified
TCP to 192.0.2.10 on port 443                            One connection
No saved rule matched. If time runs out this attempt will be denied.

[Allow once]  [Deny once]  [Review a saved rule…]
```

- Keep a pending list with program,
  destination,
  protocol,
  identity confidence,
  remaining time and the exact effect of doing nothing.
  A retry of the same attempt updates the existing row.
  Distinct connections remain separately addressable.
  A bulk answer shows the affected requests before applying.
- A session process can use Qt on Plasma for the list and native notifications to bring it forward.
  Notifications may be hidden or delayed.
  The service tracks pending requests and deadlines.
  Do not put arguments,
  environment or private destinations on a lock screen.
- On expiry show the verdict and disable the old buttons.
  Recheck the decision after a rule reload.
  A stale reply from before a restart cannot authorize a new flow.
  Remembering a rule is a separate,
  explicit edit with an exact path or pattern,
  destination constraints,
  action,
  duration and a preview of affected programs.
  Never save a permanent answer from a timeout.
- For unattended work,
  expose the same read-only decision check to a CLI before starting the job.
  Report the rule that won or why the answer is unknown.
  A missing UI,
  a locked session,
  a vanished peer and an overloaded queue are distinct reasons in the event history.
  Failures must not strand pending packets.
  The fixture's disconnected peer demonstrated why each request needs a deadline independent of UI health.

## What would justify another step

First compare recorded decisions without enforcing a new policy.
Use positive and negative matches across changing tool versions,
an inherited TCP socket,
unconnected UDP,
a process that exits,
parallel attempts and a retransmission.
Record attribution as correct,
incorrect or unknown.
Wrong executable attribution that could create a remembered rule blocks migration.

A replacement would also need tests of IPv6,
inbound and forwarded traffic,
DNS and command rules,
IVPN split tunnelling,
kernel WireGuard traffic,
rootless Podman,
libvirt,
boot and reload,
reject versus silent drop,
a locked desktop and a real UI session.
The fixture covered none of these end to end.
The production defaults on a lost listener or absent UI,
access to permanent policy and acceptable new kernel dependencies remain design choices.

Codex ran and checked the guest probes.
Pi runs `nfqueue-program-attribution-feasibility-2026-12-20`
and `firewall-prompt-and-rule-workflow-design-2026-12-20` examined the installed interfaces,
source and existing rule tools.
The interaction and architecture are proposals.
There is no owner acceptance for an implementation.

[decision]: ../decision/keep-opensnitch-for-executable-path-patterns.md
[memory]: ../troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md
[audit]: ../audit/tech-colony-firewall-control-vet-2026-12-20.md
[walk]: ../../package/wg/cli-quicker/README.md#rule-walk-and-conditions
[attribution]: ../troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md
[wireguard]: ../troubleshooting/opensnitch-1-8-wg-quicker-wireguard.md

[rule-tests]: ../../package/wg/cli-quicker/src/opensnitch-rule-answer.unit.test.ts
[endpoints]: ../../package/wg/cli-quicker/src/opensnitch-operation.ts
[toolchain]: ../../package/wg/cli-quicker/src/opensnitch-toolchain-rules.ts
