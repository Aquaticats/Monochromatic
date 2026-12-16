# pacman 7.1.0 `IgnorePkg` ignores upgrades only, so no `pacman.conf` list blocks an install

Status at 2026-11-29T23:26:04-05:00:
agent-written;
not reviewed or approved by the owner.
Everything under "Verification" was run by this round on 2026-11-29
against pacman 7.1.0 and the source at tag `v7.1.0`.
The upstream audit is complete and the draft is marked do-not-file.
Open:
no filing decision from the owner,
and the hook workaround is verified only in a private user namespace,
never on a running system.
Updated at 2026-12-03T05:45:09-05:00 by a session asking whether to remove and blocklist `plymouth`:
when another package provides an ignored dependency's name,
`pacman` installs that package instead of failing,
measured on a fixture and on a copy of this machine's package database
(see "An ignored dependency goes to another provider when one exists").
The pacman version and source commit are unchanged.

## Symptom

A person who wants a package to stay off a machine writes its name into `IgnorePkg` in `/etc/pacman.conf`,
which is the package list the manual offers for that purpose.
Three things then happen,
all measured on a throwaway repository (the harness under "Verification";
its package names are its own).

A system upgrade leaves the package alone and says so:

```text
:: Starting full system upgrade...
warning: fixture-pkg: ignoring package upgrade (1.0-1 => 1.1-1)
 there is nothing to do
```

An explicit install of the same name asks a question and installs on Enter,
and `--noconfirm` installs without a person seeing the question:

```text
:: fixture-pkg is in IgnorePkg/IgnoreGroup. Install anyway? [Y/n] 
```

When no other package provides the ignored name,
a package that needs it cannot be installed at all:

```text
resolving dependencies...
warning: ignoring package fixture-net-1.0-1
warning: cannot resolve "fixture-net", a dependency of "fixture-client"
:: The following package cannot be upgraded due to unresolvable dependencies:
      fixture-client

:: Do you want to skip the above package for this upgrade? [y/N] error: failed to prepare transaction (could not satisfy dependencies)

:: unable to satisfy dependency 'fixture-net' required by fixture-client
```

Those three lines with real package names are what
[upstream issue 23][issue-23] reported for `libftdi` needed by `flashrom`,
so the shape is not an artefact of the fixture.

When another package provides the ignored name,
the install goes through with that package instead,
and the only sign is one warning line
(the provider-fallback harness under "Verification",
where `fixture-net-git` provides `fixture-net`):

```text
resolving dependencies...
warning: ignoring package fixture-net-1.0-1
looking for conflicting packages...

Packages (2) fixture-net-git-0.1-1  fixture-client-1.0-1
```

This machine has a real case.
The `cachyos` repository serves `plymouth-git` `24.004.60.r144.g34663432-1`,
which provides `plymouth`,
beside `plymouth` `26.134.222-5`
(`expac --sync '%r/%n %v provides:%P'`,
read at 2026-12-03T05:42-05:00).
With `plymouth` added to `IgnorePkg` in a copy of `/etc/pacman.conf`,
and a copy of `/var/lib/pacman` from which the installed `plymouth` and its three dependents were taken out,
a print-only install of `plymouth-kcm` chose the older git build
(the mirror host is masked):

```text
https://<mirror>/cachyos/repo/x86_64/cachyos/plymouth-git-24.004.60.r144.g34663432-1-x86_64.pkg.tar.zst
file:///var/cache/pacman/pkg/plymouth-kcm-6.8.3-1.1-x86_64_v4.pkg.tar.zst
```

The same run without the `IgnorePkg` entry chose `plymouth-26.134.222-5`.
Installing the `plasma` group with `--needed` chose `plymouth-git` the same way,
because `plymouth-kcm` and `breeze-plymouth` are members of that group.
So a list entry meant to keep a package off the machine can swap in an older build of it.
The `nfs-utils` entry has no such provider in this machine's repositories
(the same `expac` listing),
so for that name the dependency failure is what applies.

On this machine the list holds one entry:
`IgnorePkg   = nfs-utils` at `/etc/pacman.conf:27`,
(since 2026-12-03T05:55:40-05:00 the line reads `IgnorePkg   = nfs-utils plymouth plymouth-git` at line 28,
recorded in [remove-plymouth-from-the-workstation-and-keep-it-off.md](../decision/remove-plymouth-from-the-workstation-and-keep-it-off.md)),
added on 2026-11-29 at 06:13 (read at 2026-11-29T22:39:31-05:00,
with `pacman --query nfs-utils` answering `error: package 'nfs-utils' was not found`);
the copy of the file from before the edit,
`/etc/pacman.conf.before-nfs-utils-was-ignored-2026-11-29`,
holds the same line commented out at line 26.
The session that added it recorded why the list was the chosen tool:
the owner asked to "blocklist" the package,
and the session answered that `pacman` "has no list that forbids a package" (see "What rests on what").

## Root cause

### The list is one library option, matched by name

`pacman` parses the configuration directive into a list of strings
([`src/pacman/conf.c` lines 649 and 650][conf-parse])
and hands it to the library ([`src/pacman/conf.c` line 979][conf-option]),
which is where it stays:

```c
/* src/pacman/conf.c:649-650 */
		} else if(strcmp(key, "IgnorePkg") == 0) {
			setrepeatingoption(value, "IgnorePkg", &(config->ignorepkg));
```

```c
/* src/pacman/conf.c:979 */
	alpm_option_set_ignorepkgs(handle, config->ignorepkg);
```

`--ignore` on a command line adds to the same list
([`src/pacman/pacman.c` lines 820 to 822][ignore-option]).
The library's only reader is a predicate that matches a package name against the list with `fnmatch`,
and answers whether the package is ignored
([`lib/libalpm/package.c` lines 829 to 836][should-ignore]):

```c
/* lib/libalpm/package.c:829-836 */
int SYMEXPORT alpm_pkg_should_ignore(alpm_handle_t *handle, alpm_pkg_t *pkg)
{
	alpm_list_t *groups = NULL;

	/* first see if the package is ignored */
	if(alpm_list_find(handle->ignorepkg, pkg->name, _alpm_fnmatch)) {
		return 1;
	}
```

Nothing in that function refuses anything.
The manual states the intended scope in one sentence
([`doc/pacman.conf.5.asciidoc` lines 102 to 105][manual]) and the library overview states it in one line
([`README` line 75][overview]):

```text
*IgnorePkg =* package ...::
	Instructs pacman to ignore any upgrades for this package when performing
	a '\--sysupgrade'. Shell-style glob patterns are allowed.
```

```text
* ignorepkgs: Packages to ignore when upgrading.
```

So the list is a filter on one operation,
by design and in both of its descriptions.

### The sysupgrade step is the only place it skips a package

`alpm_sync_sysupgrade()` walks the installed packages and asks a helper
whether the repository's build should join the transaction
([`lib/libalpm/sync.c` lines 241 to 244][sysupgrade-call]):

```c
/* lib/libalpm/sync.c:241-244 */
				if(spkg) {
					if(check_literal(handle, lpkg, spkg, enable_downgrade)) {
						trans->add = alpm_list_add(trans->add, spkg);
					}
```

That helper is where the list takes effect:
a match logs a warning and returns zero,
so the package never enters the target list
([`lib/libalpm/sync.c` lines 93 to 102][check-literal]).

```c
/* lib/libalpm/sync.c:93-102 */
		/* check IgnorePkg/IgnoreGroup */
		if(alpm_pkg_should_ignore(handle, spkg)
				|| alpm_pkg_should_ignore(handle, lpkg)) {
			_alpm_log(handle, ALPM_LOG_WARNING, _("%s: ignoring package upgrade (%s => %s)\n"),
					lpkg->name, lpkg->version, spkg->version);
		} else {
			_alpm_log(handle, ALPM_LOG_DEBUG, "adding package %s-%s to the transaction targets\n",
					spkg->name, spkg->version);
			return 1;
		}
```

The same function holds the other two refusals:
an ignored package's downgrade
(`lib/libalpm/sync.c:106-112`) and an ignored package that would replace an
installed one (`lib/libalpm/sync.c:155-163`).
Those three branches are the whole of what the list refuses.

### An explicit target is a question whose default answer is yes

A name typed on the command line is resolved by `alpm_find_dbs_satisfier()`,
which passes `prompt` as 1
(`lib/libalpm/deps.c:755-762`),
so an ignored package produces a question instead of a refusal
([`lib/libalpm/deps.c` lines 755 to 762][satisfier]),
and the frontend asks it ([`src/pacman/callback.c` lines 441 to 451][question]):

```c
/* src/pacman/callback.c:441-451 */
	switch(question->type) {
		case ALPM_QUESTION_INSTALL_IGNOREPKG:
			{
				alpm_question_install_ignorepkg_t *q = &question->install_ignorepkg;
				if(!config->op_s_downloadonly) {
					q->install = yesno(_("%s is in IgnorePkg/IgnoreGroup. Install anyway?"),
							alpm_pkg_get_name(q->pkg));
				} else {
					q->install = 1;
				}
			}
```

`yesno` is `question(1, ...)`
([`src/pacman/util.c` lines 1764 to 1770][yesno]),
so an empty answer means yes,
and `--noconfirm` never reads an answer at all:
it returns the preset
([`src/pacman/util.c` lines 1736 to 1738][preset]),
which is yes for this question.

```c
/* src/pacman/util.c:1736-1738 */
	if(config->noconfirm) {
		fprintf(stream, "\n");
		return preset;
```

`--print` answers the same question yes without printing it
([`src/pacman/callback.c` lines 427 to 439][print-answers]),
which is why a print-only check cannot show that the question exists.
Only an explicit no skips the target,
and the skip is a warning with a zero exit status
([`src/pacman/sync.c` lines 639 to 643][skipping]):

```c
/* src/pacman/sync.c:639-643 */
	/* skip ignored packages when user says no */
	if(alpm_errno(config->handle) == ALPM_ERR_PKG_IGNORED) {
			pm_printf(ALPM_LOG_WARNING, _("skipping target: %s\n"), targname);
			return 0;
	}
```

`pacman --upgrade` never consults the list:
the only caller under `src/pacman/` outside the library is the `[ignored]`
marker in `-Qu` output ([`src/pacman/query.c` line 339][query-ignored]),
and a package file given with `-U` installs over the ignored one.
Group members are asked the same default-yes question
([`lib/libalpm/sync.c` lines 285 to 296][group-question]),
and `--downloadonly` answers yes without asking
([`src/pacman/callback.c` lines 448 to 450][question]).

### A dependency the list refuses fails the whole install

Dependency resolution asks the same predicate,
but passes `prompt` as 0 for packages pulled in as dependencies ([`lib/libalpm/deps.c` line 829][dependency]),
so a match is logged and refused without a question:

```c
/* lib/libalpm/deps.c:657-672 */
			if(alpm_pkg_should_ignore(handle, pkg)) {
				alpm_question_install_ignorepkg_t question = {
					.type = ALPM_QUESTION_INSTALL_IGNOREPKG,
					.install = 0,
					.pkg = pkg
				};
				if(prompt) {
					QUESTION(handle, &question);
				} else {
					_alpm_log(handle, ALPM_LOG_WARNING, _("ignoring package %s-%s\n"),
							pkg->name, pkg->version);
				}
				if(!question.install) {
					ignored = 1;
					continue;
				}
```

The missing dependency then ends the preparation of the transaction
([`lib/libalpm/deps.c` lines 838 to 843][unresolvable]):

```c
/* lib/libalpm/deps.c:838-843 */
		} else {
			handle->pm_errno = ALPM_ERR_UNSATISFIED_DEPS;
			char *missdepstring = alpm_dep_compute_string(missdep);
			_alpm_log(handle, ALPM_LOG_WARNING,
					_("cannot resolve \"%s\", a dependency of \"%s\"\n"),
					missdepstring, pkg->name);
```

This is the failure [upstream issue 23][issue-23] reported,
and it is the only way the list stops an install:
by making the install fail,
not by refusing the ignored package's own files.
It fails only when no package outside the list provides the name,
as "An ignored dependency goes to another provider when one exists" shows.

### An ignored dependency goes to another provider when one exists

`resolvedep` looks for a dependency in two passes
([`lib/libalpm/deps.c` lines 636 to 749][resolvedep]).
The first pass looks for a package whose own name is the dependency's,
and an ignored match there only sets a flag and moves on
(`lib/libalpm/deps.c:669-672`,
quoted under "A dependency the list refuses fails the whole install").
The second pass walks every package that provides the name,
asks the same ignore question of each,
and keeps the ones the list does not name:

```c
/* lib/libalpm/deps.c:677-716 */
	/* 2. satisfiers (skip literals here) */
	for(i = dbs; i; i = i->next) {
		alpm_db_t *db = i->data;
		if(!(db->usage & (ALPM_DB_USAGE_INSTALL|ALPM_DB_USAGE_UPGRADE))) {
			continue;
		}
		for(j = _alpm_db_get_pkgcache(db); j; j = j->next) {
			alpm_pkg_t *pkg = j->data;
			if((pkg->name_hash != dep->name_hash || strcmp(pkg->name, dep->name) != 0)
					&& _alpm_depcmp_provides(dep, alpm_pkg_get_provides(pkg))
					&& !alpm_pkg_find(excluding, pkg->name)) {
				if(alpm_pkg_should_ignore(handle, pkg)) {
					alpm_question_install_ignorepkg_t question = {
						.type = ALPM_QUESTION_INSTALL_IGNOREPKG,
						.install = 0,
						.pkg = pkg
					};
					if(prompt) {
						QUESTION(handle, &question);
					} else {
						_alpm_log(handle, ALPM_LOG_WARNING, _("ignoring package %s-%s\n"),
								pkg->name, pkg->version);
					}
					if(!question.install) {
						ignored = 1;
						continue;
					}
				}
				_alpm_log(handle, ALPM_LOG_DEBUG, "provider found (%s provides %s)\n",
						pkg->name, dep->name);

				/* provide is already installed so return early instead of prompting later */
				if(_alpm_db_get_pkgfromcache(handle->db_local, pkg->name)) {
					alpm_list_free(providers);
					return pkg;
				}

				providers = alpm_list_add(providers, pkg);
				/* keep looking for other providers in the all dbs */
			}
```

One provider is returned without a question;
only two or more make `pacman` ask which to use:

```c
/* lib/libalpm/deps.c:720-738 */
	count = alpm_list_count(providers);
	if(count >= 1) {
		alpm_question_select_provider_t question = {
			.type = ALPM_QUESTION_SELECT_PROVIDER,
			/* default to first provider if there is no QUESTION callback */
			.use_index = 0,
			.providers = providers,
			.depend = dep
		};
		if(count > 1) {
			/* if there is more than one provider, we ask the user */
			QUESTION(handle, &question);
		}
		if(question.use_index >= 0 && question.use_index < count) {
			alpm_list_t *nth = alpm_list_nth(providers, question.use_index);
			alpm_pkg_t *pkg = nth->data;
			alpm_list_free(providers);
			return pkg;
		}
```

The flag from the first pass is read only after both passes come back empty,
so it becomes the dependency failure only when no provider is left:

```c
/* lib/libalpm/deps.c:743-747 */
	if(ignored) { /* resolvedeps will override these */
		handle->pm_errno = ALPM_ERR_PKG_IGNORED;
	} else {
		handle->pm_errno = ALPM_ERR_PKG_NOT_FOUND;
	}
```

The function's own comment says an ignored package is skipped when `prompt` is false
(`lib/libalpm/deps.c:631-633`),
and a provider is a different package,
so the fallback follows the list's documented meaning rather than contradicting it.

`--print` hides the one warning line,
because print operations turn warnings off
([`src/pacman/pacman.c` lines 1292 to 1299][print-logmask]):

```c
/* src/pacman/pacman.c:1292-1299 */
	/* set up the print operations */
	if(config->print && !config->op_s_clean) {
		config->noconfirm = 1;
		config->flags |= ALPM_TRANS_FLAG_NOCONFLICTS;
		config->flags |= ALPM_TRANS_FLAG_NOLOCK;
		/* Display only errors */
		config->logmask &= ~ALPM_LOG_WARNING;
	}
```

So a print-only run shows the swapped target and nothing else.

### Nothing in `pacman.conf` refuses a transaction

The options that look like a block,
and what each does:

- `IgnorePkg` and `IgnoreGroup`:
  the upgrade filter and the questions above.
- `HoldPkg`:
  a prompt when the named package is **removed**.
  Measured:
  `pacman --remove --noconfirm fixture-pkg` printed the HoldPkg question and exited 1,
  because that question's preset is no
  ([`src/pacman/util.c` lines 1776 to 1782][hold-preset],
  `noyes`).
  It does not apply to installs or upgrades at all.
- `NoUpgrade` and `NoExtract`:
  paths inside packages,
  never package names
  ([`doc/pacman.conf.5.asciidoc` lines 135 to 157][file-options]).
- `--assume-installed`:
  satisfies a dependency check and stops nothing
  ([`doc/pacman.8.asciidoc` lines 229 to 233][assume-installed]).

The construct that refuses a transaction by package name is a pre-transaction hook,
which is a `HookDir` entry rather than a list,
and which is measured under "Verified workarounds".

## Verification

### Versions and inputs

- pacman 7.1.0,
  libalpm 16.0.1:
  `pacman --version` on this machine,
  2026-11-29T22:39:31-05:00.
- Source:
  tag `v7.1.0`,
  commit `5683f8477a0afcc6b331766175a83445b2dcfe89`,
  cloned from `https://gitlab.archlinux.org/pacman/pacman.git`
  with `gh repo clone`-style depth 1 and its push URL set to `DISABLED`.
- The harness builds its own packages,
  a local `file://` repository with `repo-add`,
  and one installation root per arm.
  Each package is a tarred `.PKGINFO` and one file,
  so nothing from a distribution repository is needed.

### Harness

It needs `sh`,
`bsdtar`,
`repo-add`,
`pacman` with `repo-add` from pacman 7,
and an unprivileged user namespace,
so the hook arms can chroot without root.
It writes only under `mktemp --directory`'s folder:

```sh
# pacman-ignorepkg-harness.sh
# Run as: unshare --user --map-root-user --mount --propagation private sh pacman-ignorepkg-harness.sh
#!/bin/sh
# pacman-ignorepkg-harness.sh
# Shows what pacman 7.1.0's IgnorePkg does and does not stop, on a throwaway
# repository and one throwaway installation root per arm. Nothing outside the
# throwaway folder is written.
# Run as: unshare --user --map-root-user --mount --propagation private sh pacman-ignorepkg-harness.sh
set -eu
base=${TMPDIR:-${HOME}/temp/agent}
mkdir --parents "${base}"
work=$(mktemp --directory "${base}/pacman-ignorepkg-harness.XXXXXXXX")
printf 'working in %s\n' "${work}"
mkdir --parents "${work}/repo" "${work}/cache" "${work}/gnupg" "${work}/hooks" \
  "${work}/conf" "${work}/log" "${work}/arm-base/root" "${work}/arm-base/db"

# .PKGINFO is the only metadata a package needs for this probe.
stage() { # stage <name> <version> [dependency]
  dir=${work}/stage/$1-$2
  mkdir --parents "${dir}/usr/share/$1"
  printf '%s %s\n' "$1" "$2" > "${dir}/usr/share/$1/version"
  {
    printf 'pkgname = %s\n' "$1"
    printf 'pkgbase = %s\n' "$1"
    printf 'pkgver = %s\n' "$2"
    printf 'pkgdesc = harness package\n'
    printf 'url = https://example.invalid/harness\n'
    printf 'builddate = 0\npackager = harness\nsize = 0\narch = x86_64\n'
    [ $# -lt 3 ] || printf 'depend = %s\n' "$3"
  } > "${dir}/.PKGINFO"
  bsdtar --create --zstd --file "${work}/repo/$1-$2-x86_64.pkg.tar.zst" \
    -C "${dir}" .PKGINFO usr
}

config() { # config <file> <IgnorePkg line or empty> [HoldPkg line or empty]
  {
    printf '[options]\nArchitecture = x86_64\nSigLevel = Never\n'
    printf '%s\n%s\n' "${2:-}" "${3:-}"
    printf '\n[fixture]\nServer = file://%s/repo\n' "${work}"
  } > "${work}/conf/$1"
}

hook() { # hook <arm name> <file> <description> <exec> [<extra trigger line>]
  {
    printf '[Trigger]\nOperation = Install\nOperation = Upgrade\n'
    [ $# -lt 5 ] || printf '%s\n' "$5"
    printf 'Type = Package\nTarget = fixture-pkg\n'
    printf '\n[Action]\nDescription = %s\nWhen = PreTransaction\n' "$3"
    printf 'Exec = %s\nAbortOnFail\nNetworkAccess = allowed\n' "$4"
  } > "${work}/arm-$1/hooks/$2"
}

refresh() {
  # pacman compares the served database's modification time in whole seconds, so
  # a database rewritten in the same second as the last refresh looks unchanged
  # and is not downloaded; an old timestamp on the local copy forces the fetch.
  touch --date='2000-01-01 00:00:00' "${work}/arm-$1/db/sync/"*
  pacman --sync --refresh --root "${work}/arm-$1/root" --dbpath "${work}/arm-$1/db" \
    --cachedir "${work}/cache" --logfile "${work}/log/pacman.log" --gpgdir "${work}/gnupg" \
    --hookdir "${work}/hooks" --config "${work}/conf/plain.conf" --noconfirm > /dev/null
}

arm() { # arm <name> <config> <hookdir> <pacman arguments...>
  name=$1 conf=$2 hooks=$3
  shift 3
  printf '\n===== %s: pacman %s =====\n' "${name}" "$*"
  pacman "$@" --root "${work}/arm-$name/root" --dbpath "${work}/arm-$name/db" \
    --cachedir "${work}/cache" --logfile "${work}/log/pacman.log" \
    --gpgdir "${work}/gnupg" --hookdir "${hooks}" --config "${work}/conf/$conf" \
    --color never || printf 'exit %s\n' "$?"
  printf 'installed: '
  pacman --query --root "${work}/arm-$name/root" --dbpath "${work}/arm-$name/db" \
    --config "${work}/conf/$conf" --quiet | tr '\n' ' '
  printf '; fixture-pkg file: '
  cat "${work}/arm-$name/root/usr/share/fixture-pkg/version" || printf 'absent\n'
}

stage fixture-pkg 1.0-1
stage fixture-net 1.0-1
stage fixture-client 1.0-1 fixture-net
# A group member, so a group pull has something the ignore list can act on.
group=${work}/stage/fixture-grouped-1.0-1
mkdir --parents "${group}/usr/share/fixture-grouped"
printf 'grouped 1.0-1\n' > "${group}/usr/share/fixture-grouped/version"
{
  printf 'pkgname = fixture-grouped\npkgbase = fixture-grouped\npkgver = 1.0-1\n'
  printf 'pkgdesc = harness group member\nurl = https://example.invalid/harness\n'
  printf 'builddate = 0\npackager = harness\nsize = 0\narch = x86_64\n'
  printf 'group = fixturegroup\n'
} > "${group}/.PKGINFO"
bsdtar --create --zstd --file "${work}/repo/fixture-grouped-1.0-1-x86_64.pkg.tar.zst" \
  -C "${group}" .PKGINFO usr
repo-add --quiet -- "${work}/repo/fixture.db.tar.gz" \
  "${work}/repo/fixture-pkg-1.0-1-x86_64.pkg.tar.zst" \
  "${work}/repo/fixture-net-1.0-1-x86_64.pkg.tar.zst" \
  "${work}/repo/fixture-client-1.0-1-x86_64.pkg.tar.zst" \
  "${work}/repo/fixture-grouped-1.0-1-x86_64.pkg.tar.zst"
config plain.conf ''
config ignore-pkg.conf 'IgnorePkg = fixture-pkg'
config ignore-net.conf 'IgnorePkg = fixture-net'
config hold-pkg.conf '' 'HoldPkg = fixture-pkg'
config ignore-glob.conf 'IgnorePkg = fixture-*'

# The base root installs 1.0-1 while the list already names the package, which is
# the state a machine reaches when it stops using the package and adds the line.
arm base ignore-pkg.conf "${work}/hooks" --sync --refresh --noconfirm
arm base ignore-pkg.conf "${work}/hooks" --sync --noconfirm fixture-pkg

# The newer build arrives, as a real upgrade would, and every arm starts from a
# copy of the installed root.
stage fixture-pkg 1.1-1
repo-add --quiet -- "${work}/repo/fixture.db.tar.gz" \
  "${work}/repo/fixture-pkg-1.1-1-x86_64.pkg.tar.zst"
for name in sysupgrade-ignored sysupgrade-plain explicit-install explicit-print \
  explicit-answered-no explicit-file group-ignored unmet-dependency holdpkg \
  hook-refuse-install hook-allow-install hook-refuse-remove; do
  cp --archive "${work}/arm-base" "${work}/arm-$name"
  refresh "$name"
done

# Hooks run chrooted into the target root, so those roots hold the binaries that
# decide the hook's exit status; AbortOnFail is what turns it into a refusal.
for name in hook-refuse-install hook-allow-install hook-refuse-remove; do
  mkdir --parents "${work}/arm-$name/root/usr/bin" "${work}/arm-$name/root/usr/lib" \
    "${work}/arm-$name/root/lib64" "${work}/arm-$name/hooks"
  cp /usr/bin/false /usr/bin/true "${work}/arm-$name/root/usr/bin/"
  cp /usr/lib/libc.so.6 "${work}/arm-$name/root/usr/lib/"
  cp /usr/lib64/ld-linux-x86-64.so.2 "${work}/arm-$name/root/lib64/"
done
hook hook-refuse-install refuse.hook 'harness blocklist' /usr/bin/false
hook hook-refuse-remove refuse.hook 'harness removal hold' /usr/bin/false 'Operation = Remove'
hook hook-allow-install allow.hook 'harness control' /usr/bin/true

arm sysupgrade-ignored ignore-pkg.conf "${work}/hooks" --sync --sysupgrade --noconfirm
arm sysupgrade-plain plain.conf "${work}/hooks" --sync --sysupgrade --noconfirm
arm explicit-install ignore-pkg.conf "${work}/hooks" --sync --noconfirm fixture-pkg
arm explicit-print ignore-pkg.conf "${work}/hooks" --sync --print fixture-pkg
printf '\n===== explicit-answered-no: pacman --sync fixture-pkg, answering n =====\n'
printf 'n\n' | pacman --sync fixture-pkg --root "${work}/arm-explicit-answered-no/root" \
  --dbpath "${work}/arm-explicit-answered-no/db" --cachedir "${work}/cache" \
  --logfile "${work}/log/pacman.log" --gpgdir "${work}/gnupg" --hookdir "${work}/hooks" \
  --config "${work}/conf/ignore-pkg.conf" --color never || printf 'exit %s\n' "$?"
arm explicit-file ignore-pkg.conf "${work}/hooks" --upgrade --noconfirm \
  "${work}/repo/fixture-pkg-1.1-1-x86_64.pkg.tar.zst"
arm group-ignored ignore-glob.conf "${work}/hooks" --sync --noconfirm fixturegroup
arm unmet-dependency ignore-net.conf "${work}/hooks" --sync --noconfirm fixture-client
arm holdpkg hold-pkg.conf "${work}/hooks" --remove --noconfirm fixture-pkg
arm hook-refuse-install ignore-pkg.conf "${work}/arm-hook-refuse-install/hooks" \
  --sync --noconfirm fixture-pkg
arm hook-allow-install ignore-pkg.conf "${work}/arm-hook-allow-install/hooks" \
  --sync --noconfirm fixture-pkg
arm hook-refuse-remove ignore-pkg.conf "${work}/arm-hook-refuse-remove/hooks" \
  --remove --noconfirm fixture-pkg
printf '\nthe throwaway folder is %s\n' "${work}"
```

The run whose output this record quotes was written at 2026-11-29T23:17:47-05:00.
Its last line names the throwaway folder it worked in:
`the throwaway folder is .../pacman-ignorepkg-harness.ssjOB3qa`.
Each arm's `installed:` line agrees with its `fixture-pkg file:` line,
`1.0-1` where the package stayed and `1.1-1` where an upgrade went through.

### Patterns that work cleanly

Each line is the measured output of the named arm.

The list skips the package during an upgrade,
and a control arm without the list upgrades it in the same repository:

```text
===== sysupgrade-ignored: pacman --sync --sysupgrade --noconfirm =====
:: Starting full system upgrade...
warning: fixture-pkg: ignoring package upgrade (1.0-1 => 1.1-1)
 there is nothing to do
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

```text
===== sysupgrade-plain: pacman --sync --sysupgrade --noconfirm =====
:: Starting full system upgrade...
...
upgrading fixture-pkg...
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.1-1
```

An explicit install asks,
and the default answer installs:

```text
===== explicit-install: pacman --sync --noconfirm fixture-pkg =====
:: fixture-pkg is in IgnorePkg/IgnoreGroup. Install anyway? [Y/n] 
...
upgrading fixture-pkg...
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.1-1
```

`--print` names the target and asks nothing,
which is what a print-only check shows:

```text
===== explicit-print: pacman --sync --print fixture-pkg =====
file:///.../cache/fixture-pkg-1.1-1-x86_64.pkg.tar.zst
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

Answering no is the whole of the refusal the interactive path can produce:

```text
===== explicit-answered-no: pacman --sync fixture-pkg, answering n =====
:: fixture-pkg is in IgnorePkg/IgnoreGroup. Install anyway? [Y/n] n
warning: skipping target: fixture-pkg
 there is nothing to do
```

A package file given to `--upgrade` goes over the ignored one with no question at all:

```text
===== explicit-file: pacman --upgrade --noconfirm /.../fixture-pkg-1.1-1-x86_64.pkg.tar.zst =====
loading packages...
...
upgrading fixture-pkg...
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.1-1
```

A group whose member matches the list (`IgnorePkg = fixture-*`) asks the same question and installs the member:

```text
===== group-ignored: pacman --sync --noconfirm fixturegroup =====
:: fixture-grouped is in IgnorePkg/IgnoreGroup. Install anyway? [Y/n] 
:: There is 1 member in group fixturegroup:
...
installing fixture-grouped...
installed: fixture-grouped fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

### Patterns that fail

A dependency of a requested package is refused,
and the requested package cannot be installed:

```text
===== unmet-dependency: pacman --sync --noconfirm fixture-client =====
resolving dependencies...
warning: ignoring package fixture-net-1.0-1
warning: cannot resolve "fixture-net", a dependency of "fixture-client"
:: The following package cannot be upgraded due to unresolvable dependencies:
      fixture-client

:: Do you want to skip the above package for this upgrade? [y/N] error: failed to prepare transaction (could not satisfy dependencies)

:: unable to satisfy dependency 'fixture-net' required by fixture-client
exit 1
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

`HoldPkg`,
the other list,
refuses a removal and nothing else:

```text
===== holdpkg: pacman --remove --noconfirm fixture-pkg =====
checking dependencies...
warning: fixture-pkg is designated as a HoldPkg.
:: HoldPkg was found in target list. Do you want to continue? [y/N] 
exit 1
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

### The transaction a hook can refuse

A pre-transaction hook whose program exits non-zero,
with `AbortOnFail`,
refuses the install,
and a second arm with the same hook shape whose program exits zero lets the same upgrade through,
so the abort is the hook's exit status and not the fixture's:

```text
===== hook-refuse-install: pacman --sync --noconfirm fixture-pkg =====
...
:: Running pre-transaction hooks...
(1/1) harness blocklist
error: command failed to execute correctly
error: failed to commit transaction (failed to run transaction hooks)
Errors occurred, no packages were upgraded.
exit 1
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

```text
===== hook-allow-install: pacman --sync --noconfirm fixture-pkg =====
...
:: Running pre-transaction hooks...
(1/1) harness control
:: Processing package changes...
upgrading fixture-pkg...
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.1-1
```

The same hook on `Operation = Remove` refuses a removal:

```text
===== hook-refuse-remove: pacman --remove --noconfirm fixture-pkg =====
...
:: Running pre-transaction hooks...
(1/1) harness removal hold
error: command failed to execute correctly
error: failed to commit transaction (failed to run transaction hooks)
exit 1
installed: fixture-pkg ; fixture-pkg file: fixture-pkg 1.0-1
```

### Provider-fallback harness, run at 2026-12-03T05:43:50-05:00

Same pacman 7.1.0 and libalpm 16.0.1 (`pacman --version`,
2026-12-03),
and the source re-read from a fresh clone at commit `5683f8477a0afcc6b331766175a83445b2dcfe89`.
It needs `sh`,
`bsdtar`,
`repo-add`
and an unprivileged user namespace,
and writes only under `mktemp --directory`'s folder.
`fixture-net-git` plays `plymouth-git`:
an older build under another name that provides the ignored name.

```sh
#!/bin/sh
# pacman-ignorepkg-provider-fallback-harness.sh
# Shows that pacman 7.1.0, asked for a package whose dependency is in IgnorePkg,
# installs another package that provides the dependency's name when one exists.
# Nothing outside the throwaway folder is written.
# Run as: unshare --user --map-root-user sh pacman-ignorepkg-provider-fallback-harness.sh
set -eu
base=${HOME}/temp/agent
mkdir --parents "${base}"
work=$(mktemp --directory "${base}/pacman-ignorepkg-provider-fallback.XXXXXXXX")
printf 'working in %s\n' "${work}"
mkdir --parents "${work}/repo" "${work}/cache" "${work}/gnupg" "${work}/hooks" \
  "${work}/conf" "${work}/log"

stage() { # stage <name> <version> [extra .PKGINFO line ...]
  name=$1 version=$2
  shift 2
  dir=${work}/stage/${name}-${version}
  mkdir --parents "${dir}/usr/share/${name}"
  printf '%s %s\n' "${name}" "${version}" > "${dir}/usr/share/${name}/version"
  {
    printf 'pkgname = %s\npkgbase = %s\npkgver = %s\n' "${name}" "${name}" "${version}"
    printf 'pkgdesc = harness package\nurl = https://example.invalid/harness\n'
    printf 'builddate = 0\npackager = harness\nsize = 0\narch = x86_64\n'
    for line in "$@"; do printf '%s\n' "${line}"; done
  } > "${dir}/.PKGINFO"
  bsdtar --create --zstd --file "${work}/repo/${name}-${version}-x86_64.pkg.tar.zst" \
    -C "${dir}" .PKGINFO usr
}

# fixture-net-git plays plymouth-git: an older build under another name that provides the ignored name.
stage fixture-net 1.0-1
stage fixture-net-git 0.1-1 'provides = fixture-net'
stage fixture-client 1.0-1 'depend = fixture-net'
repo-add --quiet -- "${work}/repo/fixture.db.tar.gz" "${work}/repo/"*.pkg.tar.zst

config() { # config <file> <IgnorePkg line or empty>
  {
    printf '[options]\nArchitecture = x86_64\nSigLevel = Never\n%s\n' "$2"
    printf '\n[fixture]\nServer = file://%s/repo\n' "${work}"
  } > "${work}/conf/$1"
}
config plain.conf ''
config ignore-name.conf 'IgnorePkg = fixture-net'
config ignore-both.conf 'IgnorePkg = fixture-net fixture-net-git'
config ignore-glob.conf 'IgnorePkg = fixture-net*'

arm() { # arm <name> <config> <pacman arguments ...>
  name=$1 conf=$2
  shift 2
  root=${work}/arm-${name}/root db=${work}/arm-${name}/db
  mkdir --parents "${root}" "${db}"
  common="--root ${root} --dbpath ${db} --cachedir ${work}/cache --logfile ${work}/log/pacman.log --gpgdir ${work}/gnupg --hookdir ${work}/hooks --config ${work}/conf/${conf} --color never"
  printf '\n===== %s: pacman %s, with %s =====\n' "${name}" "$*" "${conf}"
  # shellcheck disable=SC2086
  pacman --sync --refresh --noconfirm ${common} > /dev/null
  # shellcheck disable=SC2086
  pacman "$@" ${common} 2>&1 || printf 'exit %s\n' "$?"
  printf 'installed: '
  # shellcheck disable=SC2086
  pacman --query ${common} | tr '\n' ' '
  printf '\n'
}

arm control plain.conf --sync --noconfirm fixture-client
arm ignored-name ignore-name.conf --sync --noconfirm fixture-client
arm ignored-name-print ignore-name.conf --sync --print fixture-client
arm ignored-both ignore-both.conf --sync --noconfirm fixture-client
arm ignored-glob ignore-glob.conf --sync --noconfirm fixture-client
```

Its output,
with the throwaway folder's random suffix and the home folder masked:

```text
working in ~/temp/agent/pacman-ignorepkg-provider-fallback.XXXXXXXX

===== control: pacman --sync --noconfirm fixture-client, with plain.conf =====
resolving dependencies...
looking for conflicting packages...

Packages (2) fixture-net-1.0-1  fixture-client-1.0-1

Total Download Size:  0.00 MiB

:: Proceed with installation? [Y/n] 
:: Retrieving packages...
 fixture-client-1.0-1-x86_64 downloading...
 fixture-net-1.0-1-x86_64 downloading...
checking keyring...
checking package integrity...
loading package files...
checking for file conflicts...
:: Processing package changes...
installing fixture-net...
installing fixture-client...
installed: fixture-client 1.0-1 fixture-net 1.0-1 

===== ignored-name: pacman --sync --noconfirm fixture-client, with ignore-name.conf =====
resolving dependencies...
warning: ignoring package fixture-net-1.0-1
looking for conflicting packages...

Packages (2) fixture-net-git-0.1-1  fixture-client-1.0-1

Total Download Size:  0.00 MiB

:: Proceed with installation? [Y/n] 
:: Retrieving packages...
 fixture-net-git-0.1-1-x86_64 downloading...
checking keyring...
checking package integrity...
loading package files...
checking for file conflicts...
:: Processing package changes...
installing fixture-net-git...
installing fixture-client...
installed: fixture-client 1.0-1 fixture-net-git 0.1-1 

===== ignored-name-print: pacman --sync --print fixture-client, with ignore-name.conf =====
file://~/temp/agent/pacman-ignorepkg-provider-fallback.XXXXXXXX/cache/fixture-net-git-0.1-1-x86_64.pkg.tar.zst
file://~/temp/agent/pacman-ignorepkg-provider-fallback.XXXXXXXX/cache/fixture-client-1.0-1-x86_64.pkg.tar.zst
installed: 

===== ignored-both: pacman --sync --noconfirm fixture-client, with ignore-both.conf =====
resolving dependencies...
warning: ignoring package fixture-net-1.0-1
warning: ignoring package fixture-net-git-0.1-1
warning: cannot resolve "fixture-net", a dependency of "fixture-client"
:: The following package cannot be upgraded due to unresolvable dependencies:
      fixture-client

:: Do you want to skip the above package for this upgrade? [y/N] error: failed to prepare transaction (could not satisfy dependencies)

:: unable to satisfy dependency 'fixture-net' required by fixture-client
exit 1
installed: 

===== ignored-glob: pacman --sync --noconfirm fixture-client, with ignore-glob.conf =====
resolving dependencies...
warning: ignoring package fixture-net-1.0-1
warning: ignoring package fixture-net-git-0.1-1
warning: cannot resolve "fixture-net", a dependency of "fixture-client"
:: The following package cannot be upgraded due to unresolvable dependencies:
      fixture-client

:: Do you want to skip the above package for this upgrade? [y/N] error: failed to prepare transaction (could not satisfy dependencies)

:: unable to satisfy dependency 'fixture-net' required by fixture-client
exit 1
installed:
```

Patterns that work cleanly:
the `control` arm installs `fixture-net` itself.

Patterns that fail,
by variant:

- Swapped provider:
  `ignored-name` installs `fixture-net-git` after one warning,
  and `ignored-name-print` prints the same swapped target with no warning.
- Refused install:
  `ignored-both` and `ignored-glob`,
  where the list names every provider,
  fail with the dependency failure and exit 1.

### What rests on what

- Measured by this round on 2026-11-29:
  every quoted output in section `What rests on what`,
  the state of `/etc/pacman.conf` and of `nfs-utils` on this machine,
  the print-only comparison for the real `nfs-utils` target,
  and every source line quoted,
  read from the clone at commit `5683f8477a0afcc6b331766175a83445b2dcfe89`.
- Not measured,
  read from source:
  the group and `--downloadonly` answers,
  the `HoldPkg` preset,
  and the absence of a list reader in `upgrade.c`.
- The session that made the change on 2026-11-29 at 06:13:04 to 06:13:34 recorded its own reasoning,
  including "`pacman` has no list that forbids a
  package" and a print-only run that showed an explicit install still goes through,
  at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:176-182`.
  This record did not see that session's transcript.
- The shape of the dependency failure is also what [upstream issue 23][issue-23] reports for `libftdi` and `flashrom`.
- Measured on 2026-12-03 by the session that added the provider fallback:
  the provider-fallback harness output,
  the `plymouth` print-only runs,
  the `expac` provider listing,
  and the source lines at `lib/libalpm/deps.c:631-749`,
  `src/pacman/pacman.c:1292-1299`
  and `lib/libalpm/hook.c:363-372`,
  read from a fresh clone at commit `5683f8477a0afcc6b331766175a83445b2dcfe89`.
- Not measured,
  read from source:
  that a hook's package trigger ignores what a package provides.

### Probe limits

- The print-only comparison for the real package ran against a copy of
  `/var/lib/pacman/sync` taken at 2026-11-29T23:06:45-05:00,
  with a copy of `/etc/pacman.conf` and a second copy in which only the `IgnorePkg` line was commented out;
  both arms printed the same target list,
  ending in `nfs-utils 3.2.1-1.1`,
  and both exited 0.
  That shows the target is selected;
  it does not exercise a transaction.
- The hook arms need a target root that can chroot,
  so they ran in a private user and mount namespace.
  The same arms under `fakeroot` alone failed with
  `could not change the root directory (Operation not permitted)` before the hook's program ran,
  which is a limit of that route and not of `pacman`.
- Nothing was run against the host's installed package set beyond the read-only print and query commands in section `Probe limits`.
- The `plymouth` runs of 2026-12-03 are print-only,
  against a copy of `/var/lib/pacman` taken at 2026-12-03T05:41-05:00
  whose `local` folder had the entries of `plymouth`,
  `cachyos-plymouth-bootanimation`,
  `cachyos-plymouth-theme`
  and `plymouth-kcm` deleted.
  They show the target `pacman` selects,
  not a transaction;
  the fixture's real install shows the transaction's shape.

## Verified workarounds

### A pre-transaction hook that aborts the transaction

This is the blocklist `pacman` offers:
a hook file in a `HookDir` whose `[Action]` runs a program that exits non-zero,
with `AbortOnFail` set.
The manual states the directive
([`doc/alpm-hooks.5.asciidoc` lines 86 to 88][abort-on-fail]):

```text
*AbortOnFail*::
	Causes the transaction to be aborted if the hook exits non-zero.  Only
	applies to PreTransaction hooks.
```

and the library implements exactly that
([`lib/libalpm/hook.c` lines 660 to 662][hook-abort]):

```c
/* lib/libalpm/hook.c:660-662 */
			if(_alpm_hook_run_hook(handle, hook) != 0 && hook->abort_on_fail) {
				ret = -1;
			}
```

The hook file the harness installs,
for a package that must neither be installed nor upgraded:

```ini
# /etc/pacman.d/hooks/fixture-blocklist.hook
[Trigger]
Operation = Install
Operation = Upgrade
Type = Package
Target = fixture-pkg

[Action]
Description = fixture blocklist
When = PreTransaction
Exec = /usr/bin/refuse
AbortOnFail
NetworkAccess = allowed
```

The program it runs is the deciding part,
and for a real machine it should be a small script that tells the person what to do instead.
`Exec` is resolved inside the target root,
and in pacman 7 it runs under the transaction sandbox,
so a hook that needs the network declares `NetworkAccess = allowed`.

Tradeoffs:

- It refuses the transaction,
  so a person who wants the package installed anyway must edit or remove the hook first.
- It fires on the operations named in its trigger only:
  a `Remove` trigger needs its own entry,
  as the harness's removal arm shows.
- It refuses *after* the download and after `pacman` has asked its questions,
  so the person sees the transaction fail rather than being told up front.
- A forced transaction does not skip it:
  the hook is part of the transaction,
  and `pacman` reports `error: failed to commit transaction (failed to run transaction hooks)`.
- The trigger reads package names from the transaction,
  so a package installed from a file with `-U` matches it too,
  which is the behaviour `IgnorePkg` lacks.
- A `Type = Package` trigger matches the names of the packages in the transaction,
  never what they provide
  ([`lib/libalpm/hook.c` lines 363 to 372][hook-match],
  read from source and not run):

  ```c
  /* lib/libalpm/hook.c:363-372 */
  static int _alpm_hook_trigger_match_pkg(alpm_handle_t *handle,
  		struct _alpm_hook_t *hook, struct _alpm_trigger_t *t)
  {
  	alpm_list_t *install = NULL, *upgrade = NULL, *remove = NULL;

  	if(t->op & ALPM_HOOK_OP_INSTALL || t->op & ALPM_HOOK_OP_UPGRADE) {
  		alpm_list_t *i;
  		for(i = handle->trans->add; i; i = i->next) {
  			alpm_pkg_t *pkg = i->data;
  			if(_alpm_fnmatch_patterns(t->targets, pkg->name) == 0) {
  ```

  So a hook that refuses `plymouth` lets `plymouth-git` through.
  Name every provider in its own `Target` line,
  or use a glob such as `plymouth*`,
  which also catches `plymouth-kcm` and any later package whose name starts the same way.

### What the hook costs, and how it fails

The hook's program must exist inside the target root,
and its exit status is the only signal,
so a typo in `Exec` also aborts the transaction
(`call to execv failed (No such file or directory)` followed by `error: failed to commit transaction`,
measured under `fakeroot`).
On a real system the program lives in `/usr/bin` and stays there,
which makes that risk small but not zero.

## Workarounds not run

Both of these would need a package built for the machine's own repository,
so neither was run;
the mechanisms come from `pacman`'s documented behaviour,
not from a test.

### A package built above the repository's version

Build a package with the same name and a higher version than the repository's,
install it,
and `pacman` sees an installed package that is newer than the repository's,
so `--sysupgrade` has nothing to do and an explicit install reinstalls the local build.

Tradeoffs:
every upstream version bump must be answered with a higher local version,
the package's files are then whatever the local build contains,
and the machine's package database records a package that no repository provides,
so signature and provenance checks say nothing about it.

### A wrapper that filters targets

A shell function or a small program that inspects `pacman`'s arguments and refuses the names on a list.

Tradeoffs:
every path that runs `pacman` must go through it (hooks,
other tools,
a person typing a full path),
and it sees only the command line,
not a dependency the resolver adds.

## What does not work

- Treating `IgnorePkg` as a blocklist.
  Measured in section `What does not work`:
  it lets an explicit install,
  a `-U` upgrade,
  a group pull and a reinstall through,
  and only survives an upgrade.
- Reading a print-only run as proof that the list has no effect on installs.
  `--print` answers the ignore question yes
  ([`src/pacman/callback.c` lines 427 to 439][print-answers]),
  so the run shows the target either way;
  the session's own print-only check was right about the outcome and could not show the question that causes it.
- `HoldPkg` as the blocklist.
  Measured in section `What does not work`:
  it prompts on removal only,
  and its preset is no,
  so `--noconfirm` refuses a removal while an install is untouched.
- `IgnorePkg` to keep a dependency out.
  Measured in section `What does not work`:
  when no other package provides the name,
  the dependent package cannot be installed at all,
  which is a broken install rather than a held package;
  when another package provides it,
  that package is installed instead after one warning line,
  which for `plymouth` on this machine is the older `plymouth-git`.
- `--ignore` on the command line as a per-run block.
  It appends to the same list
  ([`src/pacman/pacman.c` lines 820 to 822][ignore-option]),
  so it has the same effect and the same gaps.
- `NoUpgrade` and `NoExtract` as package lists.
  They take paths inside packages
  ([`doc/pacman.conf.5.asciidoc` lines 135 to 157][file-options]),
  so a package name there matches nothing.

## Upstream filing decision

Nothing filed,
and nothing recommended;
`pacman` behaves as its own manual and library overview describe,
so there is no defect to report.
`.out-of-scope/` holds no entry for `pacman`,
`alpm` or Arch
(checked 2026-11-29).

### Duplicate search

Run 2026-11-29 against the project's GitLab tracker through its API
(`/api/v4/projects/pacman%2Fpacman/issues`,
`state=all`,
`per_page=100`),
one query per line:

- `IgnorePkg`:
  5 hits.
  207 "RFC - KeepGroup option to keep groups synced",
  93 "Add --assume-installed as a configuration option in pacman.conf",
  68 "Migration of bugs from Flyspray",
  24 (a working-directory error),
  23 "Print the reason a package is ignored in the warning messages".
- `ignorepkg`:
  the same 5.
- `blocklist`:
  0 hits.
- `ignore package`:
  13 hits,
  none about blocking an install.
- `prevent install`:
  4 hits,
  none about `IgnorePkg`.
- `block package`,
  `prevent upgrade`,
  `hold package`,
  `deny install`,
  `IgnorePkg install`:
  the same unrelated sets,
  plus 40 "Unclear prompt when trying to uninstall a package listed in the HoldPkg setting".

Two are worth reading in full,
and both were:

- [Issue 23][issue-23] is the closest report:
  a package in `IgnorePkg` was refused as a dependency,
  the install failed with the same three warnings measured in section `Duplicate search`,
  and the request is to print *why* the package is ignored.
  It does not ask for a blocklist.
- [Issue 207][issue-207] is an open RFC about keeping groups synced,
  and asks only in passing "should this have any interaction with `IgnorePkg` or `IgnoreGroup`?".

No issue asks for `IgnorePkg` to refuse installs,
and none reports the upgrade-only scope as a bug.

### Work in progress

- Merge requests,
  `state=all`,
  `search=IgnorePkg` and `search=ignorepkg`:
  0 hits.
- Open merge requests in the project:
  73 at 2026-11-29,
  none touching the ignore list in its title or the search above.
- Commits touching the code path:
  `lib/libalpm/sync.c` last changed 2025-10-10 (`2ae63606`,
  about temporary download directories),
  before that 2025-08-05 and 2025-05-26,
  none about the ignore list;
  `lib/libalpm/package.c` last changed 2025-11-20 (`bdedf621`,
  dropping md5sum support from repository databases).
  So no maintainer is working in this path now.

### The six constraints

1. Is it really upstream's fault?
   No.
   The behaviour is documented in the manual,
   in the library overview and in the function's name,
   and it is what the option's own description promises.
   What is surprising is the default-yes question and the dependency failure,
   and the second has its own open report (issue 23).
   The provider fallback measured on 2026-12-03 is the same design:
   the resolver's comment calls an ignored dependency skipped (`lib/libalpm/deps.c:631-633`),
   and a provider is a different package.
2. Can upstream fix it?
   Yes.
   A new option or an `IgnorePkg` mode that refuses a target is a small change in `resolvedep` and `alpm_sync_prepare`,
   and the hook machinery shows the refusal path already exists.
   Fixability is not why this is not filed.
3. Are they supporting this use case?
   No.
   Neither the manual,
   the library overview nor the hook documentation offers a way to hold a package against installation;
   the only hold-shaped features are `HoldPkg` for removals and hooks.
4. Would the repo welcome the contribution?
   Not evaluated to the point of a patch,
   but the policy is open:
   [`doc/submitting-patches.asciidoc`][submitting] asks for an idea to be discussed on the
   tracker or `pacman-dev` first,
   names the GitLab merge request as the review queue,
   and says "We welcome most submissions here".
   No ban on AI-assisted reports was found in `HACKING`,
   `doc/submitting-patches.asciidoc`,
   `.gitlab-ci.yml` or the project's file list (read at commit `5683f8477a0afcc6b331766175a83445b2dcfe89`).
5. Will they likely fix it?
   Not evaluated,
   and the signal is neutral:
   no issue asks for it,
   no maintainer has declined it,
   and there is no recent work in the path.
   The option's documented scope is an argument against,
   not a decision.
6. Is there a prototype?
   No,
   and none is warranted while constraint 1 fails:
   writing a patch for a documented design decision would be a feature to argue about,
   not a fix to verify.
   The skill's auto-prototype step applies when constraints 1 to 5 hold or nearly hold,
   and they do not.

### Risk to the poster

`gitlab.archlinux.org` requires a manually approved account
(the page served on 2026-11-29 carries "Due to an influx of spam,
we have had to require each new account to be manually approved").
The project runs no trust or blocklist system that this round could find:
no `VOUCH`-style file,
no contribution ban in the documents read,
and the tracker's issue list shows ordinary reports.
Filing a feature request that contradicts a documented design would cost the
poster a maintainer's time and could draw a terse refusal in public,
which is a mild but real risk to an account that other projects may see.
Filing is the poster's decision.

### Draft, do not file as-is

~~~md
### `IgnorePkg` cannot hold a package against installation, only against upgrade

`IgnorePkg` in `pacman.conf` is described as ignoring "any upgrades for this
package when performing a `--sysupgrade`", and that is what it does. A package
on the list is still installed by `pacman -S`, by `pacman -U`, and as a member
of a requested group, and the only refusal it can produce is the failure of
another package's install when the ignored package is its dependency.

Measured on pacman 7.1.0 with a throwaway `file://` repository (script below):

- `pacman -Syu` prints `warning: fixture-pkg: ignoring package upgrade (1.0-1 => 1.1-1)`
  and leaves the package alone.
- `pacman -S fixture-pkg` prints `:: fixture-pkg is in IgnorePkg/IgnoreGroup. Install anyway? [Y/n]`
  and installs on the default answer; `--noconfirm` installs without reading one.
- `pacman -S fixture-client`, whose dependency `fixture-net` is on the list,
  fails with `warning: ignoring package fixture-net-1.0-1` and
  `error: failed to prepare transaction (could not satisfy dependencies)`.
- When another package, `fixture-net-git`, provides `fixture-net`, the same
  `pacman -S fixture-client` prints `warning: ignoring package fixture-net-1.0-1`
  and installs `fixture-net-git` instead.

Source, at `5683f8477a0afcc6b331766175a83445b2dcfe89`:

- `lib/libalpm/sync.c#L93-L102`: the ignore list is consulted in
  `check_literal`, which is called only from `alpm_sync_sysupgrade`.
- `src/pacman/callback.c#L442-L451`: an ignored target is a `yesno` question
  whose preset is yes.
- `lib/libalpm/deps.c#L657-L672`: an ignored dependency is refused without a
  question, and the install fails.
- `lib/libalpm/deps.c#L677-L738`: the second pass of `resolvedep` returns a
  provider the list does not name, so the install fails only when no provider is
  left.

Request: make the hold possible from configuration, for example by letting
`IgnorePkg` entries carry `Install`/`Upgrade`/`Remove` scopes, with the same
refusal a pre-transaction hook with `AbortOnFail` already produces, and a test
under `test/` for each operation a listed package can arrive through.

Workaround today: a `PreTransaction` hook with `AbortOnFail`, which refuses the
transaction but has to be written per package and is refused only after the
download.

Reproduction: the harness script in `doc/troubleshooting/`
(`pacman-ignorepkg-ignores-upgrades-only-and-is-no-blocklist.md`).
~~~

Two fields only the poster can answer,
if this ever becomes an issue:
the pacman version string on their machine,
and their GitLab account name.

## Link verification

Every source link in this file is pinned to commit `5683f8477a0afcc6b331766175a83445b2dcfe89`,
the commit of tag `v7.1.0`.

`agent-browser` could not read any `gitlab.archlinux.org` page.
In a session of this worktree's own
(`agent-browser session id --scope worktree --prefix pacman`),
`open` of the commit-pinned blob URL answered `Oh noes!`,
and the page's text was the instance's bot protection:

```text
Oh noes!

Access Denied: error code 4d1dbaddfcc0f385.

Go home

Protected by Anubis From Techaro. Made with ❤️ in 🇨🇦.

Mascot design by CELPHASE.

This website is running Anubis version v1.28.2.
```

That text is what the browser read at 2026-11-29T23:23:38-05:00 from the
commit-pinned `#L93-102` link into `lib/libalpm/sync.c`,
the file behind the first quoted block under "Root cause".
The same refusal came for the `/-/raw/` URL and for the API's raw file,
and a control page (`https://example.com`) rendered its text in the same session,
so the browser works and the instance refuses it.
`web_fetch` was refused as well,
with `拒绝访问：错误代码 9fffd7f56070f260` (`Access denied: error code ...`).
The same wall is recorded for an earlier round in
[`nfsrahead-holds-a-udev-event-ten-seconds-for-a-mount-udev-cannot-see.md`][nfsrahead].

Each link was checked another way instead:

- `curl --location` of the commit-pinned `/-/raw/` file answered HTTP 200,
  and its sha256 equals the clone's file at that commit
  (`curl` of `lib/libalpm/sync.c`:
  39166 bytes,
  sha256 `6b297364eaba94e82a1e30b50dde9b3b96f88075855b66ff455aca1e24995d46`,
  2026-11-29T23:21:50-05:00).
- The clone of tag `v7.1.0` was `git clone --depth 1 --branch v7.1.0`
  from `https://gitlab.archlinux.org/pacman/pacman.git`,
  and every quoted block was compared line for line against it by script
  before this commit.
- The GitLab API's raw file at the same commit returned the same bytes.
- The links added on 2026-12-03 (`[resolvedep]`,
  `[print-logmask]`,
  `[hook-match]`) were checked the same way.
  `agent-browser open` of the `[resolvedep]` selection at 2026-12-03T05:46:06-05:00 again read
  `Oh noes!` and `Access Denied: error code 4d1dbaddfcc0f385.` from Anubis `v1.28.2`.
  `curl --location` of each file's commit-pinned `/-/raw/` URL at 2026-12-03T05:44:25-05:00
  gave the same sha256 as the fresh clone's file:
  `lib/libalpm/deps.c` `e42e6c015dbe22107b2f79bf4137fa550a16c83ad4eaffd785cba5f750b34e56`,
  `src/pacman/pacman.c` `5233e707f1667b59a47e4180bec292d3aaf6e6a93c16a7f52ca0f39071a1244d`,
  `lib/libalpm/hook.c` `99f1044badd36f83bb781d9d59409b0cdff0f26e1aa95ebd88d0f25f776b199a`.
  Each quoted block was cut from the clone's lines by script.

No GitHub mirror holds commit `5683f8477a0afcc6b331766175a83445b2dcfe89`
(`archlinux/pacman` answers 404,
`devkitPro/pacman` does not hold it),
so there is no second platform whose permalink could be opened instead.

[assume-installed]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/doc/pacman.8.asciidoc#L229-233
[query-ignored]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/query.c#L339
[issue-23]: https://gitlab.archlinux.org/pacman/pacman/-/issues/23
[issue-207]: https://gitlab.archlinux.org/pacman/pacman/-/issues/207
[nfsrahead]: nfsrahead-holds-a-udev-event-ten-seconds-for-a-mount-udev-cannot-see.md
[conf-parse]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/conf.c#L649-650
[conf-option]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/conf.c#L979
[should-ignore]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/package.c#L829-836
[manual]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/doc/pacman.conf.5.asciidoc#L102-105
[overview]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/README#L75
[sysupgrade-call]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/sync.c#L241-244
[check-literal]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/sync.c#L93-102
[group-question]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/sync.c#L285-296
[satisfier]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/deps.c#L755-762
[dependency]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/deps.c#L657-672
[resolvedep]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/deps.c#L636-749
[print-logmask]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/pacman.c#L1292-1299
[hook-match]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/hook.c#L363-372
[unresolvable]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/deps.c#L838-843
[question]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/callback.c#L441-451
[print-answers]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/callback.c#L427-439
[preset]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/util.c#L1736-1738
[yesno]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/util.c#L1765
[skipping]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/sync.c#L639-643
[ignore-option]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/pacman.c#L820-822
[file-options]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/doc/pacman.conf.5.asciidoc#L179-196
[hold-preset]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/src/pacman/util.c#L1789-1795
[abort-on-fail]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/doc/alpm-hooks.5.asciidoc#L86-88
[hook-abort]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/lib/libalpm/hook.c#L660-662
[submitting]: https://gitlab.archlinux.org/pacman/pacman/-/blob/5683f8477a0afcc6b331766175a83445b2dcfe89/doc/submitting-patches.asciidoc
