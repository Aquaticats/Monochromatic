# `mpm-shadow 0.2.7-alpha.47` aborts when a host lookup cannot start a thread

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/Cargo.toml` is now `package/chromapm/cli/Cargo.toml`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/http/the_real_client_over_hyper.rs` is now `package/chromapm/cli/src/toolchain/http/the_real_client_over_hyper.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

## Symptom

At 2026-12-13T13:40:01+00:00 Codex ran the published GNU Linux binary without a lockfile
and a request for `cargo:fd-find@latest`.
A disposable container refused new threads.
The command `mpm-shadow update` stopped on signal 6 and wrote no lock.
Its error read

```text
# stderr from mpm-shadow update
OS can't spawn worker thread: Resource temporarily unavailable (os error 11)
```

The same failure appeared with a plan covering crates.io,
npm and PyPI.
These runs deliberately imposed the refusal.
They do not measure how often a real workstation reaches a task limit.

## Root cause

The panic named `hyper-util-0.1.22/src/client/legacy/connect/dns.rs:122:24`.
The [default resolver at lines 121 to 125][resolver] submits the system address lookup to Tokio.

```rust
// hyper-util/src/client/legacy/connect/dns.rs:121
fn call(&mut self, name: Name) -> Self::Future {
    let blocking = tokio::task::spawn_blocking(move || {
        (&*name.host, 0)
            .to_socket_addrs()
            .map(|i| SocketAddrs { iter: i })
```

When the operating system refuses a thread and no worker can take the job,
[Tokio 1.54.2 at lines 496 to 500][empty] reports `NoThreads`.
When a worker is already busy,
a temporary refusal can leave the job for that worker.

```rust
// tokio/src/runtime/blocking/pool.rs:496
Err(e) => {
    // The OS refused to spawn the thread and there is no thread
    // to pick up the task that has just been pushed to the queue.
    return Err(SpawnError::NoThreads(e));
}
```

[The blocking submission at lines 385 to 387][panic] panics on this error.

```rust
// tokio/src/runtime/blocking/pool.rs:385
Err(SpawnError::NoThreads(e)) => {
    panic!("OS can't spawn worker thread: {e}")
}
```

The release profile in `package/mpm-shadow/cli/Cargo.toml:110` stops the process at a panic.

```toml
# package/mpm-shadow/cli/Cargo.toml:110
panic = "abort"
```

## Verification

Inside a fresh rootless Linux container with networking disabled,
mount the binary read-only at `/test-mpm`.
Run the following Python program as a user subject to `RLIMIT_NPROC`.
It creates a private home and applies the limit only to the child.
A process exempt from this limit cannot reproduce the refusal with this fixture.

```python
# Disposable container input for Python 3
import json, os, resource, subprocess
from pathlib import Path
os.environ.update(HOME="/disposable", LC_ALL="C", TMPDIR="/disposable")
Path("/disposable").mkdir(mode=0o700)
os.chdir("/disposable")
tool = dict(request="cargo:fd-find@latest", route="cargo-binstall",
            manager="cargo", packageId="fd-find", bins=["fd-find"])
plan = dict(schemaVersion=1, tools={"cargo:fd-find": tool})
Path("chromapm.plan.jsonc").write_text(json.dumps(plan))
def refuse_threads():
    resource.setrlimit(resource.RLIMIT_NPROC, (1, 1))
p = subprocess.run(["/test-mpm", "update"], preexec_fn=refuse_threads)
print("returncode", p.returncode, "lockfile", Path("chromapm.lock.json").exists())
```

- The GNU binary from `monochromatic-mpm-shadow-v0.2.7-alpha.47` printed the panic.
  Python reported `returncode -6 lockfile False`.
- At 2026-12-13T13:43:18+00:00 the GNU binary from `monochromatic-mpm-shadow-v0.2.7-alpha.48` named `cargo:fd-find`,
  reported `cannot start a host lookup thread: Resource temporarily unavailable (os error 11)`
  and returned `1` with no lockfile.
- With a separate local HTTPS fixture,
  zero spare threads left all six remote requests unresolved.
  A pinned Cargo version still resolved locally.
  With one spare thread the six remote lookups finished and wrote the expected versions in plan order.
- With room for concurrent workers the fixture observed all three registry hosts at once
  and at most one active request per host.
  An HTTP 503 for one npm tool held that tool while the other five were written.
  The command returned `3`.

## Verified workarounds

Install the published fix from a plan containing `mpm-shadow`.
If the old binary cannot resolve a host at all,
run the update where a thread can start and use the resulting lock with the downloaded archives.

```sh
# Repository root with the toolchain plan
mise run chromapm:update -- mpm-shadow
mise run chromapm:install -- --frozen-lockfile
```

Commit `6cb4be49b2` ships the resolver wired in
`package/mpm-shadow/cli/src/toolchain/http/the_real_client_over_hyper.rs:103`.

```rust
// package/mpm-shadow/cli/src/toolchain/http/the_real_client_over_hyper.rs:103
let resolver = SystemResolver::new();
let mut tcp = HttpConnector::new_with_resolver(resolver.clone());
```

The resolver returns an I/O error if it has no worker.
An existing worker can drain the queue when another thread cannot start.
This preserves error reporting and can reduce overlap.
A remote lookup still needs a worker.

```rust
// package/mpm-shadow/cli/src/toolchain/http/resolving_hosts_when_threads_are_scarce.rs:134
Err(error) if *workers == 0 => {
    return Err(io::Error::new(
        error.kind(),
        format!("cannot start a host lookup thread: {error}"),
    ));
}
```

## What does not work

The serial release reproduced the failure.
Falling back to serial registry reads alone still reaches the default resolver.
Reserving a worker for every update also produced a warning for a purely local Cargo pin.
The shipped client reserves a worker before concurrent registry reads and starts one on demand for serial reads.

## Upstream filing decision

Codex checked these questions on 2026-12-13T13:44:46+00:00.
Owner review is open.

- Responsibility is shared.
  The panic comes from the observed Tokio branch.
  Choosing a resolver that calls it and building with abort on panic are application decisions.
- A library could expose a fallible submission path.
  The application can already replace its resolver.
- The default connector uses the blocking path.
  No guarantee that the connector returns a recoverable error on the very first refused worker was established.
- The Tokio contribution guide,
  readme,
  issue and pull request templates,
  the hyper-util readme and tracker searches for `AI-generated`,
  `AI policy` and `LLM` showed no stated ban in the checked material.
  Two matches in Tokio reviews describe individual submissions.
- Searches for `NoThreads`,
  `spawn_blocking`,
  `fallible` and the panic text found related Tokio discussions.
  Issue `4955` concerns queue pressure and pull request `8836` concerns a sharded queue.
  Neither describes this complete resolver path.
  The blocking pool history includes `cf4ab4f3b8` on runtime construction.
  The published `tokio-1.54.2` source still contains the panic.
  These checks found no rejection of a fallible resolver.
- Only the mpm client change was prototyped and verified.
  There is no tested library patch covering task ownership after a failed submission.

Nothing to add upstream from this reproduction.
No external issue or comment was sent.

[resolver]: https://github.com/hyperium/hyper-util/blob/7924e45446deb477537eefa8daabdfc2c54a7c6f/src/client/legacy/connect/dns.rs#L121-L125
[empty]: https://github.com/tokio-rs/tokio/blob/6eb667dfcfb290b906e40949bb2eccf27a6212fc/tokio/src/runtime/blocking/pool.rs#L492-L501
[panic]: https://github.com/tokio-rs/tokio/blob/6eb667dfcfb290b906e40949bb2eccf27a6212fc/tokio/src/runtime/blocking/pool.rs#L385-L387
