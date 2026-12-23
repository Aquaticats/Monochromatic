# Reproducing the parallel Git worker launch fixtures

## Source state

Capture the TypeScript implementation at commit `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
The captured entry point is:

- `package/git-policy/cli/bin/native-mutation-parallel.ts`

The capture imports it through:

- `package/git-policy/cli/bin/native-gate-image-tag.ts`
- `package/git-policy/cli/bin/native-planted-parallel.ts`
- `package/git-policy/cli/bin/native-planted-controls-proof.ts`
- `package/git-policy/cli/bin/native-planted-controls-unit.ts`
- `package/mutation-test/cli-cargo-mutants/src/plan.ts`
- `package/mutation-test/cli-cargo-mutants/src/unit-images.ts`
- `package/mutation-test/cli-cargo-mutants/src/start-units.ts`
- `package/mutation-test/cli-cargo-mutants/src/launch-units.ts`

The Node version used for capture was `v26.15.1` with built-in TypeScript type stripping.

## Capture steps

The generator and inert stand-ins were disposable files below
`$HOME/temp/agent/port-run-parallel-git-commands-for-git-6360-scratch`.
They are not committed.
A disposable Node script did the following:

1. Materialized each case's disposable root,
   files,
   closed `fake-bin` directory,
   image registry and stand-in configuration.
1. Wrote one inert stand-in executable per role,
   each using Node by absolute interpreter path and resolving no program through the host `PATH`.
1. Ran the actual TypeScript entry point with `process.execPath`,
   a working directory inside the disposable root,
   and an environment whose complete `PATH` was `<root>/fake-bin`.
1. Normalized only the fields named in `README.md`.
1. Wrote `cases.json` as two-space indented JSON with one final newline.

Run the capture twice into separate output and work directories:

```sh
# package/git-policy/cli.mutation/fixtures/run-parallel-git-commands/REPRODUCE.md
/usr/bin/env PATH="$HOME/temp/agent/empty-closed-bin" \
  /usr/bin/node "$HOME/temp/agent/port-run-parallel-git-commands-for-git-6360-scratch/capture.mjs" \
  /path/to/Monochromatic \
  "$HOME/temp/agent/run-parallel-capture-one" \
  "$HOME/temp/agent/run-parallel-work-one"
/usr/bin/env PATH="$HOME/temp/agent/empty-closed-bin" \
  /usr/bin/node "$HOME/temp/agent/port-run-parallel-git-commands-for-git-6360-scratch/capture.mjs" \
  /path/to/Monochromatic \
  "$HOME/temp/agent/run-parallel-capture-two" \
  "$HOME/temp/agent/run-parallel-work-two"
```

Compare the two output directories byte for byte:

```sh
# package/git-policy/cli.mutation/fixtures/run-parallel-git-commands/REPRODUCE.md
diff --recursive \
  "$HOME/temp/agent/run-parallel-capture-one" \
  "$HOME/temp/agent/run-parallel-capture-two"
```

Both capture runs produced no differences.
The disposable roots were left to expire under the scratch retention rule.
No TypeScript file,
container,
systemd unit or mutation campaign was changed or started.
