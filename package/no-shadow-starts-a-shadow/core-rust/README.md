# monochromatic-no-shadow-starts-a-shadow

The rule that a shadow never starts a shadow,
held once for `cargo-shadow`,
`pnpm-shadow` and `search-shadow`.
The library is `monochromatic_no_shadow_starts_a_shadow`.

A shadow sits first on `PATH` under the real tool's name.
Another copy or another release of a shadow has the same name,
so a path,
a name and a version cannot tell what a file is.
Every shadow program carries its own identity text,
`MONOCHROMATIC-SHADOW-IDENTITY/1 <crate> <version>`,
in the ELF section `.monochromatic_shadow_identity`,
and this crate reads that section from a candidate,
follows launcher records to the program a launcher would start,
and checks the chosen program once more while it is open.
A program the check cannot see,
a script that starts a shadow or a launcher with no record,
is stopped by the arrival marker the starting shadow leaves in the environment:
it names that process,
its birth identity,
the tool name the start looked up,
and how many shadow starts the chain has made.

The identity text,
the marker's variable name and the start-name folder prefix stay byte for byte as they were,
because programs installed today judge one another by them.

## How a program uses it

Add the crate as a dependency and invoke its macro at the crate root,
so the program carries its own crate name and version in its section:

```rust monochromatic-lint-skip-rustdoc
monochromatic_no_shadow_starts_a_shadow::declare_shadow_identity!();
```

Pass `own_identity()` to each call that writes a marker or prints a stop line.
The tests of the four rule parts live in `src/shadow_identity_tests.rs`.
