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

None at this moment.

The branches also add entries to `pnpm-lock.yaml` and `sandbox-deps.json`,
and may change `package/terminal-recording`.

## Recorded and merged

`package/watch-restart/cli`,
`package/async-prompt/cli`,
`package/wg/cli-quicker`,
`package/fs-id/cli`,
`package/forbidden-strings/cli`,
`package/backup-path/cli`,
`package/linter/monochromatic-lint`,
`package/mutation-test/cli-unused-export`,
`package/css/cli`,
`package/wg/cli-allowedips`,
`package/page-weight/cli`,
`package/file-enforcer/cli` and `package/dependency-catalog/cli-tighten`.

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

## Next group, not started

These start once the packages under "Held now" are merged and reviewed.
If you are changing the commands of one,
write it under "Coming later" and it moves back:

- `package/fy/cli`.
- `package/fy/cli-rust`.
- `package/search-shadow/cli`.
- `package/pnpm-shadow/cli`.
- `package/cargo-shadow/cli`.
- `package/chromapm/cli`.
- `package/before-enter/cli`.
- `package/environment/launcher`.
- `package/env-local-json/core`.
- `package/git-clone-size/cli`.

## Coming later

A package that another session is rebuilding is recorded after that work lands.
Known now:

- `package/git-policy/cli` waits for issue 6360,
  which moves its tooling to Rust and edits its `README.md`,
  `package.json` and `tsconfig.json` over several rounds.
- `package/windows-firewall/cli` comes last,
  after its session says that the commands have settled.
  The `.cast` files in `doc/planning/windows-firewall-wfwc-design-round-2026-12-22/recording/` are mock-ups of designs
  and go into no README.

To move a package later in the queue,
write it here or tell the session.
