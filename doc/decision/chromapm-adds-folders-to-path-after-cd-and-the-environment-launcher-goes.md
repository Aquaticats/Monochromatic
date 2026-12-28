# chromapm adds folders to PATH after `cd`, and the environment launcher goes

## Decided

By the owner on 2026-12-27.

1.  After `cd`,
    chromapm adds the folders of the project to `PATH`.
    Asked "Who should add a project's folders to PATH after `cd`?",
    the owner chose "chromapm (Recommended)".
    The text of the option:
    "A small hook in fish,
    bash and zsh.
    For:
    each worktree and each project gets its own commands,
    and chromapm knows most of the folders already.
    A downloaded project asks you first,
    and asks again when its list changes.
    Against:
    chromapm then acts in your terminals,
    and a project without tools needs a small plan."
    The question said:
    only folders,
    behind the person's own,
    and gone when they leave.
2.  Nothing of ours sets other variables in a terminal.
    The owner wrote:
    "Shouldn't whatever we do only manage PATH and let Pants handle other env vars?"
    Later that day the owner asked for a program of its own for other variables,
    within what a person allows:
    [Variables that a folder sets after `cd`](../planning/variables-that-a-folder-sets-after-cd.md).
    chromapm still sets none.
3.  `package/environment/launcher` is deleted,
    with its command.
    The owner wrote:
    "And the launcher needs to go too",
    and the question said that it goes in every case.

This replaces two answers of 2026-12-19:
["New launcher package" and "Explicit command only"](owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md).
It narrows what the owner wrote on 2026-12-17,
"chromapm shouldn't own env var injection":
`PATH` after `cd` is chromapm's,
and every other variable still is not.

## A person may always set PATH

The owner wrote on the same day:
"My impression:
PATH isn't something to prevent people from setting."
So the folders of a project come behind the person's own,
a folder that the person adds meanwhile stays,
and only what was added is taken away.
What is asked about is a project that was downloaded,
never the person.

## Where every other variable belongs

The owner wrote on 2026-12-27:
"On Pants and env vars that aren't PATH:
Most of these are 1 secrets or 2 should be global to my user account anyway 3 only apply to some Pants tasks".

All `BUILD` files were read that day.
Their tasks ask for 142 names,
and the ones that the launcher had to do with fall into these groups:

1.  **Secrets**,
    such as `GITHUB_TOKEN`,
    `HCLOUD_TOKEN` and the passwords for signing:
    `secret`,
    or the program reads them itself.
    The launcher never had them.
2.  **The account**,
    in `~/.config/environment.d`:
    `JAVA_HOME`,
    `ANDROID_HOME` and `ANDROID_SDK_ROOT`.
    They name a link that chromapm keeps on the installed version,
    so the settings of the account do not change with each version.
    `SLINT_EMIT_DEBUG_INFO` and `SLINT_ENABLE_EXPERIMENTAL_FEATURES` as well.
    Claude had put these two into the third group,
    and the owner wrote:
    "probably should also be account global?"
    The tasks that need them ask for them by name already,
    a task for a release does not and stays without them,
    and an editor that starts `slint-lsp` has them too.
    `RUSTUP_TOOLCHAIN` is not needed:
    `rustup` has a default for the whole account.
    On 2026-12-28 that default was a `nightly` nothing had updated since 2026-11-29,
    so terminals,
    editors and agents built with another Rust than the push checks.
    It names the version of the lock since then,
    and `chromapm install --global` keeps it there:
    the `rust` row of the account's plan has the option `rustupDefault`.
3.  Some tasks:
    what is only for a test or a single task stands in its `BUILD` file.

The owner asked for the exceptions.
Four kinds fit none of the three groups,
and none of them is anything to write down:

- What the login sets anew each time,
  such as `XDG_RUNTIME_DIR`,
  `WAYLAND_DISPLAY` and `DBUS_SESSION_BUS_ADDRESS`.
- What the machine that runs the task sets,
  such as `CI` and `GITHUB_SHA`.
- What somebody chooses for one call,
  such as `ANDROID_SERIAL` and `MVM_BACKEND`.
- What one program tells the next one,
  such as `SECRET_SHELL`.

One kind would change the second group:
a value that differs from project to project.
[Gradle says](https://docs.gradle.org/current/userguide/toolchains.html) that `JAVA_HOME` "applies globally"
and "cannot be used to specify different JDK versions for different projects".
A project that needs another version than the account names it in its own build.

So nothing of ours fills in variables for Pants.
The first plan of that day,
that the repository's own `pants` adds them,
was stopped.

Measured with Pants 2.34.0:
a task gets only what its `BUILD` file says and what `pants` was started with.
It got nothing from `.pants.bootstrap` and nothing from `[subprocess-environment]` in `pants.toml`.

- The steps of the daily update are `pnpm`,
  `cargo-shadow`,
  `node` and `pants`.
  It runs under the manager of the account,
  which reads `~/.config/environment.d`.
- `cargo-shadow`,
  the `gradlew` files and the writer of library checksums find the values by themselves.
- GitHub's machines and rented machines set their own.

## Two more answers of the owner

Given on 2026-12-27,
after the first.

- Asked whether the commands of the main checkout should still be found everywhere,
  the owner chose "Only inside of the checkout",
  against Claude's recommendation.
  The text of the option:
  "That file goes,
  and only the hook of chromapm adds folders.
  For:
  one thing does it all,
  and a folder outside has only your own commands.
  Against:
  `mvm` in your home folder is then unknown."
  The file is what file-enforcer writes for the shells,
  `.cache/path.fish` and `.cache/path.bash`.
- Asked whether the folders of a checkout count without another question
  when the owner ran `chromapm install` there,
  the owner chose "They count (Recommended)".

## What follows from that

- That file also puts the folders of `cargo-shadow`,
  `pnpm-shadow` and `search-shadow` in front for agents.
  The hook of chromapm has to do that for agents,
  also in the shells of agents that have no prompt,
  before the file goes.
- A project is allowed by the content of its list and not by its place,
  so a change is asked about again,
  as the first answer says.

## How the commands of Claude get it

Many distributions put this near the top of `~/.bashrc`,
and the owner's file had it:

```sh
# ~/.bashrc
# If not running interactively, don't do anything
[[ $- != *i* ]] && return
```

Claude Code reads the file in a bash nobody types in,
so nothing below that line counted for its commands.
On 2026-12-28 Claude proposed to put the line of chromapm above it.
The owner answered instead:
"Fix the "if not running interactively don't do anything" line to only cover what it intended to cover instead."
So only the two color aliases and the prompt stand under that condition now,
as does each line that is only for somebody who types.

That is not enough by itself:
Claude Code keeps the functions of `~/.bashrc`,
but starts each command with the `PATH` it was started with itself.
A `SessionStart` hook in `~/.claude/settings.json` therefore leaves a line in the file `CLAUDE_ENV_FILE` names,
which [runs before each command](https://code.claude.com/docs/en/hooks#persist-environment-variables)
and calls `__chromapm_refresh` where that function exists.
**Written by Claude**,
as is where the line stands.
Measured in new sessions that day:
started in the checkout,
the first command finds `cargo-shadow`,
`pnpm-shadow` and `search-shadow` first;
started in `/tmp`,
it finds them after `cd` into the checkout and not before.
The guard in front of `rm` stays,
and the line takes about a millisecond and a half.

## What was compared

Eighteen prototypes by three vendors,
shown in recordings.
They are on the branch `feat/secret-store-cli-prototype-of-paths-that-follow-cd`,
in `package/secret-store/cli/prototype-of-paths-that-follow-cd`,
`package/environment/launcher/prototype-of-what-comes-after-it`
and `package/environment/launcher/prototype-of-one-thing-for-both-jobs`.
A section in the rules of `secret` was Claude's favourite at first.
It fell because folders on `PATH` are no secret,
and because its password protects nothing here:
a program that could change what is allowed could change the settings of the shell as well.
