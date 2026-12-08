# A platform with no artifact row is told the state and a step that settles it

Recorded 2026-12-07T20:29:09-05:00.
Unapproved and non-final:
the round that wrote this did the work and checked it;
the owner declares completion.

## What the sentence said before

`artifact_for_host` printed one sentence when the lock held no row for the running host's platform:

> the toolchain lock has no artifact for `<tool>` on `<platform>`;
> run `<update>` on a machine that resolves it,
> or add the platform to the plan

The source wrote its three substitutions as `{}` in one `format!` call;
the names in angle brackets above stand for them,
in the words they print.

Neither clause could settle that state.

`update` writes the same lock wherever it runs:
which rows a release gets is read from that release's asset names and from the platform id,
never from the host (`src/toolchain/update_github_assets.rs`,
the guard in `score`,
and `src/toolchain/update_github.rs`,
the loop over `LINUX_PLATFORMS`).
So no machine resolves a row a release does not name.

And the plan has no field that adds a platform:
every downloaded tool is recorded for the four Linux platform ids only
(`src/toolchain/update_resolve.rs`,
`LINUX_PLATFORMS`),
and a lock row keyed by any other id is refused when the lock is read
(`src/toolchain/model_decode/the_artifacts_and_their_digests.rs`).

## The states that reach the sentence

- The host's platform is one of the four the lock records,
  and the entry's release carries no asset the chooser takes for it:
  a `-musl` platform where no asset's name says `musl`,
  a CPU the release ships no build for,
  or an `options.asset` glob that matches none of the names it does carry.
  A glob cannot add a name,
  so it is not the way out.
- The host's platform is not one of the four,
  where no plan and no release can write a row.

A third shape,
an entry with no artifact rows at all,
is reachable only through a route that reads no artifact row,
and those routes never call this function.

## What the sentence says now

It names the tool,
the platform,
the four ids a lock records,
the rule that left the row out,
and that no other machine and no glob settles it;
then two steps:

- a version whose release carries a build the platform can take,
  written into the plan's request,
  followed by the named `update` of the run's own scope and an install;
- an install that reads no artifact row:
  a `cargo:`,
  `npm:`,
  `pipx:` or `go:` request,
  the program's own installer,
  or the system package manager.

A platform the lock never records is told that no plan and no release gives it a row,
and is printed no `update` at all,
because none can settle that state.

## The step a control shows working

`src/toolchain/update_resolve_tests.rs`,
`a_pinned_version_whose_release_names_a_musl_build_gives_a_musl_platform_its_row`
stages a stand-in release whose names say `musl` for both CPUs against one that names none,
and shows both `musl` rows appearing once the plan's request names the version whose release carries them.
The reason the pin is what does it:
an exact request the lock already holds keeps its own rows,
and a version the lock does not hold is looked up like any other request
(`src/toolchain/update_resolve.rs`,
`resolve_origin`).

## The keys this state has already taken out of the lock

Measured with this command from the repository root:

```sh
python3 -I -c 'import json;l=json.load(open("toolchain.lock.json"));r=[(t,p) for t,x in l["tools"].items() if str(x.get("request","")).startswith("github:") for p,a in (x.get("artifacts") or {}).items() if p.endswith("-musl") and "musl" not in str(a.get("url","")).rsplit("/",1)[-1].lower()];print(len(r),"keys of",len({t for t,_ in r}),"tools")'
```

- At `8587b3ab04` (2026-12-07T19:53:37-05:00) it answered `43 keys of 22 tools`.
- At `a2e09e1d9d` (2026-12-07T20:07:33-05:00,
  `chore(toolchain): lock monochromatic-search-shadow 0.2.3-alpha.8`)
  a real lock step ran under the rule and the count fell to `41 keys of 21 tools`:
  `cargo:monochromatic-search-shadow` lost `linux-arm64-musl` and `linux-x64-musl`,
  because its release names an aarch64 and an x86_64 gnu tarball and nothing that says `musl`.

So the state is no longer only a prediction:
a run of the repository's own lock step has written a lock
whose `musl` keys are gone for a tool a person may install on a `musl` machine.
The 41 keys that remain are the `musl` rows resolved before the rule,
and the next lock step leaves each of them out the same way.

## What is not measured

Whether the program inside a name that says no C library starts on a `musl` machine.
`caddy` and `opentofu` are Go programs and a Go build without cgo is statically linked and starts there;
`cmake` is built against glibc and does not;
the name says neither.
The rule refuses the platform rather than guess,
which the coordinating session chose on 2026-12-07T11:20:03-05:00 with the owner's veto open;
it is not an answer of the owner,
as this page first said
(`doc/handover/questions-for-the-owner.md`,
section "Four choices from the read-only rounds of 2026-12-07 on open tasks").
The control `a_release_that_names_only_the_other_libraries_assets_leaves_both_musl_keys_empty`
says that in its own doc instead of stating the glibc assumption as fact.
