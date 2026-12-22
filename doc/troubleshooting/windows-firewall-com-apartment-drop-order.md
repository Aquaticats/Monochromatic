# `wfwc.exe` exits with 0xC0000005 after printing correct output

**Symptom.** Every command works. The output is complete and correct. Then the
process exits with `-1073741819` (`0xC0000005`, `STATUS_ACCESS_VIOLATION`)
instead of `0`. Nothing is printed to stderr, and a debug build behaves the same
as a release one.

Because the crash is *after* all output, this is invisible interactively — the
terminal shows a perfect run. It only surfaces when something checks the exit
code:

```powershell
.\target\debug\wfwc.exe rule list --all --json > $null
"$LASTEXITCODE"     # -1073741819
```

Which is how it was found: a PowerShell pipeline comparing wfwc's rule count
against `Get-NetFirewallRule` reported a non-zero exit despite printing the
right numbers.

## Cause

Rust runs a type's `Drop::drop` body **first**, and drops that type's **fields
afterwards**. The original `ComFirewall` relied on the opposite:

```rust
pub struct ComFirewall {
    policy: INetFwPolicy2,   // a COM interface pointer
    _not_send: PhantomData<*const ()>,
}

impl Drop for ComFirewall {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };   // tears down the apartment...
    }
}                                      // ...and THEN `policy` is Released
```

`CoUninitialize` tears down the thread's COM apartment. Only then does `policy`
go out of scope and call `Release` on an interface belonging to an apartment
that no longer exists — a use-after-free, which the CRT reports as an access
violation during process teardown.

The ordering is documented Rust behaviour, not a subtlety of the `windows`
crate: `Drop::drop` runs, then fields drop in declaration order. It is easy to
get backwards because the mental model "the destructor is the last thing that
happens" is true for the *type* and false for its *fields*.

## Fix

Wrap the interface in `ManuallyDrop` so the automatic field drop is suppressed,
then release it explicitly, before the apartment:

```rust
policy: ManuallyDrop<INetFwPolicy2>,

impl Drop for ComFirewall {
    fn drop(&mut self) {
        unsafe {
            ManuallyDrop::drop(&mut self.policy);   // Release the interface
            CoUninitialize();                       // then drop the apartment
        }
    }
}
```

`ManuallyDrop<T>` still `Deref`s to `T`, so no call site changes.

## Why the `!Send` marker matters here too

`CoInitializeEx` and `CoUninitialize` are **per-thread**. If a `ComFirewall`
could be moved to another thread, its `Drop` would call `CoUninitialize` on a
thread that never initialised COM, while leaking the apartment on the thread
that did. The `PhantomData<*const ()>` field makes the type `!Send`, so the
compiler rejects that outright.

This is why `wfwc-svc` confines every firewall call to one dedicated worker
thread and communicates with it over a channel, rather than sharing a
`ComFirewall` between threads.

## How to catch this class of bug

Interactive testing will not. Assert on the exit code:

```powershell
.\target\debug\wfwc.exe <cmd> > $null 2>&1; if ($LASTEXITCODE -ne 0) { throw "exit $LASTEXITCODE" }
```

The integration-test task (`mise run test:integration`) constructs and drops a
`ComFirewall` per test, in its own process under nextest, so a regression here
fails the suite rather than hiding behind correct-looking output.
