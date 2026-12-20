# Desktop freeze of 2026-12-20 and the firewall question: open work

What happened and why:
[`opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md`](../troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md).
The owner's requests of 2026-12-20,
in their words:
"Coordinate with the other sessions for fixes.",
"/troubleshooting-doc opensnitch bug (or at least lack of prevention against misuse)",
and "Consider moving to Colony Firewall Control".

## Running agent units

Each runs as its own systemd user unit and writes `summary.json` in its run folder under `~/temp/agent/pi-runs/` when it ends.

- `pi-opensnitch-daemon-memory-against-process-chain-depth-in-a-guest-1`:
  the daemon's memory against chain depth in a guest.
  On its end:
  copy its numbers and generator into the troubleshooting doc's "Controlled reproduction" and both catalogs,
  replacing "Not run yet".
- `pi-colony-firewall-control-candidate-audit-1` and `pi-opensnitch-incumbent-audit-for-the-colony-vet-1`:
  the two halves of [`tech-colony-firewall-control-vet-2026-12-20.md`](../audit/tech-colony-firewall-control-vet-2026-12-20.md).
  On both ends:
  score both against the frozen criteria,
  run the sensitivity matrix,
  and finish the report with a ranking or a no-recommendation result.

## Taken by another session

The session "CLI git rust implementation handover" took the agent-side fixes at 2026-12-20T16:55-05:00
in the round `driver-guard-holds-every-scope-an-agent-starts-to-caps-and-a-deadline`
(branch `fix/pi-shared-subagent-driver-guard-holds-every-scope-an-agent-starts-to-caps-and-a-deadline`):
the Pi run guard refuses a scope or unit without `TasksMax`,
`MemoryMax` and `CPUQuota`,
asks for `RuntimeMaxSec` where the scope takes it,
and the driver ends a run's scopes through `cgroup.kill`.

## Owed after the guest reproduction

The prototype is recorded in the troubleshooting doc and its patch sits beside it.
Once the guest run reports,
run the readiness check the `troubleshooting-doc` skill lists before any filing question.

## Owner decisions not yet asked

- A memory cap on `opensnitchd.service` (root,
  the owner's machine):
  asked once the reproduction gives the daemon's normal peak to size it from.
- Building this machine's daemon with the prototype patch (root,
  a locally patched daemon to keep rebased).
- Filing upstream:
  asked only after the prototype,
  the reproduction and the readiness check are recorded.
