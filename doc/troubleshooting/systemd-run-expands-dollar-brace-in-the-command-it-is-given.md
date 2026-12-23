# `systemd-run` 262.2 expands `${NAME}`, a whole `$NAME` and `$$` in the command it is given, so the shell reads an empty string where the text was

Note 2026-12-16T23:25:58-05:00:
`doc/troubleshooting/systemd-run-expands-dollar-signs-in-its-command-line.md` left the tree on 2026-11-28 in `43cc899da7`.
`package/git-policy/cli/src/native/binary/binary_zfs_step_22_measurement_guest_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_step_22_measurement_guest_tests.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_locked_unit_tests.rs` is now `package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_forced_act_guest_arms_locked_unit_tests.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `f6244fb0e1`.
`package/translation-repair/probe/README.md` is now `package-paused/translation-repair/probe/README.md`,
moved 2026-12-15 in `7626767621`.

## Status

Unapproved and non-final.
What this record states was measured on this host on 2026-11-28 against systemd 262.2 (262.2-1-arch);
the source trace was read from the tag `v262.2`;
no case in it needs a reboot,
a device or a service manager of the run's own.

The section "Where this repository is exposed" was measured again on 2026-11-28
and every place it names now passes the switch or,
for `cargo-shadow`,
keeps its doubling,
with a control each.
Those edits are unapproved and non-final as well:
what was done and checked is stated with each place,
and the one gap left open is the `AGENTS.md` wording named in "What a round writes".
The owner declares the work complete.

## Symptom

A command handed to `systemd-run` as a shell script loses part of its text before the shell runs it.
On 2026-11-28 a script started as `systemd-run --user --scope ... bash -c '<script>'` held `${PIPESTATUS[0]}`,
and `systemd-run` printed this on its standard error:

```text
Invalid environment variable name evaluates to an empty string: PIPESTATUS[0]
```

The shell then received an empty string there and printed an empty status where the exit status of a failed command belonged.
The same script without `systemd-run` printed `1`.

Two messages exist,
and which one appears says what the expansion made of the name inside `${...}`:

- `Invalid environment variable name evaluates to an empty string: PIPESTATUS[0]`
  The text between `${` and `}` is not a variable name at all (here because of `[` and `]`,
  and a leading `#` and a `.` do the same),
  so there is nothing to look up and the word loses that span.
- `Referenced but unset environment variable evaluates to an empty string: FOO`
  The name is a legal variable name but the environment the expansion reads does not hold it,
  so a script that sets `FOO` for itself,
  rather than exporting it,
  loses the same span.

The loss is quiet in the ways that decide whether it is noticed:

- the run still exits 0,
  so a caller that reads `systemd-run`'s own status sees success,
  and the case `E5` below shows both arms exiting 0;
- for a service,
  the message goes to the unit's journal with the unit's name in front,
  and the caller's terminal never shows it (`C1` to `C3`);
- a script that reads `$?` or a bare `$name` inside a longer word keeps working,
  so the surviving neighbours make the emptied span look like a shell bug rather than a manager one.

The forms that trigger it,
all measured in section `Symptom`:
`${NAME}` anywhere in any word,
`$NAME` as a whole argument,
and `$$`.
The forms that do not:
`$NAME` inside a longer word,
`$?`,
`$(...)`,
`$((...))`,
and `%s`.

## Root cause

### What the installed manual says

The manual for the installed release states the behaviour twice.
`systemd-run(1)`,
the paragraph before the options:

```text
After systemd-run passes the command to the service manager, the
manager performs variable expansion. This means that dollar characters
("$") which should not be expanded need to be escaped as "$$". Expansion
can also be disabled using --expand-environment=no.
```

Its own example of the switch,
under "Variable expansion and output redirection using a shell":

```text
$ systemd-run --expand-environment=no -t bash \
      -c 'echo $SHELL $$ >/dev/stdout'
/bin/bash 12345
```

The paragraph in section `What the installed manual says` understates one case:
for `--scope` the expansion is not the manager's,
and `--expand-environment` says so itself:

```text
--expand-environment=BOOL
    Expand environment variables in command arguments. If enabled (the default), environment
    variables specified as "${VARIABLE}" will be expanded in the same way as in commands specified
    via ExecStart= in units. With --scope, this expansion is performed by systemd-run itself, and
    in other cases by the service manager that spawns the command. Note that this is similar to, but
    not the same as variable expansion in bash(1) and other shells.

    See systemd.service(5) for a description of variable expansion. Disabling variable expansion
    is useful if the specified command includes or may include a "$" sign.

    Added in version 254.
```

`systemd.service(5)`,
"Command lines",
is the grammar the expansion follows:

```text
Basic environment variable substitution is supported. Use "${FOO}" as part of a word, or as a
word of its own, on the command line, in which case it will be erased and replaced by the exact
value of the environment variable (if any) including all whitespace it contains, always
resulting in exactly a single argument. Use "$FOO" as a separate word on the command line, in
which case it will be replaced by the value of the environment variable split at whitespace,
resulting in zero or more arguments. For this type of expansion, quotes are respected when
splitting into words, and afterwards removed.
```

```text
Unless for commands with the special executable prefix ":", to pass a literal dollar sign, use
"$$". Variables whose value is not known at expansion time are treated as empty strings. Note
that the first argument (i.e. the program to execute) may not be a variable.
```

Those sentences are the same ones the pages are built from:
[the expansion paragraph][man-run-expansion],
[the `--expand-environment` entry][man-run-more] and [the `$$` sentence][man-service-dollar].

Three consequences follow from that text,
and each is measured in section `What the installed manual says`:

- the expansion is not shell syntax,
  so quoting does nothing and only `$`/`${`/`$$` move;
- a name the environment does not hold becomes an empty string rather than an error;
- `$$` is the only spelling of a literal dollar sign,
  and the `:` prefix that does the same in a unit file is not available through `systemd-run`
  (measured in `E3`:
  the word is taken as a program name and the start fails).

### Which program expands, by kind of unit

A scope and a service differ in who does the work,
not in whether it is done.

`systemd-run --user --scope`:
`systemd-run` expands its own argument vector before it executes the command.
It reads the environment it merged itself,
which is the caller's environment plus what `--setenv=` and the resolved user add,
so a variable the calling shell exported is expanded,
and a service's unit environment plays no part.
The message appears on `systemd-run`'s own standard error,
after the `Running as unit:` line it prints before the expansion.

`systemd-run` as a service,
which is the default and is also what `--pty`,
`--pipe` and `--wait` start:
`systemd-run` sends the command as the unit's `ExecStart=`,
and the manager's executor expands it in the environment accumulated for that unit,
so the caller's exported variables are absent and `--setenv=` is the way in.
The message goes to the unit's journal,
prefixed with the unit's name,
and the caller's terminal never shows it.

Measured,
both at once:
`FOO=from-the-caller systemd-run --scope ... bash -c 'echo "${FOO}"'` prints the value (`A2`),
while the same value through a service prints nothing and leaves the message in the journal (`C5a`),
and `--setenv=FOO=...` makes both print it (`C5b`).

### The call chain for a scope

[`src/run/run.c:85`][run-c-arg-expand-environment] holds the default:

```c
static bool arg_expand_environment = true;
```

`--expand-environment=` writes that word,
and it is parsed at [`src/run/run.c:282`][run-c-parse].

[`src/run/run.c:2519`][run-c-scope] starts a transient scope and,
being a scope,
ends by replacing `systemd-run` itself with the command:

```c
static int start_transient_scope(sd_bus *bus) {
```

[`src/run/run.c:2697`][run-c-merge-env] builds the environment the expansion reads:

```c
        env = strv_env_merge(environ, user_env, arg_environment);
```

[`src/run/run.c:2707`][run-c-expand] is the expansion,
and its `log_warning` at line 2723 is the message the coordinator saw:

```c
        if (arg_expand_environment) {
                _cleanup_strv_free_ char **expanded_cmdline = NULL, **unset_variables = NULL, **bad_variables = NULL;

                r = replace_env_argv(arg_cmdline, env, &expanded_cmdline, &unset_variables, &bad_variables);
                if (r < 0)
                        return log_error_errno(r, "Failed to expand environment variables: %m");

                free_and_replace(arg_cmdline, expanded_cmdline);

                if (!strv_isempty(unset_variables)) {
                        _cleanup_free_ char *ju = strv_join(unset_variables, ", ");
                        log_warning("Referenced but unset environment variable evaluates to an empty string: %s", strna(ju));
                }

                if (!strv_isempty(bad_variables)) {
                        _cleanup_free_ char *jb = strv_join(bad_variables, ", ");
                        log_warning("Invalid environment variable name evaluates to an empty string: %s", strna(jb));
                }
        }
```

[`src/run/run.c:2727`][run-c-exec] then executes what is left,
which is why the shell sees the loss and not an error:

```c
        execvpe(arg_cmdline[0], arg_cmdline, env);
```

### The call chain for a service

For a service the same two steps happen on the other side of the bus.

[`src/run/run.c:1263`][run-c-use-ex-prop] decides whether the command travels as `ExecStart=` or as `ExecStartEx=`,
which is the property that carries execution flags:

```c
        bool use_ex_prop = !arg_expand_environment || arg_via_shell;
```

[`src/run/run.c:1475`][run-c-flag] turns the switch into the flag once the property is the extended one:

```c
                                        (arg_expand_environment ? 0 : EXEC_COMMAND_NO_ENV_EXPAND)|
```

The executor expands the command's argument vector,
and [`src/core/exec-invoke.c:6708`][exec-invoke-guard] guards it with exactly that flag:

```c
        if (final_argv && !FLAGS_SET(command->flags, EXEC_COMMAND_NO_ENV_EXPAND)) {
```

[`src/core/exec-invoke.c:6711`][exec-invoke-call] is the call:

```c
                r = replace_env_argv(final_argv, accum_env, &replaced_argv, &unset_variables, &bad_variables);
```

[`src/core/exec-invoke.c:6723`][exec-invoke-message] reports both lists,
and the invalid-name one is the message this record quotes (line 6725):

```c
                if (!strv_isempty(bad_variables)) {
                        _cleanup_free_ char *jb = strv_join(bad_variables, ", ");
                        log_warning("Invalid environment variable name evaluates to an empty string: %s", strna(jb));
                }
```

### The two functions that do the replacing

[`src/basic/env-util.c:892`][env-util-replace-env-argv] walks the argument vector,
and the two halves of the grammar are its two branches.
[`src/basic/env-util.c:916`][env-util-whole-word] is the whole-argument form:

```c
                if (word[0] == '$' && !IN_SET(word[1], '{', '$')) {
```

[`src/basic/env-util.c:922`][env-util-split] looks the name up and splits the value at whitespace (line 925):

```c
                        if (env_name_is_valid(name)) {
                                e = strv_env_get(env, name);
                                if (e)
                                        r = strv_split_full(&m, e, WHITESPACE, EXTRACT_RELAX|EXTRACT_UNQUOTE);
```

[`src/basic/env-util.c:959`][env-util-in-word] is every other word,
and line 963 of that call is why a bare `$name` inside a longer word survives:
the braceless form is off here.

```c
                r = replace_env_full(
                                word,
                                /* length= */ SIZE_MAX,
                                env,
                                /* flags= */ 0,
```

[`src/basic/env-util.c:727`][env-util-dollar] enters the dollar handling:

```c
                        if (*e == '$')
```

[`src/basic/env-util.c:740`][env-util-double-dollar] turns `$$` into one `$`:

```c
                        } else if (*e == '$') {
```

[`src/basic/env-util.c:762`][env-util-braced] looks up the name of a `${...}`:

```c
                                r = strv_env_get_n_validated(env, word+2, e-word-2, flags, &t, pu, pb);
```

[`src/basic/env-util.c:653`][env-util-validated] is that function:

```c
static int strv_env_get_n_validated(
```

[`src/basic/env-util.c:676`][env-util-invalid-is-empty] is where an invalid name becomes an empty string and is reported:

```c
                e = NULL; /* Resolve invalid variable names the same way as unset ones */
```

[`src/basic/env-util.c:31`][env-util-name-valid] is the test behind the message's word "Invalid":

```c
static bool env_name_is_valid_n(const char *e, size_t n) {
```

It applies the character set at [`src/basic/env-util.c:50`][env-util-charset]:

```c
        for (const char *p = e; p < e + n; p++)
                if (!strchr(VALID_BASH_ENV_NAME_CHARS, *p))
                        return false;
```

[`src/basic/env-util.c:20`][env-util-charset-comment] is where the set is named as bash's:

```c
/* We follow bash for the character set. Different shells have different rules. */
```

`[`,
`]`,
`#` and `.` are outside that set,
which is why `${PIPESTATUS[0]}`,
`${#A[@]}` and `${a.b}` lose their span while `${FOO}` is merely looked up.

### Which release made this the default

Two entries in the repository's `NEWS` explain the history,
and both matter to a reader on an older host.

[`NEWS:7644`][news-254],
in "CHANGES WITH 254" of tag `v262.2`:

```text
        * systemd-run gained a new switch --expand-environment=no to disable
          server-side environment variable expansion in specified command
          lines. Expansion defaults to enabled for all execution types except
          --scope, where it defaults to off (and prints a warning) for backward
          compatibility reasons. --scope will be flipped to enabled by default
          too in a future release. If you are using --scope and passing a '$'
          character in the payload you should start explicitly using
          --expand-environment=yes/no according to the use case.
```

[`NEWS:2858`][news-258],
in "CHANGES WITH 258" of the same tag:

```text
        * systemd-run's --expand-environment= switch, which was disabled
          by default when combined with --scope, has been changed to be
          enabled by default. This brings cmdline expansion of transient
          scopes on par with services.
```

So on 262.2 a scope expands by default,
as measured here;
on a release before 258 it did not,
and printed a warning when asked to;
on a release before 254 there was no switch at all,
which matters for the workaround in section `Which release made this the default`:
`--expand-environment=no` against an older manager is refused as an unknown property,
and [`src/run/run.c:2021`][run-c-old-manager-hint] is where `systemd-run` explains that:

```c
                if (!arg_expand_environment &&
                    sd_bus_error_has_names(&error,
                                           SD_BUS_ERROR_UNKNOWN_PROPERTY,
                                           SD_BUS_ERROR_PROPERTY_READ_ONLY))
                        log_notice_errno(r, "Hint: --expand-environment=no is not supported by old systemd");
```

For a scope the switch never reaches the manager,
so a scope's `--expand-environment=no` works whatever the manager's release.

### The grammar, as measured

Each line is a measured case,
named as its section in "Verification" names it.

- `${NAME}` inside a longer word,
  with the name in the environment:
  one argument holding the exact value,
  whitespace included (`A2`,
  `G1`).
- `${NAME}` as a whole argument:
  the same,
  one argument (`G1`).
- `$NAME` as a whole argument:
  split at whitespace into zero or more arguments,
  and two words result here (`A6`,
  `G2`).
- `$NAME` inside a longer word:
  left alone for the shell,
  which then expands it itself (`A6`,
  `G4`).
- `$$`:
  one `$`,
  so a script's `$$` reaches the shell as `$` and prints an empty process number (`A4`).
- `${#A[@]}` and `${a.b}`:
  invalid names,
  emptied,
  and both are named in one message (`A5`).
- A name that is a legal name but unset:
  emptied,
  with the other message (`A1`).
- `$?`:
  left alone inside a word,
  so `status=$?` works;
  as a whole argument it is not a name at all and is emptied,
  which is why `$$?` is the safe spelling there (`H1`).
- `$(...)`,
  `$((...))` and `%s`:
  untouched (`E1`,
  and the case `F3` in the same group).
- `$$` doubling as a workaround:
  `$${...}` reaches the shell as `${...}` (`D4a`).

## Verification

### Version under test

`systemd-run --version` on this host:

```text
systemd 262 (262.2-1-arch)
```

The installed manual pages are `/usr/share/man/man1/systemd-run.1.gz`,
`/usr/share/man/man5/systemd.service.5.gz` and `/usr/share/man/man5/systemd.exec.5.gz`,
dated 2026-11-05.
The source was read from a clone of `systemd/systemd` at tag `v262.2`,
commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5` (`git log` of that clone;
shallow,
one commit).

### The harness

Every case is one `systemd-run` call with this package's own limits,
run on this host on 2026-11-28:

```sh
# every case, one systemd-run call each
systemd-run --user --quiet --scope --slice=agent-work.slice \
  --property=MemoryMax=256M --property=CPUQuota=50% \
  --property=TasksMax=64 --property=IOWeight=1 --property=RuntimeMaxSec=30 \
  -- bash -c '<script>'
```

For a service the same words are used without `--scope`,
with `--wait --collect --pipe` added so the call stays synchronous and the unit goes away,
and with `--unit=<name>` so the journal can be read for that unit alone.
`--quiet` hides `Running as unit:` and nothing else,
so the warnings still appear.

The limits are the ones this repository's rules name,
sized to a few milliseconds of shell work;
they are not part of the phenomenon.
A case whose command is a `systemd-run` call inside another scope was run the same way.

### Patterns that work cleanly

A variable in the environment,
a bare name inside a longer word,
`$?`,
`$(...)`,
`$((...))` and `%s`:

```sh
FOO=from-the-environment systemd-run --user --quiet --scope --slice=agent-work.slice \
  --property=MemoryMax=256M --property=CPUQuota=50% --property=TasksMax=64 \
  --property=IOWeight=1 --property=RuntimeMaxSec=30 \
  -- bash -c 'printf "A2=[%s]\n" "${FOO}"'
```

```text
A2=[from-the-environment]
status=0
```

```sh
systemd-run ... -- bash -c 'printf "E1=[%s] F3=[%s]\n" "$(printf hi)" "$((1 + 2))"'
```

```text
E1=[hi] F3=[3]
status=0
```

```sh
systemd-run ... -- bash -c 'false; printf "status=[%s]\n" "$?"'
```

```text
status=[1]
status=0
```

### Patterns that fail, by variant

The invalid-name variant,
with an array element and with a name that is not a name:

```sh
systemd-run ... -- bash -c 'false | true; printf "A3=[%s]\n" "${PIPESTATUS[0]}"'
systemd-run ... -- bash -c 'A=(x y); printf "A5a=[%s] A5b=[%s]\n" "${#A[@]}" "${a.b}"'
```

```text
Invalid environment variable name evaluates to an empty string: PIPESTATUS[0]
A3=[]
status=0
Invalid environment variable name evaluates to an empty string: #A[@], a.b
A5a=[] A5b=[]
status=0
```

The unset-name variant,
which is what a script that sets its own variable meets:

```sh
systemd-run ... -- bash -c 'FOO=inside-the-script; printf "A1=[%s]\n" "${FOO}"'
```

```text
Referenced but unset environment variable evaluates to an empty string: FOO
A1=[]
status=0
```

The double-dollar variant,
where nothing is reported because `$$` is legal:

```sh
systemd-run ... -- bash -c 'printf "A4=[%s]\n" "$$"'
```

```text
A4=[$]
status=0
```

The whole-argument variant,
which changes the argument count rather than a word's text:

```sh
SPACED='one two' systemd-run ... -- /usr/bin/printf 'A6 whole=[%s]\n' '$SPACED'
```

```text
A6 whole=[one]
A6 whole=[two]
status=0
```

### The same cases with the expansion switched off

`--expand-environment=no` restores every one of them,
and each arm is listed with the same label changed from `A` to `B`:

```sh
systemd-run ... --expand-environment=no -- bash -c 'FOO=inside-the-script; printf "B1=[%s]\n" "${FOO}"'
FOO=from-the-environment systemd-run ... --expand-environment=no -- bash -c 'printf "B2=[%s]\n" "${FOO}"'
systemd-run ... --expand-environment=no -- bash -c 'A=(x y); printf "B5a=[%s]\n" "${#A[@]}"'
```

```text
B1=[inside-the-script]
status=0
B2=[from-the-environment]
status=0
B5a=[2]
status=0
```

The array element and the double dollar come back too,
`B3=[1]` and `B4=[2064945]` (a process number,
so it differs every run),
and the invalid name is then rejected by bash itself rather than by the manager:

```text
/usr/bin/bash: line 1: ${a.b}: bad substitution
status=1
```

### The service forms

A service expands the same words in its unit environment,
and the message goes to the journal:

```sh
systemd-run --user --quiet --wait --collect --pipe --slice=agent-work.slice \
  --property=MemoryMax=256M --property=CPUQuota=50% --property=TasksMax=64 \
  --property=IOWeight=1 --property=RuntimeMaxSec=30 --unit=probe-c1 \
  -- bash -c 'printf "C1=[%s]\n" "${PIPESTATUS[0]}"'
journalctl --user --unit=probe-c1 --no-pager --lines=5 --output=cat
```

```text
C1=[]
status=0
Started [systemd-run] /usr/bin/bash -c "printf \"C1=[%s]\\n\" \"\${PIPESTATUS[0]}\"".
probe-c1.service: Invalid environment variable name evaluates to an empty string: PIPESTATUS[0]
```

`--pty` behaves the same way (`C2`),
and so does `--wait` with no `--pipe`,
where the script's own output goes to the journal as well (`C3`).
`--expand-environment=no` restores the service in the same way (`C4`,
printing `C4=[1]`),
and the journal for that unit holds only the `Started` line,
with no warning at all.

The environment a service reads is its own,
which is the difference a reader is most likely to trip over:

```text
C5a=[]
status=0
C5b=[set-on-the-unit]
status=0
```

`C5a` is `FOO=from-the-caller ... -- bash -c 'printf "C5a=[%s]\n" "${FOO}"'` and `C5b` is the same with `--setenv=FOO=set-on-the-unit`.

## Verified workarounds

### Pass `--expand-environment=no`

The documented switch,
measured on a scope (`D1`) and on a service (`C4`),
with `false | true; printf ... "${PIPESTATUS[0]}"` printing `1` in both.

What it changes:
the manager reads the argument vector of the command as literal text,
and `$$` is then two dollar signs rather than one.
What it costs:
a deliberate `${NAME}` stops being expanded as well,
so a caller that relied on the manager's environment for one value must pass it with `--setenv=` or read it in the shell;
and against a manager older than 254 the property is refused,
which `systemd-run` reports with its own hint ([`src/run/run.c:2021`][run-c-old-manager-hint]),
so a service on such a host cannot use it while a scope still can.

### Give the script as a file

`D2` runs a script whose text is never in the argument vector,
and the status arrives:

```sh
#!/usr/bin/env bash
# A script in a file: the expansion never reads this text.
# It is $WORK/probe.sh in the command below.
false | true
printf "D2=[%s]\n" "${PIPESTATUS[0]}"
```

```sh
systemd-run ... -- bash "$WORK/probe.sh"
```

```text
D2=[1]
status=0
```

What it costs:
a file to write,
and its path in the unit's description.
What it buys:
the script's text is exactly what a shell would see,
so `${...}`,
`$$`,
arrays and `$?` all behave as they do outside `systemd-run`,
which matters for a script long enough that every dollar needs a second look.

### Feed the script on standard input

`D3`,
with the heredoc quoted at the caller so the caller's shell leaves the text alone:

```sh
systemd-run ... -- bash -s <<'SCRIPT'
false | true
printf "D3=[%s]\n" "${PIPESTATUS[0]}"
SCRIPT
```

```text
D3=[1]
status=0
```

What it costs:
the unit's command line no longer shows what ran,
so the journal and `systemctl status` are less use when it fails.

### Double the dollar signs

`D4a` writes `$${PIPESTATUS[0]}` and the shell receives `${PIPESTATUS[0]}`;
`D4b` writes `$$$$` and the shell receives `$$`.

What it costs:
a reader of the script has to know the rule to read the text,
every `$` has to be doubled,
and a single missed one changes the meaning silently,
which is the failure this rule exists to prevent.

## What does not work

Writing the script in single quotes at the caller (`E1`).
The caller's quoting is gone by the time `systemd-run` has the argument,
so the text is expanded and the case prints `Invalid environment variable name ...` and `E1=[]`.
This is the reading the coordinator's first guess shared,
and it is the most common way to be surprised here.

A backslash before the dollar (`E2`).
The expansion is not shell syntax,
so `\${PIPESTATUS[0]}` loses the same span and leaves a stray backslash that breaks the shell's quoting:

```text
Invalid environment variable name evaluates to an empty string: PIPESTATUS[0]
/usr/bin/bash: -c: line 1: unexpected EOF while looking for matching `"'
status=2
```

The unit file's `:` executable prefix (`E3`),
which suppresses the substitution in `ExecStart=` (`systemd.service(5)`).
A command handed to `systemd-run` is not a unit file line,
so the word is a program name:

```text
Failed to find executable :printf: No such file or directory
status=1
```

`--property=Environment=NAME=value` as a way to set the variable the expansion reads (`E4`).
`systemd-run` refuses the assignment before starting anything:

```text
Unknown assignment: Environment=FOO=set
status=1
```

`--setenv=NAME=value` is the option that does it,
for a scope and for a service both (`C5b`).

Reading `systemd-run`'s exit status as a check that nothing was lost (`E5`).
Both arms of `E5` exit 0,
one of them after the warning and an emptied word.

Relying on `$?` staying literal as a whole argument.
It is left alone inside a word,
which is why `status=$?` works,
but a word that is exactly `$?` is not a name and is emptied with the invalid-name message (`H1`),
and `$$?` is the spelling that survives there.
An earlier record in this repository
([the stub this record replaces](#where-this-record-came-from)) said a literal `$?` must always be written `$$?`;
that is right for the whole-argument form and needlessly obscure inside a word.

## Where this repository is exposed

### How the search was scoped

Each scope below was searched from the worktree root with `rg`,
uncapped,
by named folder,
on 2026-11-28,
after the edits this section describes.

Code that names `systemd-run`,
outside documents:

```sh
# package/ code files naming systemd-run
rg -l --glob '!*.md' --glob '!*.json' --glob '!*.lock' --glob '!**/bundle/**' 'systemd-run' package/
```

That returned 139 files.
Four of them name `systemd-run` only because of these edits:
the new control file `package/repository-move/cli/src/systemd-scope-arguments.unit.test.ts`,
and comments `package/repository-move/cli/src/constants.ts`,
`package/repository-move/cli/src/guided-config.ts`
and `package/nested-wayland-session/cli/src/systemd_tests.rs` gained.
The same search over the commit before them,
`git grep --files-with-matches 'systemd-run' HEAD -- package/ ':!*.md' ':!*.json' ':!*.lock'`,
returns 136 files,
one of which is a bundled copy under `**/bundle/**`,
so 135 by the glob above,
which is the count this section held before.
Every one of them that builds an argument vector was read whole.

Each folder other than `package/` was searched in its own command,
so no command searched the repository root recursively:

```sh
# each folder named on its own
for d in doc .agents .github .claude .pi .config playwright data lfs; do
  rg -l --glob '!*.md' --glob '!*.json' --glob '!*.lock' 'systemd-run' "$d"
done
```

`doc/` answered with eight files,
all of them planning or troubleshooting evidence
(`branch-survey.tsv` and `commands.txt` under `doc/planning/line-break-count-of-2026-11-28-and-what-clears-it/`,
three container-build logs under `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/`,
`check-metrics-mapping-on-throwaway-profile.ts` under `doc/troubleshooting/helium-window-freezes/`,
and `measure_a_publish_and_read_its_absence.py` under
`doc/troubleshooting/measurements-of-a-start-refused-because-the-program-is-being-written/`),
and the other eight folders answered with nothing.

Task definitions:

```sh
# no task hands a command to systemd-run itself
rg -n 'systemd-run' --glob '*.toml' --glob '*.kdl' --glob '*.jsonc' package/ doc/ .agents/ \
  .github/ .claude/ mise.toml mise.local.toml file-enforcer.config.jsonc
```

returned no line.

The root's own files were named one by one,
so no command searched the root recursively:

```sh
# root files by name
rg -n 'systemd-run' AGENTS.md CLAUDE.md README.md SECURITY.md mise.toml mise.local.toml \
  package.json pnpm-workspace.yaml
```

gave six lines,
all of them rule text that shows an agent the pattern and none of them an argument vector.

Documents:
3533 Markdown files under `doc/`,
`.agents/`,
`package/` and the root were read by a script that takes a fenced code block as one command,
by the round that wrote this record,
and 58 of those blocks mention `systemd-run` while 514 mentions sit outside every block.
Five blocks hold a dollar sign that reaches `systemd-run`'s argument vector (a single-quoted shell word or a backslash-escaped one);
each is listed with what happens to it.

The rule this search exists for is not a file that can be fixed:
no document in this repository shows a `systemd-run` call whose command holds an unescaped `${...}` today,
and the failure of 2026-11-28 came from a script a round wrote to this repository's own instructions.

### Code that builds an argument vector for `systemd-run`

Fifteen places build one.
Fourteen pass `--expand-environment=no`,
and the fifteenth,
`cargo-shadow`,
encodes the same grammar by doubling every dollar,
which this record measured as complete.
Thirteen of the controls read the vector the place builds,
because a real scope cannot be started in those packages' tests;
`cargo-shadow`'s control runs a real scope,
and one place has no control at all,
for the reason its entry gives.
Every control that exists was shown red with the encoding taken out.

`package/cargo-shadow/cli/src/control_group.rs`,
`escaped`,
keeps its doubling and gains no switch:
`$${PIPESTATUS[0]}` reaches the program as `${PIPESTATUS[0]}` and `$$` as `$`,
so doubling covers all three forms,
a real scope measures it,
and the switch would say the same thing a second way.
Its control is `arguments_that_systemd_run_reads_as_a_grammar_reach_the_program_unchanged`
in `package/cargo-shadow/cli/src/quiescence_failure_tests.rs`,
which runs a real scope and now carries one more argument holding all three forms at once
(`b"${HOME}-$HOME-$$"`).
Taking the doubling out of `escaped` makes it fail with `an argument was changed on the way`.

`package/crate-release/cli/src/release-steps.ts`,
`buildPublishDryRunArguments`,
passes the switch after `--collect`.
Its control,
`switches the expansion off in front of the cargo call` in `package/crate-release/cli/src/release-steps.unit.test.ts`,
reads the vector and gives the crate directory all three forms.

`package/git-policy/cli/bin/native-capped-scope-command.ts`,
`scopeArguments`,
passes the switch after `--quiet`,
so a check's own program and arguments are handed over as written.
Its control,
`captured_scope_arguments_match`
in `package/git-policy/cli.container-tests/tests/bounded_check_command_cases/bounded_check_command_scope_cases.rs`,
puts all three forms among the program's arguments and reads the vector.

`package/git-policy/cli.container-tests/src/gate_scope_unit.rs`,
`gate_unit_arguments`,
passes the switch after `--collect`.
The earlier list did not hold it,
although `package/git-policy/cli.container-tests/src/gate_scope_start.rs` hands it a gate's whole vector.
Its control,
`unit_fixture_cases_match`
in `package/git-policy/cli.container-tests/tests/gate_scope_corpus/gate_scope_unit_cases.rs`,
holds the worktree and the log path with all three forms,
and the test that compares the vector against the captured scratch launcher's
names the one argument this command adds to that capture.

`package/ide/app/bin/language-confinement-probe.cjs`,
the `delegate.systemd-run-user` probe,
passes the switch before its `--`.
No control runs here:
the package has no test harness that starts the probe,
and the delegation it makes is expected to be refused by the confinement,
so what the switch does to the path it names is not observable from the probe.

`package/music-player/desktop-e2e/src/session-launch.ts`,
`systemdRunArguments`,
passes the switch after `--collect`,
and `package/music-player/desktop-e2e/src/session.ts` runs exactly that vector.
Its control,
`hands a braced name, a whole bare name and a double dollar to the app unchanged`,
holds the socket path and every app argument.

`package/mutation-test/cli-cargo-mutants/src/systemd-run-arguments.ts`,
`buildSystemdRunArguments`,
passes the switch after `--collect`.
`package/mutation-test/cli-cargo-mutants/src/shell-body.ts` needed no change:
it writes its own variables as a bare name inside a word,
which the source spells as `"$${logVariable}.$${attemptVariable}"`,
so the shell reads `"$log.$attempt"`,
and this grammar leaves that alone with the switch on or off;
only the caller's values,
which `quoteWord` single-quotes for the shell,
were exposed to it.
Its control,
`hands the whole argument ... to the unit unchanged`,
gives the body each of the three forms in turn.

`package/mvm/cli/src/session-daemon.ts`,
`startArguments`,
passes the switch after `--collect`.
Its control,
in `package/mvm/cli/src/cli-session-daemon.unit.test.ts`,
runs the CLI with `MVM_VIRTQEMUD_COMMAND` naming a daemon whose own words are the three forms,
and reads the vector the stand-in `systemd-run` recorded.

`package/nested-wayland-session/cli/src/systemd.rs`,
`build_child_command`,
passes the switch in the option list of the scope it builds,
and the wrapper moved into `systemd_run_command` so a test reads the vector
without asking this machine for a user manager.
Its control,
`the_scope_hands_every_argument_to_the_app_unchanged` in `package/nested-wayland-session/cli/src/systemd_tests.rs`,
gives the app all three forms.

`package/pi-shared/subagent-driver/src/batch-run-as-a-unit.ts`,
`batchUnitCommandOf`,
passes the switch after `--collect`.
The earlier list did not hold it.
Its control,
`hands a braced name, a whole bare name and a double dollar to the batch command unchanged`
in `package/pi-shared/subagent-driver/src/batch-run-as-a-unit.unit.test.ts`,
puts one form in each of the batch file,
the output file and the checkout folder.

`package/pi-shared/subagent-driver/src/unit-command-of-a-run.ts`,
`unitCommandOf`,
passes the switch after `--collect`.
Its control,
`hands a braced name, a whole bare name and a double dollar to the driver unchanged`
in `package/pi-shared/subagent-driver/src/run-settings-of-one-run.unit.test.ts`,
puts one form in the run folder,
the working folder,
the prompt file and the session path.

`package/repository-move/cli/src/constants.ts`,
`TRANSFER_SCOPE_BOUNDS`,
which `package/repository-move/cli/src/command-runner.ts` puts in front of a transfer,
gains the switch.
Its control,
in `package/repository-move/cli/src/systemd-scope-arguments.unit.test.ts`,
runs the runner with a stand-in `systemd-run` first on the search path
that records the vector it was given.

`package/repository-move/cli/src/guided-config.ts`,
`ROOT_SCOPE` and `USER_SCOPE`,
gain the switch in both,
so every printed stage command that carries them is written the same way.
The earlier list did not hold this place.
Its control,
in the same test file,
reads both scope words from `createGuidedConfig`.

`package/wg/cli-quicker/src/bypass-watch-sentinel-launch.ts`,
`systemdRunArguments`,
passes the switch after `--collect`.
Its control,
`hands a braced name, a whole bare name and a double dollar to the sentinel unchanged`
in `package/wg/cli-quicker/src/bypass-watch-sentinel-launch.unit.test.ts`,
gives the sentinel's script all three forms.

`package/wg/cli-quicker-exempt/src/sentinel_launch.rs`,
`systemd_run_arguments`,
passes the switch after `--collect`.
The earlier list named only this place's TypeScript sibling.
Its control,
`the_service_hands_a_path_with_every_form_through_unchanged`
in `package/wg/cli-quicker-exempt/src/sentinel_launch_tests.rs`,
gives the program path all three forms.

### Shell text that names `systemd-run`

Three places hold the `systemd-run` line inside a shell script a guest runs,
so a shell builds the vector rather than this repository's code.
Each now carries the switch as well,
and none has a control here:
each arm runs only inside a guest of its own,
and starting one is not this round's work.

- `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_green.rs`,
the arm that holds a refused remount.
- `package/git-policy/cli.e2e/src/check_guest_start_probe_scripts_refusals.rs`,
the arm whose `/dev/zfs` is inaccessible.
- `package/git-policy/cli.e2e/src/check_guest_forced_act_measurement.rs`,
the `measure` helper of the mount-namespace measurement.

The earlier list named the first of these as a place that builds an argument list.
It does not:
its `systemd-run` line is one line of a script.

### Argument vectors left as they are

Two argument vectors are written as literals beside the `systemd-run` call they belong to,
in tests that run only inside a guest:

- `package/git-policy/cli/src/native/binary/binary_zfs_step_22_measurement_guest_tests.rs`,
  whose vector follows `Command::new("/usr/bin/systemd-run")`.
- `package/git-policy/cli/src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_locked_unit_tests.rs`,
  whose vector is the array `a_session_command(fixture, "systemd-run", ...)` is given.

No value from anywhere reaches either:
their program is `/bin/sleep` and their arguments are a fixed number or a constant,
so the switch would protect nothing there and a control could not go red.
They are recorded here so a later reader does not take their absence for an oversight.

### The documents

The five blocks that hand `systemd-run` a dollar,
and what happens to it:

- `doc/handover/pi-auto-mode-frontier-2026-10-18.md:8498` passes `--expand-environment=no` and then a single-quoted `bash -c 'cd -- "$HOME/Monochromatic" && git status --short'`.
  The switch is what makes it correct,
  and this record of 2026-10-18 is the earliest place in the repository that names the problem.
- `doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md:632` opens a shell fence holding `$!`,
  `$(...)` and `"$PARENT"`,
  and its one `systemd-run` call sits at line 660 and runs `sleep 4`.
  All three forms are outside the grammar this record measured (`$!` and `$(...)` are left alone,
  and `"$PARENT"` is a bare name inside a word),
  and the `systemd-run` call there carries no dollar at all,
  so nothing in the fence is at risk.
  What the fence shows is why the scan counts blocks rather than invocations:
  a dollar beside a `systemd-run` line is not the same thing as a dollar in its argument vector.
- `doc/troubleshooting/ydotool-user-unit-starts-before-uinput-access.md:427` builds `/bin/sh -c "test -e '$flag' || ..."` in double quotes,
  so the caller's shell expands `$flag` and `systemd-run` receives the path.
  What keeps it correct is the caller's quoting;
  the same line inside the single quotes used elsewhere in that fence would break.
- `package/cargo-shadow/cli/doc/the-route-question-that-is-asked-again-when-one-ask-fails.md:470` runs `systemd-run` inside a container's own `bash -c`,
  and the command it starts (`/usr/lib/systemd/systemd --user`) holds no dollar.
- `package/translation-repair/probe/README.md:639` passes `--setenv=PATH=$PATH` in double quotes at the caller,
  and its `$1` arguments belong to other commands in the same fence.

### What a round writes

The script that failed on 2026-11-28 was a handover to a round,
and its shape is what this repository's rules ask for:
`systemd-run --user --scope --slice=agent-work.slice --property=... bash -c '<script>'`.
The rule file every brief carries now says it
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Rules that bind the run",
which asks for `--expand-environment=no` on a `--scope` run,
or the script given as a file),
so a round meets the rule instead of the loss.
`AGENTS.md` rule `RXI` (every non-trivial command as a background process in its own cgroup)
and rule `RXS` (the exact invocation) still say nothing about the expansion,
and neither does the `CLAUDE.md` copy of them,
so the pattern an agent copies from the rules alone still loses a dollar.
That is the gap this record leaves open,
and the sentence those two rules need is:
"On every `systemd-run` call,
pass `--expand-environment=no`,
or give the script as a file,
because the manager reads a `${NAME}`,
a whole `$NAME` and a `$$` in the command it is given."

### Where this record came from

`doc/troubleshooting/systemd-run-expands-dollar-signs-in-its-command-line.md` held one paragraph,
moved verbatim on 2026-11-23 from the old handover,
saying that `systemd-run` expands `$VAR` and that a literal `$?` must therefore be written `$$?`.
Its content lives in this record now,
with the measurement that separates the two forms of `$?`,
and the file was removed as superseded.

## Upstream filing decision

Nothing to file,
and nothing posted.

Constraint 1,
whether it is upstream's fault:
it is neither a fault nor a wording slip in the manual.
`systemd-run(1)` states the expansion in two places and gives the switch its own entry and two examples,
and `systemd.service(5)` gives the grammar the expansion follows.
The behaviour is documented,
and `--expand-environment=no` is the documented answer.
The one place the manual reads narrower than the code is that the paragraph before the options says the manager performs the expansion when a `--scope` has `systemd-run` perform it,
and its own `--expand-environment` entry corrects that a page later.

Constraint 2,
whether upstream could change it:
yes in principle (the default,
the messages,
or the manual),
which is exactly why constraints 3 to 6 decide the matter.

Constraint 3,
whether upstream supports this use case:
yes,
and more than that:
expansion is a feature the project documents for units and keeps for transient ones.
A shell script as the payload of `systemd-run` is what its own "Variable expansion and output redirection using a shell" example covers,
with the switch it recommends.

Constraint 4,
whether the repository would welcome a contribution:
the questions asked of a report here are a reproduction and a diagnosis,
which this record has;
what it does not have is a change anyone asked for.
`.github/CONTRIBUTING.md` of `systemd/systemd` was not read for this round,
so this constraint is recorded as unchecked rather than as passed.

Constraint 5,
whether they would likely change it:
no signal that they would,
and a signal that they would not:
issue `systemd/systemd#1274`,
open since 2015,
asks for *more* expansion in `ExecStart=` (a variable as the executable),
and the maintainers have left it as a request for a better error message rather than a change to the grammar.
Issue `#42442` (closed) was a documentation example that had the expansion wrong,
which is the shape a report here would take.

Constraint 6,
a prototyped minimal fix:
not made,
because constraints 3 and 5 point away from a change and this record's own conclusion is that the current behaviour is the one to keep and document.

The duplicate search,
run on 2026-11-28 with `gh search issues`,
`gh search prs` and `gh issue view` against `systemd/systemd`:
`expand-environment` in issues returned `#17340`,
`#1274`,
`#42442` and others with no match for this behaviour;
`"environment variable" expansion` returned nothing;
`PIPESTATUS` returned two unrelated issues;
`expand-environment` in pull requests returned `#43471` ("core:
apply UnsetEnvironment= after command line expansion",
merged),
which touches this code path in the direction of ordering,
not of the grammar;
`no-env-expand` returned nothing related.
No report of a shell payload losing `${...}` under `systemd-run` was found,
and no work in progress proposes to change it.

The route through `.out-of-scope/` was checked:
no file there names systemd,
and none of the eleven covers this class.

Because nothing is filed,
the risk to the poster is not weighed here;
a future session that decides to file should read that section of the skill first,
and should note that a report whose only content is "the documented behaviour happened" is the low-effort kind that trust systems exist to close.

## Link checks

On 2026-11-28,
`agent-browser` loaded each permalink below at commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`
and compared the file's text at every cited line number with the same line of the local clone of that commit;
every cited line matched.
`NEWS` could not be checked this way:
GitHub serves that file truncated (722 characters of rendered text at that commit),
so its two paragraphs were read from the clone's copy at tag `v262.2` and their line numbers are that file's own.

The manual page paragraphs are the installed pages' text,
quoted from `man` on this host on 2026-11-28;
the same sentences are in the XML that generates them,
cited below.

[run-c-arg-expand-environment]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L85
[run-c-parse]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L282
[run-c-scope]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L2519
[run-c-merge-env]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L2697
### Carried from the questions file on 2026-11-30: the round that recorded the expansion

The heading `The systemd-run dollar expansion, recorded` left the questions file,
`doc/handover/questions-for-the-owner.md`,
on 2026-11-30,
because `AGENTS.md` rule `RNX` records the rule it proposed,
and because this record holds the measurement that rule rests on.

Round:
`systemd-run-expands-dollar-brace-in-the-command-it-is-given-before-the-shell-sees-it`,
branch `docs/troubleshooting-systemd-run-expands-dollar-brace-in-the-command-it-is-given-before-the-shell-sees-it`,
merge into `main` `af6127f1bc`.

What it chose that its brief did not decide,
each with the way not taken and its cost:

- It removed `doc/troubleshooting/systemd-run-expands-dollar-signs-in-its-command-line.md`,
  whose one paragraph is now in this record with the measurement that separates the two forms of `$?`.
  Way not taken:
  keep it as a pointer,
  which costs two files for one bug,
  and leaves a record whose `$$?` advice reads as a rule for every `$?`.
- It made this record checkable by machine:
  every source citation is a permalink reference,
  and each excerpt's line range is verified by a script.
  Way not taken:
  cite `path:line` in prose only,
  as several records do,
  which costs a reader the ability to check the quote without cloning.
- It proposed a new `AGENTS.md` code instead of editing `RXS`.
  Way not taken:
  extend `RXS` with the same clause,
  which mixes cgroup sizing with command text,
  hides the obligation inside a rule about limits,
  and brings `RXS` close to the 200-character cap.
- It rounded the case labels to letters,
  `A1` to `H1`,
  and defined them where they are used,
  rather than repeating the commands for every reference.
  Way not taken:
  name each case in words at every mention,
  which costs length and spares a reader one lookup.

What it left unchecked:
`.github/CONTRIBUTING.md` of `systemd/systemd` was not read,
so the fourth constraint of the rule is recorded as unchecked rather than passed.
Nothing was filed,
so the gap changes no outcome,
and a future session that files must read it.

[run-c-expand]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L2707-L2725
[run-c-exec]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L2727
[run-c-use-ex-prop]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L1263
[run-c-flag]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L1475
[run-c-old-manager-hint]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/run/run.c#L2021-L2025
[exec-invoke-guard]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/exec-invoke.c#L6708
[exec-invoke-call]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/exec-invoke.c#L6711
[exec-invoke-message]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/core/exec-invoke.c#L6723-L6726
[env-util-replace-env-argv]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L892
[env-util-whole-word]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L916
[env-util-split]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L922-L925
[env-util-in-word]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L959-L963
[env-util-dollar]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L727
[env-util-double-dollar]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L740
[env-util-braced]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L762
[env-util-validated]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L653
[env-util-invalid-is-empty]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L676
[env-util-name-valid]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L31
[env-util-charset]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L50-L52
[env-util-charset-comment]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/env-util.c#L20
[news-254]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/NEWS#L7644-L7651
[news-258]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/NEWS#L2858-L2861
[man-run-more]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/man/systemd-run.xml#L192-L197
[man-run-expansion]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/man/systemd-run.xml#L102-L105
[man-service-dollar]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/man/systemd.service.xml#L1685-L1686
