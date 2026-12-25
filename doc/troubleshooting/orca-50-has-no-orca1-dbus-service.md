# Orca 50 has no `org.gnome.Orca1.Service`, so a program written for Orca 51 cannot reach the Orca of Ubuntu 26.04

## Symptom

On `ubuntu-26.04`,
whose `orca` package is 50.3,
the `orca` control command of `package/nested-wayland-session/cli` fails:

```text
# the AT Driver test's last answer, shortened
err calling Orca through its D-Bus interface failed: calling Orca GetVersion:
org.freedesktop.DBus.Error.ServiceUnknown: The name org.gnome.Orca1.Service was not provided by any .service files
```

The real-Orca tests of GTK 4,
Qt and Slint windows also failed there:
their transcripts held a control's name and role as two utterances,
`Yes` and `button.`,
where the tests expect one.

## Root cause

Orca 50.3 publishes its remote control as `org.gnome.Orca.Service`
([`dbus_service.py` of 50.3](https://github.com/GNOME/orca/blob/911b5c87b643bdc575776dd5f33c4d2e1dab7734/src/orca/dbus_service.py#L535-L536)):

```python
# src/orca/dbus_service.py, tag 50.3
SERVICE_NAME = "org.gnome.Orca.Service"
OBJECT_PATH = "/org/gnome/Orca/Service"
```

Orca 51.2 publishes `org.gnome.Orca1.Service`
([`dbus_service.py` of 51.2](https://github.com/GNOME/orca/blob/41ae4a5434841b5495bb695e2472029c8c2d19a5/src/orca/dbus_service.py#L789-L790)):

```python
# src/orca/dbus_service.py, tag 51.2
SERVICE_NAME = "org.gnome.Orca1.Service"
OBJECT_PATH = "/org/gnome/Orca1/Service"
```

Why 50.3 spoke a name and its role apart is not established.
What is established:
they were apart with 50.3 and the same tests passed with 51.2 on the same image.
A split that Orca 51.2 also makes,
when automatic language switching gives the name another voice,
is recorded in `doc/troubleshooting/orca-automatic-language-switching-splits-a-name-and-role.md`.

## Verification

Versions:
`orca` 50.3-0ubuntu0.1 on the GitHub image `ubuntu-26.04` 20261214.36.1;
Orca 51.2 built from GNOME's release on the same image,
and Orca 51.2 of CachyOS on the workstation.

The reproduction is the crate's own tests,
`cargo nextest run` in `package/nested-wayland-session/cli`.

Failing:
with 50.3,
[run 51717164375](https://github.com/Aquaticats/Monochromatic/actions/runs/51717164375),
445 tests run,
440 passed,
5 failed
(the AT Driver exchange,
the GTK 4,
Qt and Slint windows,
and the Electron window).

Clean:
with 51.2,
[run 51723623954](https://github.com/Aquaticats/Monochromatic/actions/runs/51723623954),
445 tests run,
445 passed,
1 skipped;
on the workstation,
445 passed,
1 skipped.

## Verified workarounds

The Rust tests check builds Orca 51.2 on the runner,
with meson from GNOME's release,
checked against the published sum,
into `/usr/local`
(`package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-install-orca.ts`).

Tradeoffs:
the job fetches from `download.gnome.org`,
builds for about fifteen seconds,
and installs development packages for the build;
nothing tests the crate against the Orca that Ubuntu ships,
and a person with that Orca cannot use the `orca` control commands.

## What does not work

- Installing Ubuntu's `orca` alone:
  it is 50.3.
- Running the crate's tests in its CachyOS container,
  which has Orca 51:
  on the workstation 441 tests passed and 4 failed,
  among them the Electron window,
  whose script is read as an ES module under the package's `target` folder.
  It would also add the image build to every run.

## Upstream filing decision

Nothing to file.
No file of `.out-of-scope/` covers it.

1.  Upstream's fault:
    no.
    An older release does not have a newer release's interface.

Constraint 1 fails,
so the other five were not examined and no draft is kept.
