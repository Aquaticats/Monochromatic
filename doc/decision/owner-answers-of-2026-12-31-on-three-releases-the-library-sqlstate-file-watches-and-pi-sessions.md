# The owner's answers of 2026-12-31 on three releases, the library sqlstate, file watches and Pi sessions

**Written by Claude** from the owner's answers in the question tool on 2026-12-31 at 02:39 and 02:43 -05:00.
The quoted words are the options the owner picked.

## cargo-shadow 0.1.5-alpha.74

> Release and install (Recommended)

The nightly update of the Rust libraries runs the installed program.
The version before stops the whole update when one library is refused;
this one holds back only the library that brought the refused one in
([issue 7335](https://github.com/Aquaticats/Monochromatic/issues/7335)).

## Version 154 of the Git program

> Release and install (Recommended)

It is installed for the account only.
Nothing root runs has changed since version 152,
so root keeps that version,
as [decided on 2026-12-30](owner-answer-of-2026-12-30-on-version-153-and-the-part-that-runs-as-root.md).

## Version 0.8.0 of the scanner forbidden-strings

> Release it (Recommended)

It is 0.8.0 and not 0.7.1 because a rule that could never match is now refused,
so a rule file with such a rule stops working until its line is changed.

## The Rust library sqlstate in exactly version 0.2.0

> Allow this version (Recommended)

The nightly update refuses a library whose new version names another source than the one before,
because that is how a library that was taken over would look.
What was checked on 2026-12-30:

- Version 0.1.0 came from `lucis-fluxum/sqlstate-rs` in 2021.
  Version 0.2.0 names `diesel-rs/diesel` and was published on 2026-11-13 by `weiznich`,
  the only owner of the library at crates.io then.
- Every file of the published version equals the one at commit `1a1d315e42da` of `diesel-rs/diesel`.
  That commit is signed and lies on the main branch of the project.
- It has no build script,
  and its source uses no unsafe code,
  no files,
  no network and no other programs.

None of our programs uses it directly:
`email_address` 0.3.1 brings it in together with the database library `diesel`,
and `jsonschema` 0.68.0 needs that version.
The owner accepted that `diesel` then stands in our lock files.
Any other version of `sqlstate` is judged anew.

## The number of file watches for containers

> Set it back now (Recommended)

A trial of the music player had set the number to 0 on 2026-12-28 for all Podman containers of this computer.
It was set back to 2147483647 on 2026-12-31 at 02:43 -05:00,
and a watch in a container worked right after.
The number of the computer outside containers was never changed.
[Why all containers share the number](../troubleshooting/rootless-podman-containers-share-the-limits-in-proc-sys-user.md).

## Limits for a Pi session started by hand

> Build nothing,
> close the issue

This ends the plan of 2026-08-29
([the plan](../planning/pi-resource-limited-execution.md),
[issue 470](https://github.com/Aquaticats/Monochromatic/issues/470)).
The Pi runs that agents start keep their limits for memory,
processors and time.
A Pi started by hand in a terminal has none:
the owner chose this knowing that such a session can use up the memory.
