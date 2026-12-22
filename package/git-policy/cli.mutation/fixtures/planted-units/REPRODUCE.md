# Reproducing the planted units fixtures

## Source state

Capture the TypeScript implementation at commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
The captured modules are:

- `package/git-policy/cli/bin/native-planted-controls-unit.ts`
- `package/git-policy/cli/bin/native-planted-controls-units.ts`
- `package/git-policy/cli/bin/native-planted-parallel.ts`

The Node version used for capture was `v26.15.1` with built-in TypeScript type stripping.
The capture ran every case in a disposable directory below
`$HOME/temp/agent` and used inert image,
unit start and unit state stand-ins.

## Capture steps

The generator is not committed.
A disposable Node script under `$HOME/temp/agent` did the following:

1. Imported the named TypeScript modules with Node's type stripping.
1. Installed a disposable loader hook that replaced only the proof lookup
   call inside `startPlantedControls` with a wrapper that passes the fixture
   controls key and harness.
1. Materialized each case's files under a disposable work root.
1. Ran the TypeScript operation.
1. Normalized only the fields named in `README.md` and the case file's
   `normalizedFields`.
1. Wrote each file as two-space indented JSON with one final newline.

Run the script twice into separate output and work directories:

```sh
# package/git-policy/cli.mutation/fixtures/planted-units/REPRODUCE.md
node --import /path/to/disposable-hook.mjs /path/to/disposable-capture.mjs \
  "$HOME/temp/agent/planted-units-capture-one" \
  "$HOME/temp/agent/planted-units-work-one" "$PWD"
node --import /path/to/disposable-hook.mjs /path/to/disposable-capture.mjs \
  "$HOME/temp/agent/planted-units-capture-two" \
  "$HOME/temp/agent/planted-units-work-two" "$PWD"
```

Compare the two directories byte for byte:

```sh
# package/git-policy/cli.mutation/fixtures/planted-units/REPRODUCE.md
diff --recursive \
  "$HOME/temp/agent/planted-units-capture-one" \
  "$HOME/temp/agent/planted-units-capture-two"
```

Both capture runs produced no differences.
The disposable roots were left to expire under the scratch retention rule.
No TypeScript file,
container,
systemd unit or mutation campaign was changed or started.
