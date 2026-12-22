# Junctions: always followed, and always resolved

## Two findings, measured

### 1. Windows Firewall does not match junction paths

Tested on Windows 11 IoT Enterprise LTSC 2024 with a copy of `curl.exe`,
a junction `link\ -> real\`,
and one block rule at a time:

- `link\curl.exe`:
  - Invoked via `link\curl.exe`:
    **HTTP 200 — not blocked**
  - Invoked via `real\curl.exe`:
    HTTP 200 — not blocked
- `real\curl.exe`:
  - Invoked via `link\curl.exe`:
    **blocked** (exit 7)
  - Invoked via `real\curl.exe`:
    **blocked** (exit 7)

A rule naming the junction path did nothing *even when the program was launched through that exact path*.
`Get-NetFirewallApplicationFilter` confirmed the rule had stored the string verbatim.
Windows Filtering Platform resolves an image to its canonical path before matching,
so the link path never appears.

This is the worst failure shape wfwc can produce:
accepted by the API,
correct in `wf.msc`,
silently ineffective.

**Consequence:**
the walker records the **canonical** path for every executable,
and that is what goes into `ApplicationName`.

### 2. Version-managed tooling puts everything behind a junction

`mise` installs each version as a junction into a content-addressed store:

```text
C:\Users\user\AppData\Local\mise\installs\claude\2.1.220
  -> C:\Users\user\AppData\Local\mise\http-tarballs\44e97696a2f4dd73bb58...
```

`scoop`,
`nvm`,
and `pnpm` do comparable things.
So for a large class of
programs — including the ones a developer most wants to allowlist — the executable is *always* behind a link.

## Why there is no `--follow-links` flag

There was one,
briefly.
It was wrong,
for a reason worth recording.

A flag has to default one way.
Either default is a silent failure:

* **Default off** — `wfwc block <mise-managed-tool>` reports "covers 0 executable(s)" and creates nothing.
  The user has asked for protection and received none.
* **Default on,
  no other change** — a junction can pull `C:\Windows\System32`
  into a watch the user pointed at their Downloads folder.

And the flag itself is cognitive overhead on a question the user has no way to
answer without first knowing that their toolchain uses junctions,
which is exactly the thing they should not need to know.

So:
**links are always followed**,
and the one genuinely dangerous case is **refused with an error** rather than governed by a flag.

## What is refused

A link is refused only when *both* hold:

1. its target lies outside the watch root,
   and
2. the target is inside `C:\Windows`,
   or is a drive/UNC-share root.

The second list ([`SYSTEM_DIRS`]) is deliberately narrower than the forbidden-watch-root list.
`C:\Users` and `C:\ProgramData` appear in the latter
because watching either *wholesale* is a mistake — but a link *target* inside them is entirely ordinary,
since that is where every version-managed toolchain installs.
Refusing those would break the case that motivated all of this.

A refusal is reported as `REFUSED to follow <link>` with the target and the reason,
not as a quiet note.

## Logical vs real

Following links creates a second requirement that pulls the opposite way.
The walker therefore carries both forms of every path:

```rust
//! The two forms of one found program.

/// One program found under a watched folder.
pub struct FoundExe {
    /// Where the walk found it, under the watched folder.
    pub logical: PathBuf,
    /// The resolved path, which rules name.
    pub real: PathBuf,
}
```

* **Ownership** (`own.rs`) is judged on `logical`.
  Using `real` would mean a followed junction escaped its own watch — the target is outside the root,
  so no watch would claim it and it would get no rules.
* **The rule** names `real`.
  Using `logical` would mean the rule never matches,
  per finding 1.

Conflating them fails in one direction or the other,
always silently.
Four tests in `reconcile_tests.rs` pin both halves,
including the case where the target is on a different drive entirely.

## Consequence for version bumps

When mise updates a tool,
the junction repoints at a new hash directory.
The next sweep resolves it,
sees a rule naming a path that no longer exists and an executable with no rule,
and issues one removal plus one addition.
Nothing has to know that a "version bump" happened — it falls out of comparing desired against actual.

This does mean a version bump leaves the tool **unprotected until the next reconcile**.
With the service running that is seconds;
without it,
until the next `wfwc sync`.
For an allowlist under default-deny that inverts to something sharper:
the tool loses network access until then.
Run the service if you depend on this.
