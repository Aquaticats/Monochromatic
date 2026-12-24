# Git 2.56.1 cannot start Helix 25.07.1 as its editor under the `apparmor.d` 0.4918.0 `git` profile

## Symptom

With `core.editor` set to `helix`,
`git commit` without a message exits 1 and makes no commit.
A second refusal stands behind the first:
an editor the profile does allow,
`/usr/bin/vim`,
starts and then cannot open the commit message when the commit goes through this repository's Git wrapper:

```text
error: there was a problem with the editor '/usr/bin/vim ...'
Please supply the message using either -m or -F option.
```

## Root cause

Git starts its editor in a part of the profile named `editor`,
and only for the programs `@{editor_path}` lists.
`/etc/apparmor.d/tunables/multiarch.d/path/core:48-49`:

```text
# /etc/apparmor.d/tunables/multiarch.d/path/core:48-49
@{editor_names} = nano nvim sensible-editor vim*
@{editor_path} = @{bin}/@{editor_names}
```

Helix is not in the list.
Its package installs `/usr/lib/helix/hx` and makes `/usr/bin/helix` a link to it,
and AppArmor judges the file the link leads to:

```text
apparmor="DENIED" operation="exec" profile="git" name="/usr/lib/helix/hx" comm="git" requested_mask="x"
```

The second refusal comes from where the message is.
The profile lets the editor write `COMMIT_EDITMSG` directly inside `.git`,
in project folders only (`/etc/apparmor.d/git`,
`profile editor`).
The wrapper keeps the message of a commit in progress deeper:

```text
apparmor="DENIED" operation="open" profile="git//editor" name="<repository>/.git/monochromatic-git-policy-cli-scratch/<service>/shadow/COMMIT_EDITMSG" comm="vim" requested_mask="r"
```

## Verification

Versions under test:
`helix 25.07.1-2.2`,
`git 2.56.1-2`,
`apparmor 5.0.2-2` and `apparmor.d 0.4918.0-2`.
The harness types a message into Helix through a terminal of its own:

```bash
# host shell, in a repository with a staged file named a
(sleep 1.5; printf 'i'; sleep 0.3; printf 'chore(fixture): message from helix'; sleep 0.3
  printf '\033'; sleep 0.5; printf ':wq\r'; sleep 2) |
  env --unset=GIT_EDITOR TERM=xterm-256color \
    script --quiet --return --command 'stty rows 40 cols 120; git commit -- a' /dev/null
git log --format=%s
```

### Patterns that fail

- The harness before the rules were loaded,
  in a repository under `~/Projects` and in one under `/mnt/encrypted/repository`:
  exit 1,
  no commit,
  and the `exec` refusal of `/usr/lib/helix/hx`.
- The `nvim` of the machine-wide toolchain,
  which is under `~/.local/share/monochromatic-dev/toolchain-global/` and not in `/usr/bin`:
  `Permission denied`.
  No rule was added for it.

### Patterns that work

- The harness after the rules were loaded,
  in both repositories:
  exit 0,
  the typed message in `git log`,
  and no refusal of `git` or its editor in the audit log in the minute after.
- At 2026-12-23T15:54:04-05:00,
  through the same kind of terminal and in one repository in each of the two places:
  `git config --edit` saved a new key,
  `git rebase --interactive HEAD~1` dropped the commit whose line was changed to `drop`,
  and the edit step of `git add --patch` staged the edited line while the file kept its own.
  The audit log gained no refusal of `git` or its editor.

## Verified workarounds

The owner requested "Set my git editor to helix if it isn't already.".

```bash
# host shell
git config --global core.editor helix
```

The rules,
loaded at 2026-12-23T15:48:19-05:00:

```text
# /etc/apparmor.d/local/git
@{lib}/helix/hx cx -> editor,

# /etc/apparmor.d/local/git_editor (new)
@{lib}/helix/hx mrix,
@{lib}/helix/runtime/{,**} r,
@{lib}/helix/runtime/grammars/*.so mr,
owner @{user_config_dirs}/helix/{,**} rw,
owner @{user_cache_dirs}/helix/{,**} rw,
owner @{HOME}/**/.git/{,**/}{*MSG,EDIT_DESCRIPTION,git-rebase-todo,ADD_EDIT.patch,addp-hunk-edit.diff}* rw,
owner @{HOME}/**/.git/{,**/}.{*MSG,EDIT_DESCRIPTION,git-rebase-todo,ADD_EDIT.patch,addp-hunk-edit.diff}* rw,
owner @{HOME}/**/.git/{,**/}config{,.worktree}* rw,
owner @{HOME}/.gitconfig* rw,
owner @{HOME}/**/.git/{,**} r,
owner @{user_config_dirs}/git/{,*} r,
@{etc_ro}/gitconfig r,
owner @{PROC}/@{pid}/cgroup r,
owner @{PROC}/@{pid}/mountinfo r,
@{sys}/fs/cgroup/{,**/}cpu.max r,
```

The rules that name `@{HOME}/**/.git/` stand a second time for `/mnt/encrypted/repository/**/.git/`.

Tradeoffs:
an editor Git starts may change the settings of any repository in the home and on the second drive,
and the account's `~/.gitconfig`,
which `git config --edit` needs.
It may read everything in `.git`.
It may not write the repository's own files,
so opening another file from inside that Helix and saving it is refused.
An editor started by a program that sets `GIT_EDITOR`,
as Claude Code does with `true`,
ignores `core.editor`.
Saving `~/.gitconfig` from `git config --global --edit` was left untried,
because the only file that rule matches is the account's real one;
opening it works.

## What does not work

- Setting `core.editor` alone.
  Every commit without `--message` then fails.
- Starting a rule with an alternation of a variable and a path,
  `owner {@{HOME},/mnt/encrypted/repository}/**`.
  The parser,
  `apparmor_parser` 5.0.2,
  answers `syntax error, unexpected end of file, expecting TOK_ID or TOK_MODE or TOK_SET_VAR`,
  so each folder has its own line.

## Upstream filing decision

Do not file as-is.
The wrapper's message folder is this repository's own,
so only the missing editor name concerns `roddhjav/apparmor.d`.

1.  **Is it really upstream's fault?**
    Yes,
    for the name:
    the list on `main` at `5c86da22a0b40270c1cb5b3ae8174acc21ef8b18` still omits Helix.
2.  **Can upstream fix it?**
    Yes,
    with a path for Helix and read rules for its runtime folder.
3.  **Are they supporting this use case?**
    Yes-soft.
    The profile has a part for editors,
    and [issue 678](https://github.com/roddhjav/apparmor.d/issues/678) about another name of Vim is closed.
4.  **Would the repo welcome our contribution?**
    Yes,
    as recorded on 2026-11-29 in the
    [tuning record](cachyos-apparmor-enforcement-workload-tuning.md#upstream-filing-decision-for-this-batch);
    not checked again.
5.  **Will they likely fix it?**
    Yes-soft.
    No refusal was found.
6.  **Have we prototyped a minimal fix?**
    Only as the local rules in section `Verified workarounds`,
    not in a clone of the profiles.

Searched on 2026-12-23 with `gh search issues --repo roddhjav/apparmor.d --include-prs`:
`helix` found nothing,
and `editor_path` found issue 678 and pull request 654,
neither about Helix.
`.out-of-scope/` has no entry for AppArmor.
Not run:
a build from upstream's `main`,
a second distribution's Helix path,
and a reproduction repository.
A report puts the poster's account in front of the maintainer,
one judged low-effort can cost the poster standing there,
and filing is the poster's decision.

### Draft (do not file as-is)

~~~md
# git: Helix cannot start as the commit editor

With `core.editor=helix`, `git commit` fails while the `git` profile enforces. `@{editor_names}` does not list Helix, and Arch installs the program as `/usr/lib/helix/hx` with `/usr/bin/helix` a link to it.

```text
apparmor="DENIED" operation="exec" profile="git" name="/usr/lib/helix/hx" comm="git" requested_mask="x"
```

Adding `@{lib}/helix/hx cx -> editor,` to the profile, and `@{lib}/helix/hx mrix,`, `@{lib}/helix/runtime/{,**} r,` and `@{lib}/helix/runtime/grammars/*.so mr,` to its `editor` part, plus Helix's folders in the user's configuration and cache, lets the commit through.

Tested with apparmor.d 0.4918.0, AppArmor 5.0.2 and Helix 25.07.1 through the `local/` files. Drafted with AI assistance.
~~~
