# What `pnpm update` does with a version on the command line

Measured on 2026-12-01 with pnpm 12.23.0,
`/home/user/Monochromatic/.cache/toolchain-bin/pnpm`,
in disposable folders under a scratch directory,
each with a `HOME` and a store of its own,
so nothing of the account's home or store took part.
The runs are what this file reports:
no page is quoted as evidence here,
and where the page and a run differ,
the run is what stands.

Each case wrote this `package.json` and then ran one command:

```json
{
  "name": "measured",
  "private": true,
  "dependencies": {
    "is-odd": "^1.0.0",
    "is-even": "latest"
  }
}
```

Where a case names another declared range,
that range stood in place of `^1.0.0`.

## The cases

- `pnpm update is-odd@3.0.1` over `^1.0.0`:
  exit 0;
  `dependencies:` printed `+ is-even 1.0.0` and `+ is-odd 3.0.1`;
  the file's `is-odd` became `^3.0.1`,
  and pnpm wrote the dependencies object in alphabetical order,
  because it rewrites `package.json` whole.
- the same command over `~1.0.0`:
  exit 0,
  `~3.0.1` written.
- the same command over `1.0.0`:
  exit 0,
  `3.0.1` written.
- the same command over `latest`:
  exit 0,
  `3.0.1` written.
- `pnpm update is-odd@latest` over `^1.0.0`:
  exit 0,
  `^3.0.1` written.
- `pnpm update is-odd@1` over `^1.0.0`:
  exit 0,
  `is-odd 1.0.0 (3.0.1 is available)` installed,
  `1` written as it was typed.
- `pnpm update 'is-odd@^2.0.0'` over `^1.0.0`:
  exit 0,
  `is-odd 2.0.0 (3.0.1 is available)` installed,
  `^2.0.0` written as it was typed.
- `pnpm update is-odd` with no version over `^1.0.0`:
  exit 0,
  `is-odd 1.0.0` installed,
  and `package.json` unchanged.
- `pnpm update is-odd@1.0.0` over `^1.0.0`:
  exit 0,
  `package.json` unchanged,
  because the range already resolves to that version.
- `pnpm update --lockfile-only is-odd@3.0.1` over `^1.0.0`:
  exit 0,
  `^3.0.1` written,
  and `Done in 104ms` with no install progress.
- `pnpm update is-odd@3.0.1 not-declared@1.0.0`:
  exit 1,
  `ERR_PNPM_UPDATE_VERSION_ON_INDIRECT_DEP`,
  `"not-declared" (requested "1.0.0") is not a direct dependency, so the requested version cannot be recorded.`,
  and `package.json` unchanged:
  the declared name's change was not applied either.
- `pnpm update not-declared@1.0.0` alone:
  the same error and exit 1,
  and `package.json` unchanged.
- `pnpm update is-odd@9.9.9` over `^1.0.0`:
  exit 1,
  `ERR_PNPM_NO_MATCHING_VERSION`,
  `Failed to resolve dependency tree: No matching version found for is-odd@^9.9.9 while fetching it from https://registry.npmjs.org/`,
  `help: The latest release of is-odd is "3.0.1".`,
  and `package.json` unchanged.
- `pnpm update is-even@latest` over `latest`:
  exit 0,
  `is-even 1.0.0` installed,
  and `package.json` unchanged.

## What the runs say as a rule

- A version on the command line is resolved and then written back into the declared range.
  A plain version takes the range operator the declaration already had
  (`^`,
  `~`,
  or none),
  and a range given on the command line is written as it was typed.
- A package the manifest does not declare is refused,
  and nothing is written,
  not even the other names' changes.
- A version the registry does not publish is refused,
  and nothing is written.
- A run whose write would change no byte writes no byte and still exits 0.
- pnpm rewrites `package.json` whole:
  its dependencies come back in alphabetical order,
  and whatever a person wrote around them is not kept.

## How `mpm-shadow update <tool id>@<version>` follows this, and where it does not

- The resolve-then-write order is kept:
  a version this tool cannot resolve leaves both `toolchain.plan.jsonc` and `toolchain.lock.json` as they were,
  because the plan is published only after every lookup answered.
- The write is not whole:
  the plan's text is spliced at that one entry's `request` value,
  so every comment and the layout survive,
  which is the owner's answer of 2026-11-13 for `install <tool>`
  (`doc/decision/mpm-shadow-install-takes-a-tool-owner-answers-2026-11-13.md`).
  The plan is a file people comment;
  `package.json` is not.
- The range operator rule has nothing to carry:
  this tool's requests hold `latest`,
  an exact version,
  a channel or a major line,
  and no `^` or `~`.
  So the version is written as it was typed.
- A tool the plan does not hold is refused before any lookup,
  with exit code 2 rather than pnpm's 1,
  because here the mistake is a name the plan does not hold,
  which is the exit code this command already answers such a name with.
- A version is asked for only where the request's route asks a registry for one:
  an `npm:`,
  `github:` or `pipx:` wheel request fails on a version that does not exist,
  while a `cargo:` request is locked as written
  (`resolve_crate` in `src/toolchain/update_registry.rs`).
  That is what lets a person raise a pinned crate with no network,
  which is the state the sentence printed for an old copy is read in.

The README's "Updating named tools" states these,
and the code that writes the plan is `src/toolchain/plan_request_rewrite.rs`.
This page is where the cases and what the runs printed are kept:
the round that measured them was on 2026-12-01,
and the controls that hold the tool's own behaviour are named there.
