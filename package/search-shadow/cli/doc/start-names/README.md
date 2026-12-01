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
