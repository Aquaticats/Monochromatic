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
`package/file-enforcer/cli`,
`package/dependency-catalog/cli-tighten`,
`package/pnpm-shadow/cli`,
`package/fy/cli`,
`package/before-enter/cli`,
`package/search-shadow/cli`,
`package/environment/launcher`,
`package/git-clone-size/cli`,
`package/chromapm/cli`,
`package/fy/cli-rust`,
`package/cargo-shadow/cli`,
`package/env-local-json/core`,
`package/terminal-exec/cli`,
`package/repository-link/check`,
`package/llm/token-count`,
`package/search-fetch/cli`,
`package/claude-code-plugin/session-transcript`,
`package/llm/image-diff`,
`package/open-code-review-issue/cli`,
`package/dependency-catalog/cli-cube`,
`package/rgffplay/cli`,
`package/deps-update/cli`,
`package/monorepo-task/pants-build`,
`package/browserslist/core-rust`,
`package/repository-move/cli`,
`package/wg/cli-quicker-exempt`,
`package/cpu-temperature/cli`,
`package/firewall/ivpn-ipv6-rule-repair`,
`package/android-exempt-unused/cli`,
`package/vmsync/cli`,
`package/mutation-test/cli`,
`package/config/opensnitch-ebpf-module-rebuild`,
`package/monorepo-task/core-exec`,
`package/mutation-test/cli-cargo-mutants`,
`package/claude-code-plugin/source`,
`package/crate-release/cli`,
`package/pi-shared/subagent-driver`,
`package/nested-wayland-session/cli`,
`package/pi-plugin/spawn` and `package/mvm/cli`.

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

- `package/git-policy/cli` waits for issue 6360,
  which moves its tooling to Rust and edits its `README.md`,
  `package.json` and `tsconfig.json` over several rounds.
- `package/windows-firewall/cli` is not recorded:
  the new package `package/windows-firewall/command-app` replaces it,
  on branch `feat/windows-firewall-commands`.
  The new one is recorded after its session says that its output has settled and that it is on `main`.
  Its commands are not final;
  that session named `wfwc`,
  `allow`,
  `block`,
  `open`,
  `rules`,
  `undo` and `doctor`,
  with no setup command because `wfwc` offers to set itself up on its first run.
  It runs only on Windows and has windows of its own,
  so its README gets a video from an `mvm` guest,
  as "Videos of Windows tools" in the design says.
  The `.cast` files in `doc/planning/windows-firewall-wfwc-design-round-2026-12-22/recording/` are mock-ups of designs
  and go into no README.

To move a package later in the queue,
write it here or tell the session.
