# chromapm adds folders to PATH after `cd`, and the environment launcher goes

## Decided

By the owner on 2026-12-27.

1.  **After `cd`,
    chromapm adds the folders of the project to `PATH`.**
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
2.  **Nothing of ours sets other variables in a terminal.**
    The owner wrote:
    "Shouldn't whatever we do only manage PATH and let Pants handle other env vars?"
3.  **`package/environment/launcher` is deleted,
    with its command.**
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

## How Pants gets the variables

Measured on 2026-12-27 with Pants 2.34.0:
a task gets only what its `BUILD` file says and what `pants` was started with.
It got nothing from `.pants.bootstrap` and nothing from `[subprocess-environment]` in `pants.toml`.
So the repository's own `pants`,
which stands in front of the locked one already,
adds the values from `.cache/chromapm.env.json` that are not set yet.
No `BUILD` file changes.

## Who else used the variables

- The steps of the daily update are `pnpm`,
  `cargo-shadow`,
  `node` and `pants`.
  Only the tasks of `pants` need them,
  so the daily update has to start our own `pants`.
- `cargo-shadow`,
  the `gradlew` files and the writer of library checksums read the values by themselves.
- `slint-lsp` wants two values when an editor starts it.
  They go into the settings of the editor,
  as the owner's rule of 2026-12-18 says:
  "Sometimes changing the actual application or the config in the actual app is the correct answer - for env vars."
- A terminal of the owner had none of the four on 2026-12-27.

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
