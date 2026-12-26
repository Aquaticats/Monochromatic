# systemd 262.3: when the kernel kills one program in an Odytty terminal, every window, shell and session of that Odytty closes

Status:
**Written by Claude** on 2026-12-25.
The owner chose the setting under "Workaround in force" that day
(question tool,
"Stay open (Recommended)").

## Symptom

The kernel runs short of memory and kills one program.
A second later whole terminal windows are gone,
with every shell and Claude session in them,
although only one program inside was killed.

On 2026-12-25 this closed both running Odytty processes,
with six Claude sessions in one of them.
Why the kernel killed anything that day is
[a page of its own](linux-closes-the-desktop-with-memory-and-swap-free-when-min-ttl-ms-is-1000.md).
The journal shows systemd doing the rest:

```text
16:43:29 app-io.unfinished_works.odytty@e23b….service: The kernel OOM killer killed some processes in this unit.
16:43:29 app-io.unfinished_works.odytty@e23b….service: Killing process 7525 (odytty) with signal SIGKILL.
16:43:29 app-io.unfinished_works.odytty@e23b….service: Killing process 7526 (bash) with signal SIGKILL.
16:43:29 app-io.unfinished_works.odytty@e23b….service: Killing process 1297858 (claude) with signal SIGKILL.
16:43:53 app-io.unfinished_works.odytty@e23b….service: Failed with result 'oom-kill'.
```

## Root cause

KDE starts each Odytty as a systemd service,
and everything started in its windows belongs to that service.
Such a service has `OOMPolicy=stop`,
which is systemd's default:

```c
// src/core/service.c:1262
s->oom_policy = s->cgroup_context.delegate ? OOM_CONTINUE : UNIT(s)->manager->defaults.oom_policy;
```

([line 1262][default-policy].)
When the kernel kills any process of the service,
systemd runs `service_notify_cgroup_oom_event`
([lines 4735 to 4766][oom-event]):

```c
// src/core/service.c:4743
if (s->oom_policy == OOM_CONTINUE)
        return;

// src/core/service.c:4761
case SERVICE_EXITED:
case SERVICE_RUNNING:
case SERVICE_RUNNING_REVALIDATING:
        if (s->oom_policy == OOM_STOP)
                service_enter_stop(s, SERVICE_FAILURE_OOM_KILL);
```

So `stop` ends the whole service for one killed process,
whichever it was,
and `continue` leaves the rest alone.

An earlier reading in the session that wrote this page was wrong:
that the kernel had picked the terminals because they have the same kill priority as the agents.
The journal lines show systemd,
not the kernel,
ending `odytty` and the shells.
Which process the kernel had killed in each window is not known,
because its reports were lost.

## Verification

- systemd 262.3,
  source read at commit `23650e6f09a1` (tag `v262.3`),
  2026-12-25.
- Both units that closed read `OOMPolicy=stop` afterwards,
  and so did the seven opened since.

A throwaway unit limited to 64 MiB,
in which `tail /dev/zero` runs into the limit:

```sh
# doc/troubleshooting/a-memory-kill-inside-a-terminal-closes-every-window-of-it.md
systemd-run --user --quiet --expand-environment=no --no-ask-password --wait --pipe --collect \
  --unit='app-io.unfinished_works.odytty@memorykilltest.service' \
  --property=MemoryMax=64M --property=MemorySwapMax=0 \
  bash -c 'tail /dev/zero; echo "program inside ended $?"; sleep 2; echo "the rest still runs"'
```

What goes on:

- the unit named like an Odytty window,
  with the setting:
  it prints `program inside ended 137` and `the rest still runs`,
  and ends with status 0.

What ends whole:

- the same command under the name `memory-kill-test-control.service`,
  which the setting does not reach:
  it prints `program inside ended 137`,
  never the second line,
  and ends with `Failed with result 'oom-kill'`;
- both Odytty services on 2026-12-25 at 16:43.

## Workaround in force

One file in each of the three folders systemd reads for an Odytty window,
`app-io.unfinished_works.odytty@.service.d`,
`app-io.unfinished_works.odytty-.service.d` and
`app-io.unfinished_works.odytty-.scope.d`,
below `~/.config/systemd/user`:

```ini
# ~/.config/systemd/user/app-io.unfinished_works.odytty@.service.d/20-stay-open-when-a-program-inside-is-killed.conf
[Service]
OOMPolicy=continue
```

(`[Scope]` in the folder for scopes.)
`systemctl --user daemon-reload` gave it to the seven open windows at once,
with their process numbers unchanged.

What it gives up:

- When the kernel picks `odytty` itself,
  its windows still close.
- A window that stays open keeps its memory,
  so the kernel may have to kill more programs one by one.
- `systemd-oomd` ends a whole unit by itself and does not ask for this setting
  ([its page](systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md)).

Other terminals have systemd's default still.

## What does not work

- **Letting the kernel take agent runs first:**
  asked on 2026-12-25 whether runs started by the Pi launcher should get a higher kill priority,
  the owner chose "Same for all".
  It would not have helped here either:
  one killed program of any kind inside a window was enough.

## Upstream filing decision

Nothing to file.

1.  **Is it upstream's fault?**
    No:
    `stop` is the documented default for services,
    and suits one that is a single program.
2.  **Can upstream fix it?**
    Not asked,
    since the first constraint fails.
3.  **Do they support this use?**
    Yes,
    `OOMPolicy=continue` is made for it.
4.  **Would they welcome a report?**
    Not looked up,
    for the same reason.
5.  **Would they likely fix it?**
    Not looked up,
    for the same reason.
6.  **Is there a prototype?**
    None is needed.

[default-policy]: https://github.com/systemd/systemd/blob/23650e6f09a1049b7336be2d3ab9675cdba6d3f8/src/core/service.c#L1262
[oom-event]: https://github.com/systemd/systemd/blob/23650e6f09a1049b7336be2d3ab9675cdba6d3f8/src/core/service.c#L4735-L4766
