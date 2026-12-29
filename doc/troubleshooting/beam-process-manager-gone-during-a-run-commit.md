# Beam's client can end with the sandbox process manager unavailable during a run

Recorded on 2026-12-29 from the run log of 2026-12-28 local time and from the
source of the installed `beam-client` 0.2.245.
A long `mvm --backend beam run-commit` run met the words three times in half an hour,
each time some minutes after the first whole round of a long test run on a 16-vCPU,
32-GiB spot machine.
Beam took all three machines back:
its own records of them say `stop_reason: preempted`.

## Symptom

On 2026-12-28 local time,
three runs of the same test command at Beam ended with status 1,
the status a red test run has.
The first was saved in the agent scratch folder as `beam-process-manager-gone.log` and its end held these lines:

```text
# doc/troubleshooting/beam-process-manager-gone-during-a-run-commit.md -- end of the first run's log, 2026-12-29
! Unable to cancel process 1076: <_InactiveRpcError of RPC that terminated with:
        status = StatusCode.DEADLINE_EXCEEDED
        details = "Deadline Exceeded"
        debug_error_string = "DEADLINE_EXCEEDED:Deadline Exceeded"
>
✗ sandbox process manager address unavailable
[info] [2026-12-29T00:23:56.304Z] [mvm] [createBeamTemplate] saving the Beam template gp-fr12
[info] [2026-12-29T00:23:57.077Z] [mvm] [beamRunCommit] destroying mvm-gp-fr-ed27e
[info] [2026-12-29T00:24:01.025Z] [mvm] [beamDestroy] VM gp-fr-ed27e destroyed: Beam's listing no longer names mvm-gp-fr-ed27e
```

mvm treated the status 1 as the command's own,
saved a template from the machine,
and destroyed it.
The other two runs ended at 19:50:10 and 19:52:51 local time with status 1;
their logs were overwritten,
so whether they printed the same words is not known.
The same runs of the same size ended well at 17:40.

## What the installed client source shows

The installed `beam-client` 0.2.245 runs streaming `beam vm exec` through `exec_vm` in `beta9/cli/vm.py`.
For a foreground call without `--json`,
`exec_vm` calls `exec_container` from `beta9/cli/container.py`
(`beta9/cli/vm.py:1001-1002`).

In `exec_container`,
the command's two output streams are copied by threads and its status is waited
for in another thread (`beta9/cli/container.py:112-122`).
When any exception escapes that block,
the `except BaseException` handler tries to cancel the guest process when its local `exit_code` is still below zero,
under a three-second RPC bound (`beta9/cli/container.py:127-134`).
If that cancel call itself raises,
the handler prints the first line through `terminal.warn`
(`beta9/cli/container.py:135`):

```python
# beta9/cli/container.py:134-135, installed beam-client 0.2.245 (beta9 0.1.303)
                except Exception as exc:
                    terminal.warn(f"Unable to cancel process {process.pid}: {exc}")
```

The log's first line is that warning with a gRPC `DEADLINE_EXCEEDED` error.
`terminal.warn` prints `! ` and the text on standard error
(`beta9/terminal.py:117-118`).

The same original exception is re-raised and caught by the outer handler
(`beta9/cli/container.py:141-153`).
A `grpc.RpcError` is raised again without `terminal.error`;
any other exception in that list is printed by `terminal.error(str(exc))`,
which writes `✗ <text>` on standard error and exits 1
(`beta9/terminal.py:128-160`):

```python
# beta9/cli/container.py:141-153, installed beam-client 0.2.245 (beta9 0.1.303)
    except (
        SandboxConnectionError,
        SandboxProcessError,
        OSError,
        UnicodeError,
        grpc.RpcError,
    ) as exc:
        if timed_out and isinstance(
            exc, (SandboxConnectionError, SandboxProcessError, grpc.RpcError)
        ):
            terminal.error(f"Command timed out after {timeout:g}s")
        if isinstance(exc, grpc.RpcError):
            raise
        terminal.error(str(exc))
```

The second line is that `terminal.error(str(exc))`.
The installed client holds no copy of
`sandbox process manager address unavailable`
(a search over its `beta9` package finds none),
so the text is the `error_msg` of a response the client received.
Two paths raise a listed exception with such a response message:
`Sandbox.connect` raises `SandboxConnectionError(response.error_msg)` when the
`PodSandboxConnect` answer is not ok (`beta9/abstractions/sandbox.py:373`),
and `SandboxProcess.status` raises `SandboxProcessError(response.error_msg)`
when its status answer is not ok
(`beta9/abstractions/sandbox.py:1537`);
the process output reads raise the same error type from their answers
(`beta9/abstractions/sandbox.py:1597` and `:1610`).
An actual gRPC transport exception would be re-raised by the `grpc.RpcError` branch and would not print the `✗` line.

So the source shows only this:
the client lost a sandbox or process RPC answer,
or could not connect to the sandbox process manager,
then failed to cancel the guest process as well.
The first line says only that cancelling the process did not answer within its bound.
The second says only that Beam answered a sandbox or process RPC with the
message `sandbox process manager address unavailable`.
Neither line says whether the machine was reclaimed,
whether its sandbox or VM ended,
or whether only the connection or process manager was lost.

## What Beam's documentation says about spot machines

Beam's Capacity Tiers page,
read on 2026-12-29
([Capacity Tiers](https://docs.beam.cloud/v2/compute/capacity-tiers.md)),
says:

- Spot uses spare capacity and may be interrupted with 30 seconds' notice.
- Spot sandboxes terminate when reclaimed;
  persistent mounts survive,
  while process state and temporary files do not.
- Spot virtual machines receive a 30-second graceful shutdown window on preemption;
  the disk and URLs remain,
  while memory is lost;
  start a preempted VM explicitly with `beam vm start <name>`,
  and incoming traffic does not restart it;
  the VM details show the preemption reason.
- `Shared` and `Performance` are not preemptible.

Beam's Lifecycle page,
read on 2026-12-29
([Lifecycle](https://docs.beam.cloud/v2/vm/lifecycle.md)),
lists VM states `starting`,
`running`,
`stopping`,
`stopped`,
`paused` and `error`.
The installed client's table also names `queued` and `deleted`
(`beta9/cli/vm.py:545-552`).

## What follows and what does not

From the source and those pages,
the two client lines are consistent with three different states:
a spot VM or sandbox taken back and stopped or terminated,
a sandbox or VM ended or removed,
or only the connection or sandbox process manager address lost while the machine still runs.
The lines alone do not tell them apart.

The machine's state in Beam's listing is what tells them apart.
A machine absent from `beam vm list`,
or listed in `stopping`,
`stopped`,
`error`,
`deleted` or `paused`,
no longer runs the command.
A machine listed as `running` or `starting` still stands.

Beam keeps the records of ended machines,
and they tell the three states apart afterwards.
`beam --no-input vm list --all --json`,
asked on 2026-12-28 at 20:43 local time,
holds `stop_reason: preempted` and `last_exit_code: 562` for each of the three machines.
The machine that was stopped by hand for the real run holds no `stop_reason` and `last_exit_code: 560`.
The same list names 50 spot machines with `stop_reason: preempted`:
31 of them lived five minutes or less when Beam took them back,
the median four minutes and the longest 65.
On 2026-12-28 (UTC) it was 10 of the 653 spot machines made that day.

## What mvm does now

For `run-commit`,
`exec` and `run` at Beam,
mvm recognises the client's last line `✗ sandbox process manager address unavailable`
on standard error and asks Beam once with `beam vm list` whether the machine still runs.

- When Beam's listing no longer names the machine,
  or names it in a state other than `running` or `starting`,
  the run ends with status 121 and `runCommitMachineGoneSentence` naming the machine and provider.
  A record with `stop_reason: preempted` makes the sentence say that Beam took the spot machine back;
  another reason in `stop_reason`,
  `crash_reason` or `error` stands in the sentence with provider identifiers masked.
  No template is saved from a gone machine and no result file is pulled.
- When the listing still names the machine as `running` or `starting`,
  the run ends with status 123 and `connectionBrokeWhileRunningSentence`,
  keeps no template and pulls no result.
- When the listing gives no answer,
  the run ends with status 123 and a sentence saying Beam could not be asked.

A command that prints the same words itself and exits 1 keeps its own status 1
and its output.
The streaming `beam vm exec` wrapper prints an end marker on standard error
after the guest script has exited and the filter removes that marker before forwarding.
mvm reads the client's lines only after the last marker.
The command's own words come before the marker,
so they are not taken for the client's.
For `exec` and `run`,
where JSON mode keeps the command's stderr inside the JSON answer on standard output,
the client's own lines are checked only on the client's standard error and the command's output is returned unchanged.

A machine that is already absent when `run` or `run-commit` reaches its destroy no longer fails the destroy:
a gone machine gets no template,
its destroy confirms nothing is left,
and the run reports status 121 rather than a destroy error.

## Verification

The stand-in Beam tests are in
`package/mvm/cli/src/backend/beam/a-client-that-lost-its-process-manager-is-not-a-failed-command.unit.test.ts`.
Before the change,
the gone cases ended with status 1 instead of 121,
the still-running cases ended with status 1 instead of 123,
and the run-commit command-own case leaked the new end marker into standard error.
After the change,
all ten cases of that file pass.

One real run on 2026-12-29 used
`mvm --backend beam run-commit --name beam-gone-01 --vcpus 2 -- sh -c 'echo mvm-gone-real-started; sleep 180'`.
After `mvm-gone-real-started` arrived on standard output,
Beam's own client ended the machine from outside with
`beam --no-input vm stop mvm-beam-gone-01-e0c57` while the command slept.
The run exited with status 121.
Its end on standard error was:

```text
# doc/troubleshooting/beam-process-manager-gone-during-a-run-commit.md -- end of the real run, 2026-12-29
! Unable to cancel process 930: <_InactiveRpcError of RPC that terminated with:
        status = StatusCode.DEADLINE_EXCEEDED
        details = "Deadline Exceeded"
        debug_error_string = "DEADLINE_EXCEEDED:Deadline Exceeded"
>
✗ sandbox process manager address unavailable
mvm: the machine mvm-beam-gone-01-e0c57 on beam is gone, so the run cannot read the command's output or exit status any more; the command is lost with the machine
[error] [2026-12-29T01:24:37.791Z] [mvm] [beamRunCommit] the connection to the machine was lost (the command stream ended with status 121), so no template is saved from this run
[info] [2026-12-29T01:24:37.792Z] [mvm] [beamRunCommit] destroying mvm-beam-gone-01-e0c57
[info] [2026-12-29T01:24:38.583Z] [mvm] [beamDestroy] destroying mvm-beam-gone-01-e0c57
[info] [2026-12-29T01:24:41.708Z] [mvm] [beamDestroy] VM beam-gone-01-e0c57 destroyed: Beam's listing no longer names mvm-beam-gone-01-e0c57
```

No template was saved,
the machine was destroyed,
and `mvm --backend beam list --prefix beam-gone` answered `no VM begins this round's prefix`.

## Verified workarounds

- Run the work again on another machine or provider when a Beam run ends with
  status 121 and a sentence says the machine is gone.
  Tradeoff:
  the lost command's work must run from the start,
  because its output and exit status are gone with the machine.
- Let a command that itself prints `✗ sandbox process manager address unavailable` end with its own status.
  Tradeoff:
  mvm checks the client's lines only after the guest script's end marker.

## What does not work

- Treating status 1 with those words as the command's own failure.
  The client also exits 1 when it loses the sandbox process manager,
  so a red test status cannot be told from the client's own failure by status alone.
- Reading the words anywhere in standard error.
  A command can print the same words itself;
  only text after the guest script's end marker belongs to the client.
- Assuming a spot machine was taken back whenever these lines come.
  A machine stopped by hand ends the client with the same two lines;
  only the machine's record tells them apart.

## Upstream filing decision

No upstream issue was filed.
The client's lines come from its ordinary error path,
and Beam's documented spot behavior says a preempted VM is stopped with its disk and URLs remaining.
Nothing recorded here shows a client or provider defect.
