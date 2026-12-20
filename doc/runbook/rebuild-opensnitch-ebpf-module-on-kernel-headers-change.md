# Rebuild OpenSnitch's eBPF kernel program when the default kernel's headers change

## What this proves

The default CachyOS kernel headers trigger a pacman hook that builds the local `opensnitch-ebpf-module-git` recipe as its owner and installs the three kernel objects for the new headers tree.
A second run with the same objects builds nothing.
A failed build,
including a missing `bc`,
leaves the old objects in place and does not fail the kernel transaction.

No GUI or service manager is involved.
The hook was proved in a capped container with stand-in headers packages,
and the real recipe was built by these steps on the project's workstation at 2026-12-15T21:55:04-05:00,
for `7.3.9-1-cachyos`.
There the hook itself was installed last,
after the build by hand had worked:
that order leaves no hook behind when the recipe does not build.

Short version to run now:

1.  Install `bc` explicitly with `sudo pacman --sync --needed --asexplicit bc`.
2.  Build the program with `mise run //package/config/opensnitch-ebpf-module-rebuild:build`.
3.  Install the built program and the hook with the `sudo install` commands in `Steps`.
4.  Write the host's recipe path and owner into `/etc/opensnitch-ebpf-module-rebuild.conf`.
5.  Create `/var/log/opensnitch-ebpf-module-rebuild.log` and run the manual rebuild for the installed default headers tree.
6.  Check the installed objects with the command at the end of `What to check`;
    each object must name `/usr/lib/modules/<release>-cachyos/build/`.

## Setup

Status:
TODO

Run the steps from a checkout of this repository.
The commands that write the configuration must be run as the ordinary user who owns the recipe folder,
not as root.

The host must have:

- CachyOS with pacman.
- Node at `/usr/bin/node` (`pacman --query nodejs` prints a version).
- The local recipe at `$HOME/aur/opensnitch-ebpf-module-git`,
  owned by the user running these steps,
  with `PKGBUILD`,
  the local source clone and the two patches present.
- The recipe's build tools installed:
  `git`,
  `clang22`,
  `llvm22`,
  `libelf`,
  `rsync` and `coreutils`.
- The default kernel headers installed:
  `ls /usr/lib/modules/*-cachyos/build/Makefile` prints one path.
- `bc` is installed by the first step.
  It is not installed by the hook,
  because pacman holds its database lock during the hook.

Confirm the starting state:

```bash
test -f "$HOME/aur/opensnitch-ebpf-module-git/PKGBUILD"
test "$(stat -c %U "$HOME/aur/opensnitch-ebpf-module-git")" = "$(id -un)"
node --version
ls /usr/lib/modules/*-cachyos/build/Makefile
```

Expected:
every command succeeds,
`node --version` prints a version,
and the last command prints the installed default headers tree's `Makefile`.

## Steps

Status:
TODO

1.  Install `bc` and mark it explicit,
    so an orphan sweep does not remove it:

    ```bash
    sudo pacman --sync --needed --asexplicit bc
    ```

    Expected:
    pacman installs `bc` or reports it is up to date.
    `pacman --query --explicit bc` prints `bc` with its version.

2.  Build the program from the repository root:

    ```bash
    mise run //package/config/opensnitch-ebpf-module-rebuild:build
    ```

    Expected:
    rolldown reports `dist/final/node/rebuild.mjs` was written,
    and `test -s package/config/opensnitch-ebpf-module-rebuild/dist/final/node/rebuild.mjs` succeeds.

3.  Install the built program:

    ```bash
    sudo install -Dm644 -o root -g root \
      package/config/opensnitch-ebpf-module-rebuild/dist/final/node/rebuild.mjs \
      /usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs
    ```

    Expected:
    `/usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs` exists and is owned by root.

4.  Install the pacman hook:

    ```bash
    sudo install -Dm644 -o root -g root \
      package/config/opensnitch-ebpf-module-rebuild/pacman/opensnitch-ebpf-module-rebuild.hook \
      /etc/pacman.d/hooks/opensnitch-ebpf-module-rebuild.hook
    ```

    Expected:
    `/etc/pacman.d/hooks/opensnitch-ebpf-module-rebuild.hook` exists and is owned by root.

5.  Write the host-specific configuration,
    substituting the current user's home and name at install time:

    ```bash
    printf 'recipe_dir=%s\nbuild_user=%s\n' \
      "$HOME/aur/opensnitch-ebpf-module-git" "$(id -un)" \
      | sudo tee /etc/opensnitch-ebpf-module-rebuild.conf > /dev/null
    sudo chmod 0644 /etc/opensnitch-ebpf-module-rebuild.conf
    ```

    Expected:
    `sudo cat /etc/opensnitch-ebpf-module-rebuild.conf` prints `recipe_dir=` naming the recipe folder and `build_user=` naming the current ordinary user,
    with no `@` placeholders left.

6.  Create the log file a person can read later:

    ```bash
    sudo install -Dm644 -o root -g root /dev/null \
      /var/log/opensnitch-ebpf-module-rebuild.log
    ```

    Expected:
    `/var/log/opensnitch-ebpf-module-rebuild.log` exists and is readable.

7.  Build once by hand for the installed default headers tree,
    using the same program the hook runs:

    ```bash
    for dir in /usr/lib/modules/*-cachyos/build; do
      release="$(basename "$(dirname "$dir")")"
      break
    done
    sudo /usr/bin/node /usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs --release "$release"
    ```

    Expected:
    the command prints `OpenSnitch kernel program was rebuilt against the headers of kernel <release> and installed.` (or `OpenSnitch kernel program is already built for kernel <release>; nothing was built.` when the objects already name it).
    The build runs as the configured ordinary user,
    not root.

The hook runs automatically on the next `linux-cachyos-headers` install or upgrade;
the manual run in step 7 proves the same program and recipe path before that update arrives.

## What to check

Status:
TODO

Check the installed files:

```bash
test -s /usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs
test -s /etc/pacman.d/hooks/opensnitch-ebpf-module-rebuild.hook
test -s /etc/opensnitch-ebpf-module-rebuild.conf
test -s /var/log/opensnitch-ebpf-module-rebuild.log
```

Expected:
all four commands exit 0.

Check that `bc` stays explicit and installed:

```bash
pacman --query --explicit bc
```

Expected:
a line starting `bc` with a version.

Check the last log entry:

```bash
tail --lines=20 /var/log/opensnitch-ebpf-module-rebuild.log
```

Expected:
a line containing `opensnitch-ebpf-module-rebuild: rebuilt for kernel <release>` (or `already built for kernel <release>` on a repeat run).

Check that pacman still owns the replaced objects and reports their recorded metadata as altered:

```bash
pacman --query --owns /usr/lib/opensnitchd/ebpf/opensnitch.o
sudo pacman --query --check --check opensnitch-ebpf-module-git
```

Expected:
the first command prints that the file is owned by `opensnitch-ebpf-module-git`;
the second reports the three objects as altered files (`3 altered files`).
This is the tradeoff of installing without a second pacman transaction while pacman holds its database lock.

Finally,
check the kernel named inside every installed object:

```bash
for dir in /usr/lib/modules/*-cachyos/build; do
  release="$(basename "$(dirname "$dir")")"
  break
done
for object in \
  /usr/lib/opensnitchd/ebpf/opensnitch.o \
  /usr/lib/opensnitchd/ebpf/opensnitch-procs.o \
  /usr/lib/opensnitchd/ebpf/opensnitch-dns.o; do
  printf '%s\n' "$object"
  strings "$object" | grep -E '/usr/lib/modules/[^/]+/build/' | sort -u | head --lines=4
done
```

Expected:
for each of the three objects,
the lines name `/usr/lib/modules/<release>/build/` with the same `<release>` as the installed default headers tree;
no object names a different kernel.

## Restore

Status:
TODO

Remove the hook,
program,
configuration and log with these literal paths:

```bash
sudo rm /etc/pacman.d/hooks/opensnitch-ebpf-module-rebuild.hook
sudo rm /usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs
sudo rmdir /usr/lib/opensnitch-ebpf-module-rebuild
sudo rm /etc/opensnitch-ebpf-module-rebuild.conf
sudo rm /var/log/opensnitch-ebpf-module-rebuild.log
```

Expected:
each command succeeds and the removed files are absent.

The installed OpenSnitch objects stay in place until `opensnitch-ebpf-module-git` is reinstalled or upgraded through pacman;
that package overwrites them with its own objects.
`bc` remains installed because it was marked explicit;
remove it only with `sudo pacman --remove --recursive bc` if it is no longer wanted.

## After the boot of 2026-12-19T20:51:57-05:00 on kernel 7.3.9-2-cachyos

The objects rebuilt on 2026-12-17 for this kernel loaded at the boot:
`opensnitchd` ran with `ProcMonitorMethod` `ebpf`,
and its log held no warning or error from 20:52:18.
With the owner's yes,
`LogLevel` was set to 0 from 21:02:37 to 21:02:59 local time and then put back to 2 from a copy of the config file.
In that window the eBPF exec monitor logged 2,913 exec events,
each naming the started program by its own path:
`/usr/bin/systemctl` started by `/usr/bin/sudo` read as `/usr/bin/systemctl`.
A test `ssh` to another machine made in the same window left no line in the log,
for a reason not found.
