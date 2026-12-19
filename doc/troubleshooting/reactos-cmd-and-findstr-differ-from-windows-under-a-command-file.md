# ReactOS 0.4.17-dev-1443-ga9f9b6b cmd /c file.cmd returns 0 for exit /b 7 and findstr rejects /c

## Symptom

`mvm exec` on a ReactOS guest writes the command into a `.cmd` file under
`C:\mvm\exec` and runs it with `cmd.exe /d /c <file>`
(`package/mvm/cli/src/reactos-command-file.ts:169-185` and
`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md:195-199`).
Two ReactOS command-line tools differed from Windows in ways that broke that command path:

- A command file ending with `exit /b 7` ran through `cmd.exe /d /c C:\mvm\cm\direct-exit-b.cmd` returned status **0**.
  The file was:

  ```bat
  @echo off
  exit /b 7
  ```

  A command file ending with `exit 5` returned **5**,
  and a successful `echo` file returned **0**.
  With mvm's label wrapper,
  the same build returned status **7** for `exit /b 7`,
  **9** for `cmd.exe /d /c exit 9`,
  **5** for `exit 5`,
  **0** for a successful command,
  **1** for a command that does not exist,
  and **1** for a `findstr` that found nothing.
- `findstr /C:"[fonts]" C:\ReactOS\win.ini` and `findstr /c:"[fonts]" C:\ReactOS\win.ini` printed its usage and exited
  **2**:

  ```text
  FINDSTR: Prints all lines of a file that contain a string.

    FIND [ /C ] [ /I ] [ /N ] [ /V ] "string" [ file... ]
      /C  Count the number of lines that contain string
      /I  Ignore case
      /N  Number the displayed lines, starting at 1
      /V  Print lines that do not contain the string
  ```

  `/c:fonts` without quotes failed the same way.
  `findstr fonts C:\ReactOS\win.ini` and `findstr "[fonts]" C:\ReactOS\win.ini` both found `[fonts]` and exited **0**.
  `find "[fonts]" C:\ReactOS\win.ini` also found `[fonts]` and exited **0**.

Both faults were seen on build `0.4.17-dev-1443-ga9f9b6b` of ReactOS,
commit `a9f9b6b3564265852255ed984eca1db303a785bb`
(x64-msvc-win-dbg nightly build),
on 2026-12-18.

## Root cause

### cmd stores exit /b's code in nErrorLevel, then returns 0 from the batch

A `cmd.exe /d /c <file>` run enters the single-command path in `base/shell/cmd/cmd.c`.
`_tmain` parses the line and passes the result of `ParseCommandLine` to `cmd_exit`
([cmd-main][]):

```c
// reactos/base/shell/cmd/cmd.c:2424-2445 at a9f9b6b
        /* Do the /C or /K command */
        GetCmdLineCommand(commandline, &pCmdLine[2], bAlwaysStrip);
        nExitCode = ParseCommandLine(commandline);
        if (fSingleCommand == 1)
        {
            // nErrorLevel = nExitCode;
            bExit = TRUE;
        }
        fSingleCommand = 0;
    }
    if (!bExit)
    {
        /* Call prompt routine */
        nExitCode = ProcessInput();
    }

    /* Do the cleanup */
    Cleanup();
    cmd_free(lpOriginalEnvironment);

    cmd_exit(nExitCode);
    return nExitCode;
}
```

`ParseCommandLine` returns the value from `ExecuteCommand`
([cmd-parseline][]):

```c
// reactos/base/shell/cmd/cmd.c:636-650 at a9f9b6b
INT ParseCommandLine(LPTSTR cmd)
{
    INT Ret = 0;
    PARSED_COMMAND *Cmd;

    Cmd = ParseCommand(cmd);
    if (!Cmd)
    {
        /* Return an adequate error code */
        return (!bParseError ? 0 : 1);
    }

    Ret = ExecuteCommand(Cmd);
    FreeCommand(Cmd);
    return Ret;
}
```

`Execute` sees the `.cmd` extension,
calls `Batch`,
and returns its value
([cmd-execute][]):

```c
// reactos/base/shell/cmd/cmd.c:416-426 at a9f9b6b
    /* check if this is a .BAT or .CMD file */
    dot = _tcsrchr (szFullName, _T('.'));
    if (dot && (!_tcsicmp (dot, _T(".bat")) || !_tcsicmp (dot, _T(".cmd"))))
    {
        while (*rest == _T(' '))
            rest++;

        *FirstEnd = _T('\0');
        TRACE ("[BATCH: %s %s]\n", debugstr_aw(szFullName), debugstr_aw(rest));
        dwExitCode = Batch(szFullName, first, rest, Cmd);
    }
```

Inside `Batch`,
each command's return value is assigned to `ret`;
at end of file `ReadBatchLine` calls `ExitBatch`;
and `Batch` returns that last command's return value (`ret`) rather than the global `nErrorLevel`
([cmd-batch-loop][],
[cmd-batch-eof][]):

```c
// reactos/base/shell/cmd/batch.c:447-475 at a9f9b6b
    while (bc == &new && !bExit)
    {
        Cmd = ParseCommand(NULL);
        if (!Cmd)
        {
            if (!bParseError)
                continue;

            /* Echo the pre-parsed batch file line on error */
            if (bEcho && !bDisableBatchEcho)
            {
                if (!bIgnoreEcho)
                    ConOutChar(_T('\n'));
                PrintPrompt();
                ConOutPuts(ParseLine);
                ConOutChar(_T('\n'));
            }
            /* Stop all execution */
            ExitAllBatches();
            ret = 1;
            break;
        }

        /* JPP 19980807 */
        /* Echo the command and execute it */
        bc->current = Cmd;
        ret = ExecuteCommandWithEcho(Cmd);
        FreeCommand(Cmd);
    }
```

```c
// reactos/base/shell/cmd/batch.c:496-498 at a9f9b6b
    /* Always return the last command's return code */
    TRACE("Batch: returns %d\n", ret);
    return ret;
```

```c
// reactos/base/shell/cmd/batch.c:569-575 at a9f9b6b
    if (!BatchGetString(textline, ARRAYSIZE(textline) - 1))
    {
        TRACE("ReadBatchLine(): Reached EOF!\n");
        /* End of file */
        ExitBatch();
        return NULL;
    }
```

`CommandExit` handles `/B` by jumping to `:EOF` when a batch context exists,
then parses the optional exit code into `nErrorLevel`,
and returns `nErrorLevel` only when `bExit` is true
([cmd-exit][]):

```c
// reactos/base/shell/cmd/internal.c:632-688 at a9f9b6b
    if (_tcsnicmp(param, _T("/B"), 2) == 0)
    {
        param += 2;

        /*
         * If a current batch file is running, exit it,
         * otherwise exit this command interpreter instance.
         */
        if (bc)
        {
            /* Windows' CMD compatibility: Use GOTO :EOF */
            TCHAR EofLabel[] = _T(":EOF");
            cmd_goto(EofLabel);
        }
        else
        {
            bExit = TRUE;
        }
    }
    else
    {
        /* Exit this command interpreter instance */
        bExit = TRUE;
    }

    /* Search for an optional exit code */
    while (_istspace(*param))
        ++param;

    /* Set the errorlevel to the exit code */
    if (_istdigit(*param))
    {
        nErrorLevel = _ttoi(param);
        // if (fSingleCommand == 1) return nErrorLevel;
    }

    return (bExit ? nErrorLevel : 0);
}
```

`cmd_goto` for `:EOF` only moves the batch cursor to the end of the file and
marks the current compound command stopped,
returning 0 without setting `bExit` ([cmd-goto][]):

```c
// reactos/base/shell/cmd/goto.c:83-94 at a9f9b6b
    /* Support jumping to the end of the file, only if extensions are enabled */
    if (bEnableExtensions &&
        (_tcsnicmp(param, _T(":EOF"), 4) == 0) &&
        (!param[4] || _istspace(param[4])))
    {
        /* Position at the end of the batch file */
        bc->mempos = bc->memsize;

        /* Do not process any more parts of a compound command */
        bc->current = NULL;
        return 0;
    }
```

So on the file ending with `exit /b 7`:

1. `CommandExit` sets `nErrorLevel` to 7 but returns `0`,
   because `bExit` is still false.
2. `Batch` stores that `0` in `ret`.
3. The loop reaches EOF,
   `ReadBatchLine` calls `ExitBatch`,
   and `Batch` returns `ret`,
   which is `0`.
4. `Execute` returns `0`,
   `ParseCommandLine` returns `0`,
   and `cmd_exit` exits `cmd.exe` with `0`.

Plain `exit 5` follows a different branch in `CommandExit`:
it sets `bExit = TRUE`,
so `CommandExit` returns `5`;
`Batch` stores `5` in `ret`
and returns `5`.
That is why `exit 5` propagated while `exit /b 7` did not.

mvm's wrapper avoids both effects.
`reactosCommandFileText` emits `call :mvm_command`,
then `exit %errorlevel%`,
then the label
(`package/mvm/cli/src/reactos-command-file.ts:51-76`):

```bat
@echo off
echo <marker>
call :mvm_command
exit %errorlevel%
:mvm_command
<command lines>
```

`CALL :label` is the subroutine branch of `cmd_call`.
It calls `Batch` and keeps the existing `nErrorLevel` when `Batch` returns 0
([cmd-call][]):

```c
// reactos/base/shell/cmd/call.c:192-211 at a9f9b6b
    /* "CALL :label args ..." - Call a subroutine of the current batch file, only if extensions are enabled */
    if (bEnableExtensions && (*first == _T(':')))
    {
        INT ret;

        /* A batch context must be present */
        if (!bc)
        {
            ConErrResPuts(STRING_ERROR_CALL_BAD_LABEL);
            FreeCommand(Cmd);
            return (nErrorLevel = 1);
        }

        ret = Batch(bc->BatchFilePath, first, param, NULL);
        nErrorLevel = (ret != 0 ? ret : nErrorLevel);
    }
    else
    {
        nErrorLevel = DoCommand(first, param, NULL);
    }
```

A label containing `exit /b 7` leaves `nErrorLevel == 7` inside the label context and returns 0 to `cmd_call`;
`cmd_call` keeps 7.
The label context
then ends at EOF,
and the top-level wrapper runs `exit %errorlevel%`,
which expands to `exit 7`.
The non-label branch of `cmd_call` assigns `DoCommand(...)` directly to `nErrorLevel`,
so calling an external batch file with `cmd.exe /d /c call <file>` returned 0 in the live run.

### findstr never implements the /c: option and falls through to usage

In `base/applications/findstr/findstr.c`,
the command-line loop tests only the second character of each option,
and the `case 'c'` and `case 'C'` entries are commented out ([findstr-parser][]):

```c
// reactos/base/applications/findstr/findstr.c:160-175 at a9f9b6b
  /* Scan the command line */
  while ((--argc) && (needle == NULL))
    {
      if (*(opt = *++argv) == '/')
        {
          switch (opt[1])
	    {
	      case 'b':
	      case 'B':		/* Matches pattern if at the beginning of a line */
	        at_start = 1;
	        break;

	      //case 'c':
	      //case 'C':		/* Literal? */
	      //  literal_search = 1;
	      //  break;
```

`/c:` therefore reaches `default`,
which calls `usage()` and exits 2
([findstr-default][]):

```c
// reactos/base/applications/findstr/findstr.c:217-220 at a9f9b6b
	      default:
	        usage ();
	        exit (2);		/* syntax error .. return error 2 */
	        break;
```

The usage resource is inherited from `find` wording and describes `/C` as a line count,
not as `findstr`'s literal-string option
([findstr-usage][]):

```text
// reactos/base/applications/findstr/lang/en-US.rc:5-10 at a9f9b6b
    IDS_USAGE "FINDSTR: Prints all lines of a file that contain a string.\n\n\
  FIND [ /C ] [ /I ] [ /N ] [ /V ] ""string"" [ file... ]\n\
    /C  Count the number of lines that contain string\n\
    /I  Ignore case\n\
    /N  Number the displayed lines, starting at 1\n\
    /V  Print lines that do not contain the string"
```

When an argument does not begin with `/`,
it becomes `needle` directly
([findstr-needle][]):

```c
// reactos/base/applications/findstr/findstr.c:222-232 at a9f9b6b
      else
        {
          /* Get the string */
	  if (needle == NULL)
	    {
              /* Assign the string to find */
              needle = *argv;
	    }
	}
    }
```

`find_str` then searches with `strstr` for that literal substring
([findstr-strstr][]):

```c
// reactos/base/applications/findstr/findstr.c:90-107 at a9f9b6b
      /* Locate the substring */

      /* strstr() returns a pointer to the first occurrence in the
       string of the substring */
      c = strstr (temp_str, sz);

      if ( ((invert_search) ? (c == NULL) : (c != NULL)) )
	{
	  if (!count_lines)
	    {
	      if (number_output)
		printf ("%ld:", line_number);

	      /* Print the line of text */
	      puts (this_line);
	    }

	  total_lines++;
	} /* long if */
```

That explains why `findstr fonts ...` and `findstr "[fonts]" ...` worked:
the search argument is taken as a plain needle and matched by `strstr`.
The command also prints a `---------------- win.ini` header and uses `count_lines`,
`invert_search`,
`ignore_case`,
`number_output` and `only_fname` in this path;
the other parsed flags are not used by `find_str`.

Uncommenting only the `case 'c'` block would not implement `/c:`.
The loop would set `literal_search = 1` and break,
but it does not consume the `:"[fonts]"` tail of the same argument as the needle.
The loop would then treat the next argument (`C:\ReactOS\win.ini`) as `needle` and,
with no file arguments left,
search standard input.
`findstr_c.patch` attached to jira [CORE-15767][jira-15767] parses the colon for this reason.
The [closing comment on PR 1447][pr-1447-comment] also records that mapping
`/c` to `count_lines` confuses `find /C` with `findstr /C:`.

## Verification

Version under test:
ReactOS `0.4.17-dev-1443-ga9f9b6b`,
commit `a9f9b6b3564265852255ed984eca1db303a785bb`,
x64-msvc-win-dbg build reported by `ver` as:

```text
ReactOS Command Line Interpreter
Version 0.4.17-amd64-dev 20261212-0.4.17-dev-1443-ga9f9b6b
Running on: ReactOS [Version 5.2.3790] Service Pack 2
```

Run on 2026-12-18 in libvirt guest `reactos-cm-a`,
created and destroyed by this run.
Test command files were copied with `mise run //package/mvm/cli:run -- --backend libvirt push` and executed with
`mise run //package/mvm/cli:run -- --backend libvirt exec`.

### Harness

Create the two files in a ReactOS guest:

```bat
@echo off
exit /b 7
```

```bat
@echo off
exit 5
```

Run these commands in the guest (inside a `cmd` line,
or through `mvm exec`):

```bat
cmd.exe /d /c C:\mvm\cm\direct-exit-b.cmd
cmd.exe /d /c C:\mvm\cm\direct-exit.cmd
cmd.exe /d /c C:\mvm\cm\direct-ok.cmd
cmd.exe /d /c call C:\mvm\cm\direct-exit-b.cmd
findstr /C:"[fonts]" C:\ReactOS\win.ini
findstr /c:"[fonts]" C:\ReactOS\win.ini
findstr /c:fonts C:\ReactOS\win.ini
findstr fonts C:\ReactOS\win.ini
findstr "[fonts]" C:\ReactOS\win.ini
find "[fonts]" C:\ReactOS\win.ini
```

Direct `mvm exec` invocations used one quoted word after `--`,
for example:

```sh
# local shell
mise run //package/mvm/cli:run -- --backend libvirt exec reactos-cm-a -- \
  'cmd.exe /d /c C:\mvm\cm\direct-exit-b.cmd'
```

### Catalogs

Working cleanly on the same build:

- `cmd.exe /d /c C:\mvm\cm\direct-exit.cmd` (file ends with `exit 5`):
  status **5**.
- `cmd.exe /d /c C:\mvm\cm\direct-ok.cmd` (file echoes `direct-ok`):
  status **0** and printed `direct-ok`.
- `cmd.exe /d /c C:\mvm\cm\label-exit-b.cmd` (mvm's label wrapper around `exit /b 7`):
  status **7**.
- `mvm exec ... -- 'exit /b 7'`:
  status **7**;
  `mvm exec ... -- 'exit 5'`:
  status **5**;
  `mvm exec ... -- 'cmd.exe /d /c exit 9'`:
  status **9**;
  `mvm exec ... -- findstr definitely_not_present C:\ReactOS\win.ini`:
  status **1**;
  `mvm exec ... -- mvmcmnosuchcommand`:
  status **1**.
- `findstr fonts C:\ReactOS\win.ini`:
  status **0**,
  printed `---------------- win.ini` and `[fonts]`.
- `findstr "[fonts]" C:\ReactOS\win.ini`:
  status **0**,
  printed `---------------- win.ini` and `[fonts]`.
- `find "[fonts]" C:\ReactOS\win.ini`:
  status **0**,
  printed `---------- C:\REACTOS\WIN.INI` and `[fonts]`.

Failing on the same build:

- `cmd.exe /d /c C:\mvm\cm\direct-exit-b.cmd` (file ends with `exit /b 7`):
  status **0** instead of **7**.
- `cmd.exe /d /c call C:\mvm\cm\direct-exit-b.cmd`:
  status **0** instead of **7**.
- `findstr /C:"[fonts]" C:\ReactOS\win.ini`:
  status **2** and the usage text quoted in section `Symptom`.
- `findstr /c:"[fonts]" C:\ReactOS\win.ini`:
  status **2** and the same usage text.
- `findstr /c:fonts C:\ReactOS\win.ini`:
  status **2** and the same usage text.

Current `master` of `reactos/reactos` at `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21` (2026-12-18) has the same source
lines in `base/applications/findstr/findstr.c`,
`base/shell/cmd/internal.c`,
`base/shell/cmd/batch.c` and `base/shell/cmd/call.c` as `a9f9b6b`.

### Patched cmd.exe prototype (2026-12-19)

A minimal patch was built from ReactOS source at `a9f9b6b` with RosBE-Unix 2.2.1
(GCC 8.4.0 amd64,
CMake Debug),
building only the `cmd` target and its dependencies.
The diff is [the patch beside this record](reactos-cmd-and-findstr-differ-from-windows-under-a-command-file.patch);
`git apply --check` accepted it on a clean checkout at `a9f9b6b`:

```diff
-    return (bExit ? nErrorLevel : 0);
+    /* An explicit /B code is the batch command's return value too. */
+    return ((bExit || _istdigit(*param)) ? nErrorLevel : 0);
```

The unpatched GCC build and the patched build were pushed into libvirt guest
`reactos-cmd-exit-b-report-1-c` of the same nightly build,
under `C:\rcv2\orig\cmd.exe` and `C:\rcv2\patched\cmd.exe`.
The stock nightly `C:\ReactOS\system32\cmd.exe` was also run.
The command files were:

```bat
@echo off
exit /b 7
```

```bat
@echo off
exit 5
```

```bat
@echo off
nosuchprogram_xyz
```

and a file ending with `echo direct-ok`.
Each was run as `<folder>\cmd.exe /d /c <file>` through `mvm exec`;
the guest was created and destroyed by this run.

Statuses before and after the patch:

- Stock nightly `cmd.exe /d /c ... direct-exit-b.cmd`:
  **0** (expected 7);
  `... direct-exit.cmd`:
  **5**;
  `... direct-fail.cmd`:
  **1**;
  `... direct-ok.cmd`:
  **0**;
  `... direct-exit-b.cmd` through `call`:
  **0** (expected 7).
- Unpatched GCC build under `C:\rcv2\orig\cmd.exe`:
  same statuses as stock,
  **0** for direct and `call` `exit /b 7`.
- Patched GCC build under `C:\rcv2\patched\cmd.exe`:
  **7** for direct `exit /b 7` and `call`,
  **5** for `exit 5`,
  **1** for the missing command,
  **0** for the echo file.

Inputs changed by the patch and comparison with Windows and Wine:
[Windows's `exit` documentation][windows-exit] says that with `/b` the `ERRORLEVEL` environment variable is set to that number and the batch script exits;
[Wine's `WCMD_exit`][wine-exit] sets `errorlevel = rc` and ends the batch at EOF
(the `/c` path returns that `errorlevel`).
The patch changes only explicit `exit /b <number>` inside a batch context:
it returns `nErrorLevel` instead of 0.
An argumentless `exit /b` follows the unchanged branch and still returns 0;
Wine's `wcstol` of an empty parameter likewise gives 0.
Plain `exit 5`,
a missing command and echo are unchanged.

## Verified workarounds

### cmd: run the command inside a called label and exit with `%errorlevel%`

This is the workaround mvm uses in `package/mvm/cli/src/reactos-command-file.ts:51-76`.
The file text is:

```bat
@echo off
echo <marker>
call :mvm_command
exit %errorlevel%
:mvm_command
<command lines>
```

The command runs in the label context.
`exit /b N` sets `nErrorLevel` and ends the label through `GOTO :EOF`;
`cmd_call` keeps that `nErrorLevel`
because its return value was 0;
the wrapper then runs a plain `exit N`,
which sets `bExit` and returns N to `cmd.exe` and the guest agent.
Measured statuses on build `0.4.17-dev-1443-ga9f9b6b`:
7 for `exit /b 7`,
9 for a last command that exited 9,
5 for `exit 5`,
0 for a successful command,
and 1 for a missing command and for a `findstr` with no match.

Tradeoff:
the command is text of a batch file,
not a parsed command argv,
so a literal percent sign must be written as `%%`,
and `%1` and its kind refer to the wrapper file's arguments,
which are none.
`exit /b` ends the label subroutine rather than the outer command interpreter,
and plain `exit` ends `cmd.exe` at once.

The wrapper is verified for the statuses listed in section `Verification`,
including `label-exit-b.cmd`,
and by the unit test in `package/mvm/cli/src/reactos-guest-texts.unit.test.ts` that checks the generated text.

### cmd: use plain exit N when the batch file does not need to return

A command file ending with plain `exit 5` returned 5 through `cmd.exe /d /c <file>`.
Tradeoff:
plain `exit` terminates the whole `cmd.exe` instance with that code,
so a batch file that another batch file calls cannot use it to return to its caller.
In mvm's wrapper,
a caller's `exit 5` still returns 5 because the wrapper's label runs in the same `cmd.exe` process.

### findstr: omit /c: and pass one quoted or bare string

On this build:

```bat
findstr "[fonts]" C:\ReactOS\win.ini
findstr fonts C:\ReactOS\win.ini
find "[fonts]" C:\ReactOS\win.ini
```

each returned status 0 and printed `[fonts]`.
Tradeoff:
ReactOS's `findstr` currently matches the needle with `strstr`,
and `/r`,
`/b`,
`/e` and `/x` are parsed but not used by `find_str`;
this workaround relies on that literal-substring behavior.
On Windows,
`findstr "a b" file` means either word while `findstr /c:"a b" file` means the whole literal phrase,
so dropping `/c:` is not portable to Windows when the pattern contains spaces or metacharacters.
`find` is a separate command with its own syntax and output.

## What does not work

- Running the command file directly as `cmd.exe /d /c <file>` when the file ends with `exit /b 7`:
  returns 0 on this build.
- Wrapping an external batch file in `cmd.exe /d /c call <file>`:
  returned 0 on this build because `cmd_call`'s non-label branch assigns the
  result of `DoCommand` (0 from `Batch`) back to `nErrorLevel`
  (`base/shell/cmd/call.c:208-211`).
- `findstr /C:` uppercase,
  `/c:` lowercase,
  with or without quotes around the string:
  all fall through the option switch to `usage(); exit(2)`.
- Uncommenting only the commented `case 'c'`/`case 'C'` block in `findstr.c` lines 172-175:
  it sets `literal_search = 1` but never reads the `:string` tail as the needle.
  The next argument becomes `needle` and the file search is lost;
  this is a source-reading result,
  not a built patch.
- PR 1447's approach of setting `count_lines = 1` for `/c`:
  reviewers rejected it because `findstr /c` is a literal search string,
  unlike `find /c` counting lines ([PR 1447 closing comment][pr-1447-comment]).
  The larger `findstr_c.patch` attached to [CORE-15767][jira-15767] was
  not merged and was not built or verified by this run.

## Upstream filing decision

On 2026-12-19 the owner chose the option "Prepare the strongest" in the question tool,
whose text was:

> I pick the drafts that pass the most checks (ReactOS accepts clearly labelled AI help) and prepare each with a public reproduction for you to review and post yourself.
> Pro:
> the bugs reach maintainers.
> Con:
> your time,
> and your account is the one seen.

That option authorized preparing one report with a public reproduction for the owner to review and post,
including creating the public reproduction repository in the owner's GitHub account.
This run posted nothing to Jira or GitHub issues;
the owner posts the report.
On 2026-12-19 the owner answered "I will post it (Recommended)" for the cmd draft in the question tool,
after a summary that quoted its opening text,
its checks before posting and the risk to the poster;
the owner posts it.

The cmd report below is prepared for posting.
The findstr `/c:` defect is left out of this filing:
its six-constraint check still fails constraint 6 because no prototype was built for it,
so its record is not as strong as the cmd report's.
The earlier findstr comment draft stays marked do not file as-is.

The risk to a poster is real:
ReactOS requires disclosure for AI-generated issue text and says contributions that ignore its communication rules may
be closed without review;
a public filing also exposes the poster's account to maintainers and any trust system.
Filing is the poster's decision.

### Check `.out-of-scope/`

`.out-of-scope/` was checked on 2026-12-18.
It has entries for tools and tool families such as Bun,
Cargo,
Codeberg,
JSR,
Lightning CSS,
Pi and TypeScript,
but none names ReactOS,
Jira,
`cmd` or `findstr`.
No exemption applies.

### Duplicate search and work in progress

Searches run on 2026-12-18:

- Jira JQL `project = CORE AND text ~ "exit /b"` returned four issues:
  CORE-10495,
  CORE-13672,
  CORE-14326 and CORE-12597.
  [CORE-10495][jira-10495] (fixed) covers `call test.bat` and `%errorlevel%`;
  [CORE-13672][jira-13672] (fixed) covers command separators and `exit` errorlevel.
  Neither covers `cmd /c file.cmd` losing an explicit `exit /b N` in the current source.
  [CORE-8002][jira-8002] is the open `cmd.exe` metabug.
  No issue matched `cmd /c file.cmd` returning 0 for `exit /b 7`.
- Jira JQL for `findstr` and `/c` returned ten issues,
  including [CORE-15767][jira-15767],
  "findstr ignores piped text".
  It reports `systeminfo | findstr /C:"OS Version"` printing help and exiting instead of searching,
  calls the documented switches unimplemented,
  and carries attachments `findstr_c.patch` and `findstr_changes.txt`.
  It is unresolved,
  selected for development,
  and updated 2023-01-26.
  That is the duplicate
  for the `findstr /c:` defect;
  no new issue is drafted for it.
- GitHub PR search on `reactos/reactos` for `findstr` found PR 1447,
  `"/c" option not working for findstr command`,
  closed unmerged on 2019-08-15.
  The [closing comment][pr-1447-comment] states that `/c` is
  literal search and the PR's `count_lines` mapping is wrong.
  No open PR
  or branch matched the findstr defect.
- GitHub PR searches for `exit /b`,
  `cmd errorlevel`,
  `errorlevel`,
  `batch exit`,
  `cmd /c`,
  `exit code batch` and `cmd exit` found no PR changing this `cmd /c` batch status path.
- Commit history read with `gh api` for `base/applications/findstr/findstr.c` and `base/shell/cmd/internal.c`:
  the newest commits on these files are formatting or the 2020 `cmd` errorlevel work;
  no newer fix is in progress.
- Trust or blocklist search over the repository tree at
  `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21` found only the unrelated `boot/freeldr/freeldr/lib/cache/blocklist.c`,
  no VOUCH or contributor trust list.

### Re-run of duplicate, work-in-progress and trust searches (2026-12-19)

On 2026-12-19 the Jira REST search `project = CORE AND text ~ "exit /b"` returned 27 issues,
inspected by key and summary;
including CORE-10495,
CORE-13672,
CORE-14326,
CORE-12597 and the open CORE-8002 metabug.
None reports `cmd /c file.cmd` losing an explicit `exit /b N`.
The Jira search `project = CORE AND (summary ~ "cmd" OR text ~ "cmd /c") AND text ~ "errorlevel"` returned six issues:
CORE-13974,
CORE-10495,
CORE-5622,
CORE-14261,
CORE-13672 and CORE-1038;
none covers this batch status path.

GitHub PR searches on `reactos/reactos` on 2026-12-19 used the queries `exit /b`,
`cmd errorlevel`,
`errorlevel`,
`batch exit`,
`cmd /c`,
`exit code batch` and `cmd exit`,
and `gh pr list --state all --search` for `internal.c`,
`cmd.c`,
`batch.c`,
`errorlevel`,
`cmd exit` and `exit /b`;
no open or merged PR changes this `cmd /c` batch exit-status path.
Open PRs touching `base/shell/cmd` were PR 9832 (`[CMD] Tidy up docs`) and unrelated PR 9723.
`gh api` for commits on `base/shell/cmd/internal.c` showed newest work in 2020,
and CORE-15767 remains the duplicate for the findstr `/c:` defect.
`gh search code 'VOUCHED' --owner reactos` returned nothing,
and no contributor trust or blocklist file was found in the repository tree.
The cited lines on `master` at `d352c31cca05c4118b97ecdc21f75fcd6d7cbe21`
were re-read on 2026-12-19 and match `a9f9b6b`.

### The 6-constraint check

#### `cmd /c file.cmd` returns 0 for `exit /b 7`

1. Is it really upstream's fault?
   Yes.
   `CommandExit` stores the explicit code in `nErrorLevel` and returns 0 when `/B` is used in a batch context;
   `Batch` then returns the last command's return value rather than `nErrorLevel`.
   This is a behavior defect,
   not wording.
2. Can upstream fix it?
   Yes.
   It is a small code path in `base/shell/cmd/internal.c` and `base/shell/cmd/batch.c`;
   nothing in the architecture makes `exit /b N` unable to reach the batch result.
3. Are they supporting this use case?
   Yes.
   ReactOS's `cmd.exe` targets Windows batch compatibility,
   and related errorlevel defects CORE-10495
   and CORE-13672 were fixed.
4. Would the repo welcome our contribution?
   Yes with disclosure for a Jira issue:
   [CONTRIBUTING.md][policy-ai] permits clearly labeled
   AI-generated issue text in a quote block or `<details>` section,
   but its PR template says descriptions must be written by the contributor,
   not an AI tool,
   and its AI rule says PR descriptions and commit messages must be written by the contributor.
5. Will they likely fix it?
   Plausible.
   Related `cmd` errorlevel issues were fixed,
   no issue or PR covers this exact path,
   and no maintainer has declined it;
   tracker and commit history show no recent work in progress on `internal.c`.
6. Have we prototyped a minimal fix compatible with their architecture?
   Yes.
   The one-line patch in [the patch beside this record](reactos-cmd-and-findstr-differ-from-windows-under-a-command-file.patch)
   was built from `a9f9b6b` as a GCC amd64 `cmd.exe` and tested in a guest of the nightly build on 2026-12-19:
   patched `cmd.exe` returned 7 for direct and `call` `exit /b 7`,
   5 for `exit 5`,
   1 for a missing command and 0 for an echo file (section `Patched cmd.exe prototype (2026-12-19)`).
   `git apply --check` accepted the patch on a clean checkout at `a9f9b6b`.

#### `findstr /c:` is rejected

1. Is it really upstream's fault?
   Yes.
   The `case 'c'`/`case 'C'` option handling is commented out in `findstr.c`,
   and the fallback prints usage
   and exits 2.
   The usage text is also stale `find` text.
2. Can upstream fix it?
   Yes.
   It needs option parsing for the `:string` tail
   as well as the missing case;
   the attached `findstr_c.patch` shows a possible approach.
   No architectural limit blocks it.
3. Are they supporting this use case?
   Yes.
   `findstr /c:string` is documented Windows syntax,
   and CORE-15767 itself reports the same command shape.
4. Would the repo welcome our contribution?
   Yes with disclosure for a Jira comment on [CORE-15767][jira-15767],
   under the same [CONTRIBUTING.md AI rule][policy-ai];
   a PR description would have to be written by the contributor.
5. Will they likely fix it?
   Plausible but uncertain.
   CORE-15767 is selected
   for development and has an unmerged patch from 2019;
   the last activity was 2023-01-26,
   and no current PR or maintainer claim is active.
6. Have we prototyped a minimal fix compatible with their architecture?
   No.
   The existing attachment `findstr_c.patch` is not this run's work and was not built;
   the commented case alone is insufficient.
   No prototype was compiled or tested.
   This is why the findstr defect is not prepared for posting in this filing.

### Final text to post for the cmd defect (2026-12-19)

The fenced text below is ready for the owner to post on ReactOS Jira after the checks listed outside it.
The short message at the start of `Description` is left as a marked placeholder:
the owner writes it in their own words,
and the facts it must carry are listed after this fence.
Everything else in the description is AI-written and sits inside one `{quote}` block whose first line labels it AI-generated,
as [CONTRIBUTING.md][policy-ai] requires of AI text in an issue.
The text is Jira wiki markup,
because ReactOS Jira renders that and not Markdown:
CORE-20869 and CORE-15767 use `{code}` and `{{...}}`,
and CORE-10495 shows a single line break rendered as a forced break.
So each paragraph is one line,
code is `{{...}}`,
and blocks are `{noformat}`,
which needs no language support from the tracker's code plugin.
`pandoc` 3.11 converted the Markdown draft (`--from=gfm --to=jira --wrap=none`),
and its Jira reader parsed the result back as one quote holding the lists and code blocks;
Jira's own renderer was not run.
The summary names only machine checks (CI run links,
guest run of the compiled prototype,
source trace);
it does not claim the poster verified them.

The reproduction workflow uses QEMU 11.1.4 in an Arch Linux container with TCG for the x64 nightly job
and KVM for the `0.4.16-release` i386 job.
TCG avoids the unrelated `IoCreateFile` assertion recorded in
[the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md);
an earlier TCG run on the hosted runner's QEMU 10.2.1 timed out before first logon,
so the workflow builds QEMU 11.1.4 in the container.

~~~text
Title: cmd: cmd /c file.cmd returns 0 when the batch file ends with exit /b 7
Project: Core ReactOS
Issue type: Bug
Component/s: Shell
Module: cmd
Labels: none

Description:
\[OWNER MESSAGE PLACEHOLDER: write your own short message here in your own words. It must carry: on ReactOS {{0.4.17-dev-1443-ga9f9b6b}} and on the {{0.4.16}} release, {{cmd.exe /d /c <file>}} returns status 0 instead of 7 when the batch file ends with {{exit /b 7}}; the public reproduction is [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction] .\]

{quote}
*AI-generated report* (prepared with an AI coding assistant; machine-checked by the linked CI runs, the guest run of the compiled prototype, and the source trace below)

Tested build: ReactOS {{0.4.17-dev-1443-ga9f9b6b}}, commit {{a9f9b6b3564265852255ed984eca1db303a785bb}}, {{reactos-bootcd-0.4.17-dev-1443-ga9f9b6b-x64-msvc-win-dbg}} (archive SHA-256: {{40fb3edf4d69ee9723c1faab3bb288a98367a77f8a73076966a086646c0871c7}}).

Reproduction: [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction]

The public workflow pins that archive by SHA-256, boots the x64 nightly under QEMU 11.1.4 TCG in an Arch Linux container (the 0.4.16 i386 release job stays on KVM), installs ReactOS unattended, runs the command files with {{cmd.exe /d /c <file>}}, and fails on the step that asserts the expected status. Two red runs on that asserting step, with both the nightly job and the release job red on it: [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50498668907] on repository commit {{18fd044d3a3d4336a5db2ebb80590dd9439edee2}} and [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50499295123] on repository commit {{6a3e30c020a4010973af51f7d1f4f37f5cdd43c9}} (the workflow file is identical at both commits):

* Nightly job: [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50498668907] and [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50499295123]
* Release job, ReactOS {{0.4.16-release}} i386 ({{ReactOS-0.4.16-i386.zip}}, SHA-256 {{e5851510cf5b79ef51a76b8155dd5ef7faca1155f44d0a1d41c35b77ece4ce2a}}): the same two runs, [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50498668907] and [https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50499295123]

Minimal command file:

{noformat}
@echo off
exit /b 7
{noformat}
Run with:

{noformat}
cmd.exe /d /c C:\path\to\EXITB.CMD
cmd.exe /d /c call C:\path\to\EXITB.CMD
{noformat}
Expected status of both: 7. Observed status on both builds: 0. The user-visible effect is that a caller relying on an explicit {{exit /b N}} status through {{cmd.exe /d /c}} reads 0 instead of N (mvm's guest command path met this with {{exit /b 7}}). On the same build, controls behaved as expected: a file ending with {{exit 5}} returned 5, a file whose last command does not exist returned 1, and an echo file returned 0. Other {{exit /b}} numbers and interactive {{cmd}} sessions were not tested, and no wider failure was seen in these runs.

Source trace:

* {{base/shell/cmd/internal.c}} lines 632-688 [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/internal.c#L632-L688] {{CommandExit}} handles {{/B}} in a batch context by calling {{cmd_goto(":EOF")}}, then parses the optional code into {{nErrorLevel}}, and returns {{(bExit ? nErrorLevel : 0)}}. With {{/B}}, {{bExit}} stays false, so it returns 0.
* {{base/shell/cmd/goto.c}} lines 83-94 [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/goto.c#L83-L94] {{GOTO :EOF}} sets {{bc->mempos = bc->memsize}} and returns 0 without setting {{bExit}}.
* {{base/shell/cmd/batch.c}} lines 445-499 and 569-575 [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/batch.c#L445-L499] [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/batch.c#L569-L575] {{Batch}} stores {{ret = ExecuteCommandWithEcho(Cmd)}} and returns that {{ret}}; at EOF {{ReadBatchLine}} calls {{ExitBatch()}} and {{Batch}} returns the 0 from {{exit /b 7}}.
* {{base/shell/cmd/cmd.c}} lines 416-426, 636-650 and 2420-2445 [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L416-L426] [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L636-L650] [https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L2420-L2445] {{Execute}} returns {{Batch}}'s value, {{ParseCommandLine}} returns it, and {{\_tmain}} passes it to {{cmd_exit}}.
* The same lines are present on ReactOS {{master}} at {{d352c31cca05c4118b97ecdc21f75fcd6d7cbe21}} (checked 2026-12-19).

Prototype fix: A minimal patch built from the same source commit and tested in a libvirt guest of the nightly build changed {{base/shell/cmd/internal.c}} line 688:

{noformat}
-    return (bExit ? nErrorLevel : 0);
+    /* An explicit /B code is the batch command's return value too. */
+    return ((bExit || _istdigit(*param)) ? nErrorLevel : 0);
{noformat}
The patched {{cmd.exe}} returned 7 for {{cmd.exe /d /c <file>}} and {{cmd.exe /d /c call <file>}} when the file ended with {{exit /b 7}}; {{exit 5}} still returned 5, a missing command returned 1, and an echo file returned 0. An unpatched GCC build of the same source returned 0 for both {{exit /b 7}} cases, like the stock nightly. Windows documents that {{/b}} sets {{ERRORLEVEL}} to the given number and leaves the batch script; Wine's {{WCMD_exit}} sets {{errorlevel = rc}} and ends the batch at EOF. An argumentless {{exit /b}} takes the unchanged branch and still returns 0; Wine's {{wcstol}} of an empty parameter also gives 0.

Suggested fix: Make {{exit /b}} return an explicit code from a batch context, for example by returning {{nErrorLevel}} when a digit was given in {{CommandExit}} in {{base/shell/cmd/internal.c}}, and add a {{modules/rostests}} cmd test that runs a batch file ending with {{exit /b 7}} under {{cmd /c}} and checks the process exit code.

No duplicate issue or open pull request matching this path was found in the Jira and GitHub searches run on 2026-12-19; related CORE-10495 and CORE-13672 are resolved and cover different command errorlevel paths.
{quote}
~~~

Checks the owner should do before posting:
- Read the public reproduction repository,
  its README and its AI disclosure,
  and check the two red runs on the step `Assert: cmd.exe /d /c file.cmd returns exit /b 7`.
- Review the source trace,
  the patch beside this record,
  and the guest statuses in section `Patched cmd.exe prototype (2026-12-19)`;
  optionally re-run the reproduction workflow.
- Fill the `[OWNER MESSAGE PLACEHOLDER]` with their own short message carrying the facts named there,
  keep the AI-written text inside the `{quote}` block,
  switch Jira's editor to its preview to see the text rendered before posting,
  and check Jira's Project,
  Issue type,
  Component/s and Module fields (Labels none).
- Check ReactOS's live CONTRIBUTING.md on the day of posting,
  and write any pull request description and commit messages themselves;
  CONTRIBUTING.md:84 forbids AI-written PR descriptions
  and commit messages,
  and CONTRIBUTING.md:66-67 requires the author's full legal name on code commits.
  No PR description or commit message is drafted here.

### Draft additive comment on CORE-15767 for the findstr defect: do not file as-is

This is an additive comment draft on the existing duplicate [CORE-15767][jira-15767],
not a new issue.
It is marked do not file as-is
because no prototype was built,
this run has no owner permission to post,
and ReactOS requires AI-generated issue text to be labeled and placed
in a quote block or `<details>` with a human message.

~~~md
Still present on ReactOS 0.4.17-dev-1443-ga9f9b6b (commit a9f9b6b3564265852255ed984eca1db303a785bb), and current master d352c31cca05c4118b97ecdc21f75fcd6d7cbe21 has the same code.

On the tested build:
`findstr /C:"[fonts]" C:\ReactOS\win.ini`, `findstr /c:"[fonts]" C:\ReactOS\win.ini` and `findstr /c:fonts C:\ReactOS\win.ini` all print the FINDSTR/FIND usage text and exit 2. `findstr "[fonts]" C:\ReactOS\win.ini` and `find "[fonts]" C:\ReactOS\win.ini` both find `[fonts]` and exit 0.

Source trace at a9f9b6b:
- `findstr.c` lines 160-175: the option loop switches on `opt[1]`, and `case 'c'`/`case 'C'` is commented out. https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L160-L175
- `findstr.c` lines 217-220: unknown options call `usage(); exit(2);`. https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L217-L220
- `findstr.c` lines 222-232: non-option arguments become `needle`; `find_str` uses `strstr` at lines 90-107, which is why removing `/c:` works for the tested literal patterns. https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L222-L232 https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L90-L107
- `lang/en-US.rc` lines 5-10: the usage text still says `FIND [ /C ]` and describes `/C` as counting lines. https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/lang/en-US.rc#L5-L10

Note that uncommenting only the `case 'c'` block would set `literal_search = 1` but would not consume the `:string` tail as `needle`; the next argument would become `needle` and the file path would be lost. The attached `findstr_c.patch`'s colon parsing addresses that. `findstr "[fonts]" file` works as a workaround on this build, but it relies on ReactOS's current literal `strstr` behavior.
~~~

### Readiness check

Recorded on 2026-12-19 against ReactOS `0.4.17-dev-1443-ga9f9b6b` (commit `a9f9b6b`) and current `master`
`d352c31cca05c4118b97ecdc21f75fcd6d7cbe21`:

1. Latest release and other maintained lines (2026-12-19):
   the GitHub release list was read;
   newest is [`0.4.16-release`][reactos-0-4-16] (2026-08-29),
   whose asset is `ReactOS-0.4.16-i386.zip`,
   then `0.4.15-release` (2025-03-21).
   The reproduction ran on nightly `0.4.17-dev-1443-ga9f9b6b` x64 debug and on `0.4.16-release` i386;
   both reproduced the bug in runs
   [50498668907](https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50498668907)
   and
   [50499295123](https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50499295123).
   `0.4.15` and older lines were not run;
   no maintained older line is listed on the release page.
   Current `master` source matches the tested build in the four cited files.
2. Prior art (2026-12-19):
   [CORE-15767][jira-15767],
   [CORE-10495][jira-10495],
   [CORE-13672][jira-13672],
   [CORE-8002][jira-8002] and PR 1447 plus its comments were read;
   the duplicate,
   work-in-progress and trust searches were re-run as recorded in
   section `Re-run of duplicate, work-in-progress and trust searches (2026-12-19)`.
   CORE-15767's attached patch was read for scope,
   not built.
3. Intake (2026-12-19):
   GitHub issues are disabled on `reactos/reactos`;
   Jira is the tracker.
   The [GitHub PR template][pr-template] repeats the human-written description rule;
   [CONTRIBUTING.md][policy-ai] requires AI-generated issue text to be labeled in a quote block or `<details>` section,
   and says PR descriptions and commit messages must be written by the contributor;
   [CONTRIBUTING.md][policy-ai] lines 66-67 also require the author's full legal name on code commits.
   Jira custom fields observed on existing issues include Project,
   Issue type,
   Component/s and Module.
   The final text below carries a marked owner-message placeholder and one `{quote}` block,
   in Jira wiki markup,
   whose first line labels the AI-generated text;
   no PR description or commit message is drafted.
4. Automation (2026-12-19):
   [`.github/workflows/stale.yml`][policy-stale] sets `days-before-issue-stale: -1` and `days-before-issue-close: -1`,
   so it warns and closes PRs only;
   `.github/labeler.yml` labels PRs by changed files;
   no issue triage bot was found in the repository workflows.
   Jira automation was not inspected.
5. Duplicate,
   work-in-progress and trust-system searches (2026-12-19):
   re-run with the queries and results in section
   `Re-run of duplicate, work-in-progress and trust searches (2026-12-19)`;
   no duplicate of the cmd report,
   no open fix,
   and no VOUCH or contributor trust list was found.
6. Draft reproduction run as written (2026-12-19):
   the workflow in the public repository ran twice with the final workflow:
   [run 50498668907](https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50498668907)
   on repository commit `18fd044d3a3d4336a5db2ebb80590dd9439edee2` and
   [run 50499295123](https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50499295123)
   on repository commit `6a3e30c020a4010973af51f7d1f4f37f5cdd43c9`
   (the workflow file is identical at both commits).
   In both runs both jobs passed setup and control steps and failed on the asserting step,
   `direct-exit-b=0` and `call-exit-b=0` while the controls were `direct-exit=5`,
   `direct-fail=1` and `direct-ok=0`.
   The x64 nightly job ran under QEMU 11.1.4 TCG and the i386 release job under KVM;
   the logged runners were AMD EPYC 9V74 for both jobs in run 50498668907,
   and AMD EPYC 7763 for the nightly job and Intel Xeon 6973P-C for the release job in run 50499295123.
   No job stopped at the unrelated `IoCreateFile` assertion,
   including the nightly job on the EPYC 7763,
   which is the runner model that stopped under KVM in
   [the nested-AMD-KVM record](reactos-x64-debug-boot-stops-in-iocreatefile-paged-code-on-nested-amd-kvm.md).
   An earlier run of the workflow with the hosted runner's QEMU 10.2.1 TCG,
   [run 50496235541](https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction/actions/runs/50496235541),
   timed out waiting for first logon in the nightly job,
   so the workflow was moved to QEMU 11.1.4 in the Arch Linux container.
   The prototype guest run in section `Patched cmd.exe prototype (2026-12-19)` produced the before and after statuses.
7. Runnable reproduction repository with a CI workflow (2026-12-19):
   created private on 2026-12-19T06:42:27Z as
   <https://github.com/Aquaticat/reactos-cmd-exit-b-returns-zero-reproduction>;
   every file,
   commit message,
   and commit author name and email was read before the visibility change;
   it holds only fresh scripts and reproduction files,
   no local path,
   no account name beyond the owner's,
   no token,
   and every commit uses `Aquaticat <66041952+Aquaticat@users.noreply.github.com>`;
   made public on 2026-12-19T11:56:12Z.
   Later commit `18fd044d3a3d4336a5db2ebb80590dd9439edee2`
   moved the x64 nightly job to TCG in the QEMU 11.1.4 Arch container,
   logged `lscpu` and loaded KVM modules in every job,
   and added the `Dockerfile`;
   commit `6a3e30c020a4010973af51f7d1f4f37f5cdd43c9` added the QEMU version note to the README.
   Every changed file,
   commit message,
   and author was read before each push on 2026-12-19,
   and neither commit adds a binary.
8. Verdict (2026-12-19):
   all six constraints hold,
   the reproduction ran on the latest release line and the nightly under TCG without the unrelated KVM assertion,
   and two runs are red on the asserting step;
   recommendation to file the cmd report,
   with the risk to the poster written next to it below.
   Nothing was posted;
   filing is the poster's decision.

### Risk to the poster (2026-12-19)

ReactOS requires disclosure for AI-generated issue text and says contributions that
ignore its communication rules may be closed without review;
the proposed text labels the AI-written details in a `{quote}` block and leaves the short outer message to the owner.
A public filing exposes the poster's account to maintainers,
and any trust or blocklist system,
though the 2026-12-19 search found none in the repository tree.
The public reproduction repository carries the poster's account name.
Filing is the poster's decision;
the recommendation above names this risk.

## Status

Unapproved and non-final:
a Pi run wrote this on 2026-12-18T22:34:40-05:00 and updated it on 2026-12-19T09:39:23-05:00,
and its report cites no owner acceptance.
The owner chose "Prepare the strongest" in the question tool on 2026-12-19,
which authorized preparing the cmd report and the public reproduction repository;
it did not authorize posting.
What is done:
this record documents the two ReactOS 0.4.17-dev-1443-ga9f9b6b command line differences met by mvm,
traces both to ReactOS source,
records live guest reproductions,
mvm's verified cmd wrapper,
the findstr workaround,
the patched `cmd.exe` prototype,
the public reproduction with two red TCG CI runs on both lines,
and the upstream-filing audit.
What is checked:
ReactOS build `0.4.17-dev-1443-ga9f9b6b` (commit `a9f9b6b`) in guest `reactos-cm-a` and the prototype guest,
ReactOS `0.4.16-release` i386 under KVM and nightly `0.4.17-dev-1443-ga9f9b6b` under QEMU 11.1.4 TCG in the public CI,
current ReactOS `master` `d352c31` source comparison,
the cited Jira issues and GitHub PR comment links,
and the cited source lines.
What is open:
owner review and posting of the cmd report,
whether to file the CORE-15767 comment later,
and the owner's acceptance.
The owner declares completion.

[findstr-parser]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L160-L175
[findstr-default]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L217-L220
[findstr-usage]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/lang/en-US.rc#L5-L10
[findstr-needle]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L222-L232
[findstr-strstr]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/applications/findstr/findstr.c#L90-L107
[cmd-exit]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/internal.c#L632-L688
[cmd-goto]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/goto.c#L83-L94
[cmd-batch-loop]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/batch.c#L445-L499
[cmd-batch-eof]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/batch.c#L569-L575
[cmd-execute]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L416-L426
[cmd-parseline]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L636-L650
[cmd-main]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/cmd.c#L2420-L2445
[cmd-call]: https://github.com/reactos/reactos/blob/a9f9b6b3564265852255ed984eca1db303a785bb/base/shell/cmd/call.c#L192-L214
[policy-ai]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/CONTRIBUTING.md#L80-L86
[wine-exit]: https://github.com/wine-mirror/wine/blob/c8cb72863a2413b76c292ed9f2bd79cfcd1ecb32/programs/cmd/builtins.c#L3873-L3884
[windows-exit]: https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/exit#:~:text=If%20%2Fb%20is%20specified%2C%20the%20ERRORLEVEL%20environment%20variable%20is%20set%20to%20that%20number.
[policy-stale]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/workflows/stale.yml#L20-L30
[pr-template]: https://github.com/reactos/reactos/blob/d352c31cca05c4118b97ecdc21f75fcd6d7cbe21/.github/PULL_REQUEST_TEMPLATE.md#L1
[reactos-0-4-16]: https://github.com/reactos/reactos/releases/tag/0.4.16-release
[jira-15767]: https://jira.reactos.org/si/jira.issueviews:issue-html/CORE-15767/CORE-15767.html#:~:text=systeminfo%20%7C%20findstr%20%2FC%3A%22OS%20Version%22
[jira-10495]: https://jira.reactos.org/si/jira.issueviews:issue-html/CORE-10495/CORE-10495.html#:~:text=call%20internal%20command%20should%20set%20the%20%25errorlevel%25%20variable
[jira-13672]: https://jira.reactos.org/si/jira.issueviews:issue-html/CORE-13672/CORE-13672.html#:~:text=cmd%3A%20%3Ccommand%3E%20%26%26%20echo%20%22This%20always%20echoes%22
[jira-8002]: https://jira.reactos.org/si/jira.issueviews:issue-html/CORE-8002/CORE-8002.html#:~:text=METABUG%20-%20cmd.exe%20Command-line%20interpreter%20bugs
[pr-1447-comment]: https://github.com/reactos/reactos/pull/1447#issuecomment-521581224
