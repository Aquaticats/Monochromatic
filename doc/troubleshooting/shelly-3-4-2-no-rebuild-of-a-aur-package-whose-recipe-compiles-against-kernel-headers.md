# Shelly 3.4.2-1 offers no rebuild of an AUR package whose recipe names kernel headers, so a `-git` module built against the previous kernel keeps its stale object until someone rebuilds it by hand

Diagnosis recorded `2026-11-29T20:12:41-05:00`.
All runs in this record are container runs of `docker.io/cachyos/cachyos-v4:latest` inside
`systemd-run --user --scope --slice=agent-work.slice`
(`--cpus 3 --memory 8G --pids-limit 1024 --blkio-weight 10 --rm` for the container,
`MemoryMax=10G CPUQuota=300% TasksMax=1024 IOWeight=1` for the scope).
No build,
install or restart of this record's own ran on the host.
This record is unapproved and non-final:
the owner declares completion.

## Symptom

On 2026-11-29 the owner asked why `opensnitch-ebpf-module-git` offered no update,
and after the rebuild read the missing rebuild as a defect of the AUR helper
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"OpenSnitch's kernel module is rebuilt for the running kernel,
and the owner names the missing automatic rebuild a defect of the AUR helper"):

```text
Rebuild and restart, and this looks like a defect in the aur helper for not auto rebuilding pkgs whenever a new kernel is installed.
```

`shelly 3.4.2-1` is the helper installed on this machine.
What a person sees with it is nothing at all:
no line for the package in any listing of updates,
`All AUR packages are up to date.` from the upgrade check,
and the hand-built package counted among the AUR packages by `shelly list aur`.
The listing line was measured in the container below;
on this machine it rests on the installed package's version being identical to the AUR's
(`1.8.0.r224.a1353848-1` on both sides) and on the comparison the code makes,
because no update command of the helper was run on the host.
The installed object keeps naming the kernel it was compiled against,
`7.3.5-1-cachyos` and then `7.3.6-1-cachyos` after one hand rebuild,
while the machine runs `7.3.6-3-cachyos`.

The failure is not a message:
it is a listing that has nothing to show because the two things it compares
(a version string and,
for `-git` packages,
an upstream commit) did not move.
Nothing in the helper looks at what the package was built against.

## Root cause

### What decides that an installed foreign package has an update

`shelly list-updates aur` and `shelly upgrade aur` both reach one function,
`getPackagesNeedingUpdate`:

```zig
// Shelly.PackageManager/src/aur/manager.zig:595 (v3.4.2, c27924866484e631e1b7040b0d5d482e400d77b3)
pub fn getPackagesNeedingUpdate(self: *Self, check_devel: bool) ![]models.Update {
    ...
    const foreign = try self.alpm.get_foreign_packages();      // :601
    ...
    for (foreign) |package| {                                  // :607
        const name = package.name() orelse continue;
        try names.append(self.allocator, name);
        try installed.append(self.allocator, .{
            .name = name,
            .version = package.version() orelse "",
            .explicit = package.install_reason() == .Explicit,
        });
    }
    var response = try self.aur_client.getInfo(names.items);   // :616
    ...
    const base_updates = try collectVersionUpdates(self.allocator, installed.items, response.results);  // :619
    if (!check_devel) return base_updates;
```

`collectVersionUpdates` is the whole of the version decision:

```zig
// Shelly.PackageManager/src/aur/manager.zig:195
pub fn collectVersionUpdates(
    allocator: std.mem.Allocator,
    installed: []const InstalledSnapshot,
    aur_packages: []const models.Package,
) ![]models.Update {
    for (aur_packages) |package| {
        for (installed) |local| {
            if (!std.mem.eql(u8, package.name, local.name)) continue;
            ...
            // Match pacman, including versions with an empty epoch emitted by
            // older native builders, so equal versions do not trigger rebuilds.
            if (AlpmManager.compare_package_versions(remote_version, local_version) <= 0) break;   // :214
            try updates.append(allocator, try models.Update.init(...));
            break;
        }
    }
```

So an update is offered when the AUR's version string compares greater than the installed one.
Two strings,
and nothing else.
The comment at `:212-213` states the intent in the code's own words:
"so equal versions do not trigger rebuilds".

For `opensnitch-ebpf-module-git` both sides were `1.8.0.r224.a1353848-1`:
the installed package,
the AUR's RPC answer and upstream's newest commit were the same.
No version comparison anywhere can see a kernel change.

### What the `-git` check compares, and where its state lives

The devel half of the same function walks foreign packages whose name ends in a VCS suffix
(`isVcsPackage`,
`:4070`,
`-git`,
`-svn`,
`-hg`,
`-bzr`,
`-darcs`,
`-cvs`),
skips those whose version already differs,
and compares the upstream head with a stored commit:

```zig
// Shelly.PackageManager/src/aur/manager.zig:632
for (installed.items, 0..) |local, installed_index| {
    if (!isVcsPackage(local.name) or containsUpdate(updates.items, local.name)) continue;
    // Stored VCS revisions do not establish continued publication.
    if (findPackage(response.results, local.name) == null) continue;
    const stored = self.vcs_store.get(local.name);
```

its comparison:

```zig
// Shelly.PackageManager/src/aur/manager.zig:3573 (runVcsCheck)
for (candidate.entries, candidate.remote_shas) |entry, *remote_sha| {
    const fetched = fetcher.function(fetcher.data, io, environ, entry.url, entry.branch) catch continue;
    remote_sha.* = fetched orelse continue;
    if (!candidate.first_seen and entry.commit_sha.len != 0 and
        !std.mem.eql(u8, remote_sha.slice(), entry.commit_sha))
    {
        candidate.needs_update = true;
    }
}
```

where the remote head comes from `git ls-remote` (`fetchRemoteSha`,
`:3548`),
and the first sight of a package compares the installed version's own commit
with the remote one (`firstSeenVcsNeedsUpdate`,
`:3486`,
`installedVcsCommit`,
`:3477`).
The stored state is a JSON file under the data home:

```zig
// Shelly.PackageManager/src/aur/manager.zig:320
const vcs_store_path = try std.fs.path.join(allocator, &.{ data_home, "Shelly", "vcs.json" });
```

One entry per package,
one object per git source,
with `Url`,
`Branch`,
`Protocols` and `CommitSha`
(`Shelly.PackageManager/src/aur/vcs.zig`,
`Store`).
Measured in the container after two listings:

```json
{
  "demo-headers-git": [
    { "Url": "http://127.0.0.1:8099/demo-upstream.git", "Branch": "", "Protocols": ["http"],
      "CommitSha": "df00db0d31e3cc6c3c9309df8b90c1b0a2c79334" }
  ],
  "demo-bump-git": [
    { "Url": "http://127.0.0.1:8099/demo-bump-upstream.git", "Branch": "", "Protocols": ["http"],
      "CommitSha": "fa2d6b5bae1f812760801ff7774550b3c3806ec1" }
  ]
}
```

A kernel upgrade moves none of those fields.
The `vcs.json` of the host names `a1353848`-shaped commits for its `-git` packages,
and the object's kernel is not in the file.

### What `update aur <packages>` fetches and builds

`update` calls `updatePackages`,
which enters the install path:

```zig
// Shelly.PackageManager/src/aur/manager.zig:712
pub fn updatePackages(self: *Self, package_names: []const []const u8) !void {
    ...
    var result = try self.installPackagesImpl(package_names);
```

and `installPackagesImpl` builds what it prepared in its own cache directory and installs it:

```zig
// Shelly.PackageManager/src/aur/manager.zig:1209
try self.alpm.install_local_packages(install_paths, .{ .needed = self.needed });
```

The cache path is its own,
never the user's recipe folder:

```zig
// Shelly.PackageManager/src/aur/manager.zig:3263
fn cachePath(self: *Self, package_base: []const u8) ![]u8 {
    if (!endpoints.isValidPackageBase(package_base)) return error.InvalidAurPackageBase;
    return std.fs.path.join(self.allocator, &.{ self.cache_root, package_base });
}
```

and the checkout comes from the AUR base,
not from disk:

```zig
// Shelly.PackageManager/src/aur/manager.zig:2920
fn downloadPackageBase(self: *Self, package_base: []const u8) !bool {
    ...
    if (std.Io.Dir.cwd().statFile(self.io(), git_dir, .{})) |_| {
        var remote = try self.runAsInvokingUser(&.{ "git", "-C", cache_path, "remote", "get-url", "origin" }, null, null);
        ...
        // pull.rebase in the user's config would refuse a dirty checkout.
        var pull = try self.runAsInvokingUser(&.{ "git", "-C", cache_path, "pull", "--ff-only", "--no-rebase" }, null, null);
        clone_needed = pull.exit_code != 0;
    }
    if (clone_needed) {
        if (!(try self.removeCacheDirectory(cache_path))) return false;
        var clone = try self.runAsInvokingUser(&.{ "git", "clone", expected_remote, cache_path }, null, null);
```

So an `update` builds the AUR's current `PKGBUILD` in `~/.cache/Shelly/<pkgbase>`.
Measured in the container,
twice.
With a local edit in that checkout and no upstream commit,
the helper found no change at all:

```text
No PKGBUILD changes.
```

With a local edit and a new upstream commit,
the pull failed,
the checkout was replaced,
and the review compared the AUR's text with the edited one,
naming the edit as removed:

```text
+ # an upstream comment, added to force the cached checkout to be replaced

- #LOCAL-EDIT-MARKER: this line exists only in the local copy
```

and after the run the marker count was `0` and `git status --short` was empty.
So `shelly update aur opensnitch-ebpf-module-git` on this machine would build the AUR's recipe,
not the locally changed one under `~/aur`,
whose change (LLVM 22,
`linux-cachyos-headers`) is what makes the module build here at all
(`doc/troubleshooting/opensnitch-ebpf-module-clang-23-needs-llvm-22.md`,
"The AUR recipe change").
The AUR recipe's own `clang` is LLVM 23 here and its `linux-headers` is Arch's,
for a kernel this machine does not run.

### What the helper reads about a package's build

Nothing.
`makepkg`'s make dependencies are resolved when the helper builds
(`collectBuildOnlyDependencies`,
`removeBuildOnlyDependencies` in `manager.zig`),
the installed package's `.BUILDINFO` is written only by its own builder
(`Shelly.PackageManager/src/repo/pkginfo.zig:452`) and never read for a decision,
and `uname`/`/usr/lib/modules` appear nowhere in the update path.
The one place a kernel is read at all is the post-upgrade restart report:

```zig
// Shelly.PackageManager/src/alpm/restarts.zig:61
const osrelease_path = std.fs.path.join(
    self.allocator,
    &.{ options.proc_root, "sys", "kernel", "osrelease" },
);
```

```zig
// Shelly.PackageManager/src/alpm/restarts.zig:84
running_kernel_modules_present = stat.kind == .directory;
needs_reboot = !running_kernel_modules_present.?;
```

That reads whether the *running* kernel's module directory exists,
to say "reboot" after a transaction (`--restart-services`).
It never asks what a package was built against,
and it rebuilds nothing.

### The helper ships no hook, unit or timer

Measured in the container on the installed package,
and matching the host's earlier reading:

```text
$ pacman --query --list shelly | grep --extended-regexp '\.hook$|\.service$|\.timer$|/hooks/|/systemd/'
no .hook, .service or .timer file in the shelly package
```

The package ships the binary,
the GTK UI,
the notification service,
icon and desktop files,
translations,
shell completions,
and a polkit policy
(`aur-recipe-shelly/PKGBUILD:185-187`,
the same policy the CachyOS recipe installs).
Nothing in it runs when a package the helper does not manage changes.

### Nothing in the project's own record of itself names such a rebuild

Searched in the source clone at `v3.4.2` (`c27924866484e631e1b7040b0d5d482e400d77b3`):
`rg -i 'rebuild'` over `README.md`,
`docs/*.md`,
`CONTRIBUTING.md`,
`AGENTS.md` returns four hits,
all about rebuilding Shelly itself or TUI worker output.
`rg -i 'uname|kernel|linux-headers|dkms' -g '*.zig'` returns the restart report in section `Nothing in the project's own record of itself names such a rebuild`,
the build sandbox's capability list,
and test fixtures.
The configuration file the package ships (`/etc/shellybuild.conf`) has sections `[build]`,
`[package]`,
`[destinations]`,
`[sandbox]` and no key about kernels or rebuilds.
The tracker is walked in section `Duplicate search and work in progress`.

## Out-of-scope list

`.out-of-scope/` holds eleven entries;
none covers Arch packaging,
AUR helpers,
kernel modules or this bug class
(`bun-install`,
`cargo-workspace`,
`claude-code-upstream-bugs`,
`codex-harness`,
`jsr`,
`lightningcss`,
`low-impact-typescript-formatting`,
`module-es-monolith`,
`pi-gpt55-long-context`,
`terminal-title-fork-parity-tests`,
`typescript-project-references`).
No exemption matches,
so the decision in section `Out-of-scope list` is made on the constraints alone.

## Sources, pinned

Every claim about the helper's code in this record rests on the clone at the commit `c27924866484e631e1b7040b0d5d482e400d77b3`,
which is the tag `v3.4.2` the installed package was built from.
Each citation in section `Sources, pinned` points into one of these selections.
Every link was loaded in `agent-browser` on 2026-11-29,
with one exception:
the AUR's cgit answers the browser with Anubis's "Access Denied" page,
so that recipe was read from the git clone at `ce1e4c5` instead,
and its link is recorded for a person who can pass the wall.

- `getPackagesNeedingUpdate`:
  [manager.zig:595-620][shelly-update-decision]
- `collectVersionUpdates` and its version comparison:
  [manager.zig:195-224][shelly-version-compare]
- the VCS store's path:
  [manager.zig:318-321][shelly-vcs-path]
- `installedVcsCommit` and `firstSeenVcsNeedsUpdate`:
  [manager.zig:3477-3499][shelly-vcs-first-sight]
- `fetchRemoteSha`:
  [manager.zig:3548-3565][shelly-vcs-fetch]
- `runVcsCheck`,
  the commit comparison:
  [manager.zig:3573-3586][shelly-vcs-compare]
- the store's shape:
  [vcs.zig:197-260][shelly-vcs-store]
- `updatePackages`:
  [manager.zig:712-729][shelly-update-packages]
- `downloadPackageBase`,
  the fetch and replace:
  [manager.zig:2920-2967][shelly-fetch]
- `cachePath`:
  [manager.zig:3263-3266][shelly-cache-path]
- the install of the built archives:
  [manager.zig:1209][shelly-install]
- what the restart report reads:
  [restarts.zig:61-90][shelly-restarts]
- the RPC form the helper posts:
  [rpc_client.zig:411-421][shelly-rpc-form]
- the AUR recipe at 3.4.2-1,
  at `ce1e4c5` ([the `shelly` PKGBUILD on AUR cgit][aur-shelly-recipe])
- CachyOS's own recipe,
  which stops at 3.0.3,
  at `25b2b375` ([CachyOS PKGBUILDS][cachyos-shelly-recipe])

## Verification


### Versions under test

- `shelly 3.4.2-1` from the `cachyos` repository,
  built 2026-11-26,
  installed 2026-11-27T14:07:24 on the host and installed from the same repository inside the container
  (`pacman --query --info shelly` in the container:
  `Version : 3.4.2-1`).
- The distribution's recipe:
  the AUR's `shelly` at commit `ce1e4c509d2d03d58f3f5071364c98104cb9d7e2`
  (`upkg: shelly 3.4.2-1`,
  2026-11-26T16:13:50-05:00),
  whose `pkgver=3.4.2` and `source=(... archive/v${pkgver}.tar.gz)` pin the tag:

  ```text
  # PKGBUILD:5-6,22
  pkgver=3.4.2
  pkgrel=1
  source=("${pkgname}-${pkgver}.tar.gz::https://github.com/Seafoam-Labs/Shelly-ALPM/archive/v${pkgver}.tar.gz"
  ```

  `git rev-parse v3.4.2` in the clone gives `c27924866484e631e1b7040b0d5d482e400d77b3`,
  2026-11-26T13:32:34-05:00.
  The version and `pkgrel` match the installed package exactly,
  and CachyOS's own recipe repository carries only `shelly 3.0.3`
  (`CachyOS/CachyOS-PKGBUILDS`,
  `shelly/PKGBUILD`,
  last commit `25b2b37534fd`,
  2026-08-07),
  so the recipe that produced 3.4.2-1 is the AUR one.
  That last step is inference from three matching facts,
  not a measurement of the build service;
  the source clone is the tag that recipe pins either way.
- The host's kernel:
  `7.3.6-3-cachyos`;
  its headers package `linux-cachyos-headers` in the container's repositories is `7.3.6-1`,
  and `/usr/lib/modules/7.3.6-3-cachyos/build` does not exist in the container,
  so a container build against the *running* kernel's headers must fail,
  and anything that builds must name a tree by hand.
- `rebuild-detector 4.4.5-1` and `dkms 3.4.5-1` on the host;
  both installed from the same repositories in the container.

### Harness: a stand-in AUR service, so the probe can move one thing at a time

The container serves three recipes over HTTP on `127.0.0.1:8099`:
an RPC endpoint answering `v=5&type=info&arg[]=...` (the form `buildInfoFormBody` posts,
`Shelly.PackageManager/src/aur/rpc_client.zig:411`),
and dumb-HTTP git repositories
for the package bases and for their upstreams.
`shelly --aur-url http://127.0.0.1:8099 ...` points the helper at it,
which is the same switch a person uses for a mirror.

Three packages,
each built by `makepkg` as a regular user and installed with `pacman --upgrade`,
so all three are foreign in pacman's eyes:

- `demo-headers-git`,
  whose recipe names kernel headers as a make dependency and whose
  `build()` compiles an out-of-tree kernel module against `/usr/lib/modules/$(uname -r)/build`,
  as the real recipe does:

  ```bash
  # PKGBUILD of the stand-in, build()
  makedepends=('git' 'bc' 'clang' 'llvm' 'linux-cachyos-headers')
  local kdir="/usr/lib/modules/$(uname -r)/build"
  kdir="${KERNEL_DIR:-$kdir}"
  make -C "$kdir" M="$PWD" LLVM=1 modules
  ```

- `demo-bump-git`,
  the same shape with no headers,
  whose upstream gains a commit;
- `demo-plain`,
  a plain package whose AUR version moves from `1.0-1` to `2.0-1`.

The container's own kernel is the host's,
so the built module records a kernel that is not running,
which is the incident's shape:

```text
KERNEL_DIR=/usr/lib/modules/7.3.6-1-cachyos/build
uname-r=7.3.6-3-cachyos
name:           demo_probe
vermagic:       7.3.6-1-cachyos SMP preempt mod_unload
```

### Catalogue: what the listing offers

The positive control ran first:
two packages that a version comparison or a commit comparison *can* see,
in the same listing that later has nothing for `demo-headers-git`.

```text
$ shelly --aur-url http://127.0.0.1:8099 list-updates aur     # after the two controls moved
┌───────────────┬───────────────┬───────────────┬──────────────────────────────────────────────┐
│ Name          │ Installed     │ Available     │ Description                                  │
├───────────────┼───────────────┼───────────────┼──────────────────────────────────────────────┤
│ demo-bump-git │ r1.fa2d6b5b-1 │ latest-commit │ Stand-in foreign VCS package whose upstream…  │
│ demo-plain    │ 1.0-1         │ 2.0-1         │ Stand-in foreign package whose AUR version…   │
└───────────────┴───────────────┴───────────────┴──────────────────────────────────────────────┘
AUR Total: 2 packages need updates
```

Its JSON form names the same two:

```json
[{"Name":"demo-bump-git","Version":"r1.fa2d6b5b-1","NewVersion":"latest-commit",...},
 {"Name":"demo-plain","Version":"1.0-1","NewVersion":"2.0-1",...}]
```

Before the controls moved,
the same command printed `All AUR packages are up to date.` and `[]`,
which is the probe's clean start.

Then the headers package changed version in the container,
`linux-cachyos-headers 7.3.6-1` → `7.3.7-1` (a stand-in package that carries the same tree under the new
version and moves the tree's own version fields,
because no CachyOS archive serves an older headers package from this machine's mirrors),
and the listing was read again:

```text
$ pacman --query linux-cachyos-headers
linux-cachyos-headers 7.3.7-1
$ ls -d /usr/lib/modules/*/
/usr/lib/modules/7.3.6-1-cachyos/
/usr/lib/modules/7.3.7-1-cachyos/
$ shelly --aur-url http://127.0.0.1:8099 list-updates aur
… demo-bump-git  r1.fa2d6b5b-1  latest-commit
… demo-plain     1.0-1          2.0-1
AUR Total: 2 packages need updates
$ grep --count 'demo-headers-git'   # over that same output
0 lines name demo-headers-git
```

The installed package still recorded the tree it was built for:

```text
$ cat /usr/share/demo-headers-git/build-record.txt
KERNEL_DIR=/usr/lib/modules/7.3.6-1-cachyos/build
uname-r=7.3.6-3-cachyos
```

and the helper had nothing to say about it,
before or after.
`vcs.json` held the package's upstream commit and nothing about a kernel.

### Catalogue: what happens when the helper is asked to update it

`update aur` on the edited cache copy,
after the local edit and no upstream commit:
`No PKGBUILD changes.` then `Skipped demo-headers-git: review declined` with `--no-confirm`
(the review prompt's default answer is no;
a person at the prompt can say yes).
After an upstream commit it re-cloned,
showed the local edit as a removed line,
and again declined.
No build happened in either arm because `--no-confirm` is the safe automatic answer;
the fetch-and-replace half is what the run shows.

### Not verified in a container

- The owner's actual package,
  `opensnitch-ebpf-module-git`:
  it needs the LLVM 22 build path
  and a clone of a real AUR recipe,
  and the stand-in reproduces the part under test
  (a recipe whose make dependency is the kernel headers,
  a version that does not move,
  an object that records its kernel).
- A `shelly build` of the stand-in recipe through the helper:
  `shelly build` refuses to run as root (`BuilderMustNotRunAsRoot`) and the CLI's own review prompt is the only way in,
  so the build path was exercised with `makepkg` instead.
- The host itself:
  nothing was run there but `shelly --help`,
  `--version` and `list`.

## Verified workarounds

Each way below says how it works,
what it stores or changes for good,
what it gives up,
which kernel it builds for,
and whether it was run in the container.

### A check that tells a person the object is stale, run

Reads the kernel out of the object's own vermagic string and compares it with the running kernel:

```bash
# /usr/local/bin/demo-firewall-stale-check, run in the container
object=/etc/demo-firewall/opensnitch.o
running=${1:-$(uname -r)}
built_for=$(strings "$object" | grep --only-matching 'vermagic=[^ ]*' | head -1 | cut --delimiter='=' --fields=2)
if [ "$built_for" != "$running" ]; then printf 'STALE: the object was built for %s\n' "$built_for"; exit 1; fi
```

- Object built for 7.3.6-1 while 7.3.6-3 runs,
  which is the host's shape.
  The check names both versions,
  says the object is stale,
  and exits 1.
- Object rebuilt for 7.3.7-1 while 7.3.7-1 runs.
  The check names both versions,
  says the object is current,
  and exits 0.

- How it works:
  no state of its own;
  the object's vermagic is the record.
- Stores:
  nothing.
- Gives up:
  it only tells;
  nothing rebuilds,
  and the daemon keeps the stale object loaded until a person acts.
  It also reads vermagic,
  so an object stripped of `.modinfo` reads as unreadable
  (the check says so and exits 2).
- Which kernel:
  the running one,
  by definition;
  it can be handed another name for a probe,
  which is how the refusal case in section `A check that tells a person the object is stale, run` was measured.

### A pacman hook that builds when the headers package changes, run

```ini
# /usr/share/libalpm/hooks/95-demo-firewall-rebuild.hook
[Trigger]
Operation = Install
Operation = Upgrade
Type = Path
Target = usr/lib/modules/*/build/include/

[Action]
Description = Rebuilding the demo firewall object for the new kernel headers
When = PostTransaction
Exec = /usr/local/bin/demo-rebuild-hook
```

The rebuild inside it,
measured:

```text
# /var/log/demo-rebuild-hook.log, after `pacman --upgrade` of the headers package
2026-11-30T02:20:38+00:00 uid=0 euid=0 args=
plain makepkg as this identity:
==> ERROR: Running makepkg as root is not allowed as it can cause permanent,
catastrophic damage to your system.
makepkg as the regular user through sudo:
==> Finished making: demo-firewall-module 1.0-1
```

- How it works:
  the hook fires inside the transaction that installs the new headers,
  hands the package to a regular user through `sudo --user`,
  builds against the tree the transaction just installed,
  and installs the result.
  The hook itself runs as `uid=0`.
- Which kernel:
  the new one,
  and only because the hook names the tree
  (`KERNEL_DIR=/usr/lib/modules/7.3.7-1-cachyos/build`);
  the recipe's own line names `/usr/lib/modules/$(uname -r)/build`,
  which is the kernel that is still running.
- Stores:
  nothing of its own;
  the rebuilt package lands in pacman's database under the same version string,
  so nothing later can tell the two builds apart.
- Gives up:
  it must separate the build user's identity from the hook's root (`makepkg` refuses root,
  measured),
  needs the recipe's make dependencies present (`bc` was missing and `makepkg --syncdeps` had to install it again,
  measured on the host and in the container),
  and it builds during the kernel's own transaction,
  which on this machine is the transaction that deletes the running kernel's module tree.
  It also does not touch the daemon:
  the hook rebuilt and installed an object while `opensnitchd` kept the old one in memory until restarted.

### A boot-time unit that compares, rebuilds and restarts, run

```bash
# /usr/local/bin/demo-firewall-boot-rebuild, run in the container
target=${1:-$(uname -r)}
tree=/usr/lib/modules/$target/build
printf '%s unit starts for kernel %s; daemon already loaded:%s\n' \
  "$(date --iso-8601=seconds)" "$target" "$(tail -1 /var/log/demo-firewall.log)"
/usr/local/bin/demo-firewall-stale-check "$target" || true
if [ ! -d "$tree" ]; then printf 'refusing: %s does not exist, so nothing can be built for %s\n' "$tree" "$target"; exit 3; fi
sudo --non-interactive --user builder env HOME=/work/home KERNEL_DIR="$tree" \
  bash -c 'cd /work/build/demo-firewall-module && makepkg --noconfirm --syncdeps --cleanbuild --force'
sudo pacman --upgrade --noconfirm /work/build/demo-firewall-module/demo-firewall-module-*.pkg.tar.zst
pkill --full --signal TERM /opt/demo-firewall/opensnitchd
setsid /opt/demo-firewall/opensnitchd &
```

Both arms,
in order:

```text
# before the reboot, with 7.3.6-3 still running and no tree for it
unit starts for kernel 7.3.6-3-cachyos; daemon already loaded:… loaded 4f8128d4 ()
running=7.3.6-3-cachyos built_for=7.3.6-1-cachyos
STALE: the object was built for 7.3.6-1-cachyos
refusing: /usr/lib/modules/7.3.6-3-cachyos/build does not exist, so nothing can be built for 7.3.6-3-cachyos
exit 3

# after the reboot, with 7.3.7-1 running and its tree installed
unit starts for kernel 7.3.7-1-cachyos; daemon already loaded:… loaded 4f8128d4 ()
running=7.3.7-1-cachyos built_for=7.3.6-1-cachyos
STALE: the object was built for 7.3.6-1-cachyos
rebuilding for 7.3.7-1-cachyos
==> Finished making: demo-firewall-module 1.0-1
restarting the daemon
after: 2026-11-30T02:46:54+00:00 loaded b8574c73 ()
```

and afterwards

```text
$ strings /etc/demo-firewall/opensnitch.o | grep --only-matching 'vermagic=[^ ]*'
vermagic=7.3.7-1-cachyos
$ /usr/local/bin/demo-firewall-stale-check 7.3.7-1-cachyos
running=7.3.7-1-cachyos built_for=7.3.7-1-cachyos
current
```

The daemon's own log is the fact that decides this way's ordering:

```text
2026-11-30T02:46:35+00:00 loaded 4f8128d4 ()
2026-11-30T02:46:40+00:00 loaded 4f8128d4 ()
2026-11-30T02:46:45+00:00 loaded 4f8128d4 ()
2026-11-30T02:46:50+00:00 loaded 4f8128d4 ()
2026-11-30T02:46:54+00:00 loaded b8574c73 ()
```

The daemon loaded the stale object before the unit ran,
and kept it for the unit's whole build.

- How it works:
  one unit,
  after boot,
  reads the object's vermagic,
  refuses when the target kernel's headers tree is absent,
  otherwise rebuilds through the recipe and installs,
  then restarts the daemon
  so the kernel gets the new object.
- Which kernel:
  the one the machine booted,
  whose headers tree the boot has just found;
  it names the tree by path,
  so it can build for a kernel that is not the running one only if that tree exists.
- Stores:
  one rebuilt package per boot that needed it,
  under the unchanged version string,
  and the daemon's restart as a wrinkle in its uptime.
- Gives up:
  the firewall is loaded and running with the stale object for the whole time between
  boot and the unit's restart (measured in section `A boot-time unit that compares, rebuilds and restarts, run`:
  four samples over fifteen seconds with the stale hash),
  so traffic in that window is judged by the wrong offsets,
  which is the incident again for a few seconds;
  it needs the recipe's make dependencies on disk (the host's `bc` was removed as an orphan on
  2026-11-21 and a rebuild ended 8 without it,
  measured both on the host and in the container);
  and it rebuilds the AUR's recipe unless the recipe path names the local change.

### The helper's own named rebuild, run by hand after each kernel upgrade, run (read-and-refused)

`shelly update aur opensnitch-ebpf-module-git` is the named rebuild,
and on this machine it is the wrong recipe:
the AUR's,
not the changed one.
Measured in the container,
its fetch replaces a local edit in the helper's own cache;
the local recipe under `~/aur` is not in that cache at all.
`shelly build` refuses root (`BuilderMustNotRunAsRoot`) and the CLI review declines without a person.

- How it works:
  one command a person runs after each kernel upgrade.
- Which kernel:
  the running one;
  the recipe's `uname -r` names it,
  and a rebuild between the upgrade
  and the reboot fails for want of that tree (measured:
  `make: *** /usr/lib/modules/7.3.6-3-cachyos/build: No such file or directory`).
- Stores:
  one package,
  same version string.
- Gives up:
  it depends on a person remembering,
  it needs the recipe's `bc` (measured:
  `Missing dependencies: -> bc`),
  and through the helper it builds a recipe that does not carry the local LLVM 22 change,
  so on this machine it fails for the reason the earlier record documents.

### DKMS packaging, run

```text
dkms add -m demo-ebpf -v 1.0
dkms build -m demo-ebpf -v 1.0 -k 7.3.7-1-cachyos
dkms install -m demo-ebpf -v 1.0 -k 7.3.7-1-cachyos
Building module(s)..... done.
Signing module /var/lib/dkms/demo-ebpf/1.0/build/demo-ebpf.ko
Installing /usr/lib/modules/7.3.7-1-cachyos/updates/dkms/demo-ebpf.ko.zst
Running depmod......... done.
demo-ebpf/1.0, 7.3.7-1-cachyos, x86_64: installed
```

and without a tree for the kernel,
DKMS says exactly that:

```text
Error! Your kernel headers for kernel 7.3.7-1-cachyos cannot be found at
/usr/lib/modules/7.3.7-1-cachyos/build or /usr/lib/modules/7.3.7-1-cachyos/source.
```

- How it works:
  DKMS keeps the source under `/usr/src`,
  and the distro's hooks rebuild and install it
  for every kernel whose tree is present,
  then `depmod`;
  the module is loaded *by the kernel* from `/usr/lib/modules/<release>/updates/dkms/`,
  so the kernel only ever loads an object built for itself.
- Which kernel:
  each kernel with a tree,
  named by the hook;
  DKMS needs no `uname -r`.
- Stores:
  the module source,
  a per-kernel build,
  a signing key,
  and the module inside the kernel's own tree.
- Gives up:
  it covers kernel modules only.
  OpenSnitch's object is loaded by the daemon with `bpf()`,
  not by the module loader,
  so `depmod` and the module tree have nothing to do with it;
  the object is a file the daemon reads (`/etc/opensnitchd/opensnitch.o` in the package),
  and DKMS would have to be taught to build and install that file *and* restart the daemon,
  which is this way's own work,
  not DKMS's.

### Upstream of all of them: an object whose offsets are relocated when it is loaded

OpenSnitch's tracker holds the request.
Issue #1261,
"[Feature Request] Build ebpf module using libbpf" (closed 2025-01-18),
says in its own words that the module "is dependent on the current kernel version.
This means that when a new kernel is released,
the ebpf module will need to be rebuilt",
and a collaborator answered that CO-RE is the fix and that the project would move to Cilium's library.
The searches and their results are in section `Duplicate search and work in progress`.

- How it works:
  `BPF_CORE_READ`-style field access,
  resolved against the running kernel's BTF at load time,
  so one object works across kernels and no rebuild is needed at all.
- Which kernel:
  whatever is running,
  by construction.
- Stores:
  nothing new;
  the same object file,
  with relocations instead of fixed offsets.
- Gives up:
  it is a rewrite of the probe sources against CO-RE,
  it needs the kernel's BTF
  (`CONFIG_DEBUG_INFO_BTF`,
  present here:
  `pahole -C sk_buff /sys/kernel/btf/vmlinux` named the fields),
  and it is the upstream project's work,
  not this machine's.
  Nothing was added to that project's draft or tracker by this round.

### What each of the four facts does to every way

The four facts,
and the answer each way gives:

- The recipe builds against the running kernel's headers,
  and a kernel upgrade leaves the new kernel not running until the reboot.
  The check,
  DKMS and CO-RE are untroubled.
  The hook works only because it names the new tree (`KERNEL_DIR=/usr/lib/modules/7.3.7-1-cachyos/build`),
  which the container shows a build *can* do:
  a module built against `7.3.7-1-cachyos/build` while `7.3.6-3-cachyos` runs recorded `vermagic=7.3.7-1-cachyos`,
  and the same recipe without that name failed with `No such file or directory` for `7.3.6-3-cachyos/build`.
  The boot unit names only a tree that exists
  and refuses otherwise (exit 3,
  measured).
  The named-by-hand rebuild fails before the reboot (measured).
- The installed package was built from a locally changed recipe,
  and the AUR's own recipe does not build here.
  The helper's `update aur` replaces the change (measured);
  a hook or unit that builds `~/aur` keeps it;
  DKMS and CO-RE are indifferent to which recipe built the object.
- A make dependency the first build installed was removed as an orphan three days later.
  A hook,
  a unit,
  or a hand rebuild all need it back:
  `makepkg` without `--syncdeps` ends 8 with `Missing dependencies: -> bc` (measured in the container,
  and on the host in the earlier record).
  The check and CO-RE need nothing built.
- After a boot into a new kernel the firewall has loaded the stale object before any rebuild that runs
  after the boot.
  Measured:
  four samples of the daemon's object hash were the stale one until the unit's restart.
  Only a way that runs *before* the daemon starts,
  or one that needs no rebuild
  (CO-RE,
  and DKMS if it ever covered the object),
  avoids that window.

## What does not work

- **Asking the helper for an update.**
  Measured:
  `list-updates aur` offered nothing for the package
  whose headers dependency moved,
  while offering two others in the same listing.
  The comparison is two version strings (`manager.zig:214`) and,
  for `-git`,
  one upstream commit (`manager.zig:3573`).
- **`rebuild-detector`.**
  Installed on this machine (`4.4.5-1`) with its hook;
  `checkrebuild` named no package while the object was stale,
  and it names none in the container either.
  It checks dynamic linking (`ldd` "not found"),
  and the Python,
  Perl,
  Ruby and Haskell interpreter versions
  (`/usr/bin/checkrebuild:63-114`),
  never a compiled-in kernel version.
- **`paru`,
  `yay`,
  `pikaur`.**
  Each has a rebuild notion,
  and each is a person's choice,
  not a reaction to a dependency:
  `paru --rebuild` = "Always build target packages" (`paru-source/src/help.rs:69`),
  and its devel check compares `ls-remote` with a stored commit (`paru-source/src/devel.rs:482-491`);
  `yay --rebuild`,
  `--rebuildall`,
  `--rebuildtree` set a mode that decides whether an already built
  package is skipped (`yay-source/pkg/sync/build/installer.go:390-400`),
  and its devel store compares a stored hash with the remote head (`yay-source/pkg/vcs/vcs.go:210-232`);
  `pikaur --rebuild` is "always rebuild AUR packages" (`pikaur-source/pikaur/args.py:210-211`),
  and its only automatic devel rule is age:
  a `-git` package older than a configured number of days
  (`pikaur-source/pikaur/updates.py:113-137`).
  None of the three names `uname`,
  a headers package,
  or DKMS in a rebuild decision (searched their sources for `uname|linux-headers|/usr/lib/modules|dkms`,
  no hit in a decision path).
- **A pacman hook that simply runs `makepkg`.**
  Measured:
  `Running makepkg as root is not allowed`.
  The hook must hand the build to a regular user,
  which means a `sudo` rule with no password,
  a fixture user,
  or a helper that does it (`shelly --isolated`'s `systemd-nspawn` root,
  untested here).
- **A hook that restarts the daemon instead of rebuilding.**
  The daemon's restart is not the gap:
  a restart of a stale object is what the incident had.
  Measured in the container:
  the hook rebuilt
  and installed a new object,
  and the daemon kept the old one until restarted.
- **`alpm-hooks(5)` alone as the place to build.**
  It gives a hook root,
  the transaction's paths,
  and `PostTransaction` timing (`man 5 alpm-hooks`,
  "ACTIONS"),
  and only the file list to trigger on;
  it offers no user,
  no session and no build environment.
  Everything else is the hook's own script.
- **Reading the package's `.BUILDINFO`.**
  It is written by `makepkg` and by the helper's builder
  (`Shelly.PackageManager/src/repo/pkginfo.zig:452`),
  it names the headers package version
  (`installed = linux-cachyos-headers-7.3.5-1` in the host's old package),
  and pacman does not keep it in the installed database (`/var/lib/pacman/local/shelly-3.4.2-1/` holds `desc`,
  `files`,
  `mtree` and no `buildinfo`;
  on the host the old module's package file kept it).
  A tool that wanted it would have to keep the package files,
  and a version string for a make dependency is still a string,
  not the kernel the object was compiled for.
- **The build environment switch through the helper's `build`.**
  Not usable non-interactively:
  `shelly build` answers `BuilderMustNotRunAsRoot` for the elevated caller,
  and the CLI's review is the only way past.
- **A rebuild at the moment of the kernel's installation,
  without naming the new tree.**
  The tree the recipe names is the running kernel's,
  and the running kernel's tree is the one the transaction
  deletes (`doc/troubleshooting/kernel-upgrade-without-reboot-removes-running-kernel-modules.md`).
  A hook that does not name the new tree fails;
  measured as the refusal in section `What does not work`.

## Duplicate search and work in progress

Every query below was run on 2026-11-29 against `Seafoam-Labs/Shelly-ALPM` with `gh`.

Issues and pull requests,
`gh search issues --repo Seafoam-Labs/Shelly-ALPM --limit 20 <query>`:

- `rebuild`:
  12 hits;
  #2274 open ("VCS store not updated after successful -git upgrade … shown as latest-commit forever"),
  #792 closed ("VCS packages updates are not detected"),
  #645 closed ("zfs-dkms-staging-git wrongly shown as available update"),
  the rest about builder bugs.
- `kernel`:
  20 hits,
  none about rebuilding a package when a dependency moves;
  #1761 closed,
  "[Feature]:
  Decouple kernel updates from package updates".
- `headers`:
  12 hits;
  #2017 closed (`mediatek-mt7927-dkms` install failure),
  the rest unrelated.
- `makedepends`:
  8 hits;
  #2235 closed ("AUR build dependency cleanup leaves transitive repo dependencies behind as orphans"),
  #1815 and #2087 about installing makedepends at build time.
- `rebuild dependency`,
  `rebuild after`,
  `auto rebuild`,
  `dependency changed`:
  no hit.
- `kernel update`:
  3 hits;
  #1761 (decouple kernel updates),
  #1306 (reboot notification),
  #1098 (stuck hooks).
- `dkms`:
  5 hits;
  #2017,
  #2075,
  #2007,
  #645.
- `pacman hook`:
  2 hits;
  #2189,
  #1108 (hooks not shown in output).
- `linux-headers`:
  10 hits,
  none about rebuilding.
- `soname`,
  `relink`,
  `ebpf`,
  `dependencies updated`,
  `reinstall automatic`:
  no relevant hit.

Read in full:
#1761,
#2274,
#792,
#645,
#1195.
The only maintainer statement on the neighbourhood of this request is on #1761,
in answer to a request to hold kernel updates back:
"This is not something that can be done.
Nor is it safe to do so."
#792 is the same question for upstream commits,
and its close says the helper now does VCS rebuilds.
#1195 (local PKGBUILD management) ends with a maintainer reply that the project went with Atoll and
that a separate custom repo system is "not on our roadmap at this current point in time".
No issue asks for a rebuild when a *dependency* moves,
and neither the code nor the tracker holds such a feature half-built.

Pull requests:
`gh search prs --repo Seafoam-Labs/Shelly-ALPM rebuild` and
`gh pr list --state all --search "updatePackages"` returned no pull request touching
`getPackagesNeedingUpdate` or `updatePackages`;
the file's recent commits are the 3.4.x work on the TUI and the Flatpak backend,
not this area.

OpenWrt of the neighbouring project:
`evilsocket/opensnitch` issues searched with `gh search issues --repo evilsocket/opensnitch "<query>"`:

- `CO-RE`,
  `BPF_CORE_READ`,
  `compile once`,
  `relocation`:
  #774 open (custom and hardened kernels),
  #1261 closed (build the module with libbpf,
  answered with CO-RE).
- `libbpf`:
  #1261,
  #712,
  #680,
  #1481.
- `kernel headers`:
  #1537 open (CachyOS 6.19 build failure),
  #1087,
  #1595,
  #427.
- `rebuild`:
  #774,
  #1261,
  the rest unrelated.

## Trust and blocklist search

`Seafoam-Labs/Shelly-ALPM`,
searched 2026-11-29 at `c27924866484e631e1b7040b0d5d482e400d77b3`:

- `CONTRIBUTING.md`:
  read whole;
  it is a guide to the project's structure and build,
  and names no policy about who may file,
  and nothing about AI assistance.
- `SECURITY.md`,
  `CODE_OF_CONDUCT.md` (absent),
  `.github/ISSUE_TEMPLATE/{bug_report.yml, feature_request.yml, config.yml}`:
  read whole;
  the forms ask for a pre-flight checklist,
  platform,
  version,
  device information,
  description,
  steps,
  expected and actual behaviour.
  `config.yml` sets `blank_issues_enabled: false` and points questions at a chat and the project's site.
- `.github/workflows/`:
  listed;
  none names a vouch,
  allowlist or blocklist system,
  and none closes issues by author.
  No `VOUCHED`-style file exists in the tree.
- Tracker searches above found no maintainer statement refusing outside reports or AI-assisted ones.

No trust or blocklist system was found.
The filer must check the live repository again on the day of posting,
because a list can be added at any time.

## The six constraints

1. **Is it really upstream's fault?**
   Partly,
   and the record says where it is not.
   The helper's own job is defined by its help text and its code as "installed foreign packages with
   newer AUR or VCS revisions":
   two version strings and,
   for `-git`,
   one commit.
   A kernel-header make dependency is outside that definition,
   and nothing in the project's docs claims otherwise,
   so "it does not do this" is a limitation of the design,
   not a defect of its stated behaviour.
   What *is* a defect by the project's own words is the review path measured here:
   the helper rebuilds from its cache,
   and with no upstream commit it reported `No PKGBUILD changes.` for a cache copy carrying a local edit,
   which means the text it would build is not the text it fetched.
   That is a separate,
   smaller report.
   The reading the project took ("a defect in the aur helper for not auto rebuilding pkgs whenever a
   new kernel is installed") is therefore not supported as a defect:
   it is a design boundary,
   and the evidence against the reading is the helper's own documentation and the three comparable helpers,
   none of which does it either.
2. **Can upstream fix it?**
   Yes,
   with work:
   the decision point is one function
   (`getPackagesNeedingUpdate`),
   and the state to compare against is already on disk twice over
   (`.BUILDINFO` in the package file,
   and the installed object's own vermagic).
   It is not an architectural impossibility,
   and the shape exists in the ecosystem (DKMS for modules).
   The size is a design question:
   a rebuild needs a recipe the helper does not own,
   a headers tree that is not the running kernel's,
   and a daemon restart with its own policy.
3. **Are they supporting this use case?**
   The helper supports AUR `-git` packages and devel checks explicitly (`--no-devel`,
   `docs`,
   `README`),
   and it builds AUR packages whose recipes name kernel headers as make dependencies without comment.
   It does not document a rebuild-on-dependency-change,
   and issue #1761 shows the maintainer treating kernel-update coupling as something to avoid.
4. **Would the repo welcome our contribution?**
   Undetermined and leaning thin:
   no contribution policy bans outside reports,
   no AI policy exists,
   and issue forms are open,
   so nothing forbids a report;
   but the maintainer's #1761 answer and #1195's "not on our roadmap" are a stated direction away from
   kernel-coupled behaviour,
   which makes an unsolicited design proposal unlikely to land.
5. **Will they likely fix it?**
   No signal that they would:
   no issue asks for it,
   no roadmap entry
   (searched above),
   and the nearest maintainer statements point the other way.
   Constraint 5 therefore fails on evidence,
   not on silence.
6. **Have we prototyped a minimal fix?**
   No,
   and the skill's condition for one does not hold:
   with constraints 4 and 5 against,
   and constraint 1 reading "design",
   a prototype would be a design proposal the project has said it does not want.
   No patch was written.

The decision this record supports:
keep the diagnosis,
run the check or the boot unit,
and file nothing.
The draft in section `The six constraints` is kept as the skill keeps a draft that must not be filed as-is.

## Risk to the poster

Filing would put a real person's account in front of a project that has just answered a neighbouring
request with "This is not something that can be done.
Nor is it safe to do so."
No trust or blocklist system was found (searched above,
2026-11-29),
so nothing stops a filing;
but a report that argues the helper *should* couple itself to kernel updates contradicts the maintainer's
stated direction,
and an agent-written report on that ground is exactly the kind a maintainer judges low-effort,
whatever its reproduction.
Filing is the poster's decision,
and this record recommends none.

## Readiness check

1. Reproduce on the latest release:
   `3.4.2-1` is the latest on the AUR (RPC `LastModified` 1795727635,
   2026-11-26) and it is what the container ran.
   Older lines were not tested.
2. Prior art in the code:
   read `manager.zig` (the update path),
   `vcs.zig`,
   `restarts.zig`,
   and the tracker issues listed in section `Readiness check`,
   including the maintainer's reasons.
3. Fit the target's intake:
   `bug_report.yml` read whole;
   the fields a report must fill are platform,
   version,
   application,
   device information,
   description,
   steps,
   expected,
   actual;
   the pre-flight box
   "I have verified the issue is reproducible with the latest available Shelly version" is the one this
   record's container run answers.
   Blank issues are off.
4. What automation does to a new filing:
   the templates apply labels only through the forms' `labels:` keys,
   and no workflow closes or comments on new issues;
   nothing there was triggered
   because nothing was filed.
5. Duplicate,
   work-in-progress and trust searches re-run on the day:
   not applicable,
   nothing is posted.
6. The reproduction run exactly as written:
   the container script in the record was run as written,
   and its output is quoted in section `Readiness check`.
   Not run on the owner's machine.
7. A clean-machine reproduction repository:
   not created;
   nothing is to be filed,
   and the container script is the artifact.
8. Verdict:
   not ready and not recommended,
   on constraints 4 and 5 and on constraint 1's reading.
   The blocker is not something an agent can clear:
   it is the project's stated direction.

## Upstream filing artifact

Do not file as-is.
The draft is kept so a future session can re-evaluate if the project's direction changes.

~~~md
# [Feature]: rebuild a foreign package when a make dependency it was built against changes

### Pre-flight Checklist

- [x] I have searched existing issues and this is not a duplicate.
- [x] I have verified the issue is reproducible with the latest available Shelly version.
- [x] I have/will fill this template with the required information to the best of my ability.

### Platform

Arch-based with libalpm

### Shelly version

3.4.2-1

### Shelly Application

- [x] Shelly CLI

### Device Information

- Distribution:
  CachyOS
- Kernel:
  7.3.6-3-cachyos,
  headers package linux-cachyos-headers

### Summary

A foreign package whose recipe compiles against the kernel headers is never rebuilt when the headers
package changes version.
`list-updates aur` and `upgrade aur` compare the installed version with the
AUR's version,
and for `-git` packages the upstream commit,
so a package built against 7.3.5 headers
keeps running on 7.3.6 with no line anywhere to say it is stale.

### Motivation / Use Case

A compiled eBPF object whose recipe reads the kernel's own headers reads a struct field at an offset
the compiler froze.
When the kernel moves that field,
the object keeps working and returns wrong
values;
this happened here with `opensnitch-ebpf-module-git`,
whose version did not change.

### Reproduction

1. Install a package whose `makedepends` names `linux-cachyos-headers` and whose `build()` uses
   `/usr/lib/modules/$(uname -r)/build`,
   built against headers 7.3.6-1.
2. Update `linux-cachyos-headers` to 7.3.7-1.
3. `shelly list-updates aur`.

Expected:
something offers the package for a rebuild,
or a command reports it as built for another
kernel.
Actual:
`All AUR packages are up to date.`,
while a positive control in the same listing
(a version bump and a new upstream commit) is offered.

### Suggested fix

`getPackagesNeedingUpdate` (`Shelly.PackageManager/src/aur/manager.zig:595`) already collects the
installed snapshot;
a third comparison beside `collectVersionUpdates` (`:619`) and the VCS check
(`:632`) could compare the headers package's installed version with the version recorded in the
package's `.BUILDINFO`,
or the object's vermagic with the running kernel,
and offer a rebuild.
The rebuild itself needs a headers tree that may not be the running kernel's,
which the recipe's own
`uname -r` line refuses,
so a rebuild during the kernel's transaction would have to name the new tree.
~~~

[shelly-update-decision]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L595-L620
[shelly-version-compare]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L195-L224
[shelly-vcs-path]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L318-L321
[shelly-vcs-first-sight]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L3477-L3499
[shelly-vcs-fetch]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L3548-L3565
[shelly-vcs-compare]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L3573-L3586
[shelly-vcs-store]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/vcs.zig#L197-L260
[shelly-update-packages]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L712-L729
[shelly-fetch]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L2920-L2967
[shelly-cache-path]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L3263-L3266
[shelly-install]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/manager.zig#L1209
[shelly-restarts]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/alpm/restarts.zig#L61-L90
[shelly-rpc-form]:
https://github.com/Seafoam-Labs/Shelly-ALPM/blob/c27924866484e631e1b7040b0d5d482e400d77b3/Shelly.PackageManager/src/aur/rpc_client.zig#L411-L421
[aur-shelly-recipe]:
https://aur.archlinux.org/cgit/aur.git/tree/PKGBUILD?h=shelly&id=ce1e4c509d2d03d58f3f5071364c98104cb9d7e2
[cachyos-shelly-recipe]:
https://github.com/CachyOS/CachyOS-PKGBUILDS/blob/25b2b37534fd/shelly/PKGBUILD
