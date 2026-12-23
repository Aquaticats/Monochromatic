# Reproducing the planted proof identity fixtures

## Source state

Capture the TypeScript implementation at commit `e33bbf2bff6febea2a49a0867d0d7f13f4990df0`.
`identity.json` lists the captured TypeScript modules with their SHA-256 digests and byte sizes.
The Node version used for capture was `v26.15.1`.

## Capture steps

The generator is not committed because the task forbids committing TypeScript generators.
A disposable Node TypeScript script under `$HOME/temp/agent` did the following for each case:

1. Import the harness digest,
   its files list and its literal from `package/git-policy/cli/bin/native-planted-controls-harness.ts`
   at the source commit.
1. Materialize each case's directories and files under a fresh disposable directory below the capture output directory.
1. Resolve fixture file references,
   such as the sample Rust harness files,
   from `fixtures/planted-proof-identity`.
1. Run `plantedHarnessDigest({ files: selectedFiles, directory })`.
1. Normalize only the Node filesystem error detail after a Node code to `<runtime-error>`.
1. Write the case name,
   operation,
   input and expected output as two-space indented JSON with one final newline.

Run the script twice into two different disposable directories:

```sh
# package/git-policy/cli.mutation/fixtures/planted-proof-identity/REPRODUCE.md
node capture_identity.ts "$HOME/temp/agent/capture-one" \
  "$PWD/package/git-policy/cli.mutation/fixtures/planted-proof-identity" \
  "$PWD" e33bbf2bff6febea2a49a0867d0d7f13f4990df0
node capture_identity.ts "$HOME/temp/agent/capture-two" \
  "$PWD/package/git-policy/cli.mutation/fixtures/planted-proof-identity" \
  "$PWD" e33bbf2bff6febea2a49a0867d0d7f13f4990df0
```

Compare the two directories byte for byte:

```sh
# package/git-policy/cli.mutation/fixtures/planted-proof-identity/REPRODUCE.md
diff --recursive "$HOME/temp/agent/capture-one" "$HOME/temp/agent/capture-two"
```

The two captures used for this corpus produced no differences.
The disposable roots were removed after capture.
No TypeScript file,
container,
unit or mutation campaign was changed or started.
