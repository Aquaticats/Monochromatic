# QEMU guest agent 7.6.2 guest-exec hands cmd.exe quotes as `\"`, so `/c` commands misread them

Status:
unapproved and non-final,
written by the round of 2026-12-18,
citing no owner acceptance and no review by another vendor.
Checked by a live ReactOS guest through mvm,
source reads of QEMU 2.9.0,
GLib 2.42.2,
and ReactOS `a9f9b6b`,
and a browser check of every external link below.
Open:
no upstream filing is permitted by this run's brief,
and the source read is upstream QEMU 2.9.0 and GLib 2.42.2,
not the packager's patched sources.

## Symptom

Through the QEMU guest agent 7.6.2 for Windows,
`guest-exec` of `cmd.exe` with `/c` and an argument holding `"` reaches `cmd.exe` with each `"` written as `\"`.
The command interpreter then keeps the backslashes and treats every quotation mark as a delimiter of its own language:
a quoted echo prints `\"two words\"` instead of `two words`,
and `reg add` fails in either of two ways.

A quoted registry key with a value fails with this exact output and status 1:

```text
# guest stdout from guest-exec of cmd.exe /d /c
reg: Invalid system key
```

An unquoted registry key whose `/d` value is quoted and contains a space fails with this exact output and status 1:

```text
# guest stdout from guest-exec of cmd.exe /d /c
reg: Invalid syntax. Type "REG ADD /?" for help.
```

Splitting the command into separate `guest-exec` arguments does not mend it:
`reg add` exits 0 but stores the quotes as literal characters in the value,
so a later `reg query` prints `"two words"` where the caller asked for `two words`.
The surface pattern is any `cmd.exe /c` command line whose words include a double quote:
`echo "two words"`,
`reg add "HKCU\Software\X" ...`,
or `reg add HKCU\Software\X ... /d "two words"`.

## Root cause

### The tested agent is QEMU 2.9.0 with GLib 2.42.2

The package is `qemu-ga-win-7.6.2-2.el7ev` (x64 MSI).
Its `qemu_ga.exe` reports `FileVersion` `7.6.2`
and embeds build paths naming `qemu-2.9.0`,
and its `libglib_2.0_0.dll` reports version `2.42.2`.
Virtio-win's package changelog says "qemu guest agent builds based on qemu 2.9.0"
([`rpm_changelog` at `fe58e15`][virtio-changelog]).
The source read is therefore QEMU tag `v2.9.0`
(commit `359c41abe32638adad503e386969fa428cecff52`) and GLib tag `2.42.2`
(commit `aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73`),
not the current releases.
The current sources still use the same path:
QEMU master's [`qga/commands.c:409-477`][qemu-master-commands] still calls `g_spawn_async_with_pipes`,
and GLib main's [`glib/gspawn-win32.c:250-339`][glib-main-protect] still carries `protect_argv_string`.

### Where guest-exec builds the Windows command line

The brief points at `qga/commands-win32.c`.
That file is not where guest-exec runs in QEMU 2.9.0.
[`qga/Makefile.objs:1-3`][qemu-makefile] builds `commands.o` for every guest agent and adds `commands-win32.o` only for `CONFIG_WIN32`:

```make
# qga/Makefile.objs, QEMU v2.9.0
qga-obj-y = commands.o guest-agent-command-state.o main.o
qga-obj-$(CONFIG_POSIX) += commands-posix.o channel-posix.o
qga-obj-$(CONFIG_WIN32) += commands-win32.o channel-win32.o service-win32.o
```

`qmp_guest_exec` is in the common [`qga/commands.c:382-426`][qemu-commands-exec],
not in `qga/commands-win32.c`.
QEMU's own Windows command-line escaping does exist in [`qga/service-win32.c:42-96`][qemu-service-escape]
as `win_escape_arg`,
writing `\"` for each quote
(`g_string_append(buffer, "\\\"");` at line 69),
but only `ga_install_service` calls it ([`qga/service-win32.c:98-130`][qemu-service-use]).
It is not on the `guest-exec` path.

### Step 1: QEMU turns the QMP argument list into a `char **`

`guest_exec_get_args` in [`qga/commands.c:227-258`][qemu-commands-args] copies `path` and every
`StrList` argument value into a NULL-terminated array,
one pointer per element:

```c
/* qga/commands.c:243-250, QEMU v2.9.0 */
    for (it = entry; it != NULL; it = it->next) {
        args[i++] = it->value;
        pstrcat(str, str_size, it->value);
        if (it->next) {
            pstrcat(str, str_size, " ");
        }
    }
    args[i] = NULL;
```

`qmp_guest_exec` puts `path` first,
appends the caller's `arg` list,
and passes that array to GLib ([`qga/commands.c:403-426`][qemu-commands-call]):

```c
/* qga/commands.c:403-426, QEMU v2.9.0 */
    arglist.value = (char *)path;
    arglist.next = has_arg ? arg : NULL;
...
    argv = guest_exec_get_args(&arglist, true);
    envp = has_env ? guest_exec_get_args(env, false) : NULL;
...
    ret = g_spawn_async_with_pipes(NULL, argv, envp, flags,
            guest_exec_task_setup, NULL, &pid, has_input_data ? &in_fd : NULL,
            has_output ? &out_fd : NULL, has_output ? &err_fd : NULL, &gerr);
```

QEMU does not build a command-line string itself.
The `"` characters in the caller's `/c` argument are still ordinary members of one argv element at this point.

### Step 2: GLib quotes each argv element for the C runtime

On Windows,
GLib 2.42.2 implements `g_spawn_async_with_pipes` in `glib/gspawn-win32.c`.
`do_spawn_with_pipes` calls `protect_argv` ([`glib/gspawn-win32.c:559-570`][glib-spawn-call]),
which calls `protect_argv_string` for every element
([`glib/gspawn-win32.c:183-210`][glib-protect-argv]).
The comment at [`glib/gspawn-win32.c:193-197`][glib-protect-comment] says why it quotes:

```c
/* glib/gspawn-win32.c:193-197, GLib 2.42.2 */
  /* Quote each argv element if necessary, so that it will get
   * reconstructed correctly in the C runtime startup code.  Note that
   * the unquoting algorithm in the C runtime is really weird, and
   * rather different than what Unix shells do. See stdargv.c in the C
   * runtime sources (in the Platform SDK, in src/crt).
```

`protect_argv_string` ([`glib/gspawn-win32.c:129-180`][glib-protect]) wraps an element in `"` when it holds a space or tab,
and inserts `\` before every `"` in the element
([`glib/gspawn-win32.c:159-177`][glib-protect-loop]):

```c
/* glib/gspawn-win32.c:159-177, GLib 2.42.2 */
  while (*p)
    {
      if (*p == '"')
	*q++ = '\\';
...
      *q++ = *p;
      p++;
    }

  if (need_dblquotes)
    *q++ = '"';
```

The helper process repeats the same transformation in its wide-character
`protect_wargv` ([`glib/gspawn-win32-helper.c:87-158`][glib-helper-protect]) and calls `_wspawnvp` with the protected array
([`glib/gspawn-win32-helper.c:368-373`][glib-helper-spawn]).
Thus an argv element `echo "two words"` is handed to the child as the command-line word `"echo \"two words\""`,
and the child's command line has `\"` wherever the caller wrote `"`.

This quoting is correct for the contract GLib targets:
a program whose startup code parses `argv` the `CommandLineToArgvW` way.
ReactOS `reg.exe` is such a program,
and direct `guest-exec` of `reg.exe` with separate arguments receives `two words` intact (section `Verification`).

### Step 3: cmd.exe does not parse its line the C runtime way

`cmd.exe` is a command interpreter,
not a `CommandLineToArgvW` consumer.
ReactOS's `cmd.exe` at commit `a9f9b6b3564265852255ed984eca1db303a785bb` reads the `/c` text in
[`base/shell/cmd/cmd.c:2420-2426`][reactos-cmd-call] through `GetCmdLineCommand`,
then runs its own parser.
`GetCmdLineCommand` ([`base/shell/cmd/cmd.c:2071-2120`][reactos-cmd-get]) strips one leading and one trailing
wrapper quote when the line starts with one,
and otherwise leaves the inner text alone;
the stripping branch is [`base/shell/cmd/cmd.c:2083-2120`][reactos-cmd-strip]:

```c
/* base/shell/cmd/cmd.c:2083-2120, ReactOS a9f9b6b */
    /* Remove leading quote, find final quote */
    if (*ptr == _T('"') &&
        (LastQuote = _tcsrchr(++ptr, _T('"'))) != NULL)
    {
...
        /* The conditions were not met: remove both the
         * leading quote and the last quote */
        _tcscpy(commandline, ptr);
        _tcscpy(&commandline[LastQuote - ptr], LastQuote + 1);
        return;
    }
```

The parser in [`base/shell/cmd/parser.c:274-276`][reactos-parser-toggle] tracks quote state by toggling on each
`"` and never gives `\` an escape meaning:

```c
/* base/shell/cmd/parser.c:274-276, ReactOS a9f9b6b */
    for (Char = ParseChar(); Char && Char != _T('\n'); Char = ParseChar())
    {
        bInQuote ^= (Char == _T('"'));
```

It copies every character,
including `\` and `"`,
into the token
([`base/shell/cmd/parser.c:343`][reactos-parser-copy]).
`StripQuotes` ([`base/shell/cmd/misc.c:480-490`][reactos-misc-strip]) removes `"` only from the
command name before searching for the executable,
not from the rest of the line.
`Execute` builds the child command line as the executable plus `rest`
verbatim ([`base/shell/cmd/cmd.c:434-444`][reactos-cmd-execute])
and calls `CreateProcess` ([`base/shell/cmd/cmd.c:459-460`][reactos-cmd-create]).

So `\"` reaches `reg.exe` unchanged as two characters,
`\` then `"`.
`reg.exe`'s C runtime then reads `\"` as a literal quotation mark rather than a delimiter,
and it splits on spaces that the caller meant to be inside quotes.
With a quoted key the literal quotes become part of `argvW[2]`;
`parse_registry_key` calls `path_get_rootkey` on that text and fails
([`base/applications/cmdutils/reg/reg.c:234-245`][reactos-reg-key],
message `STRING_INVALID_SYSTEM_KEY` in [`base/applications/cmdutils/reg/lang/en-US.rc:147`][reactos-reg-message]).
With an unquoted key the escaped quote no longer opens a quoted token,
so the space in `"two words"` splits it into `"two` and `words"`:
`reg_add` sees a non-switch token and jumps to `invalid`
([`base/applications/cmdutils/reg/add.c:242-243`][reactos-reg-add]
and [`base/applications/cmdutils/reg/add.c:305-308`][reactos-reg-invalid]),
printing `STRING_INVALID_SYNTAX`.
The quoted-key case in [`base/applications/cmdutils/reg/reg.c:324-362`][reactos-reg-wmain]
passes `argvW` straight to `reg_add`,
which is why that literal quote in `argvW[2]` is fatal.

With `echo`,
the same raw `\"` is printed as typed,
which is the simplest visible proof that `cmd.exe` received the backslash.

### The earlier reading to discard

The brief's expectation that `qga/commands-win32.c` builds the Windows command line is wrong for this package.
In QEMU 2.9.0 that file holds Windows-only commands and no `qmp_guest_exec`;
[`qga/Makefile.objs:1-3`][qemu-makefile] and [`qga/commands.c:382-426`][qemu-commands-exec] show
that the command is common,
and [`glib/gspawn-win32.c:129-180`][glib-protect] writes the `\"` sequences.

## Verification

### Version and host

Tested on 2026-12-18 in one ReactOS guest created by mvm:

- ReactOS build `0.4.17-dev-1443-ga9f9b6b`,
  commit `a9f9b6b3564265852255ed984eca1db303a785bb`.
- QEMU guest agent 7.6.2 for Windows,
  package `qemu-ga-win-7.6.2-2.el7ev`,
  x64 (`FileVersion` 7.6.2,
  QEMU 2.9.0 build path,
  GLib 2.42.2).
- Created with `mise run //package/mvm/cli:run -- --backend libvirt create --image reactos ros-box`,
  then run through the same package's exported functions.
- The guest was destroyed through mvm before this record was committed.

### Runnable harness

The harness calls mvm's exported `agentCommand` for raw `guest-exec` and `guest-exec-status`,
then mvm's exported `runGuestCommand` for the command-file path.
Save it as `reproduce-quotes.ts` and run it from `package/mvm/cli`:

```ts
// reproduce-quotes.ts, run from package/mvm/cli with domain mvm-ros-box
import { agentCommand, runGuestCommand } from './src/index.ts';

const dom = 'mvm-ros-box';

async function rawGuestExec(path: string, arg: readonly string[]) {
  const started = await agentCommand({
    domain: dom,
    execute: 'guest-exec',
    parameters: { 'capture-output': true, arg, path },
    timeoutSeconds: 30,
  }) as { pid: number };
  for (let i = 0; i < 200; i++) {
    await new Promise((resolve) => setTimeout(resolve, 250));
    const status = await agentCommand({
      domain: dom,
      execute: 'guest-exec-status',
      parameters: { pid: started.pid },
      timeoutSeconds: 30,
    }) as {
      exited?: boolean; exitcode?: number;
      'out-data'?: string; 'err-data'?: string;
    };
    if (status.exited) {
      return {
        stdout: Buffer.from(status['out-data'] ?? '', 'base64').toString('utf8'),
        stderr: Buffer.from(status['err-data'] ?? '', 'base64').toString('utf8'),
        exitcode: status.exitcode ?? -1,
      };
    }
  }
  throw new Error('guest-exec did not finish');
}

const cases = [
  {
    name: 'quoted key',
    path: 'cmd.exe',
    arg: ['/d', '/c',
      'reg add "HKCU\\Software\\MvmQuoteTest" /v Q /t REG_SZ /d "two words" /f'],
  },
  {
    name: 'unquoted key, quoted value',
    path: 'cmd.exe',
    arg: ['/d', '/c',
      'reg add HKCU\\Software\\MvmQuoteTest /v V /t REG_SZ /d "two words" /f'],
  },
  {
    name: 'echo with quotes',
    path: 'cmd.exe',
    arg: ['/d', '/c', 'echo "two words"'],
  },
  {
    name: 'direct reg.exe',
    path: 'reg.exe',
    arg: ['add', 'HKCU\\Software\\MvmQuoteTest', '/v', 'D', '/t', 'REG_SZ',
      '/d', 'two words', '/f'],
  },
];

for (const c of cases) {
  console.log(c.name, JSON.stringify(await rawGuestExec(c.path, c.arg)));
}

for (const command of [
  'echo "two words" 50%% & exit 3',
  'reg add "HKCU\\Software\\MvmQuoteTest" /v Name /t REG_SZ /d "two words" /f',
  'reg query "HKCU\\Software\\MvmQuoteTest" /v Name',
]) {
  console.log('runGuestCommand', command,
    JSON.stringify(await runGuestCommand({
      command, domain: dom, osFamily: 'reactos', shell: 'cmd.exe',
    })));
}
```

The same checks were also run through the real CLI for the workaround path:

```sh
# run from the repository root
mise run //package/mvm/cli:run -- --backend libvirt exec ros-box -- \
  'echo "two words" 50%% & exit 3'
mise run //package/mvm/cli:run -- --backend libvirt exec ros-box -- \
  'reg add "HKCU\Software\MvmQuoteTest" /v CliKey /t REG_SZ /d "two words" /f'
mise run //package/mvm/cli:run -- --backend libvirt exec ros-box -- \
  'reg query "HKCU\Software\MvmQuoteTest" /v CliKey'
```

### Patterns that work cleanly

- Direct `guest-exec` of `reg.exe` with each argument in its own argv element.
  The command line is quoted for the C runtime,
  which is what `reg.exe` parses:
  `{"path":"reg.exe","arg":["add","HKCU\\Software\\MvmQuoteTest","/v","Direct","/t","REG_SZ","/d","two words","/f"]}`
  returned exit 0 and `reg: The operation completed successfully`;
  the following `reg query` printed `Direct    REG_SZ    two words`.
- `mvm exec` (and `runGuestCommand` for `reactos`),
  which writes a command file and runs it through `cmd.exe /d /c`.
  `echo "two words" 50%% & exit 3` printed `"two words" 50%` and returned status 3.
  `reg add "HKCU\Software\MvmQuoteTest" /v Name /t REG_SZ /d "two words" /f` returned 0,
  and `reg query` printed `Name    REG_SZ    two words`.
- An unquoted `cmd.exe /d /c echo two words` works,
  returning `two words` with status 0.
  It works because the command contains no `"` for GLib to escape.

### Patterns that fail

#### Variant A: quoted key gives `Invalid system key`

```json
{"path":"cmd.exe","arg":["/d","/c","reg add \"HKCU\\Software\\MvmQuoteTest\" /v QuotedKey /t REG_SZ /d \"two words\" /f"]}
{"stdout":"reg: Invalid system key\r\n","stderr":"","exitcode":1}
```

The same command with `/s` also failed with `Invalid system key` and exit 1.
The `/s` switch only affects the leading and trailing quote stripping in `GetCmdLineCommand`;
the internal `\"` sequences remain ([`base/shell/cmd/cmd.c:2084-2120`][reactos-cmd-get]).

#### Variant B: quoted value under an unquoted key gives `Invalid syntax`

```json
{"path":"cmd.exe","arg":["/d","/c","reg add HKCU\\Software\\MvmQuoteTest /v Name /t REG_SZ /d \"two words\" /f"]}
{"stdout":"reg: Invalid syntax. Type \"REG ADD /?\" for help.\r\n","stderr":"","exitcode":1}
```

The exact `HKLM\Software\Microsoft\Windows\CurrentVersion\Run` command with
`/d "C:\mvm\GA76\qemu-ga.exe -v -l C:\mvm\ga.log"` gave the same `Invalid syntax` output and exit 1.

#### Variant C: splitting quotes into their own argv element stores literal quotes

```json
{"path":"cmd.exe","arg":["/d","/c","reg","add","HKCU\\Software\\MvmQuoteTest","/v","Split","/t","REG_SZ","/d","\"two words\"","/f"]}
{"stdout":"reg: The operation completed successfully\r\n","stderr":"","exitcode":0}
{"path":"cmd.exe","arg":["/d","/c","reg","query","HKCU\\Software\\MvmQuoteTest","/v","Split"]}
{"stdout":"\r\nHKEY_CURRENT_USER\\Software\\MvmQuoteTest\r\n    Split    REG_SZ    \"two words\"\r\n\r\n","stderr":"","exitcode":0}
```

Exit status 0 therefore hides the fault;
the value carries the quotes.

#### Visible proof of the escaping

```json
{"path":"cmd.exe","arg":["/d","/c","echo \"two words\""]}
{"stdout":"\\\"two words\\\"\r\n","stderr":"","exitcode":0}
```

The guest's stdout is the literal string `\"two words\"` followed by CRLF.

## Verified workarounds

### A command file run by cmd.exe

mvm's workaround is in `package/mvm/cli/src/reactos-command-file.ts`
and `package/mvm/cli/src/guest-exec.ts`.
`runGuestCommand` sends `osFamily === 'reactos'` to `runReactosCommand`
(`package/mvm/cli/src/guest-exec.ts:148-155`,
`206-261`).
The command is written to a fresh file under `C:\mvm\exec` through the guest
agent's file commands (`reactos-command-file.ts:113-155`),
then run through `cmd.exe /d /c <file>` (`reactos-command-file.ts:173-185`).

The file text is (`reactos-command-file.ts:51-76`):

```text
@echo off
echo mvm-exec-marker-<hex>
call :mvm_command
exit %errorlevel%
:mvm_command
<caller's command lines>
```

The file is read as a batch file,
so `cmd.exe` parses its lines with its own
batch grammar and no `CommandLineToArgvW` quoting is applied to the command text.
The label makes `exit /b` and a last command's status report correctly,
as measured in the design and done in `reactos-command-file.ts:7-11`.
A removal command follows (`reactos-command-file.ts:203-221`).

Tradeoffs,
all visible to callers:

- The command now follows batch-file percent rules:
  `%%` is one literal `%`,
  `%NAME%` expands,
  and `%1` and its kind are the file's own arguments,
  of which it has none (`reactos-command-file.ts:13-14`,
  `package/mvm/cli/README.md:2434-2440`).
- The command must be one line or more of a batch file;
  a caller's shell syntax is interpreted by the batch parser,
  not by an interactive `cmd.exe` prompt.
- Each launch writes a file under `C:\mvm\exec` and needs a second `guest-exec` to delete it.
  If that removal fails,
  the helper logs a warning and leaves the file
  (`guest-exec.ts:245-259`),
  and the guest folder must exist.
- The guest must allow a file write before the command can start;
  a partial write refuses the launch rather than running a truncated command
  (`reactos-command-file.ts:147-152`).

This workaround is verified by the CLI run above and by the unit tests in
`package/mvm/cli/src/reactos-guest-texts.unit.test.ts`.

### Call an argv-style program directly

For a single program whose startup code follows the C runtime rules,
skip `cmd.exe` and hand each argument to `guest-exec` separately.
The direct `reg.exe` case in section `Verification` shows the clean result.
The tradeoff is that this loses every `cmd.exe` feature:
built-ins,
pipes,
redirection,
`&`,
variable expansion,
and `cmd.exe`'s own `/c` syntax.
It solves the quoting fault for a single executable,
not for shell command lines.

## What does not work

- Handing the whole command to `cmd.exe /c` as one `guest-exec` argument.
  GLib wraps and escapes it for the C runtime,
  and `cmd.exe` keeps the `\"`,
  producing `\"two words\"` from `echo` and the `reg` errors above.
- Adding `/s` to `cmd.exe /c`.
  Tested with the quoted key and quoted value;
  it still returned `Invalid system key`,
  because `/s` changes only `GetCmdLineCommand`'s wrapper stripping
  ([`base/shell/cmd/cmd.c:2084-2120`][reactos-cmd-get]),
  not the inner `\"`.
- Passing the command as many `guest-exec` arguments,
  with the quoted value
  as its own element.
  `reg add` exits 0 but stores `"two words"` with literal quote characters in the registry value;
  a query exposes it.
- A bare `cmd.exe /d /c echo two words` is clean only because it contains no `"`,
  so it does not exercise or solve the failure.
- Treating ReactOS's `cmd.exe` parser as the bug to fix.
  The parser deliberately does not implement `CommandLineToArgvW` escaping;
  the tested failure is supplied by QEMU's use of GLib's `protect_argv` on an interpreter command line.
  A caller cannot expect `\"` to mean a quote to `cmd.exe`.

## Upstream filing decision

Nothing was posted.
No repository was created,
public or private,
in any account;
the brief forbids that without the owner's permission,
and this run has none.
The draft under "Draft issue" is kept for a future human filing and marked do not file as-is.

### Exemption and duplicate search

- `.out-of-scope/` was read on 2026-12-18;
  it has no QEMU or Windows command-line quoting entry (the directory holds `bun-install.md`,
  `cargo-workspace.md`,
  `claude-code-upstream-bugs.md`,
  `codeberg.md`,
  `codex-harness.md`,
  `jsr.md`,
  `lightningcss.md`,
  `low-impact-typescript-formatting.md`,
  `module-es-monolith.md`,
  `pi-gpt55-long-context.md`,
  `terminal-title-fork-parity-tests.md`,
  and `typescript-project-references.md`).
- QEMU tracks work items on GitLab,
  not in the GitHub mirror's issue tracker.
  On 2026-12-18 the GitLab API searches `guest-exec cmd.exe`,
  `guest-exec quote`,
  `guest-exec arg quote`,
  `cmd.exe quote`,
  `guest agent windows quote cmd`,
  and `qga quote cmd` returned no matching item.
  `guest-exec` returned three items:
  `#4094` (virtio-gpu heap leak),
  `#2925` (QMP channel blacklist),
  and `#1711` (working directory for `guest-exec` without a shell).
  `guest-exec windows` returned `#4094`,
  unrelated.
  `#1711` and `#2925` were read in full and are not duplicates.
  `gh search issues` and `gh search prs` over the GitHub mirror for
  `guest-exec` and `guest-exec windows quotes` returned no matching item.
- ReactOS Jira was searched through the web for `guest-exec`,
  `cmd.exe quote`,
  and `reg add invalid system key`;
  the top text match was `CORE-8002`,
  "METABUG - cmd.exe Command-line interpreter bugs" (empty description),
  and no item described QEMU guest-exec quote escaping.
  ReactOS tracker results `CORE-3763` and `CORE-4076` were unrelated registry hive records.

### Six constraints

1. **Is it really upstream's fault?**
   Soft yes for QEMU's API and documentation,
   not for GLib and not for ReactOS.
   GLib's `protect_argv_string` does what its contract says:
   encode an argv for the C runtime parser.
   ReactOS's `cmd.exe` implements its own line language.
   QEMU's `guest-exec` accepts a `path` and an argv list and offers no
   raw-command-line path or warning about interpreters such as `cmd.exe`;
   that gap is QEMU's to fix or document.
2. **Can upstream fix it?**
   Yes.
   QEMU could add a raw command-line option,
   document the argv-only contract,
   or handle `cmd.exe` specially;
   none is barred by an architectural limitation.
3. **Are they supporting this use case?**
   Soft yes.
   QEMU builds guest-exec on Windows and users call `cmd.exe /c` with it;
   the source shows the common command path compiled for `CONFIG_WIN32`,
   and no Windows-specific refusal of `cmd.exe` exists.
4. **Would the repo welcome our contribution?**
   No.
   QEMU's [`AGENTS.md:24-31`][qemu-agents-issue] bans AI-written issue descriptions and comments
   and requires a human to create issues and communicate with maintainers;
   [`AGENTS.md:40-54`][qemu-agents-posting] bans automated posting;
   [`docs/devel/llm-usage.rst:53-68`][qemu-llm-policy] says issue descriptions and comments must be written by humans.
   This run cannot truthfully provide a human-authored filing,
   and the brief forbids posting anyway.
5. **Will they likely fix it?**
   No signal either way.
   The tracker searches found no item for this,
   and recent commits to [`qga/commands.c`][qemu-master-commands] concern other changes
   (for example [`0ff7e93152`][qemu-c-0ff7e93152],
   [`28c5d27dd4`][qemu-c-28c5d27dd4],
   [`cec07c79a4`][qemu-c-cec07c79a4],
   [`b665165938`][qemu-c-b665165938],
   [`d6f67b83b8`][qemu-c-d6f67b83b8],
   and [`810f677ab8`][qemu-c-810f677ab8] nothing about `cmd.exe` quoting).
   No documented won't-fix was found.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   Not run.
   Constraint 4 already fails,
   so the auto-prototype trigger does not hold;
   no repository was created and no patch was produced.

### Readiness check

Items are recorded as not run or blocked,
with the reason:

1. Reproduce on the latest release and every other maintained major line:
   not run.
   This run tested only agent 7.6.2 (QEMU 2.9.0,
   GLib 2.42.2).
   Source reads on 2026-12-18 show QEMU master's [`qga/commands.c:409-477`][qemu-master-commands] still calls
   `g_spawn_async_with_pipes` and GLib main's
   [`glib/gspawn-win32.c:250-339`][glib-main-protect] still carries `protect_argv_string`,
   but no live latest-agent Windows guest was run.
2. Prior art in the code path:
   done.
   Tracker and commit searches are recorded under section `Exemption and duplicate search`;
   no matching issue was found.
3. Fit the target's intake:
   read.
   QEMU's [`AGENTS.md:24-31`][qemu-agents-issue],
   [`AGENTS.md:40-54`][qemu-agents-posting],
   and [`docs/devel/llm-usage.rst:53-68`][qemu-llm-policy] were read;
   a human must write and file issues,
   and automated posting is banned.
   Issue-template inspection was not run because constraint 4 already blocks filing.
4. What automation does to a new filing:
   not run;
   no filing is permitted.
5. Re-run searches on the day,
   trust-system search,
   and confirm cited code:
   not run on a filing day because no filing is permitted.
   The searches above were run on 2026-12-18.
6. Run the draft's reproduction exactly as written:
   the harness in section `Verification` was run against guest `ros-box` equivalents on 2026-12-18
   (the guest was named `qemu-ga-gu-a` in the run);
   a separate clean-runner workflow was not run because no reproduction repository may be created.
7. A runnable reproduction repository with CI:
   not run.
   The brief forbids creating any repository in any account;
   the owner's permission is missing.
8. Verdict:
   not ready to file.
   The blocker is QEMU's policy requiring human-written and human-created issues,
   plus this run's lack of permission to create a reproduction repository or post anything.
   Filing is the poster's decision.
   Risk to the poster:
   QEMU's [`AGENTS.md:132-135`][qemu-agents-sanctions] says violations may be
   treated as code-of-conduct violations and may lead to sanctions including a permanent ban.

### Draft issue

**Do not file as-is.**

~~~md
# guest-exec on Windows passes `\"` to cmd.exe for quotes in argv, breaking `/c` command lines

Labels: Guest Agent

## What happens

`guest-exec` of `cmd.exe` with `/c` and an argument holding `"` reaches
`cmd.exe` with each quote as `\"`.
`cmd.exe` then prints `\"two words\"` for `echo "two words"`,
and `reg add` fails with `reg: Invalid system key` when the key is quoted,
or with `reg: Invalid syntax. Type "REG ADD /?" for help.` when an unquoted
key has a quoted value containing a space.

## Reproduction

Run with mvm against a ReactOS, Windows, or any Windows guest with QEMU guest
agent 7.6.2, through the harness in
`doc/troubleshooting/qemu-ga-windows-guest-exec-quotes-arguments-cmd-exe-misreads.md`.
Raw `guest-exec`:

```json
{"path":"cmd.exe","arg":["/d","/c","echo \"two words\""]}
```

returns `\"two words\"` and status 0.
The quoted-key `reg add` returns `Invalid system key` and status 1.
The unquoted-key `reg add` with `/d "two words"` returns `Invalid syntax`
and status 1.

## Root cause

QEMU 2.9.0 [`qga/commands.c:382-426`](https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/commands.c#L382-L426)
builds a `char **` from `path` and `arg`
and calls GLib's `g_spawn_async_with_pipes`.
GLib 2.42.2 [`glib/gspawn-win32.c:129-180`](https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32.c#L129-L180)
quotes each argv element for the C runtime startup parser,
inserting `\` before every `"`.
ReactOS `cmd.exe` uses its own tokenizer
([`base/shell/cmd/parser.c:274-276`](https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/parser.c#L274-L276)
toggles quote state on `"` and treats `\` as an ordinary character),
so `\"` is not an escaped quote to it and reaches `reg.exe` as a backslash
and a quote.

## Suggested fix

Either document that `guest-exec` arguments follow the Windows C runtime
argument convention and that `cmd.exe /c` command lines need a batch file or
another boundary, or add a raw-command-line mode to `guest-exec`.
The tested workaround is a batch file run by `cmd.exe /d /c <file>`,
as used in mvm's `reactos-command-file.ts`.
~~~

## Limits of this reading

- The live runs used one ReactOS build (`0.4.17-dev-1443-ga9f9b6b`),
  one agent package (7.6.2,
  QEMU 2.9.0,
  GLib 2.42.2),
  and one mvm guest on 2026-12-18.
- The source read is upstream QEMU v2.9.0 and GLib 2.42.2,
  not the Fedora package's patched sources;
  the binary's embedded QEMU 2.9.0 build paths and GLib 2.42.2 version string are the evidence tying them together.
- The ReactOS source read is commit `a9f9b6b`,
  the build under test,
  not a later ReactOS revision.
- The conclusion "cmd.exe does not parse CommandLineToArgvW style" rests on
  ReactOS's `cmd.exe` source above and on the guest's observed output,
  not on a source read of Microsoft's `cmd.exe`.

[virtio-changelog]: https://github.com/virtio-win/virtio-win-pkg-scripts/blob/fe58e15cef73d7370e6e999626da1de29fb6760e/data/rpm_changelog#L107-L113
[qemu-makefile]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/Makefile.objs#L1-L3
[qemu-commands-exec]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/commands.c#L382-L426
[qemu-commands-args]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/commands.c#L227-L258
[qemu-commands-call]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/commands.c#L403-L426
[qemu-service-escape]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/service-win32.c#L42-L96
[qemu-service-use]: https://github.com/qemu/qemu/blob/359c41abe32638adad503e386969fa428cecff52/qga/service-win32.c#L98-L130
[qemu-master-commands]: https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/qga/commands.c#L409-L477
[glib-protect]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32.c#L129-L180
[glib-protect-argv]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32.c#L183-L210
[glib-protect-comment]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32.c#L193-L197
[glib-protect-loop]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32.c#L159-L177
[glib-spawn-call]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32.c#L559-L570
[glib-helper-protect]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32-helper.c#L87-L158
[glib-helper-spawn]: https://github.com/GNOME/glib/blob/aea22cb4e5c5cd90f759633dbbd3f5cf0ad6ba73/glib/gspawn-win32-helper.c#L368-L373
[glib-main-protect]: https://github.com/GNOME/glib/blob/9cadaeff3762268b2d177e2184b33cd6c2d8dda4/glib/gspawn-win32.c#L250-L339
[reactos-cmd-call]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L2420-L2426
[reactos-cmd-get]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L2071-L2120
[reactos-cmd-strip]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L2083-L2120
[reactos-cmd-execute]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L434-L444
[reactos-cmd-create]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L459-L460
[reactos-parser-toggle]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/parser.c#L274-L276
[reactos-parser-copy]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/parser.c#L343
[reactos-misc-strip]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/misc.c#L480-L490
[reactos-reg-key]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/cmdutils/reg/reg.c#L234-L245
[reactos-reg-wmain]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/cmdutils/reg/reg.c#L324-L362
[reactos-reg-add]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/cmdutils/reg/add.c#L242-L243
[reactos-reg-invalid]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/cmdutils/reg/add.c#L305-L308
[reactos-reg-message]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/cmdutils/reg/lang/en-US.rc#L147
[qemu-agents-issue]: https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/AGENTS.md#L24-L31
[qemu-agents-posting]: https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/AGENTS.md#L40-L54
[qemu-agents-sanctions]: https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/AGENTS.md#L132-L135
[qemu-llm-policy]: https://github.com/qemu/qemu/blob/fed0d8d56bfb507efe66c757cd0b8e41dac3e61f/docs/devel/llm-usage.rst#L53-L68
[qemu-c-0ff7e93152]: https://github.com/qemu/qemu/commit/0ff7e93152fad84d9848fe86bdba9924326607bc
[qemu-c-28c5d27dd4]: https://github.com/qemu/qemu/commit/28c5d27dd4dc4100a96ff4c9e5871dd23c6b02ec
[qemu-c-cec07c79a4]: https://github.com/qemu/qemu/commit/cec07c79a41827689f9b9ea7be47fd1ae17a1242
[qemu-c-b665165938]: https://github.com/qemu/qemu/commit/b665165938d89c8e1f83f970d3722f507ce87acd
[qemu-c-d6f67b83b8]: https://github.com/qemu/qemu/commit/d6f67b83b81bf49b5c62e77143ed39c020e51830
[qemu-c-810f677ab8]: https://github.com/qemu/qemu/commit/810f677ab86e649d449233b435197552024b016d
