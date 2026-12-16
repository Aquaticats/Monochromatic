# What a start is named, on the kernels measured, and how each reading was taken

Unapproved and non-final.
Read by the round that built the naming route in `src/shadow_identity/start_name_directory.rs`;
`doc/troubleshooting/a-process-is-named-after-the-last-segment-of-the-path-its-start-was-given.md`
explains why the route is the one it is.
Every file here is a reading,
not a plan.

## The readings

- `start-routes-on-7.3.6-3-cachyos.txt`:
  the five routes,
  this workstation's kernel.
- `start-routes-on-6.12.100-deb13-cloud-amd64.txt`:
  the same five,
  and the swap,
  on a rented Debian 13 machine of the long-term 6.12 branch,
  destroyed after the reading.
- `what-a-person-sees-on-7.3.6-3-cachyos.txt`:
  a real search through the built shadow,
  as a process list shows it,
  with the folder it was named in.
- `start-cost-arms.txt`:
  one start with the name route and one with the route before it,
  twenty starts per arm and five rounds.
- `start-folder-life-arms.txt`:
  how long the link of a start lives before the kernel opens it,
  and how long the folder lives,
  ten rounds for each of three arms,
  with the script that takes it (`time-the-window.sh.txt`).
- `a-start-folder-another-account-owns.txt`:
  what a start folder another account owns makes the binary do,
  before and after the account check,
  with the script that takes it (`what-a-foreign-owned-start-folder-does.sh.txt`).
- `no-machine-of-this-round-stands.txt`:
  the listing that found no `zz-` machine after the rented one was destroyed.
- `../container-check-runs/`:
  the package's own container check,
  whole,
  twice,
  with the two lines as 0.2.3-alpha.3 shipped them beside the first.

## Check the installed releases at 2026-12-12T19:36:29+00:00

Codex's checks for issue 6798 are unapproved.
On `7.3.8-1-cachyos` the process probe used a copy of `sleep` under each tool's name in a private `PATH`.
Each check compared `/proc/<pid>/exe` with the chosen file,
read `comm` and the first word of the command line,
and looked for that PID in `pgrep --exact` output.

The controls executed those same files via their open descriptors.
All four showed a numeric name and escaped the exact name search.
The released shadows kept the typed word and the exact searches found each process.

- `search-shadow` `0.2.3-alpha.11` ran `rg`.
- `cargo-shadow` `0.1.5-alpha.45` ran `cargo`.
- `pnpm-shadow` `0.1.3-alpha.9` ran `pnpm`.
- `mpm-shadow` `0.2.7-alpha.45` ran `mpm`.

### Check the real tools in a container

The [recorded checks](../container-check-runs/run-of-2026-12-12T19-36-29+00-00.txt)
used an isolated `CARGO_TARGET_DIR` with the installed `search-shadow` copied into its `release` directory.
`mise run --skip-deps //package/search-shadow/cli:test:container` skipped the source build.
The executable's SHA-256 inside the image matched the release.
All 46 checks passed.
The 17 link checks included the absence of `fdfind`.
The other checks covered 16 version announcements,
the priority and executable of both waiting programs,
six refused commands and three allowed cases.

When the previous FIFO probe missed its `grep` PID,
`ionice` reported `option requires an argument`,
the shell printed `comm:` with no name and `wait` kept the container alive.
The diagnostic run ended at its Podman limit.
After `c55c74dcdd` each probe keeps the tool on a FIFO,
looks for the command line and checks that the PID runs the expected file.
A miss ends with an error.
The container tears down its own processes on exit.
Changing just the expected command or just the expected file in the generated probes
produced exit 1 in each of the four controls.
No test container remained.

## Check the process names on the installed shadows at 2026-12-13T11:15:48+00:00

Codex repeated the process checks for issue 6798.
These results await owner review.

- The installed versions were `cargo-shadow 0.1.5-alpha.47`,
  `mpm-shadow 0.2.7-alpha.46`,
  `pnpm-shadow 0.1.3-alpha.9` and `search-shadow 0.2.3-alpha.11`.
  The seven files used to check the identity of the running program matched across the four source trees.
- For each shadow the test started a waiting copy of `cat` under the command's name.
  It used the published binary and then the worktree link.
  Exact name lookup during each wait found the child as `cargo`,
  `mpm`,
  `pnpm` or `rg`.
  Each of the eight children returned the probe text and exited successfully.
- The control started the same tools through unnamed descriptors.
  All four showed `3` as the process name.
  The exact lookup missed each one while the executable still had its expected name.

A separate check of the command search path exposed a way to miss the shadow altogether.
See [how an inherited path displaced the project tools][project-path].

[project-path]: ../../../../../doc/troubleshooting/mise-inherits-a-launcher-path-ahead-of-the-worktree-shadows.md

## The probes, so a reader can take the readings again

The three C files in `probes/` build with `gcc -O1 -o <name> <file>.c`;
`a-probe-that-starts-one-program-by-each-route.c` starts one small program by `/proc/self/fd/<n>`,
by `execveat` on the descriptor with an empty path,
by the tool's own path and through a link,
then reads `/proc/<pid>/comm`,
`/proc/<pid>/cmdline` and `/proc/<pid>/exe` and asks `pgrep` for the name it passed as `argv[0]`.
`a-probe-that-swaps-the-path-and-asks-which-file-ran.c` opens a program,
removes its name,
puts a different program there,
and asks each route which program ran.
`a-probe-that-tries-a-removed-directory.c` asks whether a link can be made inside a folder
that was removed from the filesystem and kept open by a descriptor
(it cannot:
`fs/namei.c` marks it `S_DEAD` and `may_create` answers `ENOENT`).
`the-small-target-that-sets-no-name.c` is the program they start;
it sets no name of its own,
so every name read is the kernel's own.

A probe built on a machine whose C compiler targets a newer x86-64 level than the machine
reading it refuses to start with `CPU ISA level is lower than required`;
that is the loader's note,
not the probe's code,
and `objcopy --remove-section .note.gnu.property <probe> <probe-for-old-kernels>` is what made
the rented machine read it.

`what-a-person-sees.sh.txt` and `measure-start-cost.sh.txt` are the two shell readings;
each writes only inside the run's own scratch folder and removes nothing.
`the-two-container-lines-as-0.2.3-alpha.3-shipped-them.sh.txt` runs inside the package's
container image and shows the two lines of the check that used to hang.
