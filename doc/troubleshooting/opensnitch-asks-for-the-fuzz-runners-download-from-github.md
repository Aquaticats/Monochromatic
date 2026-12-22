# OpenSnitch 1.9.0 asks before `run_fuzz_container` downloads `cargo-nextest` from GitHub

## Symptom

OpenSnitch shows a prompt saying
`run_fuzz_container is connecting to github.com on TCP port 443`.
The fuzz command waits until someone answers.

## Root cause

OpenSnitch asks before a program without a rule makes a connection.
The fuzz commands of `package/git-policy/cli.fuzz` used to download `cargo-nextest` through Node,
which had a rule.
They now run `run_fuzz_container`,
which downloads the archive itself
(`package/git-policy/cli.container-tests/src/nextest_archive_over_https.rs`).
Each worktree builds the program at another path,
so allowing one path does not help the next worktree.

The first prompt,
on 2026-12-22,
came from a test.
It started the real program and expected the download to be missing.
The test now names a proxy address nothing listens on and makes no connection to GitHub.

## Verification

- OpenSnitch 1.9.0,
  as its prompt's title reads.
- `ps` showed the prompting process was started by `fuzz_command_capture_tests` under `cargo nextest run`.
- Not yet seen:
  a real download passing under the rule.

## Verified workarounds

- [An allow rule][rule] installed as `/etc/opensnitchd/rules/000-allow-monochromatic-fuzz-runner-to-github.json`,
  root-owned,
  mode `600`.
  It lets this program reach github.com and `*.githubusercontent.com` on port 443
  from the checkout,
  its worktrees and the shared Cargo build folder.
  Tradeoff:
  any program built at those paths under that name gets the same access.
  To remove it,
  delete that one file with `sudo`.

## What does not work

- Answering the prompt once.
  GitHub sends the download on to a second host,
  and the next worktree asks again.

## Upstream filing decision

Nothing to file.
OpenSnitch asked as it is configured to.

[rule]: opensnitch-fuzz-runner-to-github-rule.json
