# Ubuntu 26.04's firefox package installs a snap that a container without snapd cannot run

## Symptom

A Rust test job on a Namespace machine ran `package/nested-wayland-session/cli` and only its Firefox browser test was
red:

```text
the Firefox test needs its program: no Firefox program is installed
```

That text is the assertion in `package/nested-wayland-session/cli/tests/orca_firefox_browser.rs:66`,
in run 51947658861.
The GitHub-hosted Ubuntu runner has a usable `firefox` on `PATH`;
the Namespace container does not.

## Root cause

Ubuntu 26.04 (Resolute) does not ship a Firefox binary in its `firefox` package.
The Ubuntu package page gives version `1:1snap1-0ubuntu8` and the description
["Installs Firefox snap and provides some system integration"][ubuntu-firefox],
and its dependency list names `snapd (>= 2.54)`.
Launchpad's page for the same package calls it ["almost a transitional package"][launchpad-firefox] whose main purpose
is to install the Firefox snap.
The Namespace container has no systemd and no snapd,
so Ubuntu's package cannot provide a working `firefox` there.

Mozilla's support page gives the supported alternative for Debian-based systems:
its own signed APT repository at `https://packages.mozilla.org/apt`,
the signing key at `https://packages.mozilla.org/apt/repo-signing-key.gpg`,
and the fingerprint `35BAA0B33E9EB396F59CA838C0BA5CE6DC6315A3`
(["Manually install Firefox on Linux"][mozilla-support]).
The page's source entry uses `URIs: https://packages.mozilla.org/apt`,
`Suites: mozilla`,
`Components: main` and `Signed-By: /etc/apt/keyrings/packages.mozilla.org.asc`.

The repository's Rust tests prepare-runner step,
`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-prepare-runner.ts`,
calls `installFirefoxWithoutStoppingOtherCrates` from
`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-install-firefox.ts`.
It runs only when a crate of the leg names the `firefox` need and `PATH` has no executable `firefox`.
It downloads Mozilla's key,
checks that gpg reports Mozilla's documented fingerprint,
and only then writes the repository source and APT preferences,
updates Ubuntu's own lists and Mozilla's,
and runs `apt-get install firefox`.
Mozilla's server gave a list that did not fit its own index while it took a release in
("File has unexpected size" and "Mirror sync in progress?"
in run 52993568056 of 2026-12-31),
so its list is asked for again with growing pauses.
When Firefox cannot be installed,
the step says why and goes on,
and only the test that needs Firefox is red.

## Verification

The Ubuntu package facts were read from [packages.ubuntu.com][ubuntu-firefox] and [Launchpad][launchpad-firefox] on
2026-12-26.
Mozilla's addresses,
key and fingerprint were read from its support page on 2026-12-26.
The Firefox test's failure was reported in run 51947658861.
Run 51972967385 on a Namespace machine installed Mozilla's Firefox with the new step
(`Installed Mozilla's Firefox package from packages.mozilla.org`),
and then the same test failed after 62.775 s because official Firefox showed its Terms of Use modal:

```text
Error: expected speech did not arrive; transcript: Screen%20reader%20on.%20Orca%20Browser%20Page%20%E2%80%94%20Mozilla%20Firefox%20dialog ... Welcome%20to%20Firefox ... Terms%20of%20Use ... Privacy%20Notice ...
```

The test now sets `termsofuse.bypassNotification` in its throwaway profile's `user.js`.
Run 51973918369 then passed the whole crate:

```text
Installed Mozilla's Firefox package from packages.mozilla.org
PASS [   5.549s] (443/446) monochromatic-nested-wayland-session::orca_firefox_browser a_real_orca_speaks_a_firefox_page
Summary [  16.070s] 446 tests run: 446 passed, 1 skipped
```

The unit controls of the new installer run `ci-push-checks-rust-tests-prepare-runner.ts` with stand-in `gpg`,
`sudo`,
`firefox` and `curl` programs,
and cover:

- a leg with the `firefox` need and no `firefox` on `PATH`:
  the key is checked before the source and packages are installed;
- a `firefox` already on `PATH`;
- a leg whose crates do not name `firefox`;
- a key with a different fingerprint;
- a key gpg cannot read;
- a signing key download that fails.

## Verified workarounds

Use Mozilla's signed APT repository,
as `ci-push-checks-rust-tests-install-firefox.ts` does:

1. Download `https://packages.mozilla.org/apt/repo-signing-key.gpg`.
2. Check with gpg that its primary key fingerprint is `35BAA0B33E9EB396F59CA838C0BA5CE6DC6315A3`.
3. Install the key at `/etc/apt/keyrings/packages.mozilla.org.asc`.
4. Write `/etc/apt/sources.list.d/mozilla.sources` with the deb822 entry for `https://packages.mozilla.org/apt`.
5. Write `/etc/apt/preferences.d/mozilla` pinning `origin packages.mozilla.org` at 1000 and Ubuntu's `firefox` at -1.
6. Run `apt-get update` and `apt-get install --yes --no-install-recommends --allow-downgrades firefox`.

Tradeoff:
this adds Mozilla's third-party repository and its signing key to the throwaway runner,
and the DEB package has no snap confinement.
The job needs network access to `packages.mozilla.org`.
The key check must run before the source is written;
if Mozilla rotates its key,
the step ends with the documented fingerprint and the file to update in its error message.

Mozilla's official Firefox builds also show the Terms of Use and Privacy Notice modal on a fresh profile unless
`termsofuse.bypassNotification` is true in `user.js`
(`browser/app/profile/firefox.js` in `mozilla-firefox/firefox`,
read 2026-12-26).
The test sets it beside its other throwaway-profile preferences.

## What does not work

- Installing Ubuntu's own `firefox` package:
  it depends on snapd and installs the snap,
  which this container cannot run.
- Installing snapd in the container:
  the Namespace image has no systemd,
  so snapd has no service manager to run under.
- Pinning only Ubuntu's `firefox` to -1:
  without Mozilla's repository and 1000 pin there is no Firefox package to choose.

## Upstream filing decision

Nothing to file.
Ubuntu packages `firefox` as the snap transition by design,
and Mozilla documents the APT repository for Debian-based users.
Constraint 1 (is it upstream's fault) fails for Ubuntu;
Mozilla already publishes the supported repository and key.
No issue or comment was drafted or posted.

[ubuntu-firefox]: https://packages.ubuntu.com/resolute/firefox#:~:text=Installs%20Firefox%20snap%20and%20provides%20some%20system%20integration
[launchpad-firefox]: https://launchpad.net/ubuntu/resolute/amd64/firefox/1:1snap1-0ubuntu8#:~:text=almost%20a%20transitional%20package
[mozilla-support]: https://support.mozilla.org/en-US/kb/manually-install-firefox-linux#:~:text=URIs%3A%20https%3A%2F%2Fpackages.mozilla.org%2Fapt
