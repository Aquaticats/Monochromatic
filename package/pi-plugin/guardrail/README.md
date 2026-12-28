# pi-guardrail

Tool-call guardrails for pi.

The extension blocks misleading `bun test` Bash tool calls,
refuses Bash tool calls that start an interactive editor whose call would never end,
refuses Bash tool calls that run a mutating Git subcommand through a path to a real Git binary,
refuses Bash,
`write`,
`edit` and `codemode` calls that delete a path the shell computes instead of spelling it,
refuses Bash tool calls that hold a here-document,
adds the agent slice to slice-less `systemd-run --user` Bash calls or refuses when it cannot place the option without doubt,
and refuses `edit` or `write` calls for protected paths matched with `.gitignore` semantics.
It also [notes heavy work on a loaded computer](#a-note-before-heavy-work-on-a-loaded-computer),
and refuses nothing for that.

## Pi dependency trust

PJY:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Installation

Add this package to global pi settings at `~/.pi/agent/settings.json`:

```json
{
  "packages": [
    "~/Monochromatic/package/pi-plugin/guardrail"
  ]
}
```

Keep project `.pi/settings.json` package-free unless the guardrail becomes shared project policy.

Loading this plugin before `@monochromatic-dev/git-executable-core/ts` is linked in the main checkout makes Pi exit at start with
`Failed to load extension`.
`mise exec -- pnpm install --offline --frozen-lockfile` in the main checkout links it;
otherwise remove the entry.
A Pi process already running loads its extensions at start,
so it is not covered until it restarts.

## Built-in behavior

### `bun test` Bash blocking

The guardrail blocks Bash tool calls that invoke `bun test` at a shell command segment boundary.

Use package Pants targets instead:

```sh
pants --no-pantsd export-codegen //package/<path>:test.unit
```

When no such task exists,
add one to the target package's `BUILD` file first.
For ad-hoc single-file runs,
use `node <file>` directly.

### Here-document blocking

The guardrail refuses a Bash tool call that holds a here-document (`<<WORD`),
also inside `$(...)`,
a process substitution or a `bash -c '...'` string,
and also in a command the parser rejects.
The text of a here-document ends at the first line that equals its end word,
and the shell runs every line after it as a command.

Write the text with the `write` tool and name the file:
`git commit --file=<path>`,
`python3 <path>`.
A here-string (`<<<`),
a bit shift and a quoted `<<` stay allowed.
A `write` or `edit` call is refused when it would give a shell script its first here-document.
Editing a script that already holds one stays allowed,
and so does running it.
The reason is in `doc/decision/no-here-documents-in-agent-shells.md`.

### Absolute-path real Git blocking

`git` on `PATH` in this repository is a wrapper.
It applies the repository's policies,
runs the commit-time checks,
and pushes after each commit.
A command that spells the Git binary by path,
such as `/usr/bin/git commit`,
starts the real binary instead,
so every one of those policies is skipped.
So does a command that takes the wrapper off the search path:
`PATH=/usr/bin:$PATH git commit`,
`export PATH=/usr/bin; git commit`,
`command -p git commit`,
`env -i git commit`,
and `env -u PATH git commit`.

The guardrail therefore blocks a Bash tool call that runs a mutating Git subcommand outside that wrapper.
The refusal names the subcommand to run instead:

```sh
git -C <repository-root> commit -m "message" path/to/file
```

`git -C <root>` is the same `git` the wrapper provides,
so it works from any directory.
Without `-C`,
plain `git` works from the repository root.

Read-only probes through the same absolute path,
or under any of those search-path forms,
stay allowed,
because they change nothing:
`status`,
`log`,
`show`,
`diff`,
`rev-parse`,
`for-each-ref`,
`ls-remote`,
`cat-file`,
`ls-files`,
and `merge-base`.
A subcommand whose effect the analyzer cannot prove read-only counts as mutating,
so only a proven read passes.

The check parses shell grammar rather than matching text,
so quoting,
chaining,
and wrappers such as `env`,
`sudo`,
`timeout`,
or a shell `-c` string do not hide a mutation.

A Git path that only the shell knows at run time stays undetected:
`bash -c "$CMD commit"` and `G=/usr/bin/git; $G commit` are not refused,
because the check reads command text and runs no shell evaluator.
The shared analyzer README lists every undetected form.

Unlike the `bun test` guard,
this one has no config switch:
running the real binary skips guards that protect committed work.

### Interactive editor blocking

A call that starts an interactive editor under this tool never ends.
The tool gives every command the null device as its standard input,
so the editor's input has already ended when it starts,
and an editor that reaches the end of its input reads its standard error instead.
The tool never writes there,
so the editor waits for ever:
on 2026-12-08 one such call held a run of this project for 7 hours and 36 minutes.

The guardrail therefore refuses a Bash tool call that starts one of the editors measured in that state,
wherever the shared shell analysis sees it in command position.
Program wrappers are stripped before the program word is read,
so `env vim x`,
`command vim x`,
`timeout 60 vim x`,
`sudo vim x` and `printf x | xargs vim` are the same start,
and so are a start after `cd`,
behind an assignment,
by absolute path,
inside `$(...)`,
in a pipeline,
after a newline,
and inside a shell's `-c` string.
A word that names an editor where no program runs stays allowed:
`echo vim`,
`grep vim notes.txt`,
`git commit -m "fix the vim mode"`,
`ls plugin/vim/`,
and `cat vimrc`.
A name lookup is one of those:
`command -v vim`,
`command -V view` and `command -pv vi` ask where a name is found and start nothing,
so they pass,
while `command vim x` and `command -p vim x` start the editor and are refused.
A program run by a relative path is a project's own program of that name,
so `./view`,
`bin/edit` and `tools/vi` pass;
an absolute path to an editor,
such as `/usr/bin/vim x`,
is the system's editor and is refused.
A relative path that happens to be the real editor is therefore not caught,
and a project that keeps its own `vim` on a relative path is why.

The refusal names the editor,
says why the call would never end,
and says what to use instead:
the `read`,
`edit` and `write` tools for a file change,
`sed --in-place='' 's/<pattern>/<replacement>/g' <file>` for a change a command should make,
and `git commit --message "<message>"` or `git commit --file <path>` for a commit's message.

#### What each installed editor did, measured 2026-12-09

Versions measured:
Vim 9.2 with patches 1 to 1178,
NVIM 0.12.7,
GNU nano 9.3,
Helix 25.07.1 (installed as `/usr/bin/helix`,
a link to `/usr/lib/helix/hx`),
`@earendil-works/pi-coding-agent` 1.8.0,
and Node 26.14.0.
Each call went through a real Pi session with Pi's own `bash` tool,
under a bound of 6 s after which the call was aborted,
because nothing else ends a waiting call.
Control:
`echo hi` and `sh -c 'exit 3'` ended by themselves,
in 19 ms and 13 ms,
so the probe could tell an end from a wait.
After every call the probe listed every process naming the file that call had asked for,
and no editor process stood after any of them.

```text
name      no argument                 one file argument
vim       waits                       waits
ex        waits                       waits
view      waits                       waits
vimdiff   waits                       waits
rvim      waits                       waits
vi        waits                       waits
edit      waits                       waits
nvim      waits                       waits
nano      ends, status 1, 12 ms       ends, status 1, 8 ms
helix     ends, status 101, 87 ms     ends, status 101, 37 ms
```

A second run the same day measured the three further names this machine installs,
each in the same shape and under the same bound:

```text
rview     waits, aborted at 6023 ms   waits, aborted at 6022 ms
vedit     waits, aborted at 6021 ms   waits, aborted at 6022 ms
vimtutor  waits, aborted at 6011 ms   ends, status 1, 11 ms
```

`vimtutor` reads its word as a language rather than as a file,
so a word that names no bundled language prints its usage and ends:
`vimtutor probe-file.txt` is that case.
A bundled language starts the tutor and waits (`vimtutor es`),
and so does the ordinary form with no word at all,
which is why the name is refused.
A listing of every name on this machine's `PATH` that is the same file as one of the refused programs
(`readlink --canonicalize` of each name in the `PATH` folders against theirs) reads ten names:
`edit`,
`ex`,
`rview`,
`rvim`,
`vedit`,
`view`,
`vim` and `vimdiff` are links to `/usr/bin/vim`,
`vi` is the script that starts it,
and `nvim` is a link to the Neovim binary.
Every one of them has a row above.

`nano`'s words are `Standard output is not a terminal`,
and Helix's are a panic from its terminal library,
`reader source not set`.
So `nano` and `helix` are not refused:
the rule is for the state,
not against a program.
`vi` is a script of this machine that starts `vim` with `-C`,
and `ex`,
`view`,
`vimdiff`,
`rvim` and `edit` are links to the same `vim` binary.

#### Forms of a refused name that end by themselves

Measured the same way,
on the same day:

```text
vim -es a-file                                    waits
vim -es -c 'qa!' a-file                           ends, 23 ms
vim -es -c '%s/one/two/g' -c 'wq' a-file          ends, 93 ms, and the file changed
ex -s a-file                                      waits
ex -s -c 'qa!' a-file                             ends, 17 ms
nvim --headless a-file                            waits
nvim --headless +qa a-file                        ends, 89 ms
nvim --headless -c '%s/one/two/g' -c 'wq' a-file   ends, 37 ms, and the file changed
vim -c 'qa!' a-file                               ends, 2055 ms
hx a-file                                         not installed on `PATH`; `/usr/bin/helix` is that program
sed --in-place='' 's/one/two/g' a-file            ends, 8 ms, and the file changed
```

Every form of a refused name is refused,
scripted forms included.
The measurement is the reason an option cannot carry the answer:
the same option word waits in one form and ends in the next,
so telling `vim -es a-file` from `vim -es -c 'qa!' a-file` means reading that editor's own
commands and knowing which of them end it.
A guard that did that would be guessing about a language it does not read,
and one wrong guess is a call that never ends.
`sed --in-place` ends and makes the change,
which is the form the refusal names instead.

#### What the guardrail does not see

These are the limits of the reading,
not shapes it chases:

- a script file that starts the editor,
  such as `deploy.sh` holding `vim "$1"`,
- an editor reached through a variable (`"$EDITOR" f`,
  or `c=$EDITOR; $c f`),
- an alias,
- a here-document body inside a command the parser rejects,
  which is read as raw words
  and so may be refused although a shell would run it as document text,
- an editor this table did not measure,
  such as `emacs`,
  `gvim`,
  `subl`,
  `code`,
  `sudoedit` or `sudo -e`,
- a script a program runs from its own configuration rather than from the command line,
- an alias that names an editor,
  which passes and is read nowhere else,
  while a function whose body starts an editor is refused even where nothing calls it.

Like the absolute real-Git guard,
this one has no config switch:
no session under this tool has a use for an editor that waits,
so no configuration value could make `vim` a sensible thing to start,
and the `blockBunTest` switch keeps its meaning unchanged.

### `systemd-run --user` slice rewriting

The polkit rule on this machine knows the agent slice,
`agent.slice`,
because the rule checks the requester's control group against that tree.
A `systemd-run --user` call without a slice puts its new unit in `app.slice`,
outside the tree the rule matches,
so a request that needs authorization from that unit can put a password dialog on the desktop.

The guardrail therefore rewrites a Bash tool call whose command holds a slice-less
`systemd-run --user` invocation by inserting `--slice=agent.slice` at one place:
just after that invocation's `systemd-run` program word.
Every other byte stays as written,
so quotes,
variables in option values,
option order,
and the rest of the command keep their exact spelling.
When one command holds several calls,
each call gets the word at its own program word,
including calls reached through a program wrapper such as `env`,
through an absolute path,
or inside a command substitution.

These calls are left exactly as written:

- a call that names `--slice`,
  `--slice-inherit`,
  or a `Slice=` property through `--property` or `-p`,
- a call whose last manager scope option is `--system`,
or that names no `--user` at all,
- a call that only prints help or its version,
- a string that mentions `systemd-run` without running it,
such as `echo "systemd-run --user x"`,
a commit message,
or a shell string that only prints the words.

When the guardrail cannot place the option without doubt,
it refuses the Bash call with text naming what stopped it,
the inserted word,
and a call the model can type instead:

- the command does not parse as shell grammar,
- an option word or command word expands at run time,
- an option is not in the systemd 262 `systemd-run` table this package carries,
- a property name expands at run time,
so it might be `Slice` or might not,
- the call stands inside a shell string such as `bash -c` or `eval`,
where insertion would change the string boundary.

The reading stops at `--`,
at the first non-option word,
and at any word that expands at run time.
Like the editor and absolute real-Git guards,
this one has no config switch:
a slice-less `--user` unit misses the slice the machine's polkit rule knows,
so no configuration value makes that call safe.
A script file's own body is not read or rewritten by this guard,
and an alias or function that runs `systemd-run` is seen only through the `systemd-run` it spells.

### Literal deletion path blocking

The guardrail refuses deletion commands whose paths are not written out,
such as one with `$HOME` or `${DIR}` in it
(`rm`,
`rmdir`,
`unlink`,
`shred` and `find -delete`),
plus targets that collapsed to a broader path,
with globs and `~` left allowed.
The shared analyzer's [Literal deletion path guard](../../agent-harness-shared/shell-command-analyzer/README.md#literal-deletion-path-guard)
gives the reason a computed path can widen and lists every form it reads and every form it does not;
the owner's decision is in [`doc/decision/literal-rm-guard-in-claude-code-and-pi.md`][the-record].
The shared `@monochromatic-dev/agent-harness-shared-shell-command-analyzer` package holds the reader.

#### The Bash surface

A `bash` call is refused when it would run such a deletion with `rm`,
`rmdir`,
`unlink` or `shred`,
including one behind a program wrapper (`sudo`,
`env`,
`timeout`,
`systemd-run`,
`flock`,
`nice`,
`command`,
`xargs`),
one written in a here-document body,
one inside a `bash -c` string or an `eval` or `ssh` command line,
one inside a function body,
one `find -exec` runs,
one `find -delete` asks for whatever its starting points spell,
one whose target is `/`,
the home folder itself,
a top-level folder,
a path holding `//`,
or a path with a segment `undefined` or `null`,
and one inside a script file the command hands a shell
(`bash deploy.sh`,
`source env.sh`,
`./cleanup` with a shell shebang),
read from disk relative to the session's working directory.

#### The `write` and `edit` surface

A `write` or `edit` call is refused when the file it would leave on disk is a shell
script holding a deletion the file does not hold now.
A script is recognized by `.sh`,
`.bash`,
`.zsh`,
`.ksh`,
`.dash`,
or `.bats`,
or by a first line that asks for a shell.
The whole resulting file is judged,
so two edits cannot split one violation between them,
and a change that repairs an old script is never refused.
The deletion family and the collapsed targets are read the same way here.
The protected-path rules above still run first and keep their own messages.

#### The `codemode` surface

Code mode runs a script a model wrote,
and Pi dispatches the `codemode` call itself through `tool_call`,
with its input `{ code }`,
so this extension reads the script before any of it runs.
A script is refused when it builds a deletion command at run time,
for `rm`,
`rmdir`,
`unlink`,
`shred` and `find -delete` alike:

- a template literal holding a `${` substitution whose literal text puts `rm` in command position,
- a string holding an `rm` command joined with `+`,
- a string that is exactly `rm`.

The nested calls a script makes arrive as ordinary tool calls carrying their parent's id,
so a script that reads its command from somewhere this extension cannot see still
meets the Bash guard at the nested `bash` call,
which is refused,
and the script receives the rejection.
That was measured through a real Pi session on 2026-11-24:
`src/pi-runtime-verifier-literal-rm.ts` records every dispatched call.

What stays undetected on this surface:
a command the script assembles from values no literal spells (a file's text through `tools.read`,
a stored value through `load`) is not read by the script guard,
a literal that puts `sh` or another shell in command position
(`` `sh -c \`rm -rf ${d}\`` ``) names no deletion program of its own,
and a regular expression in the script is read as arithmetic rather than skipped,
so a quote inside one can hide a literal after it.
A collapsed target inside a fully literal command is refused by the nested `bash` call rather than here,
which is the same answer.

#### Globs and the home-folder tilde stay allowed

Globs and `~` stay allowed,
so `rm -rf build/*` and `rm -rf ~/temp/scratch` are not refused here,
although an empty `HOME` turns `~/x` into `/x`.
The owner's answers are under [Globs][globs] and [The home-folder tilde][tilde] in the record.

[the-record]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md
[globs]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md#globs
[tilde]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md#the-home-folder-tilde

### `pnpm-lock.yaml` edit and write blocking

The guardrail ships this protected-path rule:

```json
{
  "pnpm-lock.yaml": "edit pnpm-workspace.yaml and package.json files then run `pnpm install`"
}
```

Because matching follows `.gitignore` semantics,
`pnpm-lock.yaml` matches that basename anywhere under pi's current working directory.

### A note before heavy work on a loaded computer

A `bash` call,
or a `process` call with its `start` action,
that starts heavy work while the computer is loaded runs as asked,
and one line is put at the end of its result.
The line says what is how busy,
and gives a command for this very work that can be copied.
It refuses nothing.

```text
# the line at the end of the result of `cargo test`
This computer is loaded: processor 75% busy, memory 74% used, disk nvme1n1 98% busy (the line is 50%).
This call runs as asked; to run it on a rented machine instead
(it takes the pushed commit; `--backend gcloud` when Beam is full): `mvm --backend beam run-commit -- 'cargo test'`
```

The note itself is one line;
it is broken here to fit.

Loaded means that the processor,
the memory,
the disk space of the work's folder or of the home folder,
or the busy share of a disk below them is at or above the line of rule `LXO`.
The readings and the line are the shared package (`package/computer-load/core`),
so the number stands in one place.
The graphics card is not read,
because asking for it starts a program before every heavy command,
and swap is not named by the rule.

Heavy work is:

- `cargo` and `cargo-shadow` subcommands that compile or run,
  `go build` and its like,
  `gradle`;
- a `pants` goal or task that builds or tests,
  a lint task of a Rust package,
  `cargo dylint`,
  and `monochromatic-lint` with no path or on a path that holds Rust sources;
  the same linter over Markdown or TypeScript alone is not heavy;
- an Android emulator or `qemu-system-*`;
- `podman` or `docker` `build` and `run`;
- `mvm` on the `libvirt` or `podman` backend;
- `git worktree add` while another one runs;
- `journalctl` with a pattern in `--unit`;
- a search from the top of a checkout:
  `rg`,
  recursive `grep`,
  `fd`,
  `find` and `git grep`.

The words are read with the shell parser the guards use,
so `echo cargo test` and a commit message that names a build are not heavy.
A command that starts none of this pays for the reading of its words and nothing else:
the computer is read only for heavy work.

A call that a `codemode` script makes gets its note on the result of the script.
A start of a subagent,
a read and an edit never get one.

The note never holds a call back.
A computer that cannot be read,
or takes longer than the bound in `src/heavy-work-note.ts`,
means no note.

#### What the note does not see

- A script file the command runs,
  an `npm` or `pnpm` script,
  `make`,
  and a test file run with `node`.
- A command inside the body of a shell function,
  and a command the parser rejects.
- `mvm` started through `node` or through `pants run`.
- A `cd` inside a subshell is read as if it held for the rest of the line.
- The `MVM_BACKEND` of the shell's own environment:
  only a backend the command line names counts.
- What a job asks for:
  the rule also sends away work that would push a resource over its second line,
  and a command does not say what it will take.
- A rented machine with KVM:
  Beam machines have none,
  while a Google `n1` machine has `/dev/kvm` with nested virtualization,
  as the note of an emulator says.

## Global config

A custom `--agent-dir` or `PI_CODING_AGENT_DIR` selects the folder holding `extensions/pi-guardrail.json`.
By default the optional file is at

```text
~/.pi/agent/extensions/pi-guardrail.json
```

Short form maps `.gitignore`-style patterns to refusal messages:

```json
{
  "Cargo.lock": "edit Cargo.toml then run `cargo update` intentionally",
  "package-lock.json": "edit package.json then run `npm install`"
}
```

Advanced form can also disable the `bun test` guard:

```json
{
  "blockBunTest": false,
  "pathRules": {
    "Cargo.lock": "edit Cargo.toml then run `cargo update` intentionally"
  }
}
```

Rules are appended after built-in defaults.
Use `.gitignore` negation to unguard a built-in rule:

```json
{
  "!pnpm-lock.yaml": ""
}
```

Malformed config JSON reports the config file name and full path.
The message and its cause omit the file contents and native parser error;
the cause retains only the parser error class name.

## Source structure

```text
src/
  index.ts                         # Extension entry point and tool_call registration
  bash-guard.ts                    # Shared analyzer backed `bun test`, editor, absolute real-Git, literal-`rm`, and `systemd-run` slice checks
  systemd-run-slice.ts             # Rewrites slice-less `systemd-run --user` calls or refuses with the call to type
  systemd-run-call-reading.ts      # Reads one `systemd-run` call's options and scope
  systemd-run-short-option-reading.ts # Reads short option words and their attached or next values
  systemd-run-property-reading.ts  # Reads `--property` and `-p` values for whether they name a slice
  options-the-systemd-run-table.data.ts # Systemd 262 `systemd-run` options and their value arity
  editor-that-waits-in-command.ts  # Reads a command for the editors whose start under the tool never ends
  script-file-guard.ts             # Literal-`rm` check for `write` and `edit` on shell scripts
  codemode-script-guard.ts         # Refuses a code-mode script that builds an `rm` command at run time
  codemode-script-literals.ts      # Reads the string and template literals one script spells
  heavy-work-note.ts               # The note before heavy work, for Pi and Claude Code
  heavy-work-read.ts               # The heavy work a command line starts, read with the shared parser
  heavy-work-programs.ts           # Which programs are heavy, from the words of one command
  heavy-work-pants.ts              # Whether a `pants` call builds or tests
  heavy-work-searches.ts           # Whether a search walks a whole checkout
  heavy-work-arguments.ts          # Subcommands and option values of one command
  heavy-work-elsewhere.ts          # The command that runs the work somewhere else
  heavy-work-paths.ts              # Folders a command names and the checkout they stand in
  heavy-work-quoting.ts            # Spelling of one word in a command someone copies
  heavy-work-types.ts              # Shapes of the note
  heavy-work-pi.ts                 # Puts the note on a Pi tool result
  computer-load.ts                 # What is busy, read with the computer-load package
  another-worktree-add.ts          # Whether a `git worktree add` runs already
  fixture.stand-in-computer.ts     # A loaded or idle computer for the note's tests
  fixture.stand-in-load-of-a-computer.ts # The same for a hook started as a program
  path-guard.ts                    # `ignore`-backed protected-path matching
  path-normalize.ts                # Tool path extraction and cwd-relative normalization
  config.ts                        # Global config loader orchestration
  config-normalize.ts              # Config shape validation and normalization
  config-paths.ts                  # Global config path helper
  constants.ts                     # Built-in rules and messages
  value.ts                         # Shared value-shape helpers
  types.ts                         # Shared config and decision types
  *.unit.test.ts                   # Unit tests
  verify-extension.ts         # Built extension smoke verification
  verify-pi-runtime.ts        # Real Pi session in a throwaway repository
  pi-runtime-verifier-literal-rm.ts # The bash, write and codemode arms of that session
  pi-runtime-verifier-literal-rm-session.ts # The session, its code-mode extension, and its recorder
  pi-runtime-verifier-session.ts   # Real agent session running scripted Bash calls
  pi-runtime-verifier-editor.ts    # Real agent session asking for an editor whose call never ends
  pi-runtime-verifier-scripted-provider.ts # Pi faux provider playing those calls
  pi-runtime-verifier-repository.ts # Throwaway Git repository and its reads
```

## Validation

Run package validation from the repository root:

```sh
pants --no-pantsd export-codegen //package/pi-plugin/guardrail:build
pants --no-pantsd export-codegen //package/pi-plugin/guardrail:test.unit
pants --no-pantsd export-codegen //package/pi-plugin/guardrail:lint
pants --no-pantsd export-codegen //package/pi-plugin/guardrail:verify.extension
pants --no-pantsd export-codegen //package/pi-plugin/guardrail:verify.pi-runtime
```

`verify:pi-runtime` drives a real Pi session in a throwaway repository.
It runs three arms:
the absolute real-Git sequence below,
a literal-`rm` sequence that refuses a computed deletion on `bash`,
refuses a `write` of a violating script and lands a literal one,
refuses a `codemode` script that builds its command,
and shows a nested `bash` call refused inside a script that reads its command from a file,
and an editor arm that asks the `bash` tool to start `vim` on one file.
A recorder extension beside the guardrail logs every dispatched `tool_call`,
and the run prints them,
which is how the codemode answer above was measured.
The editor arm's call must come back refused with the refusal's own words,
and no process naming that file may stand afterwards;
the arm aborts its own prompt at a bound,
because the state it tests is a call that never ends.

Pi loads the built file its manifest names,
so a change to this package's source reaches the next Pi run only after `pants --no-pantsd export-codegen //package/pi-plugin/guardrail:build`.


The session asks its Bash tool to run `/usr/bin/git commit`,
which is refused with the remedy text,
and then `/usr/bin/git status`,
which runs and prints the fixture.
The same commit then runs through the PATH wrapper and lands,
which shows the refused call would otherwise have committed.
