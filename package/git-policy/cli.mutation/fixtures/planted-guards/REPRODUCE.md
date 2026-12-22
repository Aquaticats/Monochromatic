# Reproducing the planted guard fixtures

## Source state

Capture the TypeScript implementation at commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
The captured modules are listed in each case file's `sources` field with their
SHA-256 digests and byte sizes.
The Node version used for capture was `v26.15.1`.

## Capture steps

The generator is not committed because the task forbids committing TypeScript
generators.
A disposable Node script under `$HOME/temp/agent` did the following:

1. Imported the named TypeScript modules from the repository at the source
   commit.
1. Put a disposable `podman` stand-in first on `PATH` and materialized each case
   input under a fresh disposable directory below `$HOME/temp/agent`.
1. Ran the TypeScript operation through that stand-in.
1. Normalized only the fields named in the case file's `normalizedFields` and
   in `README.md`.
1. Wrote the case name,
   operation,
   input and expected output as two-space indented JSON with one final newline.

The TypeScript unit test was run once before any Rust edit:

```sh
# package/git-policy/cli.mutation/fixtures/planted-guards/REPRODUCE.md
node package/git-policy/cli/bin/native-planted-controls.unit.test.ts
```

Run the capture script twice into two different disposable directories:

```sh
# package/git-policy/cli.mutation/fixtures/planted-guards/REPRODUCE.md
node /path/to/disposable-capture.ts "$HOME/temp/agent/planted-guards-capture-one"
node /path/to/disposable-capture.ts "$HOME/temp/agent/planted-guards-capture-two"
```

Compare the two directories byte for byte:

```sh
# package/git-policy/cli.mutation/fixtures/planted-guards/REPRODUCE.md
diff --recursive "$HOME/temp/agent/planted-guards-capture-one" "$HOME/temp/agent/planted-guards-capture-two"
```

The two captures used for this corpus produced no differences.
The disposable roots were removed after capture.
No TypeScript file,
real container,
unit or mutation campaign was changed or started.
