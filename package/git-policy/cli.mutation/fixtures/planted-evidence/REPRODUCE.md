# Reproducing the planted evidence fixtures

## Source state

Capture the TypeScript implementation at commit `392d0f685a746ea3f5407dd1d0f78d623cc1c1`.
The captured modules are listed in each case file's `sources` field with their SHA-256 digests and byte sizes.
The Node version used for capture was `v26.15.1`.

## Capture steps

The generator is not committed because the task forbids committing TypeScript generators.
A disposable Node script under `$HOME/temp/agent` did the following for each operation:

1. Import the named TypeScript module from the repository at the source commit.
1. Materialize each case input under a fresh disposable directory below `$HOME/temp/agent`.
1. Run the TypeScript operation.
1. Normalize only the fields named in the case file's `normalizedFields` and in `README.md`.
1. Write the case name,
   operation,
   input and expected output as two-space indented JSON with one final newline.

Run the script twice into two different disposable directories:

```sh
# package/git-policy/cli.mutation/fixtures/planted-evidence/REPRODUCE.md
node /path/to/disposable-capture.mjs "$HOME/temp/agent/planted-evidence-capture-one"
node /path/to/disposable-capture.mjs "$HOME/temp/agent/planted-evidence-capture-two"
```

Compare the two directories byte for byte:

```sh
# package/git-policy/cli.mutation/fixtures/planted-evidence/REPRODUCE.md
diff --recursive "$HOME/temp/agent/planted-evidence-capture-one" "$HOME/temp/agent/planted-evidence-capture-two"
```

The two captures used for this corpus produced no differences.
The disposable roots were removed after capture.
No TypeScript file,
container,
unit or mutation campaign was changed or started.
