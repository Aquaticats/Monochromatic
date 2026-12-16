# mise 2026.11.9 appends a task's `-- --help` arguments to its inline `node -e` script, so the task dies in TypeScript instead of receiving them

Note 2026-12-15T18:56:48-05:00:
`toolchain:install`,
including the `[//:toolchain:install]` label in the quoted output,
is now `chromapm:install` (renamed on 2026-12-14 in `f6f0e0ef8b`).

## Symptom

`mise run toolchain:install -- --help` fails before the task reaches its arguments:

```text
[//:toolchain:install] $ const { existsSync, readdirSync, statSync } = await import('node:fs')
[eval]:43
runMpmShadow(['install']) --help
                          ^^^^
SyntaxError [ERR_INVALID_TYPESCRIPT_SYNTAX]: Expected ';', '}' or <eof>
    at parseTypeScript (node:internal/modules/typescript:61:36)
```

The failure needs two of these at once:

- the task's body is an inline command under `shell = "node --input-type=module-typescript -e"`;
- mise appends words to that body.
 With a `usage` spec that happens when the invocation passes `-h` or `--help` after `--`,
 as in `mise run <task> -- --help`;
 a task with no `usage` spec receives every argument that way,
 and `mise run <task> -- foo` on such a body was measured to fail with the same syntax error.

Any other argument to a task with a `usage` spec reaches it as a `usage_*` environment variable
and works.
A shebang or file task receives the same words as argv and works.
Both catalogs are under [Verification](#verification).

Three error variants exist,
and they decide whether the body's work happens first.
`--help` is not valid TypeScript after an expression,
so a body whose last line is an expression fails while node parses the script and nothing runs
(18 of the 22 root tasks in this repository).
`-h` is valid there:
`show() -h` parses as the subtraction `show() - h`,
so the same body runs and then dies.
A body that ends with a block or a statement reaches the pasted word as a name instead,
whichever word it is:

```text
[eval]:131
--help
^^
ReferenceError: help is not defined
```

The variants that reach a name run the body first,
so a `buildAndTest`,
`test` or `fetch:rust-dependencies` invocation with `-- --help`,
or one ending in an expression with `-- -h`,
builds,
runs suites or fetches crates before failing.
See [What does not work](#what-does-not-work) for why the obvious fixes do not close this.

## Root cause

mise documents two different argument paths for a TOML task,
and a usage spec does not always select the first one.
From `docs/tasks/running-tasks.md`:

> - If `run` is an array,
 the arguments go only to its last entry.
> - For an inline command,
 mise appends the arguments to the command,
 quoted for the shell.
> - A shebang script or a file task receives them as script arguments,
 such as `$1` and `$@` in Bash.

([jdx/mise permalink, `docs/tasks/running-tasks.md` lines 164 to 166](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/docs/tasks/running-tasks.md#L164-L166).)

The first path is taken whenever the usage parser is bypassed.
`Task::should_bypass_usage_parser` decides that,
and `-h`/`--help` after `--` bypasses it on purpose:

```text
// src/task/mod.rs:1926-1939
    /// True when mise should not run the usage parser against this task's
    /// args. Either the task opted in via `raw_args = true`, or the user
    /// passed `--help`/`-h` after `--` for an ad-hoc passthrough.
    ///
    /// The `--` separator is the boundary between mise parsing and task
    /// parsing, so task-side help flags remain literal task arguments.
    pub(crate) fn should_bypass_usage_parser(&self) -> bool {
        if self.raw_args {
            return true;
        }
        self.trailing_args
            .iter()
            .any(|a| a == "--help" || a == "-h")
    }
```

([jdx/mise permalink, `src/task/mod.rs` lines 1926 to 1939](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/src/task/mod.rs#L1926-L1939).)

The bypass was introduced for `mise run task -- --help` by
[jdx/mise#9118](https://github.com/jdx/mise/pull/9118) (commit `c4b11b59`,
2026-04-16),
which also added `raw_args = true`.
[jdx/mise#15573](https://github.com/jdx/mise/pull/15573) later taught the **pre-`--`** help check to consult the spec,
and left the post-`--` bypass
as it was.

With the parser bypassed,
`TaskExecutor::get_cmd_program_and_args` appends the words to the script text itself rather than passing argv:

```text
// src/task/task_executor.rs:1953-1962
        // Shared (Unix, and Windows POSIX shells like `bash -c`): append the
        // forwarded args to the command string so they reach an inline `-c` shell
        // as part of the command — the documented behavior for inline TOML
        // scripts — rather than as positional parameters. Passing them as separate
        // argv to `bash -c` on Windows shifted the user's first arg into `$0`.
        // See #9355.
        let mut script = script.to_string();
        if !args.is_empty() {
            script = format!("{script} {}", shell_words::join(args));
        }
```

([jdx/mise permalink, `src/task/task_executor.rs` lines 1953 to 1962](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/src/task/task_executor.rs#L1953-L1962).)

`append_inline_args` states the whole shape once:
with no forwarded words the script comes back unchanged,
and otherwise it is the script,
one space and `shell_words::join(args)`
([jdx/mise permalink, `src/task/task_executor.rs` lines 357 to 372](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/src/task/task_executor.rs#L357-L372)).
`shell_words::join` writes one space between words and none before the first or after the last,
so the text after the marker is empty or a space followed by the words,
with no trailing whitespace of its own.
A last word's own final character therefore reaches the recovery unchanged:
a carriage return,
U+2028,
U+2029,
U+00A0,
U+FEFF,
U+3000,
U+2003,
a vertical tab or a form feed
(measured,
see [Verification](#verification)).

`inline_args_style` decides that appending is a POSIX command text edit on Unix for every inline shell.
On Windows the answer depends on the program:
`cmd.exe` with `/c` or `/k` gets `CmdCommandText`,
another non-POSIX shell program gets `SeparateArgv`,
and a POSIX shell still gets `PosixCommandText`.

```text
// src/task/task_executor.rs:339-355
fn inline_args_style(program: &str, shell_args: &[String]) -> InlineArgsStyle {
    #[cfg(windows)]
    {
        let runs_command = shell_args
            .iter()
            .any(|f| f.eq_ignore_ascii_case("/c") || f.eq_ignore_ascii_case("/k"));
        if crate::path::is_cmd_shell_program(Path::new(program)) && runs_command {
            return InlineArgsStyle::CmdCommandText;
        }
        if !crate::path::is_posix_shell_program(Path::new(program)) {
            return InlineArgsStyle::SeparateArgv;
        }
    }
    #[cfg(not(windows))]
    let _ = (program, shell_args);
    InlineArgsStyle::PosixCommandText
}
```

([jdx/mise permalink, `src/task/task_executor.rs` lines 339 to 355](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/src/task/task_executor.rs#L339-L355).)

So on Unix the last shell argument is `node --input-type=module-typescript -e`'s payload,
and the appended words land inside the evaluated TypeScript.
`node` never sees them as argv:
with `-e`,
`process.argv` is `["/usr/bin/node"]` (measured,
see [Verification](#verification)),
and the eval source is what carries the words.

The repository's own `doc/decision/mise-task-node-invocations.md` recorded an earlier reading,
"A task with a plain `run` and no `usage` spec receives post-`--` arguments from mise appended as a real argv vector,
preserving spaces.
A `usage` spec instead consumes the args into `usage_*` env vars and they do not append."
Its first sentence holds for the default shell and a plain `run = "node <entry>"`,
not for an inline `node -e` body,
where `shell_words::join` appends the words to the script text either way.
Its second holds only while the usage parser runs.
The e2e test that pins the bypass says the opposite for help flags,
and prints the mechanism our reproduction shows:

```sh
# e2e/tasks/test_task_raw_args:36-38
# Bug fix: `-- --help` now bypasses the usage parser even without raw_args.
# Previously the usage crate intercepted --help regardless of `--`.
assert "mise run normal -- --help" "got: --help"
```

([jdx/mise permalink, `e2e/tasks/test_task_raw_args` lines 37 to 38](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/e2e/tasks/test_task_raw_args#L37-L38).)

That is not a regression since 2026.11.9:
the bypass dates from 2026-04-16,
and the append path is older still.
What exposes it here is a task body written in TypeScript,
which mise's inline-command append was never intended to feed.

## Verification

Tested with mise 2026.11.9 (linux-x64,
released 2026-11-17) and node v26.13.1.
Source read at jdx/mise 2026.11.11,
commit `55853bbade5f1194731b4a47d17b4c85b8378066`;
every citation in section `Verification` was loaded in `agent-browser` and shows the quoted text.

Harness,
in a scratch directory of its own:

```toml
# mise.toml
[tasks.probe]
usage = 'arg "[args]" var=#true help="x"'
shell = "node --input-type=module-typescript -e"
run = """
const source = process.execArgv.at(-1) ?? ''
console.log('tail40:', JSON.stringify(source.slice(-40)), 'usage_args:', JSON.stringify(process.env.usage_args))
// mise appends forwarded arguments after this comment
"""
```

The eval source ends at the marker with no forwarded words and at the last word otherwise,
with no trailing newline or space (measured:
`tail40` prints the last forty characters of that source).

Commands that work cleanly:

- `mise run probe`:
 `tail40` ends at the marker,
 `usage_args` is undefined,
 and `process.argv` is `["/usr/bin/node"]`.
- `mise run probe -- alpha 'two words'`:
 node evaluates the script unchanged,
 and `usage_args` is `"alpha 'two words'"`,
 so the words arrive shell-escaped as designed.
- `mise run probe -- --foo` and `mise run probe -- -x`:
 same path,
 `usage_args` is `"--foo"` / `"-x"`.
 Only the two help spellings bypass the parser.
- `mise run probe --help` (without `--`):
 mise answers with its own task help,
 as `docs/tasks/task-configuration.md` lines 230 to 233 describe
  ([permalink](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/docs/tasks/task-configuration.md#L230-L233)).

Commands that fail,
by variant:

- `mise run probe -- --help` where the body's last line is an expression:
  `SyntaxError [ERR_INVALID_TYPESCRIPT_SYNTAX]: Expected ';', '}' or <eof>`,
  with the pasted words visible in node's `[eval]` output,
 for example `show() --help`.
- `mise run probe -- -h` where that last line is a call expression:
  the body runs first,
 printing `[]` on the probe task,
 then `ReferenceError: h is not defined`,
 because `show() -h` parses as the subtraction `show() - h`.
- The same invocation where the body ends with a block or a `;` statement,
  for either word:
  `ReferenceError: help is not defined` or `ReferenceError: h is not defined`,
  printed after the body's own work finished.

Repository-wide catalog,
run with `-- --help` on the branch of this fix,
each task under a preloaded `node:child_process` stub that records calls instead of making them so nothing had effects:
all 22 root tasks that interpolate `vars.parse_usage_args` failed before the workaround (18 with the syntax error,
4 with the reference error),
and after it all 22 recovered `--help` into the argument vector that reaches their program (21 through a
recorded child-process call,
`lint:skills` by naming `--help` as a skill root).
The durable checks live in `package/monorepo-task/core-exec/src/root-task-shared-shapes.unit.test.ts`,
which runs every shell-word shape through real mise against the root's own marker and parser,
including words that end in a line terminator the recovery refuses and words that end in whitespace it returns
unchanged.

The follow-up round carried the marker to the package task files,
which interpolate the same root `[vars]` entries their bodies already use (`vars.dispatch_workspace_node`,
`vars.parse_usage_args`).
Every one of the 31 `vars.parse_usage_args` bodies in 16 `package/*/*/mise.toml` files,
and the root `try` task (a spec with no parser),
was run the same way before and after the marker.
Before it,
30 of the 31 package bodies died while parsing the
pasted words and `lint:parse` died with `ReferenceError: help is not defined` after it had walked the tree;
`try` also reached its own tolerant child call first.
After it,
29 of the 31 hand `--help` to their program through a recorded child-process call,
`check:bundle-imports` (which consumes no arguments) runs to its closing message and exits 0,
and `lint:parse` reports `--help: no such file or directory`,
its own handling of a path argument;
`try` records `mise run --help`.
All 31 package tasks and `try` exited 0 except `lint:parse`,
whose exit 1 is
that missing-path report.

The same shape exists beyond those bodies,
tracked as [issue 6328](https://github.com/Aquaticats/Monochromatic/issues/6328):
60 further package tasks declared a `usage` spec and ran an inline `node -e` body without the shared parser or the
marker,
so the pasted words still landed in their TypeScript,
and every inline `node -e` task with no `usage` spec received every forwarded word the same way.
Five of the 60 were probed with `-- --help` under the same stub:
`upstream-fork/pify:test:mutation`,
`ide/app:test` and `upstream-fork/conf.fuzz:fuzz` fail on the pasted words (`SyntaxError` twice,
`ReferenceError` once),
while `config/tofu:test:hosts-resolver:network` and
`linter/monochromatic-lint-closure:run` fail inside their own bodies first,
which is the worse variant because that work happens before the paste fails.
The count comes from `mise tasks --all --hidden --json`,
filtered to package tasks whose `usage` is non-empty and whose `shell` is the node eval shell.

### Follow-up round on issue 6328, recorded 2026-12-16T03:50:00-05:00

Unapproved and non-final:
a Pi run wrote this note;
the owner has not accepted the change.

Measured on the tree of that round with `mise tasks --all --hidden --json`:
1,793 inline node-eval tasks in 226 task files,
of which 233 ended with the marker before the round and 1,560 did not
(63 with a `usage` spec and no parser,
1,497 with no `usage` spec).
After it all 1,793 end with the marker.

- The root `mise.toml` mends every task whose body is a root template body or a shared `vars` body:
  the 3 dispatcher templates (`lint:types`,
  `lint:oxlint`,
  `format:oxlint`),
  the 9 root own-body tasks,
  the 9 lines `run = "{{vars.fanout}}"`,
  the 5 lines `run = "{{vars.fanout_packages}}"`,
  and the one `run` array entry that is `{{vars.fanout_packages}}`.
  Those 15 single-line lines carry the marker themselves rather than the vars,
  because mise renders a var with only the vars declared above it and the marker is declared below them.
- 71 package task files gained 239 marker lines:
  237 multi-line bodies,
  and the 2 single-line bodies of `package/music-player/design/mise.toml` on their `run` lines.
- The 63 package tasks that declare a `usage` spec and read no shared parser gained a recovery:
  - the 10 whose spec takes `var=#true` words interpolate `vars.parse_usage_args` and read
    `parseUsageArgs(usageArgWords())` instead of splitting the shell-escaped `usage_args` on a space;
  - the 53 whose spec names its arguments interpolate the new shared `vars.print_help_for_forwarded_words`,
    because their `usage_<name>` variables exist only when mise's parser ran,
    and the words arrive only when it did not.
`deepmerge-ts.fuzz:recall:types` also reads its `usage_args` through the parser now.

Probe of 14 tasks through real mise with `-- --help`,
under a preloaded `node:child_process` stub that records calls instead of making them:
before,
13 exited 1 and the one mended control (`upstream-fork/pify:test:unit`) exited 0;
after,
the same 13 exited 0 and the one `{{vars.fanout}}` task met the stub's empty answer to `mise tasks --json`
(`SyntaxError: Unexpected end of JSON input`),
not a pasted word.
With the stub answering that call from the real task list,
a second probe of 8 word shapes left all 8 at exit 0,
the `{{vars.fanout}}` tasks included.
The two `:test:mutation` tasks hand `--help` to the mutation-test CLI as one argument,
as do 6 more forwarded words including a space,
a quote,
a backslash,
a semicolon and `$(...)`;
the 5 named-usage tasks record `mise run <task> --help` and print the task help;
the template and own-body tasks run their body with the word past the marker comment.
The durable checks are in `package/monorepo-task/core-exec/src/root-task-shared-shapes.unit.test.ts`:
three structural checks over every task file (marker ending,
named-usage guard,
no `process.env.usage_args` read) and one real-mise run of the help guard.
The record of that round's runs is not committed;
each check failed when its mend was taken away and passed when it was put back.

Open at that moment:
`doc/decision/mise-task-node-invocations.md` still carries its 2026-11-20 correction saying these package tasks
are affected,
which only a session allowed to edit `doc/decision/` may amend;
and a task that reads no arguments now ignores forwarded words silently,
which is the shape the shared parser already gave `check:bundle-imports`.

### Refusal for a task that takes no words, recorded 2026-12-15T23:36:11-05:00

Unapproved and non-final:
a Pi run wrote this note;
the owner has not accepted the change.

The silent drop above is mended for every inline node-eval task that declares no `usage` spec:
1,499 tasks measured with `mise tasks --all --hidden --json` on this tree,
with `format:oxlint` among them.
A task given words now names the task and the words,
says that it takes none,
runs none of its body and ends with a failure.
A task whose `usage` spec takes or names words,
and the answer to `--help` and `-h` where a help exists,
keep the behavior recorded under
[Follow-up round on issue 6328](#follow-up-round-on-issue-6328-recorded-2026-12-16t035000-0500).

The shared `vars.refuse_forwarded_words_without_usage` block is the check.
It stands as the first line of each affected body instead of a static import near the marker:
the bodies come from root templates,
shared variables and package bodies,
and a reader sees the refusal check at the top of the body and its name in the task file.
The check reads the words mise appended past the marker from `process.execArgv`,
the same source `vars.parse_usage_args` reads,
and throws before the next body line.
It is interpolated into 204 body sections:
27 sections in the root `mise.toml` (the no-usage templates and root own-body tasks)
and 177 sections in 53 `package/*/*/mise.toml` files.
`lint:monochromatic-lint`, the one no-usage body that reads its words,
does not interpolate the check.
A body inheriting a root template gets the check with the template body;
a package task that adds a `usage` spec overrides the body and its own recovery instead.
`root-task-shared-shapes.unit.test.ts` holds every wordless body to the check,
leaves word readers unguarded,
and runs both a root-template task and a package own-body task through real mise,
each with a body that would write a trace file:
no arguments writes the trace and exits 0,
an ordinary word or a parseable line-break word exits non-zero naming the task and the words,
and no trace file appears.

A word carrying a line break whose pasted lines do not parse is refused by node's TypeScript parser before the check runs,
so the check cannot name that word.

## Verified workarounds

### End the body with a marker comment and read the words from node's eval source

This repository's fix.
The last line of the body renders as a comment,
so the appended words are comment text instead of code,
and the parser reads them back from `process.execArgv.at(-1)`,
which holds the whole eval source:

```ts
// [vars].parse_usage_args, abridged; mise.toml in this repository
const forwardedArgumentsMarker = '// mise appends forwarded arguments after this comment'
const forwardedLineBreak = /[\n\r\u2028\u2029]/u
const forwardedArgumentWords = () => {
  const source = process.execArgv.at(-1) ?? ''
  const markerStart = source.indexOf('\n' + forwardedArgumentsMarker)
  if (markerStart === -1) { return '' }
  // Empty or mise's paste: one space plus the words it joined with single spaces.
  const forwarded = source.slice(markerStart + 1 + forwardedArgumentsMarker.length)
  if (forwarded === '') { return '' }
  if (!forwarded.startsWith(' ')) { throw new Error('...the body continues past the marker comment...') }
  const lineBreak = forwarded.search(forwardedLineBreak)
  if (lineBreak !== -1) {
    // A placeholder continues the broken word, so the parser counts that word.
    const position = parseUsageArgs(forwarded.slice(0, lineBreak) + 'x').length
    throw new Error('cannot read the arguments mise pasted into this script: argument ' + position + ' contains a line break ...')
  }
  return forwarded
}
const usageArgWords = () => process.env.usage_args ?? forwardedArgumentWords()
```

Tradeoffs:
every body that reads the words must end with the marker line,
in the root file and in every package task file,
and the whole weight of the workaround sits in one shared variable
that package files interpolate as they already do the other root `[vars]`;
it depends on the body's last line being the marker comment,
because mise appends to the script's end and the rendered script has no newline after that comment (measured in section `End the body with a marker comment and read the words from node's eval source`),
and on `node` exposing its eval source through `process.execArgv`;
it only recovers words,
not the `usage_*` variables a real parse would have set,
so a task whose spec has named arguments reads its own `usage_<name>` first and the recovered words as the fallback;
and a body without the marker silently receives no words,
which is only visible when mise appended some (it then fails as TypeScript,
as before);
and a word that carries a line feed,
a carriage return,
U+2028 or U+2029 anywhere cannot be delivered at all,
because it would end the marker comment early,
so the task refuses and names that word,
the last word included,
instead of running with fewer or other arguments;
and every other character in a word arrives exactly:
a trailing space,
a tab,
U+00A0,
U+FEFF,
U+3000,
U+2003,
a vertical tab and a form feed too.
mise appends nothing after the words,
so the recovery keeps the text as mise wrote it.
Remove it when mise forwards arguments as separate argv to a non-shell interpreter.

Six parser bodies do their work before the refusal,
because the refusal comes from the body's first read of its words:
`mcp`,
`run`,
`run-quick` and `run-debug` in `package/music-player/desktop-app/mise.toml`
(directory creation and a cargo build,
and `run` also copies the desktop file and the binary into the home),
`run` in `package/nested-wayland-session/cli/mise.toml`
(a release cargo build),
and `test:browser` in `package/test-harness/core/mise.toml`
(`mise run prepare:playwright`).
No body calls the recovery before its own first step,
so a task that acts first refuses after that work.
These six were confirmed by reading their bodies,
not by a data-flow proof over every parser body.

### Print the task help for the words that bypassed the parser, on a spec that names its arguments

`vars.print_help_for_forwarded_words` is this repository's recovery for a task whose `usage` spec names its
arguments (`flag "--runs <n>"`,
`arg "<host>"`) rather than taking `var=#true` words.
mise sets those `usage_<name>` variables only while its usage parser runs,
and it appends the words only when it did not,
so a word past the marker means the parser was bypassed:
the entry reads `forwardedArgumentWords()`,
and when it is not empty it prints this task's own help with `mise run <MISE_TASK_NAME> --help` and exits 0 without
running the body.

```ts
// [vars].print_help_for_forwarded_words, abridged; mise.toml in this repository
const forwardedHelpWords = forwardedArgumentWords()
if (forwardedHelpWords !== '') {
  const taskName = process.env.MISE_TASK_NAME ?? ''
  if (taskName === '') { throw new Error('cannot print this task help for the forwarded words' + forwardedHelpWords + ': mise did not set MISE_TASK_NAME') }
  console.error(taskName + ' was given' + forwardedHelpWords + ' after --, which bypasses the usage parser that sets this task usage_<name> variables; printing this task help instead of running with the defaults')
  process.getBuiltinModule('node:child_process').execFileSync('mise', ['run', taskName, '--help'], { stdio: 'inherit' })
  process.exit(0)
}
```

Tradeoffs:
the words do not become the named variables they would have been had the parser run,
so a caller cannot combine a help word with a real value;
the task runs no work at all on a help word,
which is right for `-- --help` and leaves no way to forward an argument named `-h` to a task whose spec names
its arguments;
a spec that takes `var=#true` words does not use this guard,
because those words legitimately reach the wrapped program and `parseUsageArgs(usageArgWords())` recovers them;
and the guard costs one `mise run` child on a help word.
The 53 package tasks that had this shape interpolate it,
and `root-task-shared-shapes.unit.test.ts` holds each such task to it,
or to reading `forwardedArgumentWords` itself,
and runs the guard once through real mise.

### Make the task a file task

`docs/tasks/running-tasks.md` gives file and shebang tasks real argv.
A TOML task can name
a script with `file = "..."` ([`task-configuration.md` lines 116 to 129](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/docs/tasks/task-configuration.md#L116-L129)),
or a `mise-tasks/` file task can carry `#USAGE` lines.
Tradeoffs:
the logic leaves the task file and becomes a script with an extension,
so the repository's inline-script rule
(`SCR` in `AGENTS.md`) forbids it here;
and an inline `run` that starts with `#!` does not help,
because mise writes it to an extensionless temporary file which node then runs as CommonJS without type stripping.

### Ask for help without the separator

`mise run <task> --help` prints mise's own help,
generated from the task's usage spec,
and never appends anything.
Tradeoffs:
that is the task's interface,
not the wrapped program's;
a tool's own `--help` still needs one of the other two routes.

## What does not work

- `raw_args = true`:
 it bypasses the usage parser for every invocation,
 so every argument lands in the script text.
 The issue gets worse,
 not better.
- Ending the body with an unterminated block comment or a quote:
 node reports a syntax error for the unterminated construct,
 which is the same failure with a different message.
- Reading arguments from `process.argv`:
 with `-e` mise passes no argv.
 Measured:
  `process.argv` is `["/usr/bin/node"]` while `process.execArgv` is the eval source.
- An inline `run` that starts with `#!/usr/bin/env -S node --input-type=module-typescript`:
  mise writes it to a temporary file named `script`,
 and `--input-type` applies only to `--eval` and stdin,
 so node treats the file as CommonJS and the repository's typed
  bodies fail with `SyntaxError: Missing initializer in destructuring declaration`.
  Forwarding works,
 the TypeScript does not.
- Any `shell` whose program is a real shell,
 for example `shell = "sh -c 'node ... -e \"$0\"'"`:
 mise still appends to the script text,
 so the words still end up inside the evaluated code,
 and the shell string is no longer portable to Windows.
- Relying on mise's display:
 `mise run --dry-run <task> -- --help` shows the same command
  before and after the workaround,
 because the workaround changes the body,
 not mise's append.
 Only running the task shows the arguments arriving.

## Upstream filing decision

Checked `.out-of-scope/` in this repository first:
it holds entries for bun,
cargo workspace,
Claude Code,
Codex,
JSR,
lightningcss,
low-impact TypeScript formatting,
the module ES monolith,
pi,
terminal-title fork parity tests and TypeScript project references,
and no mise entry,
so mise tracking is not exempt.

Duplicate search,
2026-11-20,
on jdx/mise:
`gh search issues` for `node --input-type`,
`shell = "node -e"`,
`usage_args`,
`appended to the command`,
`raw_args` and `args after --` returned one unrelated hit ([#4379](https://github.com/jdx/mise/issues/4379),
a `run` array
and flag error) and nothing matching.
A positive control (`gh search issues ... 'tasks'`) returned hits,
so the empty results are the search's answer,
not a broken query.
Work in progress:
`gh pr list --state all --search 'task_executor inline args'` and the recent
commit list of `src/task/task_executor.rs` show no change to this path after 2026-11-20.
Prior art read in full:
[#9118](https://github.com/jdx/mise/pull/9118) (adds the bypass),
[#15573](https://github.com/jdx/mise/pull/15573) (spec decides the pre-`--` help check),
[#12277](https://github.com/jdx/mise/pull/12277) (forwards a file task's arguments through a `-c` shell,
a neighbouring bug with a different shape).

The six constraints,
walked explicitly:

1. Is it really upstream's fault?
 Yes as a mechanism,
 not as a mistake:
 mise appends to an inline command by documented design,
 and its own e2e test pins `-- --help` forwarding.
2. Can upstream fix it?
 Yes.
 `InlineArgsStyle::SeparateArgv` already exists for Windows programs that are not POSIX shells,
 and the same decision could cover a non-shell `-e`-style program on Unix.
3. Are they supporting this use case?
 No. Nothing in the docs or tests covers a usage spec
   plus a non-shell interpreter receiving forwarded words as argv,
 and the e2e comment in `test_task_raw_args` states the split as intended ("unlike inline TOML scripts where
   args are appended to the command string",
   [lines 49 to 50](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/e2e/tasks/test_task_raw_args#L49-L50)).
   [`docs/contributing.md` lines 13 to 16](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/docs/contributing.md#L13-L16)
   also says bug reports are only for problems run into while using mise,
 which this one is,
 so a report would not be refused on that ground;
 the missing support is the constraint that fails.
4. Would the repo welcome our contribution?
 For an issue,
 yes,
 with the disclosure line
   [`docs/contributing.md` lines 21 to 26](https://github.com/jdx/mise/blob/55853bbade5f1194731b4a47d17b4c85b8378066/docs/contributing.md#L21-L26)
   requires,
 and not for a pull request:
 the same page says "mise does not accept external pull requests,
 and GitHub does not let anyone outside the maintainer team create one."
5. Will they likely fix it?
 No signal either way:
 no matching issue,
 no recent churn in the path,
 and no stated non-goal.
6. Have we prototyped a minimal fix compatible with their architecture?
 No. Since constraint 3 fails,
 the audit stops before the auto-prototype step;
 a patch could not be contributed as a pull request in any case.

Decision:
do not file as-is,
and keep no draft.
Filing would also put the poster's account
in front of the maintainers over a use case their documentation does not claim to support,
which is the risk this decision avoids;
a future session may revisit if mise ever documents argument forwarding for a non-shell interpreter,
in which case the report would need the reproduction and a maintainer-side patch sketch.

## Related

- `doc/decision/mise-task-node-invocations.md` records the inline-script shapes and now
  carries a correction pointing here.
- `doc/troubleshooting/node-eval-module-detection.md` covers why these bodies spell the
  shell as `node --input-type=module-typescript -e`.
- `doc/troubleshooting/mise-usage-args-inline-node.md` covers the related older symptom,
  a body that reads no arguments at all,
  and now shows this doc's marker shape as its fix.
- [Issue 6328](https://github.com/Aquaticats/Monochromatic/issues/6328) tracked the package tasks
  that pasted forwarded words into their inline bodies;
  this branch gave every inline node-eval body the marker and a recovery to the 63 tasks with a `usage` spec.
