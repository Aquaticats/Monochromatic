# Pants 2.34.0 `export-codegen` on a `run_shell_command` target runs nothing and exits 0

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
citing no owner acceptance and no review by another vendor.
What the owner chose to do about it:
[a Pants command that would run nothing is refused](../decision/a-pants-command-that-would-run-nothing-is-refused.md).

## Symptom

```text
# output of pants --no-pantsd export-codegen //package/monorepo-task/core-exec:lint.oxlint
[WARN] No codegen files/targets matched. All codegen target types: adhoc_tool,
experimental_wrap_as_resources, file, package_shell_command, resource, shell_command, test_shell_command
```

The exit status is 0,
so a lint or a test that never ran reads as passed.
When the command names another target that does have a source beside it,
no warning is printed at all:
a throwaway project with an `adhoc_tool` and a `run_shell_command` target ran the first,
said nothing about the second and exited 0.
`system_binary` targets are left out the same way.

## Root cause

The goal collects only targets whose sources can be generated from,
and returns 0 when none is left
([`export_codegen_goal.py`](https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/backend/codegen/export_codegen_goal.py#L53-L79)):

```python
# src/python/pants/backend/codegen/export_codegen_goal.py
for tgt in targets:
    if not tgt.has_field(SourcesField):
        continue
```

```python
# src/python/pants/backend/codegen/export_codegen_goal.py
return ExportCodegen(exit_code=0)
```

A `run_shell_command` target has no sources field.
The subsystem declares no option:
`pants help-advanced export-codegen` prints `None available.` under each of its two option headings.
A plugin cannot replace a goal Pants already has.

## Verification

Pants 2.34.0,
the binary `chromapm.lock.json` records,
on Linux.
The source lines were read at the commit of tag `release_2.34.0` with `gh api`;
`main` (`2c90b36215b069eb46299e7ac817abadf29f83e0`) still returns `exit_code=0` there.
The links were not opened in a browser.

Run what they name:

-   an `adhoc_tool`,
    `shell_command` or `package_shell_command` target.

Run nothing and exit 0:

-   a `run_shell_command` or `system_binary` target,
    with the warning when no other target is named.

On 2026-12-24 the repository declared 233 `run_shell_command` and 92 `system_binary` targets;
`pants list --filter-target-type=run_shell_command,system_binary ::` lists them.

## Verified workarounds

-   Use `pants run` for such a target.
    Tradeoff:
    `run` takes one target,
    and a person has to know the kind.
-   The command guard,
    `package/monorepo-task/core-exec/src/pants-command-goal-guard.ts`:
    a `pants` found on the search path before the locked one,
    which refuses such a command with the `run` command to use and becomes Pants for every other.
    Tradeoffs:
    a Node start on every call;
    it judges only targets written as one address,
    by reading BUILD files itself,
    so a glob,
    a folder,
    a macro's target or a target from a BUILD file it cannot read passes unjudged;
    what Pants itself starts is not checked,
    because the guard takes its folder off the `PATH` it gives Pants.

## What does not work

-   A Pants option:
    none exists.
-   A plugin with a second `export-codegen`:
    two rules for one goal name stop the scheduler.
-   Turning the targets into `shell_command` or `adhoc_tool`:
    `run` then refuses them,
    or `export-codegen` runs them without the words after `--`.

The measurements of these are in
[the record of the trial](../audit/pants-command-that-runs-nothing-four-ways-tried-on-2026-12-24.md).

## Upstream filing decision

`.out-of-scope/` was checked on 2026-12-24:
no entry covers Pants.
Nothing was posted.

Searched on 2026-12-24,
issues and pull requests of `pantsbuild/pants`:
`export-codegen exit`,
`"No codegen files/targets matched"`,
`export-codegen run_shell_command`,
`"exit 0" goal matched nothing`.
The nearest,
[pantsbuild/pants#16992](https://github.com/pantsbuild/pants/issues/16992),
is about the wording of the warning for a plugin's own target and says nothing about the status.
The subjects of the file's last three commits,
read the same day and dated 2023 to 2025,
are none about the exit status.

The six constraints:

1.  Upstream's fault:
    unclear.
    The warning and status 0 are written on purpose.
2.  Can upstream fix it:
    yes.
3.  Supported use:
    `export-codegen` is for codegen;
    running tasks through it is this repository's use.
4.  Contributions welcome:
    not for text written by an agent.
    The [contribution guide](https://www.pantsbuild.org/stable/docs/contributions) of Pants asks that issues,
    comments and descriptions be composed by a human.
5.  Likely to fix:
    no signal either way.
6.  Prototyped fix:
    no,
    since constraints 1 and 4 do not hold.

Do not file as-is,
and there is no draft to paste:
the policy of constraint 4 asks for a person's own words.
Facts such a person could start from are those under "Symptom" and "Root cause".
Filing puts the poster's account before strangers,
so whether to file at all is the poster's decision.
