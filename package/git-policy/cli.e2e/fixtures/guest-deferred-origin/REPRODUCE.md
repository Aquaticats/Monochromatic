# Reproducing the deferred-origin guest driver fixtures

The capture probe is kept outside the repository as a disposable Node module.
It creates a disposable mirror of the TypeScript sources,
removes the hard-wired recipe runner path from that copy,
and writes inert local stand-ins for `node`,
`mvm` and `tar` in one fixed `PATH`.
It starts no guest,
VM,
container service,
ZFS tool,
network,
rental,
installer or real user state.

From the repository root,
run the same probe twice with two different output and work folders under
`${HOME}/temp/agent` and compare the output folders byte for byte.

```sh
# run from the repository root; capture_deferred_origin.mjs is the kept probe from the run report
node capture_deferred_origin.mjs --repo "$PWD" --output "$HOME/temp/agent/guest-deferred-origin-run-a/output" --work "$HOME/temp/agent/guest-deferred-origin-run-a/work"
node capture_deferred_origin.mjs --repo "$PWD" --output "$HOME/temp/agent/guest-deferred-origin-run-b/output" --work "$HOME/temp/agent/guest-deferred-origin-run-b/work"
diff -rq "$HOME/temp/agent/guest-deferred-origin-run-a/output" "$HOME/temp/agent/guest-deferred-origin-run-b/output"
```

Each probe run removes the disposable case folders it creates below its work folder after reading their records.
The two output folders hold `cli-cases.json` and `run-cases.json`.
