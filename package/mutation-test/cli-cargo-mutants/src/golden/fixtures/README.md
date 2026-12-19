# Made-up golden adapters

Small made-up adapters that call this package's campaign,
scope and option builders and run the shared campaign runner.
They are not copies of any product package:
each holds only made-up scopes,
images and options needed to show one
behavior of this package.

The golden outcomes in `src/golden` are produced by running these adapters through the package's stand-in `podman`
and `cargo` (`runScenario` in `src/golden-scenarios.ts`).
A golden therefore fails only for a change of this package or
of these made-up adapters,
never for a change in another product package.

The files are:

- `bin/made-up-campaign-adapter.ts`:
  option parsing,
  campaign command,
  limits,
  baseline run and skip,
  proof,
  failures,
  two-pass and one-pass campaigns,
  and the after-report check.
- `bin/made-up-scope-adapter.ts`:
  scope table,
  `--shard`,
  `--re`,
  `--list` and `--coverage`.
- `bin/made-up-image-build-adapter.ts` and `made-up-image.Containerfile`:
  image build bounds.
- `made-up-tasks.BUILD`:
  a plain Pants target run and an inline TypeScript target run.

To recapture the golden files after an intended change of this package or of an adapter,
run every scenario through
`runScenario` and write `JSON.stringify(outcome, null, 2) + '\n'` into `src/golden/<scenario name>.json`.
