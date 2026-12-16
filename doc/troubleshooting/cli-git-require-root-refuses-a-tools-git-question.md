# Cli-git require-root refuses a tool's git question from its own package folder

## Symptom

A program that runs from a folder inside this repository asks Git for the repository root and gets a refusal
instead of the root:

```text
CommandAnswerMissingError: git rev-parse --show-toplevel answered 1:
{"schemaVersion":1,"sequence":0,"type":"finding","trigger":"pre-forward","policyId":"require-root","severity":"error","code":"require-root/not-at-root","message":"monochromatic-git-policy-cli: not at the root of the git repository. Repo root is /var/mnt/encrypted/repository/Monochromatic but effective cwd is /var/mnt/encrypted/repository/Monochromatic/package/pi-shared/subagent-driver. ...","fix":"none"}
```

On 2026-11-11 every one of ten starts of a Pi batch ended with exit status 1 and no worktree or run folder.
The batch printed only the last line of the failing start's output,
which is Node's `Node.js v26.13.0`,
so the refusal in section `Symptom` stayed hidden until it was replayed by hand.

## Root cause

The `require-root` policy of `monochromatic-git-policy-cli` refuses every Git command whose working folder is not the top of the
repository,
and it warns about that in its own finding (`code: require-root/not-at-root`,
"Tip:
cd to ... or pass `-C ...` before the subcommand").

`mise` runs a task in the folder its own `mise.toml` lives in,
so a package task's working folder is `package/<group>/<name>`,
and every child it starts inherits that folder.
A tool that asks `git rev-parse --show-toplevel` there cannot learn the root,
because the command that would tell it the root is the one the policy refuses.

This is a closed loop,
not a misconfiguration:
the policy exists so that people and agents notice where they are,
and a tool cannot satisfy it before it knows the answer the policy wants.

## Fix

Find the root without asking Git,
by walking up from the working folder to the nearest folder holding `.git`,
which is a folder in the main checkout and a file in a linked worktree.
`package/pi-shared/subagent-driver/src/checkout-of-a-command.ts` does this,
and `--checkout-folder` still names a checkout outright.

After the root is known,
every Git command that matters is run with that root as its working folder,
which the policy allows.
The commands that do this are `git worktree add`,
`git worktree remove` and `git status`,
all through `package/pi-shared/subagent-driver/src/git-command.ts`.

A tool that must ask Git from a folder it cannot choose can pass `-C <root>`,
which the policy's own tip names,
but that only works once the root is known.

## What hid it

A batch printed the last line of what each start printed,
and Node ends an uncaught error with its version,
so ten different failures read as ten identical version strings.
The package now prints the error's own message and appends the whole of what the start printed to
`<runs-folder>/<name>-start-failure.log`,
which the printed line names.

## The same closed loop, met by the branch scan of 2026-11-30

`package/mvm/cli` gained `mise run //package/mvm/cli:scan:branch` on 2026-11-30,
in merge `b32e075356`,
and a round runs it before every push.
On its first real use the merging session ran the README's own line in a round's worktree,
and the command ended with its refusal status,
2,
and scanned nothing:

```text
mvm-scan-a-branch: Command exited with status 1: git -C <worktree>/package/mvm/cli log --format=@%h%n%B origin/main..HEAD
{"schemaVersion":1,"sequence":0,"type":"finding","trigger":"pre-forward","policyId":"require-root","severity":"error","code":"require-root/not-at-root","message":"monochromatic-git-policy-cli: not at the root of the git repository. Repo root is <worktree> but effective cwd is <worktree>/package/mvm/cli. This rule exists because agents and humans frequently forget which directory they are in. Tip: cd to <worktree> or pass -C <worktree> before the subcommand.","fix":"none"}
```

The scan asked Git in the folder it was started in,
which `mise` sets to the package's own folder for a package task,
and named that folder with `-C`.
The refusal in section `The same closed loop, met by the branch scan of 2026-11-30` is the wrapper's own line,
and the scan read it as Git failing,
never as a refusal of its working folder.

Two things made it pass every control the package already had,
and both are worth knowing before the next tool does the same:

- the controls started the command at the fixture repository's own top,
  where the policy allows a command,
  and none started it in a folder below a repository's top;
- the unit controls hand the scan stand-in readers,
  so no Git ran at all.

So the scan now finds the checkout's top itself,
by walking up to the nearest folder holding `.git`,
and names that folder in every Git read
(`package/mvm/cli/src/folder-git-reads-run-in.ts`).
That is the same fix as the one above,
and it is the second consumer of it:
a tool that must ask Git and cannot choose its working folder asks for the root by reading the filesystem,
never by asking Git.

A control that would have caught it runs the built command from a folder below a made-up worktree's top,
through the command's own `mise` task,
with the wrapper as its `git`
(`package/mvm/cli/src/the-scan-reads-the-checkout-it-was-started-in.unit.test.ts`).

## The third consumer, met on 2026-11-30: the rebuild unit task named the folder it was started in

`mise run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install` (and `--check`,
and `--remove`) ended with exit 1 on this workstation:

```text
Error: <package folder> is not a Git checkout ({"schemaVersion":1,"sequence":0,"type":"finding","trigger":"pre-forward","policyId":"require-root","severity":"error","code":"require-root/not-at-root","message":"monochromatic-git-policy-cli: not at the root of the git repository. Repo root is <the checkout> but effective cwd is <package folder>. ...","fix":"none"})
```

The command defaulted the main checkout to the folder it was started in,
which `mise` sets to the package's own folder,
and asked `git rev-parse --absolute-git-dir` and `--git-common-dir` there.
With `--repository=<the main checkout>` the same task installed both units and its check passed,
so only the default was wrong (issue 6796).

The command now finds the checkout from the folder its own code lies in,
by the same walk the two consumers above use
(`package/pi-shared/subagent-driver/src/checkout-of-a-command.ts`),
and asks Git only at that checkout's root.
A worktree of the checkout answers the checkout the worktree was made from,
because the units may name neither a worktree nor a path removed with a run,
and a worktree named with `--repository` is still refused.

Two controls were added,
because neither kind the package had would have caught it.
The first control,
`package/pi-shared/subagent-driver/src/the-pi-plugins-rebuild-unit-command.unit.test.ts`,
gives the command a stand-in Git that refuses a question asked below a checkout's root.
The second control,
`package/pi-shared/subagent-driver/src/the-main-checkout-the-rebuild-unit-command-finds.unit.test.ts`,
runs the real command on the real checkout,
through the README's own `mise` line started in the package folder,
with the wrapper as its `git`.

What the mend was checked with,
and what it reported.
The same command line,
typed with no `--repository`,
exited 0 at 2026-11-30T20:15:44-05:00,
and it named every part of the rebuild that stands:
both units as this checkout renders them,
the program's own path,
and the watched reflog.
At 2026-11-30T20:16:35-05:00 the same line,
run in a worktree of this checkout standing at the commit before the mend,
ended with the refusal quoted in section `The third consumer, met on 2026-11-30: the rebuild unit task named the folder it was started in`.
