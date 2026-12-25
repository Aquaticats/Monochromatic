# uutils `env --default-signal` on Ubuntu 26.04 resets a signal's action and leaves it blocked

Status:
unapproved and non-final,
written by Claude on 2026-12-24,
citing no owner acceptance and no review by another vendor.

## Symptom

A process that blocks `SIGUSR1` and becomes another program through `/usr/bin/env --default-signal=USR1`
hands on a signal that is still blocked,
where GNU `env` hands it on unblocked.
On `ubuntu-latest`,
which is Ubuntu 26.04 since its image of 20261214,
a program started that way printed `SigBlk: 0000000000000200`.
When `SIGPIPE` is named,
this `env` also adds `RUST_SIGPIPE=default` to the environment of the program.

## Root cause

GNU `env` adds a signal given its default action to the set it unblocks
([`src/env.c`](https://github.com/coreutils/coreutils/blob/9530a14420fc1a267e90d45e8a0d710c3668382d/src/env.c#L783-L786)):

```c
// src/env.c
case DEFAULT_SIGNAL_OPTION:
  parse_signal_action_params (optarg, true);
  parse_block_signal_params (optarg, false);
```

uutils `env` only sets the action
([`src/uu/env/src/env.rs`](https://github.com/uutils/coreutils/blob/9abc6e47fadcb0db1fd69bbd598c660ca270780d/src/uu/env/src/env.rs#L1472-L1540)):

```rust
// src/uu/env/src/env.rs
SignalActionKind::Default => reset_signal(sig_value)?,
```

and `reset_signal` calls `libc::signal(sig, libc::SIG_DFL)`,
which leaves the signal mask as it was.

## Verification

The lines were read with `gh api` at GNU coreutils `v9.4` and at uutils `main` of 2026-12-24;
the links were not opened in a browser.
The behaviour of uutils was seen on a runner only,
in [run 51700023453](https://github.com/Aquaticats/Monochromatic/actions/runs/51700023453):
image `ubuntu-26.04` of 20261214.36.1,
a Node started with `--disable-sigusr1` that became the program through `env`.
On the development computer,
GNU coreutils 9.12,
the same start printed zeros.

Unblocks:

-   GNU `env` (seen on 9.12;
    the code at `v9.4`).

Leaves blocked:

-   uutils `env` of the Ubuntu 26.04 runner image.

## Verified workarounds

Go through `env` only when its `--version` says `GNU coreutils`,
as `package/monorepo-task/core-exec/src/pants-hand-over.ts` does.
Tradeoff:
with uutils `env` a blocked signal stays blocked.

## What does not work

-   `--default-signal` of uutils `env`:
    the case above.
-   `--block-signal`:
    it blocks,
    and uutils `env` has no option that unblocks.

## Upstream filing decision

`.out-of-scope/` was checked on 2026-12-24:
no entry covers uutils.
Nothing was posted.

Searched on 2026-12-24,
issues and pull requests of `uutils/coreutils`:
`env default-signal unblock`,
`env default-signal blocked`,
`env signal mask unblock`.
The nearest,
[uutils/coreutils#15187](https://github.com/uutils/coreutils/issues/15187) and
[uutils/coreutils#15186](https://github.com/uutils/coreutils/issues/15186),
are about the order of the signal options and what `--list-signal-handling` prints.

The six constraints:

1.  Upstream's fault:
    yes,
    uutils sets out to behave as GNU does.
2.  Can upstream fix it:
    yes.
3.  Supported use:
    yes,
    the option is offered.
4.  Contributions welcome:
    yes,
    with AI assistance the contributor understands and answers for
    ([AI policy](https://github.com/uutils/coreutils/blob/main/CONTRIBUTING.md#ai-policy)).
5.  Likely to fix:
    plausible.
6.  Prototyped fix:
    no. The work that found this did not cover building uutils.

Do not file as-is:
the sixth constraint is not met.
The readiness check was not run:
neither the latest release of uutils nor a local reproduction.
Filing puts the poster's account before strangers,
so whether to file at all is the poster's decision.

~~~markdown
env: --default-signal does not unblock the signal, GNU env does

With SIGUSR1 blocked in the caller, `env --default-signal=USR1 grep SigBlk /proc/self/status`
prints `SigBlk: 0000000000000200` with uutils env and `0000000000000000` with GNU env.
GNU's env.c also removes such a signal from the mask
(`parse_block_signal_params (optarg, false)` in the `DEFAULT_SIGNAL_OPTION` case).
~~~
