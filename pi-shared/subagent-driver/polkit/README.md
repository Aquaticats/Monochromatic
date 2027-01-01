# The polkit rule that refuses a run's requests to systemd's services

Three files the owner places with `sudo`,
and nothing in this folder is installed by a task:
a task runs as the account and these files are root-owned.

- `an-agent-run-asked-polkit.sh` is the one-page helper polkitd runs to learn whether the
  process asking sits inside an agent run's group.
  It is installed as `/usr/local/libexec/an-agent-run-asked-polkit`.
- `apparmor-local-polkitd` is the two lines that let the confined authority run that helper and
  the shell that reads one process's control group for it.
  It is installed as `/etc/apparmor.d/local/polkitd`.
- `10-an-agent-run-is-refused.rules` is the rule itself.
  It is installed as `/etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules`.

The rule,
what it refuses,
what happens when its helper cannot give a verdict,
the install commands in their order,
the check the owner runs after,
and the way back are all in
`doc/planning/a-polkit-rule-that-refuses-an-agents-request-to-the-system-service-manager.md`,
under "The rule,
the helper and the two profile lines,
as the project carries them",
and "Placing them,
and taking them away".
The decision that asked for them is
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A polkit rule beside the driver's guard,
and four points of it".

Why they live in this package rather than a package of their own:
the rule sits beside the guard this package ships,
the same package already carries host files under `systemd/`,
and three root-owned files placed by hand need neither a manifest,
nor a build.
