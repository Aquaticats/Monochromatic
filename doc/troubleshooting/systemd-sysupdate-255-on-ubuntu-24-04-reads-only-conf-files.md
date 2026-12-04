# systemd-sysupdate 255 (Ubuntu 24.04) ignores `.transfer` definitions, lacks `--offline`, and downloads only with `systemd-container`

Recorded 2026-12-04T07:18:55-05:00,
while fitting the aquati.cat server's update setup
(`package/ssg/aquati.cat/HANDOVER.first-publish-setup-and-publish.md`)
to the owner's Ubuntu 24.04 server.
None of this is a defect:
each is how systemd 255 and Ubuntu's packaging stand,
and systemd 257 changed the first two.
The trap is a transfer file,
or a check,
written against a newer systemd.

## Symptom

On Ubuntu 24.04 (`systemd 255 (255.4-1ubuntu8.19)`):

- `command -v systemd-sysupdate` prints nothing:
  the binary is `/usr/lib/systemd/systemd-sysupdate`,
  which is not on `PATH`.
- A transfer file named `/etc/sysupdate.d/70-aquati.cat.transfer` is not read.
  `systemd-sysupdate list` and `update` answer:

  ```text
  No transfer definitions found.
  ```

- `systemd-sysupdate list --offline` answers:

  ```text
  /usr/lib/systemd/systemd-sysupdate: unrecognized option '--offline'
  ```

- Without the package `systemd-container`,
  `/usr/lib/systemd/systemd-pull` is absent,
  and `systemd-sysupdate` runs it for every download of a `url-file` or `url-tar` source.

## Root cause

### Definitions: `.conf` only before 257

systemd 255 enumerates `sysupdate.d` with the `.conf` suffix and no other
([`src/sysupdate/sysupdate.c` lines 105 to 128 at `v255`][read255]);
`v256` holds the same three calls at the same lines:

```c
        if (directory)
                r = conf_files_list_strv(&files, ".conf", NULL, CONF_FILES_REGULAR|CONF_FILES_FILTER_MASKED, (const char**) STRV_MAKE(directory));
        ...
        } else
                r = conf_files_list_strv(&files, ".conf", root, CONF_FILES_REGULAR|CONF_FILES_FILTER_MASKED, (const char**) CONF_PATHS_STRV("sysupdate.d"));
```

systemd 257 reads `.transfer` first and falls back to `.conf` only when no `.transfer` definition exists
([`src/sysupdate/sysupdate.c` lines 230 to 236 at `v257`][read257];
`main` at `7f7b057e493afcbd92b16ae5adf5346fd806091a` has the same at lines 530 to 536):

```c
        r = read_definitions(c, (const char**) dirs, ".transfer", node);
        if (r < 0)
                return r;

        if (c->n_transfers + c->n_disabled_transfers == 0) {
                /* Backwards-compat: If no .transfer defs are found, fall back to trying .conf! */
                r = read_definitions(c, (const char**) dirs, ".conf", node);
```

So a `.conf` name works on 255 and on 257 and later,
as long as no `.transfer` file sits beside it.
Measured on this host's `systemd 262 (262.2-1-arch)`:
`systemd-sysupdate --definitions=<dir> list --offline` reads the `.conf` file,
prints `As of v257, transfer definitions should have the '.transfer' extension.`,
and exits 0.

### `--offline`: absent before 257, and 255's `list` always fetches

systemd 255's option table has no `offline` entry
([lines 1250 to 1263 at `v255`][opts255]);
systemd 257 adds it
([lines 1724 to 1727 at `v257`][opt257]):

```c
                { "offline",           no_argument,       NULL, ARG_OFFLINE           },
```

255's `verb_list` builds its context online,
fetching the source's `SHA256SUMS`
([lines 902 to 916 at `v255`][list255]):

```c
        r = context_make_online(&context, loop_device ? loop_device->node : NULL);
```

So on 255 the only parse check before any release exists is a `list` that fetches,
and it fails on the missing manifest.

### Packaging: `systemd-pull` lives in `systemd-container`

Ubuntu noble's `systemd` package holds `/usr/lib/systemd/systemd-sysupdate` ([file list][ubuSystemd]),
and `systemd-container` holds `/usr/lib/systemd/systemd-pull` ([file list][ubuContainer]);
`dpkg -S` in an `ubuntu:24.04` container with both installed printed
`systemd: /usr/lib/systemd/systemd-sysupdate` and `systemd-container: /usr/lib/systemd/systemd-pull`.
`systemd-container` depends on `libsystemd-shared (= 255.4-1ubuntu8.19)` (`apt-cache show systemd-container`),
so on a server behind on updates,
installing it upgrades `systemd` too.

### The keyring `systemd-pull` 255 hands to gpg

`systemd-pull` 255 passes `/etc/systemd/import-pubring.gpg` to `gpg --keyring=` when it exists,
else the vendor keyring
([`src/import/pull-common.c` lines 446 to 451 at `v255`][pull255]):

```c
                if (access(USER_KEYRING_PATH, F_OK) >= 0)
                        cmd[k++] = "--keyring=" USER_KEYRING_PATH;
                else
                        cmd[k++] = "--keyring=" VENDOR_KEYRING_PATH;
```

So on 255 the key must be at the `.gpg` name,
in binary form (an armored file fails,
measured under "Verification").

## Verification

Version under test:
`systemd 255.4-1ubuntu8.19`,
`systemd-container 255.4-1ubuntu8.19`,
`gpg 2.4.4-2ubuntu17.6`,
in `docker.io/library/ubuntu:24.04` under rootless `podman run --privileged`,
2026-12-04.
The harness installs those packages,
serves files over `http://127.0.0.1:8000` with a Python handler that answers `/latest/download/<name>`
with a 302 to the file (as GitHub's `releases/latest/download` does),
and runs this repository's `package/ssg/aquati.cat/server-files-for-sysupdate/` files.

### Minimal reproduction

Save as `repro.sh`:

```sh
# repro.sh
apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -qq --yes --no-install-recommends systemd systemd-container >/dev/null
mkdir -p /etc/sysupdate.d /srv/t
printf '[Source]\nType=url-file\nPath=http://127.0.0.1:9\nMatchPattern=t_@v\n\n[Target]\nType=regular-file\nPath=/srv/t\nMatchPattern=t_@v\n' > /etc/sysupdate.d/70-t.transfer
/usr/lib/systemd/systemd-sysupdate list; echo "as .transfer: exit $?"
mv /etc/sysupdate.d/70-t.transfer /etc/sysupdate.d/70-t.conf
/usr/lib/systemd/systemd-sysupdate list 2>&1 | tail -2; echo "as .conf: exit ${PIPESTATUS[0]}"
/usr/lib/systemd/systemd-sysupdate list --offline; echo "--offline: exit $?"
command -v systemd-sysupdate; echo "command -v: exit $?"
dpkg -S /usr/lib/systemd/systemd-sysupdate /usr/lib/systemd/systemd-pull
```

Run it in a fresh container:

```sh
podman run --rm --volume ./repro.sh:/repro.sh:ro docker.io/library/ubuntu:24.04 bash /repro.sh
```

Output on 2026-12-04 (the `.conf` run reads the file and fails only on the unreachable source):

```text
No transfer definitions found.
as .transfer: exit 1
Exiting.
(sd-pull) failed with exit status 1.
as .conf: exit 1
/usr/lib/systemd/systemd-sysupdate: unrecognized option '--offline'
--offline: exit 1
command -v: exit 1
systemd: /usr/lib/systemd/systemd-sysupdate
systemd-container: /usr/lib/systemd/systemd-pull
```

### The fuller run against this repository's files

Works on 255:

- A `url-file` transfer with `Verify=no` over `https://github.com/restic/restic/releases/latest/download`
  (a real GitHub release,
  through GitHub's own redirect):
  `list` showed `0.20.0` as candidate,
  and `update` printed `Successfully installed update '0.20.0'.`

- `/etc/sysupdate.d/70-aquati.cat.conf` with the real source:
  `list` fetches and ends on
  `HTTP request to https://github.com/Aquaticats/aquati.cat-builds/releases/latest/download/SHA256SUMS failed with code 404.`
  while the builds repository has no release.
- The real binary keyring at `/etc/systemd/import-pubring.gpg`,
  checked through `systemd-sysupdate --definitions=<dir> list` with a `url-file` source over `signature-check/`:
  exit 0 and `  VERSION INSTALLED AVAILABLE ASSESSMENT`.
- A full `update` of a tar made as the release job makes it
  (`tar --create --sort=name --owner=0 --group=0 --numeric-owner`,
  `sha256sum --binary`,
  `gpg --detach-sign`),
  signed by a throwaway key:
  `Successfully installed update '2026.12.04.120000-abcdefabcdef'.`,
  `Updated symlink '/srv/aquati.cat/releases/current' → 'aquati.cat_2026.12.04.120000-abcdefabcdef'.`,
  directories 755 and files 644,
  readable as `nobody`.

Fails on 255:

- The same file named `70-aquati.cat.transfer`:
  `No transfer definitions found.`
- `list --offline`:
  `unrecognized option '--offline'`.
- An armored keyring at `/etc/systemd/import-pubring.gpg`:
  `DOWNLOAD INVALID: Signature verification failed.`
- A newer build signed by another key:
  `gpg: Can't check signature: No public key`,
  then `DOWNLOAD INVALID: Signature verification failed.`;
  `current` stays on the installed build.

## Verified workarounds

- Name transfer files `*.conf`.
  Tradeoff:
  on 257 and later a single `.transfer` file anywhere in the `sysupdate.d` search path hides every `.conf` file,
  so a server keeps one naming.
- Install `systemd-container` on Debian and Ubuntu before the first download.
  Tradeoff:
  it also installs `machinectl` and `systemd-nspawn`,
  unused here.
- Check the definitions on 255 with `list` and expect the 404 for `SHA256SUMS` before any release exists.
  Tradeoff:
  the check needs the network,
  and it reads only up to the manifest fetch.

## What does not work

- `list --offline` on 255 and 256:
  the option does not exist.
- `command -v systemd-sysupdate` to find the binary on Ubuntu:
  it is not on `PATH`;
  `ls -l /usr/lib/systemd/systemd-sysupdate` finds it.

## Upstream filing decision

Nothing to file.

1.  Upstream's fault:
    no.
    Each behavior is a release's design,
    and systemd 257 added `.transfer` with a `.conf` fallback and `--offline`.
2.  Upstream can fix it:
    already changed in 257;
    Ubuntu 24.04 stays on 255.
3.  Supported use case:
    yes,
    and current releases support it.
4.  Contribution welcome:
    not checked;
    no filing is planned.
5.  Likely fix:
    already done upstream.
6.  Prototype:
    none needed.

`.out-of-scope/` holds no systemd entry (checked 2026-12-04T07:18:55-05:00).
No duplicate search was run,
since no filing is planned.

[read255]: https://github.com/systemd/systemd/blob/db11bab38ccf1ed257f310d29070843d4c58ea01/src/sysupdate/sysupdate.c#L105-L128
[read257]: https://github.com/systemd/systemd/blob/70bae7648f2c18010187c9cf20093155eaa26029/src/sysupdate/sysupdate.c#L230-L236
[opt257]: https://github.com/systemd/systemd/blob/70bae7648f2c18010187c9cf20093155eaa26029/src/sysupdate/sysupdate.c#L1724-L1727
[opts255]: https://github.com/systemd/systemd/blob/db11bab38ccf1ed257f310d29070843d4c58ea01/src/sysupdate/sysupdate.c#L1250-L1263
[list255]: https://github.com/systemd/systemd/blob/db11bab38ccf1ed257f310d29070843d4c58ea01/src/sysupdate/sysupdate.c#L902-L916
[pull255]: https://github.com/systemd/systemd/blob/db11bab38ccf1ed257f310d29070843d4c58ea01/src/import/pull-common.c#L446-L451
[ubuContainer]: https://packages.ubuntu.com/noble/amd64/systemd-container/filelist#:~:text=/usr/lib/systemd/systemd-pull
[ubuSystemd]: https://packages.ubuntu.com/noble/amd64/systemd/filelist#:~:text=/usr/lib/systemd/systemd-sysupdate
