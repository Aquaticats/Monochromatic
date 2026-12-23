# Reproducing the Git container campaign workflow fixtures

## Source state

Capture the TypeScript implementation at commit `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
The captured modules are listed with digests in `workflow.json`.

The Node version used for capture was `v26.15.1` with built-in TypeScript type stripping.

## Capture steps

The generator is not committed.
A disposable Node script and loader under `$HOME/temp/agent` did the following:

1. Registered sync resolve hooks that mapped the shared mutation index and the three planted controls modules to
   inert local stand-ins,
   while leaving the actual shared command builder and test selector in use.
1. Gave every case a fresh disposable working folder below the work root,
   a closed empty `PATH`,
   an isolated `HOME` and `XDG_RUNTIME_DIR`,
   and no session bus address.
1. Set the case arguments and environment,
   imported `package/git-policy/cli/bin/mutate-native-container.ts` with a fresh module query,
   and called the captured definition or hooks.
1. Normalized only the fields named in `README.md`.
1. Wrote `workflow.json` as two-space indented JSON with one final newline.

Run the script twice into separate work and output directories,
then compare:

```sh
# package/git-policy/cli.mutation/fixtures/run-git-container-campaign/REPRODUCE.md
diff --recursive \
  "$HOME/temp/agent/run-git-container-campaign-capture-one" \
  "$HOME/temp/agent/run-git-container-campaign-capture-two"
```

The two captures used for this corpus produced no differences.
The disposable roots were left to expire under the scratch retention rule.
No TypeScript file,
container,
systemd unit or mutation campaign was changed or started.
