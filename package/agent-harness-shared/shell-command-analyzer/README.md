# Shell command analyzer

Shared shell-command analysis for agent harness guardrails.

The package parses Bash source with `unbash` and returns command records,
redirects,
expansion flags,
parse status,
and execution context.
Argument and redirect records pair parsed values with original shell source spellings.
Literal `for` loop bindings preserve both forms for expansion-provenance checks.
Callers can distinguish commands that run while the script is evaluated
from commands only stored inside function bodies.

## Script files of fish and PowerShell

A script file is recognized by its ending or its first line:
`.bash`,
`.bats`,
`.dash`,
`.ksh`,
`.sh`,
`.zsh`,
`.fish`,
`.ps1` and `.psm1`,
and shebangs for `ash`,
`bash`,
`dash`,
`fish`,
`ksh`,
`mksh`,
`powershell`,
`pwsh`,
`sh` and `zsh`.
`isShellScriptFile` answers whether a file is one of those.
`shellScriptLanguageOf` names the language that reads it.
Bash-syntax files keep the `unbash` readers.
Fish and PowerShell files are read in their own shell words,
because the Bash parser does not read their syntax.
Fish scripts use a line reader;
PowerShell scripts use the same PowerShell 7 reader that judges Claude Code's `PowerShell` tool calls.

### Fish scripts

A fish script's simple commands are read with fish quoting,
escapes,
comments,
line continuation and `(...)` or `$(...)` command substitution.
The deletion guard recognizes `rm`,
`rmdir`,
`unlink`,
`shred` and `find -delete` behind the same program wrappers as in Bash.
A target carrying a fish variable (`$d`,
`"$d"`,
`$d[1]`,
`$$d`,
`{$d}`),
a command substitution or a collapsed broader path is refused;
single-quoted text and redirection targets are left alone.
Fish has no here-documents,
so a fish script never triggers the script here-document guard,
and Bash `<<WORD` syntax inside one is left alone.

### PowerShell scripts

A PowerShell script is read by the PowerShell 7 reader described below,
the same reader that judges Claude Code's `PowerShell` tool calls.
The deletion guard recognizes `Remove-Item` and its default aliases `del`,
`erase`,
`rd` and `ri` case-insensitively,
beside `rm`,
`rmdir`,
`unlink` and `shred`.
It understands `-Path` and `-LiteralPath` with a separate or colon value,
resolves shortened parameter names when only one parameter starts with them
(`-Rec` for `-Recurse`),
skips the values of the other PowerShell parameters it knows,
and refuses `$d`,
`${d}`,
`$env:TEMP`,
`$(...)`,
`(...)` and `@(...)` targets as computed.
A parameter the reader does not know leaves that whole command alone,
and so does a target on a drive without files:
`Remove-Item Env:$name` takes a variable away,
and `Function:`,
`Variable:` and `Alias:` are the others.
A deletion command fed by a pipeline reports `another-program-supplies-the-paths`.
A PowerShell here-string counts as a here-document for the script file guard,
while a here-string inside a comment or an ordinary string does not.

### What the fish line reader does not read

A fish script is not evaluated:
a variable assigned from a deletion program's name,
an alias or function defined by the script,
and a nested `fish -c` script string are not followed,
and commands inside an expression the reader does not split are left alone,
because refusing useful work is worse than missing a finding there.

## PowerShell 7 reading and checks

For Claude Code's `PowerShell` tool the package exports `readPowerShellCommands` and `checkPowerShellCommand`.
PowerShell script files use the same reader.
The reader tokenizes a PowerShell 7 subset into words and operators,
keeping each word's source spelling,
quoted value,
literal characters,
and whether a variable,
subexpression,
or splatting expression computes it.
It reads ASCII single and double quotes and the typographic quotes PowerShell treats alike.
It reads these like a single quote:
U+2018,
U+2019,
U+201A and U+201B,
and these like a double quote:
U+201C,
U+201D and U+201E.
It walks statements,
loops,
script blocks,
parenthesized expressions,
here-strings,
and literal nested `pwsh -Command` or `Invoke-Expression` scripts.
Commands it cannot follow (an unterminated quote,
here-string,
block comment or group,
a computed command name,
and unread keywords or .NET type-member calls) come back as unread reasons rather than a silent allow.
PowerShell scripts are not evaluated:
a variable assigned from a deletion program's name,
an alias or function defined by the script,
and a computed nested script string are not followed,
and commands inside an unread expression are left alone,
because refusing useful work is worse than missing a finding there.

`checkPowerShellCommand` applies the Bun test ban,
process-name wait loops,
real-Git mutations,
and the literal deletion path rule to those commands.
The deletion check covers `Remove-Item` and its aliases,
`rm`,
`rmdir`,
`unlink`,
`shred`,
and `find -delete`,
including paths another command supplies through a pipeline,
variable paths,
and collapsed targets such as `/`,
a Windows drive root,
a folder of Windows right under a drive (`C:\Users`,
`C:\Windows`,
`C:\Program Files`,
`C:\Program Files (x86)`,
`C:\ProgramData`),
the home folder,
a top-level folder,
a doubled separator,
or `undefined` and `null` segments.
A PowerShell here-string is a string literal in a tool call and is not refused there;
adding the first here-string to a script file is refused by the script file guard.
An unread construct leaves the caller free to allow the call with a sentence for the agent.
The reader is a subset of PowerShell 7 grammar and does not execute PowerShell.

## Every word and expression form

A nested command is reported wherever the shell grammar can put one.
The traversal descends each word part that carries a child list
(`parts` in the parser's types),
which covers `DoubleQuoted`,
`LocaleString`,
`BraceExpansion`,
`ExtendedGlob`,
and a `bracket` `Glob`,
and it descends an `ArithmeticWord` for the same reason.
`ParameterExpansion` is read through its own operation table:
`Default`,
`Remove`,
`CaseModification`,
and `Transform` carry one operand,
`Replace` carries a pattern and a replacement,
`Slice` carries an offset and an optional length,
`Names` carries none,
and the parser's `Unknown` operation is reported as unread.
Here-document bodies,
here-string words,
case patterns,
`for` word lists,
assignment values,
array elements,
and redirect targets are read as words too,
so `echo {a,$(bun test)}` reports the inner `bun test`.

The parts the grammar keeps literal are named as leaves rather than guessed at:
`Literal`,
`SingleQuoted`,
`SimpleExpansion`,
`AnsiCQuoted` (which decodes backslash escapes and expands nothing),
and the `star` and `question` `Glob` kinds,
whose `parts` field is typed `undefined`.

## A node kind the traversal does not know

`ShellCommandAnalysis.notUnderstoodNodeKinds` names every parser node kind the walk met and had no visitor for.
An empty list means the answered tree was walked whole;
a non-empty list means part of the command was named instead of read,
so `commands` is not proof that nothing else runs.

A limit this list does not cover:
past the parser's nesting budget (`MAX_SYNTAX_NESTING`,
256 in unbash 6.0.4),
a sub-field keeps its raw text and has no parts to walk,
so a command nested that deep is neither reported nor named.
That depth takes a command written to reach it.

A limit this list does not cover:
past the parser's nesting budget (`MAX_SYNTAX_NESTING`,
256 in unbash 6.0.4),
a sub-field keeps its raw text and has no parts to walk,
so a command nested that deep is neither reported nor named.
That depth takes a command written to reach it.
`parsed` still reports parser success,
because unparsable syntax and unread syntax are different answers.
`hasNotUnderstoodShellSyntax` and `NOT_UNDERSTOOD_SHELL_SYNTAX_BAN_REASON`
give guards the refusal that keeps that answer from becoming an allow.
Bash rejects the reachable unread form itself
(`printf %s ${value;text}` is a bad substitution),
so refusing it costs a rewrite and never a working command.

The adapter consumes the `unbash` 6 syntax tree,
including redirected compounds,
command-wrapper nodes,
declaration assignments,
and parameter operations.
Allocated descriptor variables are reported as `fileDescriptorVariable`,
separately from numeric `fileDescriptor` values.
Nested scripts and their diagnostics come from the parser;
the analyzer does not execute shell expressions or reparse removed legacy fields.

`parseShellReviewStructure` projects the same parser tree for model permission review.
It preserves command and control-flow roles,
quoting,
redirects,
assignments,
and nested execution.
Complete source scripts and source locations stay local.
Literal arguments and quoted here-document bodies remain data.
Runtime expansion values and effects remain unestablished by parsing.
`ShellReviewSyntaxError` rejects incomplete scripts and unsupported parameter operations.
Those expected syntax rejections retain debug diagnostics and their original thrown value.
Unexpected parser failures retain error diagnostics and the original cause.
The caller decides whether rejected syntax belongs to a current proposal or historical data;
historical recovery does not grant execution permission.

See the [AST adapter troubleshooting record](../../../doc/troubleshooting/unbash-5-ast-adapter.md)
for the original failure and verification commands.

## Real-Git mutation guard

`invokesMutatingGitThroughRealGitPath` reports shell source that mutates a repository
without going through the `git` wrapper this repository puts on PATH.

### What counts as the real Git

The executable name and the folder come from `@monochromatic-dev/git-executable-core` rather than being spelled here,
so an install outside `/usr/bin` is still recognized.
A word counts as the real Git only when it carries a path separator
and its last segment matches,
so a document under a directory named `git`
and a differently named binary beside Git stay allowed.
The folder that holds that executable is the one a search-path assignment must name to reach it.

Callers may inject executable names and folders for fixtures.
An injected name is enough to classify a path word;
an injected folder is what a `PATH` assignment is compared against.

### Path words, search paths, and default search paths

Three spellings reach the real binary,
and each one is reported:

- A path word,
  as in `/usr/bin/git commit`.
- A `PATH` assignment on the same command line,
  as in `PATH=/usr/bin:$PATH git commit`,
  `env PATH=/usr/bin git commit`,
  a standalone `PATH=/usr/bin; git commit` statement,
  or `export PATH=/usr/bin; git commit`.
  A record is read in traversal order,
  so an assignment reaches the commands after it and never the ones before it.
  The assignment reaches a nested shell too:
  `PATH=/usr/bin bash -c 'git commit'` is reported.
- A search path the repository cannot install the wrapper into:
  `command -p` (the platform default path),
  `env -i` and `env --ignore-environment` (no environment at all),
  and `env -u PATH` or `env --unset=PATH` (no search path at all).

A search-path decision never reads shell state.
An entry the shell only resolves at run time (`$PATH`,
`~/bin`,
`$(dirname "$0")`) names no readable folder and never matches,
so `PATH=$HOME/.local/bin:$PATH git commit` stays allowed.
The guard also does not look at what a folder contains:
a folder is compared by spelling,
so a directory that happens to hold a copy of Git is reported only when it is the folder the resolver reports.

### Wrappers

Program wrappers are stripped before the subcommand is read,
one entry per program,
for every wrapper layer a command line spells.
Two shapes are tabled,
in `src/program-wrappers-that-own-only-options.ts` and `src/program-wrappers-that-own-leading-words.ts`:

- Wrappers whose words before the program are their own options:
  `NAME=value` prefixes,
  `env` (including `-S` and `--split-string` payloads,
  attached as `-S'...'`/`--split-string=...` or separated),
  `sudo`,
  `doas`,
  `command`,
  `builtin`,
  `exec`,
  `nohup`,
  `setsid`,
  `time`,
  `nice`,
  `ionice`,
  `stdbuf`,
  `xargs`,
  `systemd-run`,
  `watch`,
  `eval`,
  and `busybox`.
- Wrappers that own a positional word before the program,
  which a reader must drop before the program name:
  `timeout` (duration),
  `flock` (lock file),
  `ssh` (host),
  and the two that own a number,
  `taskset` (affinity mask or cpu list) and `chrt` (priority).

A split-string payload carries a command line,
and GNU `env` appends the words after the payload to that command line,
so `env -S'/usr/bin/git' commit` is read as `/usr/bin/git commit`.
`flock -c` carries one whole command string instead,
which is that command and nothing after it.
`eval` and `watch` join the words after their options into one shell source line
instead of taking them as one program and its arguments,
so `eval '/usr/bin/git commit'` and `watch '/usr/bin/git commit'` are read as that command.
`watch -x` and `watch --exec` switch it to running those words as a program
and its arguments,
which is read as those words.
`busybox` names its applet in its first word,
so `busybox sh -c '/usr/bin/git commit'` is read as `sh -c '/usr/bin/git commit'`.
`systemd-run -E NAME=VALUE` and `--setenv=NAME=VALUE` count as assignments
for the command the unit runs,
the way an `env` prefix does.
A nested shell `-c` script string is analyzed too,
from a work list rather than by recursion,
and it inherits the search path its launcher was given.

A wrapper owns one positional number at most,
which is why `taskset 1 cc` reads `cc` as the program
and not as a second mask.

### Programs that run a command named among their arguments

`find` runs a command listed between one of its command options and that option's terminator,
so those words are read as their own command line:
`-exec`,
`-execdir`,
`-ok`,
and `-okdir`,
Each ends at a `;` word.
`-exec` and `-execdir` also end at a `+` word,
but only directly after the `{}` placeholder,
because any other argument may spell `+` as data.
`find . -exec /usr/bin/git commit {} \;` is refused,
and `find . -exec git commit {} \;` reaches the wrapper.

### A program handed to another host

`ssh` joins its arguments into one command line the remote login shell runs,
so that line is read the way a local script string is:
`ssh build-host /usr/bin/git commit` and `ssh build-host 'cd /repo && /usr/bin/git commit -m x'` are refused,
while `ssh build-host git commit` stays allowed,
because the remote search path,
and whether that host installs the wrapper,
is not in the command text.
A path word is therefore the only spelling that proves a wrapper is skipped there,
and a `PATH` assignment before `ssh` is not read as applying to the remote program.

### Read-only subcommands

Read-only subcommands and read-only argument shapes stay allowed in all of those forms:
plain `rev-parse`,
`for-each-ref`,
`log`,
`show`,
`status`,
`ls-remote` and the rest of the read set,
plus `branch`/`tag`/`config`/`symbolic-ref` listing forms and the verb-first read forms of `stash`,
`remote`,
`worktree`,
`reflog`,
`notes`,
`submodule`,
`bisect`,
`bundle`,
`sparse-checkout` and `commit-graph`.
Every other subcommand counts as mutating,
including one this package has never seen,
because only a proven read may skip the wrapper.

### What stays undetected

A Git path known only at run time is not detected,
because the guard reads command text and runs no shell evaluator:

- `bash -c "$CMD commit"` and `sh -c "$GIT commit"`.
- `G=/usr/bin/git; $G commit` and `"$G" commit`.
- `eval "$G commit"` and `$(command -v git) commit`.

A shell script string a shell reads from standard input is not followed:
`bash <<< '/usr/bin/git commit'` and `printf '%s' '/usr/bin/git commit' | bash` run a script the guard never reads.

Programs that run another program but carry no entry here are not followed either:
`su -c '/usr/bin/git commit'`,
`runuser -c '/usr/bin/git commit'`,
`unshare --mount /usr/bin/git commit`,
`nsenter --target 1 /usr/bin/git commit`,
`chroot /mnt /usr/bin/git commit`,
`systemd-cat /usr/bin/git commit`,
`script -c '/usr/bin/git commit'`,
`tmux new-session '/usr/bin/git commit'`,
`docker exec container /usr/bin/git commit`,
`podman run image /usr/bin/git commit`,
and an interpreter that runs a command the guard would have to execute,
such as `python -c` or `node -e`.

A `git` word handed to another host with `ssh` stays allowed,
as the section on that form says.

A short-option cluster whose last letter takes a separate value hides the program:
`ssh -vp 22 build-host /usr/bin/git commit`,
`systemd-run -qu build -- /usr/bin/git commit`,
`watch -tn 1 '/usr/bin/git commit'`,
and `flock -xw 5 /repo.lock /usr/bin/git commit` read that value as a program or as the wrapper's own leading word.
A `find` expression whose operand spells one of those command options
(`find . -name '-exec' -exec /usr/bin/git commit {} \;`) is read as that option too.
A unit property that carries the environment
(`systemd-run --property=Environment=PATH=/usr/bin -- sh -c 'git commit'`) is read for its option only,
never for its property value.

A `sudo` that resets the search path to its own `secure_path` is not detected:
that value lives in the sudoers configuration,
not in the command text.
`local PATH=...` inside a function is not tracked as setting the search path.
`git` reached through a relative path or a symlink whose target is the real binary is read by spelling,
never resolved.

When real-Git resolution fails the guard stays inactive and logs at debug level:
a throwing hook would fail every Bash call.

## Bun test guard

`invokesBunTest` reports shell source that runs Bun's test runner,
which this repository bans because the custom test harness runs tests as a side effect of import,
so `bun test <file>` reports `0 pass / 0 fail` even when every test passed.

### Spellings the ban reads

The subcommand is read after program wrappers are stripped,
with the same wrapper table the real-Git guard uses,
so `env bun test`,
`timeout 10 bun test`,
`nohup bun test`,
`nice bun test`,
and `command bun test` are the same invocation as `bun test`.
A `bun` word carrying a path (`/usr/local/bin/bun test`) is read by its last segment.

Bun global options are read before the subcommand,
and the options whose value is the next word are listed from `bun --help` of Bun 1.4.4,
so `bun --cwd /tmp test` and `bun -c bunfig.toml test` name the test runner.
A `test` word behind a word no listed subcommand owns still counts,
because an option that table does not know may take that word as its value.
`bun run test` and `bun install test` stay allowed.

A wrapper that joins its own arguments into shell source runs that source,
so `eval "bun test"` is refused as well.
A shell's `-c` argument is that shell's script,
so `bash -c 'bun test'` and `env sh -c 'cd x && bun test'` are refused too.

A name lookup runs nothing,
so the wrapper table answers with no program at all for one:
`command -v bun test`,
`command -V bun` and `command -pv bun test` are names to look up rather than a test run,
where `command bun test` and `command -p bun test` still are one.
Every guard that reads the wrapper table gets that answer,
because where a name is found is a fact about the shell rather than about the program a guard watches.

### A command the parser rejects

A command that does not parse is read from its raw words instead of answering "no",
because the visible text is the only evidence such a command carries:
`bun test "unterminated` is refused.
That reader knows quotes,
escapes,
and the characters Bash reads as command separators,
and it reads only the runs of words that begin where a command can begin,
so prose such as `echo "bun test` stays allowed.
It joins a word a line continuation splits (`bun te` then a backslash and a newline then `st`),
reads an ANSI-C quoted word (`$'test'`) as the text it spells,
keeps a `&` that belongs to a redirection (`>&2`,
`&>/dev/null`) inside its word,
and reads the source a second time with quoting ignored when a scan ends inside a quote,
so a `bun test` written below an unclosed quote is refused too.

A here-document body inside such a command is read as command text rather than skipped,
because that reader never follows the redirect declaring the body.
An agent writing a document that quotes the ban,
in a command that also fails to parse for an unrelated reason,
is therefore refused.

### What stays undetected

A spelling this reader never reaches is not refused:
`$(command -v bun) test`,
`su -c 'bun test'` and `script -c 'bun test'` (programs the wrapper table carries no entry for),
a shell script read from standard input (`bash <<< 'bun test'`),
and a command line assembled at run time from variables.

## Process-name wait guard

`waitsOnProcessName` reports shell source whose repeating loop looks a process up by name,
which this repository bans because the Bash tool runs the command inside a wrapper shell
whose command line contains the command text,
so `pgrep --full <pattern>` matches that wrapper and the loop never sees the process exit.
`PROCESS_NAME_WAIT_BAN_REASON` carries the replacements,
which wait on a PID under a bound.

### What the ban reads

Loop membership covers the condition list and the loop body,
so `until ! pgrep -f x; do sleep 1; done` and `while true; do pgrep -f x || break; done` both match,
while `pgrep -af x` on its own stays allowed.
A lookup word is read by its last path segment,
so `/usr/bin/pgrep` and `pg"rep"` are the same lookup as `pgrep`.
A shell's `-c` script string is read as a command line,
so `timeout 60 bash -c 'until ! pgrep -f x; do sleep 1; done'` matches.

### A command the parser rejects

A command that does not parse is read from its raw words instead of answering "no",
because the visible text is the only evidence such a command carries.
The reader reports the runs of words that begin where a command can begin,
named wrapper layers are stripped,
and any `pgrep` or `pidof` standing where a program can stand is refused,
because the loop around that lookup could not be read at all.
`until ! pgrep x; do`,
`env pgrep -f build "unterminated` and
`timeout 60 bash -c 'while pgrep -f x; do sleep 1; done' "unterminated` are refused for that reason.
So is straight-line `pgrep -af build "unterminated`,
which the parsed path allows:
an unparsable command gives the guard no way to tell a loop from a single lookup.
Prose that never reaches a program position stays allowed,
so `printf pgrep pidof "unterminated` and `echo "use pgrep in a while loop` are not refused.
A redirection standing before the lookup or attached to it is read as a redirection,
so it cannot hide the lookup:
`while >/dev/null pgrep -f x; do sleep 1; done "unterminated`,
`while 2>/dev/null pidof x; do sleep 1; done "unterminated` and
`while pgrep</dev/null -f x; do sleep 1; done "unterminated` are refused.
Only the program word hands a script to a shell,
so `printf bash -c pgrep "unterminated` is not refused.
The reader joins a word a line continuation splits,
reads an ANSI-C quoted word as the text it spells,
keeps a `&` that belongs to a redirection inside its word,
and reads the source again with quoting ignored when a scan ends inside a quote,
so `while >&2 pgrep -f x; do sleep 1; done "unterminated`,
`while $'pgrep' -f x; do sleep 1; done "unterminated`,
and a loop written below an unclosed quote are refused.

### What stays undetected or over-refused

The raw reader never follows the redirect that declares a here-document,
so a here-document body is read as command text:
`cat <<EOF` whose body spells `while pgrep x; do sleep 1; done` is refused
even though the body is document text rather than a command.

A lookup spelled through a variable (`while "$LOOKUP" -f x; do sleep 1; done`) is not read,
in a parsed command or an unparsable one.
A shell script read from standard input (`bash <<< 'until ! pgrep x; do sleep 1; done'`) is not followed either.
A command substitution inside quotes is hidden by them in an unparsable command,
so `while test "$(pgrep -f x)"; do sleep 1; done "unterminated` is not refused,
though a parsed command reads it,
because the parser hands back the commands inside a substitution.

A parsed command is read by its own program word and by shell `-c` script strings only,
so a wrapper or a command string in front of the lookup is not followed there:
`while sudo pgrep -f x; do sleep 1; done`,
`while env pgrep -f x; do sleep 1; done`,
`while timeout 5 pgrep -f x; do sleep 1; done`,
`eval "while pgrep -f x; do sleep 1; done"`
and `find . -exec pgrep -f x \;` stay allowed.
The unparsable path does strip those wrapper layers,
so the same spellings are refused
after a parse error.


## Literal deletion path guard

`findLiteralRmPaths` reports the deletion commands whose targets are not written out,
which this repository bans:
a path spelled through a variable,
a substitution,
or an arithmetic expression can widen when that value is unset or empty,
while the command text still looks narrow.
The rule is about spelling rather than effect,
so `rm --recursive ~/temp/agent/scratch` names one path and stays allowed.

The rule covers `rm`,
`rmdir`,
`unlink`,
`shred` and `find -delete` by the owner's decision in
[`doc/decision/literal-rm-guard-in-claude-code-and-pi.md`][the-record].
The readers keep the branch's `rm` names;
each program is a predicate of its own inside them.

Each finding carries the command line as written,
the word that broke the rule,
which check fired and why,
and,
for a script file,
the file and the line its command starts on.

### What counts as a deletion

For `rm`,
`rmdir`,
`unlink` and `shred` the program word is the program,
a path ending in it (`/usr/bin/rmdir`,
`./unlink`),
or a backslash-escaped spelling
(`\rm`),
or any of those behind a program wrapper the analyzer already strips
(`sudo`,
`doas`,
`env`,
`command`,
`builtin`,
`exec`,
`nohup`,
`setsid`,
`time`,
`nice`,
`ionice`,
`stdbuf`,
`timeout`,
`flock`,
`systemd-run`,
`taskset`,
`chrt`,
`busybox`).
A different program that takes one of them as a subcommand is not that program:
`git rm`,
`podman rm`,
`docker rm`,
`npm rm`,
`pnpm rm` and `cargo rm` name their own program word,
so they stay allowed.

`find -delete` is a finding whatever its starting points spell,
because the paths that action deletes are never written in the command:
`find ~/temp/agent/x -delete` is refused even though `~/temp/agent/x` is written out.

### What makes a target unacceptable

Three checks fire,
and each finding names the one that did.

A target the shell computes is a finding:
a parameter expansion (`$d`,
`"${d}"`,
`"$HOME/temp"`),
a command substitution (`"$(dirname "$0")/build"`),
a backtick substitution (`` `pwd`/scratch ``),
or an arithmetic expansion (`$((1 + 1))`),
read from the operand's source spelling rather than its parsed value.
Single quotes make a word literal,
so `rm -rf '$d'` is allowed.

A target that collapsed to a broader path is a finding whatever it spells:
`/`,
the account's home folder itself,
a top-level folder (one segment under `/`,
such as `/home`,
`/usr` or `/tmp`),
a path holding `//`,
and a path with a segment `undefined` or `null`.
The home folder is the caller's,
injected as `homeFolder` and defaulting to this process's home,
never a username written into this package.
Literal paths below those shapes stay allowed,
so `rm --recursive ~/temp/agent/scratch` and `rmdir -p ~/temp/agent/x/y` pass.

A deletion whose paths come from outside the command text is a finding whatever its operands spell:
one that `xargs` runs (`tr ' ' '\n' | xargs rm -rf`),
and one that `find -exec`,
`-execdir`,
`-ok` or `-okdir` runs.

### Sources read

The read follows every source the analyzer already reaches:
a shell `-c` string,
the source `eval` or `ssh` joins,
a function body,
the command lines `find` runs,
and a command the parser rejected (read from its raw words,
because the visible text is the only evidence it carries).

One shell-source form is read here that no other guard reads:
every here-document body,
whichever program the redirect feeds,
because a shell may read that body as a script (`bash <<'EOF'`,
`{ cat <<EOF; } > script.sh`).
A body read for its text is read with its delimiter's quoting ignored,
since a quoted delimiter still hands the shell the same script characters.

`findLiteralRmPathsInCommand` also reads the script files a Bash command runs from disk,
relative to that call's working directory:
a shell with a file operand (`bash deploy.sh`,
`busybox sh deploy.sh`,
`fish deploy.fish`,
`pwsh -File cleanup.ps1`),
`source` or `.` with a file,
and a command word carrying a path separator whose file starts with a shell shebang
(`./cleanup` with `#!/bin/bash`,
`./cleanup.fish`,
`./cleanup.ps1`).
It follows the command's own words only,
so a script that runs another script is not followed,
and a file that cannot be read gives no finding and logs at debug level.

The text a change is judged against is read the same way,
by `literalRmPathFindingsAWriteWouldAdd` and `literalRmPathFindingsAnEditWouldAdd`.

### The text a judgement reads is bounded

Both reads a judgement makes of a file take at most 262,144 bytes:
the text a `Write`,
`Edit` or `MultiEdit` call changes,
and each script file a Bash command runs.
That bound is `GUARD_FILE_READ_MAX_BYTES` in `src/guard-file-read.ts`,
and the comment beside it names the measurement that set it.

A file larger than the bound is not read at all,
so nothing in it is judged:
the call goes through,
and the guard writes one warn-level line naming the file,
its size and the bound,
on the hook's own standard error,
which is where a reader who meets the allowed call finds it.
Judging only the part that was read is the shape this bound avoids,
because a shell word split at the bound is not the text the file holds,
and a reader cannot tell a violation the read missed from one the file does not hold.

### A command the parser rejects

A command that does not parse is read from its raw words,
so `rm -rf "$d" "unterminated` is refused.
That reader has no quote information left,
so a single-quoted expansion inside such a command is refused too.

### What stays undetected

A file past the bound is not judged,
so a change to a script that already holds more than 262,144 bytes adds no finding,
and a deletion written into such a file is allowed with that line.
A write that creates a file is judged on the text it leaves,
so the same deletion is still refused in a new script of any size.

A deletion an interpreter performs (`python3 -c`,
`node -e`) is not read either,
nor one a script builds and runs (`sh script.sh` where `script.sh` holds `rm -rf "$d"`
is read only when the command names that file,
and a script it runs in turn is not).

A deletion whose program word is itself computed (`"$RM" -rf x`,
`$TOOL -rf x`) is not read,
because the program word names no known program in the command text.
A shell script read from standard input (`printf '%s' 'rm -rf "$d"' | bash`) is not followed.

Globs and `~` stay allowed by the owner's decision in [the same record][the-record],
so `rm -rf build/*` and `rm -rf ~/temp/scratch` are not refused.

### What is over-refused

A here-document body is read as shell source whatever it feeds,
so a document that quotes `rm -rf "$d"` as text is refused
when the same command also writes it to a file.
A script file the command names is read whatever its extension says
when the command hands it to a shell (`bash notes.txt`),
because the shell reads those bytes as a script.

[the-record]: ../../../doc/decision/literal-rm-guard-in-claude-code-and-pi.md

## Pi dependency trust

PJE:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.
