# The concurrent suite before repairing its observations

## Runs starting at 2026-12-21T21:43:55-05:00

Codex ran the TypeScript suite and checked every row against the independently imported `SCENARIO_CATALOG`.
The wrapper build and test sources came from `a7c5042df55`.
Only the Pants binding for a separate unit test changed in the wrapper package while the image was building.
Pants restarted the image build after that change.
No wrapper,
scenario or caught-value source changed.
The first command was

```sh
# Repository root
pants --no-pantsd run //package/git-policy/cli:test.e2e.concurrent.native -- --seed 0 --memory 4g --cpus 3
```

The other seeds used the resulting image by ID with the same read-only fixture mounts from that commit.
All ran without a network,
with Git 2.56.1,
Node 26.15.0 and the verified ELF wrapper.
The image ID was `cc76ebaf1567d07557cf3a572f6b907dceb56513c1d40238dbad4aff83a3852a`.
The owner chose the boundary seeds and the reference seed.
No acceptance of these results is recorded.

Each file keeps the printed workload prefix,
attempt labels and exits in observed order,
invariant names including duplicates,
the planted findings,
skip reasons and error text.
The comparison excludes elapsed times,
diagnostic details with process IDs and object names,
and build output.
Concurrent finish order and object identities can change even with a fixed workload.
The pre-repair reports document failures under [issue 7161][failure].
Use repaired observations for parity.

- Seed `0` had 15 passes,
  22 failures and two skips.
- Seed `1` had 13 passes,
  24 failures and two skips.
- Seed `4294967295` had 13 passes,
  23 failures,
  one close error and two skips.

The replay-degradation scenarios require a Git without replay and explain their skips.
All three planted controls reported the intended violations.
A finished push in the live container had a branch suffix missing from the old lookup.
The editor failed with `env: 'node': Permission denied` before Git printed its last line.
The separate amend,
crash,
trace and shared-file findings need their own controls.

[failure]: https://github.com/Aquaticats/Monochromatic/issues/7161
