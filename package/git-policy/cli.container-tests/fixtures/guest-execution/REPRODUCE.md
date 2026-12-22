# Reproducing the guest execution fixtures

The capture program is kept outside the repository as a disposable probe.
From the repository root,
run the same Node program twice with two different output directories under
`${HOME}/temp/agent` and compare the two directories byte for byte.

```sh
node --no-warnings capture.ts "$HOME/temp/agent/guest-execution-run-a"
node --no-warnings capture.ts "$HOME/temp/agent/guest-execution-run-b"
diff -rq "$HOME/temp/agent/guest-execution-run-a" "$HOME/temp/agent/guest-execution-run-b"
```

Each run removes the disposable case directories it creates below its output
directory once the JSON files have been written.
No guest,
`mvm`,
service manager or network is used.
