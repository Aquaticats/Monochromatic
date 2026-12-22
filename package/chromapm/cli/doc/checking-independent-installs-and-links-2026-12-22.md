# Checks of independent installs and links

## Published commands at 2026-12-22T04:47:29-05:00

Pi implemented the installer and link changes.
Codex combined them,
checked the failure paths and installed [Chromapm 0.3.0-alpha.13][release] from the repository lock at `028fe677890`.
The signature,
archive checksums and publisher attestations were verified before installation.
This report records no owner acceptance of the implementation.

The repository listed 71 matching tools and the account listed 61.
The repository list also retained five old installations because it could not read every linked checkout.
The ordinary account Git and the checkout Git each reported wrapper `0.6.1-alpha.132`.
The account's busy Git installation no longer prevented its `current` link from following the repository installation.
The [deadline measurement][queries] explains why the two read-only Rust queries get a longer wait.
The check used current commands on this host.
The next scheduled update is a separate observation.

## Changing account for a package manager

Codex used the release in a disposable CachyOS container with networking disabled.
The recording package manager refused `nodejs` on the first pass.
Chromapm still installed `hyperfine`,
returned 1 and exposed the installed program on the system path.
Only `nodejs` needed another request.
After that request both commands ran and `chromapm list` recognized both packages.
The three manager invocations reported all user and group IDs as zero.
The checkout and home contained no file owned by another account.
The package manager and the installed command responses were stand-ins.

A review by Sonnet prompted a separate test of failure between the identity changes.
Codex reproduced that failure at `b10f477d443` and restored the caller in `1eee7bd3547`.
All 54 selected tests passed.
If restoring the caller fails,
the installer stops before another write.
A different package is independent only while the caller is known.

## Checking the remaining links after a collision

Codex copied the installed Cargo and pnpm shadows into disposable accounts.
Each checkout used the matching plan entries and a lock generated offline from the repository lock.
The clear case returned 0.
A directory at `.cache/chromapm-bin/cargo-shadow` or at `.cache/cargo-shadow-bin/cargo` made the install return 1.
With both directories present the installer reported both failures.
The files inside the directories retained their contents.
Every case installed the other launcher and its alias.
Invoking `.cache/pnpm-shadow-bin/pnpm --version` reached pnpm `12.29.0` via shadow `0.1.3-alpha.14`.

[queries]: the-deadline-of-the-two-read-only-rustup-questions-and-the-measurement-it-rests-on.md
[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/51014211037
