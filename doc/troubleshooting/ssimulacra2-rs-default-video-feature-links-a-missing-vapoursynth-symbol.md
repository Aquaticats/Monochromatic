# `ssimulacra2_rs` 0.5.2 fails to link with `undefined symbol: vsscript_createScript` when it is built with its default features

Status:
diagnosed on this machine 2026-12-03;
the row that installs the tool is in `chromapm.plan.jsonc`,
and its `options.cargoNoDefaultFeatures` is what the diagnosis is for.
Unapproved and non-final.

## Symptom

`cargo binstall ssimulacra2_rs` on a machine with VapourSynth R81 finds no prebuilt archive,
falls back to `cargo install`,
and the link fails:

```text
rust-lld: error: undefined symbol: vsscript_createScript
>>> referenced by vapoursynth.af75612897e45521-cgu.0
>>>               .../out/ssimulacra2_rs.vapoursynth-<hash>.vapoursynth.<hash>-cgu.0.rcgu.o.rcgu.o:(<vapoursynth::vsscript::environment::Environment>::new)
collect2: error: ld returned 1 exit status

error: could not compile `ssimulacra2_rs` (bin "ssimulacra2_rs") due to 1 previous error
cargo-binstall: ERROR Cargo errored! ExitStatus(unix_wait_status(25856))
cargo-binstall: ERROR Fatal error: ...
```

The build fails the same way through `cargo install ssimulacra2_rs --version 0.5.2`,
because that is the command `cargo-binstall` falls back to.

## Root cause

Three facts,
in the order the failure follows from them.

First,
the crate's default feature set is `video`,
and `video` turns on `av-metrics-decoders`,
whose `vapoursynth` feature is on
(`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/ssimulacra2_rs-0.5.2/Cargo.toml`,
the `[features]` table and the `[dependencies.av-metrics-decoders]` block):

```toml
[dependencies.av-metrics-decoders]
version = "0.3.1"
features = ["vapoursynth", "y4m"]
```

```toml
[features]
default = ["video"]
video = ["av-metrics-decoders", "plotters", "statrs", "num-traits"]
```

Second,
the `vapoursynth` crate binds the C API through unprefixed symbols,
so its `vsscript` module's `Environment::new` calls `vsscript_createScript` directly,
and the linker needs a program that exports that name.

Third,
this machine's VapourSynth is `81-1.1`,
and its script library exports two functions and nothing else.
`nm --dynamic --defined-only /usr/lib/libvapoursynth-script.so.0` prints:

```text
000000000000ab10 T getVSScriptAPI
000000000000ac20 T getVSScriptAPILastError
```

`readelf --dyn-syms /usr/lib/libvapoursynth-script.so.0 | grep -c vsscript` prints `0`,
and no symbol named `vsscript_createScript` exists there,
which is exactly what the linker said.
The build script compiles the `vsscript` binding because the `video` feature asked for it,
and the link then has nothing to resolve `vsscript_createScript` against.

This was not researched against the VapourSynth project's own history:
what the record rests on is the two exported names above and the crate's own manifest.

## Verification

Version under test:
`ssimulacra2_rs` 0.5.2,
the version `toolchain.lock.json` resolves for `cargo:ssimulacra2_rs@latest`,
installed with `cargo-binstall` 1.29.0.

Note 2026-12-15T18:56:48-05:00:
`toolchain.lock.json` is now `chromapm.lock.json` (renamed on 2026-12-14 in `f6f0e0ef8b`).

Two arms,
run on the same machine,
minutes apart.

### The default features on, which is the arm that fails

This is exactly what a `cargo-binstall` row without the option does:

```sh
cargo binstall --no-confirm \
  --root /home/user/temp/agent/toolchain-cargo-rows-install-without-default-features-2026-12-03-scratch/ssimulacra2-install-with-default-features-on \
  --version 0.5.2 ssimulacra2_rs
```

It exits 70 with the link error quoted in the Symptom section.

### The default features off, which is the arm that works

```sh
cargo binstall --no-confirm \
  --root /home/user/temp/agent/toolchain-cargo-rows-install-without-default-features-2026-12-03-scratch/ssimulacra2-install-with-default-features-off \
  --version 0.5.2 --no-default-features ssimulacra2_rs
```

It compiles in about twenty seconds and prints:

```text
Installed package `ssimulacra2_rs v0.5.2` (executable `ssimulacra2_rs`)
```

The built program works,
which is the part that says the switch removes the video path and not the metric.
On a 64 by 64 gradient PNG and the same image blurred:

```sh
ssimulacra2_rs image first.png second.png
```

prints `Score: 98.14796505`,
and on the lossless pair (the same file twice) it prints `Score: 100.00000000`,
so the scale reaches its ceiling and the blur is measured,
not ignored.

## Verified workaround

Turn the crate's default features off in the row that installs it:

```jsonc
// chromapm.plan.jsonc
"cargo:ssimulacra2_rs": {
  "request": "cargo:ssimulacra2_rs@latest",
  "route": "cargo-binstall",
  "bins": ["ssimulacra2_rs"],
  "options": { "cargoNoDefaultFeatures": true }
}
```

`cargo-binstall` passes the switch to the `cargo install` it falls back to.
Its own help says so of both `--features` and `--no-default-features`,
that each mirrors the equivalent `cargo install` argument and only takes effect on that fallback
(`cargo-binstall binstall --help`,
1.29.0).
So this works through the repository's `cargo-binstall` route as it stands.

Tradeoffs:

- The features `video` brings are gone:
  `plotters`,
  `statrs` and `num-traits`,
  which the crate's plotting and statistics paths use.
  `ssimulacra2_rs image` needs none of them,
  and that is the only subcommand the README gallery's scoring uses.
  A row that needed a plotting subcommand would have to name the features it wants with
  `options.cargoFeatures` and drop `video`,
  which does not exist as a partial form here.
- The switch reaches the compiler only through the compile fallback.
  A future release that publishes prebuilt archives would install one built with the publisher's own features,
  and the row's option would silently stop mattering.
  Nothing in the lock records which way an installed copy was built.

## What does not work

- Raising the VapourSynth package version:
  the machine already runs the newest package its distribution offers (`81-1.1`),
  and the missing name is the API shape,
  not a version gap this repository can close by upgrading.
- Installing a system package that provides the metric:
  `pacman -Ql libjxl` lists no `ssimulacra2` program,
  and no other installed package ships one.
- `cargo install --features video`:
  the same default features,
  the same link error.
- Leaving the row without the option and letting the install fail:
  a `cargo:` row's failure is not a fallback,
  and `chromapm:install` stops on it.

## Upstream filing decision

Nothing filed,
and nothing drafted for filing.

- Whose fault it is:
  the crate's default feature set assumes a VapourSynth whose C API exposes `vsscript_createScript`,
  and this machine's does not.
  Whether upstream would call that a supported combination is unknown,
  because the `vapoursynth` crate's own version requirement was not read here.
- Whether a fix is possible for them:
  unknown,
  on the same missing reading.
- Whether the use case is supported:
  the crate ships `--no-default-features` as a supported build
  (its manifest's `default = ["video"]` makes the switch meaningful),
  which is enough for this repository and is all this record needed.
- Whether they welcome contributions:
  not checked.
- Whether they would fix it:
  not checked.
- A prototyped fix:
  none,
  and none is warranted:
  the consumer-side workaround in section `Upstream filing decision` solves this repository's whole problem,
  and a fix upstream would be a `vapoursynth` binding change this repository does not own.

`.out-of-scope/` was read for a matching exemption and holds none for this crate or this bug class,
so the decision in section `Upstream filing decision` rests on the checks it names and not on an exemption.
