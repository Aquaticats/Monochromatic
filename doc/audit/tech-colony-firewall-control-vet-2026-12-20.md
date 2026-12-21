# Vet: Colony Firewall Control against keeping OpenSnitch, 2026-12-20

## Report metadata

- Status
  Closed by the [decision to retain OpenSnitch](../decision/keep-opensnitch-for-executable-path-patterns.md).
- Subject:
  Colony Firewall Control.
- Scope:
  whether this workstation moves its per-program outbound firewall from OpenSnitch to Colony Firewall Control,
  or keeps OpenSnitch.
- Started:
  2026-12-20.
  Last updated:
  2026-12-20.
- Governing skill:
  `.agents/skills/choosing-technology/SKILL.md`,
  commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Compatibility fingerprint:
  `522931358c1b0e507745b3e10aadca4884f59ceaf9919efcdf90c882398fe5c8` (input kept in the section "Fingerprint input").
- Audit started by
  the session "Freeze lasting 10+ minutes" (Claude Code),
  with the Pi runs named in "Validation".
- Prior compatible report:
  none;
  `doc/audit/` holds no report with this subject slug.

## Context

The owner wrote on 2026-12-20,
after the desktop freeze recorded in
[`opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md`](../troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md):
"Consider moving to Colony Firewall Control".
That is a request to evaluate,
so this report recommends or declines and changes nothing on the machine.

Measured on 2026-12-20:

- OpenSnitch `1.8.0.r224.a1353848` runs as `opensnitchd` with its user interface (`/usr/bin/opensnitch-ui`) answering prompts.
- `/etc/opensnitchd/rules` held 214 rule files at the initial reading and 215 at installation,
  `/etc/opensnitchd/system-fw.json` holds 36 system firewall rules on nftables.
- `/etc/opensnitchd/default-config.json`:
  `DefaultAction` allow,
  `ProcMonitorMethod` ebpf,
  `QueueBypass` true.
- This repository depends on OpenSnitch in many places:
  the `troubleshooting-doc` skill's rules `OSW` and `OSQ`,
  `package/config/opensnitch-ebpf-module-rebuild`,
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
  and more than a dozen `doc/troubleshooting/opensnitch-*` records.

## Candidate sources

Only the owner's pick and the incumbent are vetted,
so no broad discovery ran and no check-in question was owed.
A broad discovery of other Linux application firewalls is a separate step the owner may ask for.

### Colony Firewall Control

- Source:
  the owner's pick.
- Repository:
  `Project-Colony/Colony-Firewall-Control` on GitHub,
  Rust,
  GPL-3.0,
  created 2026-05-25,
  releases `v0.9.3` (2026-11-24),
  `v0.10.0` (2026-12-15) and `v0.10.1` (2026-12-20).
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a root daemon;
  incumbent replacement.
- Screening:
  excluded by the requirement for executable path patterns recorded after the initial screening.

### OpenSnitch (keep the incumbent)

- Source:
  the incumbent.
- Repository:
  `evilsocket/opensnitch`,
  Go and Python,
  GPL-3.0,
  head of `master` `a1353848` from 2026-07-26.
- Base category:
  inspectable open-source local technology.
- Overlays:
  high-trust execution in a root daemon.
- Screening:
  passes;
  known defects are recorded in `doc/troubleshooting/opensnitch-*`.

## Hard constraints

- Open source and inspectable,
  because the daemon runs as root and judges every connection.
- Per-program outbound rules by executable path on Linux x86_64 with nftables.
- Runs on CachyOS rolling with kernel 7.3 and coexists with IVPN split tunnelling,
  rootless podman networking and libvirt.

## Frozen criteria and weights

Frozen 2026-12-20 before any candidate rating.
No owner preference orders them,
so each has weight 1.

- Daemon memory and processor time stay bounded under deep and wide process trees.
- Attribution accuracy:
  the program a connection is charged to.
- Migration cost and parity for the rules,
  the system firewall rules and the prompt workflow in use.
- Coexistence with IVPN split tunnelling,
  rootless podman networking and libvirt.
- Behaviour when the daemon stops or is killed (fail open or closed,
  and what is lost).
- Maintenance and upstream responsiveness,
  sampled by the skill's method.
- Human auditability of the root daemon (non-test source lines,
  files,
  runtime dependencies,
  privileged surfaces).
- Packaging and update path on CachyOS,
  with build provenance.

## Validation

Started 2026-12-20,
each in its own capped unit,
writing evidence records under its scratch folder:

- `pi-colony-firewall-control-candidate-audit-1`:
  clone,
  source,
  dependency,
  test,
  CI,
  maintenance and auditability audit of Colony,
  and a run in a disposable virtual machine with the deep-chain and sibling controls of the troubleshooting doc.
- `pi-opensnitch-incumbent-audit-for-the-colony-vet-1`:
  the same audit of OpenSnitch at `a1353848`,
  and the ledger of every responsibility OpenSnitch carries on this machine (rule `RCO`).

## Fingerprint input

```json
// doc/audit/tech-colony-firewall-control-vet-2026-12-20.md
{"baseCategories":["inspectable open-source local technology"],"decisionScope":"Whether this workstation moves its per-program outbound firewall from OpenSnitch to Colony Firewall Control, or keeps OpenSnitch","deployment":{"architecture":"x86_64","distribution":"CachyOS Linux rolling","firewallBackend":"nftables","kernel":"7.3","session":"KDE Plasma Wayland"},"hardConstraints":["open source and inspectable, because the daemon runs as root and judges every connection","per-program outbound rules by executable path on Linux x86_64 with nftables","runs on CachyOS rolling with kernel 7.3 and coexists with IVPN split tunnelling, rootless podman networking and libvirt"],"incumbent":{"name":"OpenSnitch","version":"1.8.0.r224.a1353848"},"overlays":["high-trust execution in a root daemon","incumbent dependency replacement"],"schemaVersion":1,"subject":"Colony Firewall Control","trustBoundary":"root daemon that reads every process and decides every new connection"}
```

## Executable path patterns on 2026-12-20T19:23:12-05:00

The owner said "Okay. Don't go with Colony because it doesn't support pattern matching."
This closes the comparison.
The criteria in "Frozen criteria and weights" describe the original scope.
The pattern requirement came from the owner after validation started.

Codex counted the operators in each enabled JSON rule under `/etc/opensnitchd/rules`.
Of 215 files,
90 use an executable path regular expression directly and 3 more include one in a list.
The remaining list matches a fixed path and a port.
The count excludes the 36 rules under `SystemRules[].Chains[].Rules[]` in `system-fw.json`.

- Of the 90 direct expressions,
  24 use fixed choices that expand into 64 distinct path strings.
  For example,
  `^/usr/bin/(?:scp|sftp|rsync)$` can be expressed with separate paths.
  This is a count of spellings.
  A missing binary or a symlink can still change what a rule does.
- The other 66 direct expressions allow varying directory names,
  version strings or suffixes.
  They include 61 allows,
  2 denies and 3 rejects.
  An exact list captured today would miss future installations and temporary paths.
- The 3 compound rules also use hostnames or command lines.
  An executable match alone would widen the permission.
- Codex parsed the local expressions with Python's regular expression parser,
  enumerating anchored literals,
  alternation and optional terms.
  A fixed-choice control expanded to three paths and a version-directory control was classified as variable.
  No rule contents were passed to a candidate daemon.

The decisive evidence at Colony `v0.10.1` (commit `c2ae7967`) goes beyond its importer.
`crates/cfc-core/src/rule.rs` in `RuleScope::matches_process` compares an executable to a concrete path.
`crates/cfc/src/rules/bundles.rs` resolves bundle entries to concrete executables.
`crates/cfc/src/rules/opensnitch.rs:212-235` refuses regular expressions even within lists.
A digest identifies a particular build and changes when the binary changes.
The application confinement mode described in `docs/guide/first-run.md` gives a launched process tree numeric peers.
It cannot carry the existing path patterns across unrelated launches.

## Evidence and limits

The Pi candidate audit verified the signature and checksum of the Colony release tarball and its GitHub attestation.
It built and ran the daemon in an Ubuntu 24.04 guest with kernel `6.8.0-147-generic`.
For 2,000 waiting children in a chain,
the daemon's resident memory read 16,408 KiB before and during the sample.
For 2,000 siblings it went from 16,408 to 17,308 KiB.
These were single observations without new network flows.
On a separate network test a program denial survived a daemon kill.
New non-loopback connections timed out while the daemon was down.

The incumbent audit identified work beyond matching outbound connections.
OpenSnitch also supplies inbound and forwarding policy,
the prompt and rule store,
the WireGuard endpoint updates and the toolchain rules.
The [freeze record](../troubleshooting/opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md)
distinguishes the stock daemon from the patched package.
The local fix adds a patch to carry on upgrades.

The Pi synthesis and Codex checks found no completed test of Colony with this kernel,
IVPN split tunnelling,
rootless Podman,
libvirt and the live desktop prompts together.
Codex stopped the disposable importer check on the owner's decision.
No migration or additional comparison is pending.
No weighted scores or sensitivity matrix apply after the exclusion.
Keeping the incumbent follows the owner's decision.
