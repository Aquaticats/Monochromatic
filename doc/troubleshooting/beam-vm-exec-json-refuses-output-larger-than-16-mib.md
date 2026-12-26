# `beam vm exec --json` refuses a command's output larger than 16 MiB

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-25.
What is done:
the real probe is recorded and mvm now reports the refusal in one sentence and
quotes what arrived by its ends.
What is checked:
one real invocation with `beam-client` 0.2.245,
the installed client source,
and the package's stand-in tests.
What is open:
no upstream issue was filed,
and the lost output and exit status stay lost.

## Symptom

On 2026-12-25,
with the installed `beam-client` 0.2.245 (`beta9` 0.1.303),
`mvm --backend beam exec <machine> -- 'yes A | head -c 100000000'`
on a small Beam machine exited 1 and printed nothing on standard output.
Standard error was:

```text
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- stderr of the real command
mvm: the beam command for vm exec printed no JSON (exited 1): Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)
```

The guest command's output and exit status were lost,
and the message named neither the command nor why the output was refused.

## Root cause

`beam vm exec --json` collects each of the guest command's streams whole and
prints them inside one JSON answer.
The client caps gRPC messages at 16 MiB in `beta9/channel.py:47` and installs
that cap as the channel's receive and send limit at `beta9/channel.py:187-191`:

```python
# beta9/channel.py:47, installed beam-client 0.2.245 (beta9 0.1.303)
GRPC_MAX_MESSAGE_SIZE = 16 * 1024 * 1024
```

```python
# beta9/channel.py:187-191, installed beam-client 0.2.245 (beta9 0.1.303)
        if options is None:
            options = [
                ("grpc.max_receive_message_length", GRPC_MAX_MESSAGE_SIZE),
                ("grpc.max_send_message_length", GRPC_MAX_MESSAGE_SIZE),
            ]
```

In JSON mode,
`beta9/cli/vm.py:969-993` waits for the command and then calls
`process.stdout.read()` and `process.stderr.read()` for the whole streams:

```python
# beta9/cli/vm.py:981-993, installed beam-client 0.2.245 (beta9 0.1.303)
            if not detach:
                try:
                    result.update(
                        exit_code=process.wait(timeout or None),
                        stdout=process.stdout.read(),
                        stderr=process.stderr.read(),
                    )
                except (KeyboardInterrupt, Exception):
                    with suppress(Exception):
                        process.kill()
                    raise
        if as_json:
            terminal.print_json(result)
```

Each read is one unary `PodSandboxStdout` or `PodSandboxStderr` RPC in
`beta9/abstractions/sandbox.py:1587-1611`:

```python
# beta9/abstractions/sandbox.py:1587-1598, installed beam-client 0.2.245 (beta9 0.1.303)
    def _stdout(self) -> str:
        response = self.sandbox_instance.stub._unary_unary(
            "/pod.PodService/SandboxStdout",
            PodSandboxStdoutRequest,
            PodSandboxStdoutResponse,
        )(
            PodSandboxStdoutRequest(container_id=self.sandbox_instance.container_id, pid=self.pid),
            timeout=SANDBOX_OUTPUT_RPC_TIMEOUT_SECONDS,
        )
        if not response.ok:
            raise SandboxProcessError(response.error_msg)
        return response.stdout
```

For the 100,000,000-byte stdout of the probe,
the JSON answer was 100,000,007
bytes,
above 16,777,216,
so the gRPC receive failed and the client printed the
`ResourceExhausted` error above and no JSON.
The streaming path used by `run-commit` reads each stream as a series of
chunks (`beta9/cli/container.py:112-118` submits `_copy_output` for both streams,
and `:161-165` writes each chunk as it arrives),
but a single response over 16,777,216 bytes still fails with the same ceiling.
A real probe on 2026-12-26 with `beam-client` 0.2.245 on a small Beam machine
ran a command that printed 20 MiB of small lines to standard error and ended
with status 7:

```text
# doc/troubleshooting/beam-vm-exec-json-refuses-output-larger-than-16-mib.md -- stderr of the real streaming probe
✗ rpc error: code = ResourceExhausted desc = grpc: received message larger than 
max (20971527 vs. 16777216)
```

In that probe no line of the 20 MiB response arrived,
while a first 1 MiB printed a second earlier arrived whole before the same
error;
the client stopped a command that was still sleeping after its output,
and a command that exited right after writing left its status file.
Ten MiB on standard output and ten MiB on standard error together succeeded,
so the ceiling applies to each stream's response separately,
not to both streams summed.

## Verification

Version under test:
`beam, version 0.2.245`,
installed `beta9` 0.1.303.

The failing catalog is a guest command printing more than the client's message
ceiling:

```sh
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- the probe
launcher exec -- mvm --backend beam exec <a Beam machine> -- 'yes A | head -c 100000000'
```

The working catalog is the same command after mvm's sentence and with the
output going to a file in the guest,
then brought back through a pull;
a command
whose output stays below 16 MiB keeps the JSON answer.

## Verified workarounds

- Write the command's output to a file in the guest and bring the file back
  with `mvm pull` or `--pull` of `mvm run-commit`.
  The command's output is then
  not part of the `vm exec --json` answer.
  Tradeoff:
  the exit status is not
  carried by the pull,
  so a failure's status is seen separately.
- Run the command through `mvm run-commit`,
  whose shared guest command script leaves the command's exit status in
  `/root/.mvm/command-status` when it ends.
  When the streaming client refuses an oversized response,
  `run-commit` reads that file with one short exec,
  ends with the command's own status and still brings back its `--pull` files;
  without the file it says in words what was lost and how to avoid it.
  Tradeoff:
  the oversized response's lines are still lost,
  a command the client stopped leaves no status file,
  and `run-commit` needs a pushed commit and a worktree template.
- mvm now catches this refusal in `execResultOf` and prints one sentence naming
  the guest command,
  saying its output was larger than Beam passes on and how
  to get it,
  and quoting what arrived by its beginning and end with the count
  left out.
  Tradeoff:
  the lost output and exit status are still not recovered.

## What does not work

- Raising the client's gRPC message ceiling from mvm is not available:
  mvm runs
  `beam` as installed and does not rewrite its source or settings.
- Using the streaming `beam vm exec` path for every `mvm exec` was not chosen:
  `mvm exec`,
  `mvm push` and `mvm pull` read the JSON answer's exit code and
  separate streams,
  and a sentence about the limit is simpler than a second
  streaming capture path.

## Upstream filing decision

Nothing to file.
Constraint 1 fails:
the behaviour is the client's own configured 16 MiB gRPC
message ceiling (`beta9/channel.py:47` and `:187-191`),
not an unintended
failure,
and the streaming path already offers a way around it.
No upstream issue,
comment or prototype was made;
the fix stays at mvm's
boundary.
