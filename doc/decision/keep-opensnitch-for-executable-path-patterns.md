# Keep OpenSnitch for executable path patterns

## Decision on 2026-12-20T19:23:12-05:00

The owner said "Okay. Don't go with Colony because it doesn't support pattern matching."

Keep OpenSnitch on this workstation.
Colony Firewall Control `v0.10.1` cannot carry executable path regular expressions across upgrades,
temporary paths and unrelated launches.
The [comparison](../audit/tech-colony-firewall-control-vet-2026-12-20.md)
records which rules could instead use fixed paths and which need patterns.

Codex recorded the decision and checked the saved rule shapes against the candidate source.
The decision concerns Colony.
The [userspace firewall investigation](../planning/systemd-nftables-and-an-interactive-nfqueue-firewall.md)
is a separate evaluation.
