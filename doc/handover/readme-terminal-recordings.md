# README terminal recordings: what is held now, and how other sessions fit in

One Claude Code session records the command-line tools of this repository for their READMEs,
about ten packages at a time,
one branch each.
The design and the whole list are in
[the plan](../planning/terminal-recordings-in-every-cli-readme.md).

## Held now

These packages each have a branch `docs/<name>-readme-recordings`.
Until it is merged,
their `README.md`,
`asset/readme/`,
`package.json` and `tsconfig.json` are being edited there:

- `package/page-weight/cli`.
- `package/css/cli`.
- `package/wg/cli-allowedips`.
- `package/linter/monochromatic-lint`,
  recorded and waiting for its merge.
- `package/file-enforcer/cli`.
- `package/dependency-catalog/cli-tighten`.
- `package/mutation-test/cli-unused-export`.

The branches also add entries to `pnpm-lock.yaml` and `sandbox-deps.json`,
and may change `package/terminal-recording`.

## Recorded and merged

`package/watch-restart/cli`,
`package/async-prompt/cli`,
`package/wg/cli-quicker`,
`package/fs-id/cli`,
`package/forbidden-strings/cli` and `package/backup-path/cli`.

## When you change the output of a recorded tool

Go ahead;
nothing waits for the recordings.
The weekly workflow `readme-recordings-check.yml` replays every recording
and names the outdated ones in one issue.
To check earlier,
run this from the repository root,
after building `package/terminal-recording/recorder`:

```sh
# from the repository root
node package/terminal-recording/recorder/dist/final/node/cli.mjs replay <package folder>
```

A moved entry file or build command also needs a change in the package's `asset/readme/recordings.json`.

## Coming later

A package that another session is rebuilding is recorded after that work lands.
Known now:
`package/windows-firewall/cli` comes last.
To move a package later in the queue,
write it here or tell the session.
