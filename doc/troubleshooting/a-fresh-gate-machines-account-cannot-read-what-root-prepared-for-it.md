# A fresh gate machine's account cannot read or write what root prepared for it

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-02 by the round for the gate's four PID-namespace controls,
over machines that round's own gate and action calls made and destroyed,
with `package/git-policy/cli` 0.6.1-alpha.59 and the toolchain `toolchain.lock.json` pins.

Note 2026-12-15T18:54:01-05:00:
`toolchain.lock.json` is today `chromapm.lock.json` (renamed 2026-12-14 in `f6f0e0ef8b`).
This record keeps the name of its time.

## Symptom

On a machine the gate's own call had just made from the catalogue's `Ubuntu 26.04`,
the gate's first step failed all four of its controls in 48.88 s,
and every one of the four was a compile:

```text
PID NAMESPACE CONTROL FAILED: ... (the call exited 101: error: permission denied when opening file
  `/home/ubuntu/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/fnv-1.0.7/lib.rs`
  | error: could not compile `fnv` (lib) due to 1 previous error …)
```

On a second call against the same machine the compiles went through,
and the four answered 3 of 4:
`service_commit::a_commit_from_a_pid_namespace_lands` failed with its own words,

```text
thread 'service_commit::a_commit_from_a_pid_namespace_lands' (32797) panicked at
  src/native/binary/binary_service_commit_tests.rs:225:10:
socket directory: Os { code: 13, kind: PermissionDenied, message: "Permission denied" }
```

and the line just in section `Symptom` it said the fixture's wrapper could not be hard-linked and was copied instead.

## Root cause

One cause with three faces:
the gate's script runs as root (it starts a rootful container engine),
and it prepared and ran the **account's** own work as root,
so the account met files and folders of its own home that it cannot read or write.

Measured on this round's own fresh machine,
after the gate call had failed at the step:

```text
$ id; umask
uid=1000(ubuntu) gid=1000(ubuntu) groups=1000(ubuntu)
0002

$ ls -ld /home/ubuntu/.cargo /home/ubuntu/.cargo/registry /home/ubuntu/.cargo/registry/{src,cache}
drwxr-xr-x 4 ubuntu ubuntu 4096 Dec  2 12:11 /home/ubuntu/.cargo
drwxr-xr-x 5 root   root   4096 Dec  2 12:11 /home/ubuntu/.cargo/registry
drwxr-xr-x 3 root   root   4096 Dec  2 12:11 /home/ubuntu/.cargo/registry/src
drwxr-xr-x 3 root   root   4096 Dec  2 12:11 /home/ubuntu/.cargo/registry/cache

$ ls -l /home/ubuntu/.cargo/registry/src/*/fnv-1.0.7/lib.rs
-rw-r----- 1 root root 19179 May 14  2020 /home/ubuntu/.cargo/registry/src/…/fnv-1.0.7/lib.rs

$ ls -ld /home/ubuntu/temp
drwx------ 3 root root 4096 Dec  2 12:11 /home/ubuntu/temp

$ ls -ld /home/ubuntu/git-policy-cli-rented/repository{,/node_modules}
drwxr-xr-x 20 root root 4096 Dec  2 12:11 /home/ubuntu/git-policy-cli-rented/repository
drwxr-xr-x 10 root root 4096 Dec  2 12:11 /home/ubuntu/git-policy-cli-rented/repository/node_modules
```

- The shared preparation installs the toolchain as root and then `chown --recursive`s
  `/home/ubuntu/.cargo` and `/home/ubuntu/.rustup` to the account
  (`bin/native-rented-machine-prepare.ts`,
  `prepareScriptOf`),
  which is why `.cargo` itself is the account's.
- The gate's own script then runs `cargo fetch --locked` **as root**
  (`bin/native-rented-gate-script.ts`,
  `gateScriptOf`),
  and cargo unpacks each crate with the mode its archive carries:
  `fnv-1.0.7`'s `lib.rs` is `-rw-r-----`,
  readable by its owner and its group and by nobody else.
  Root owns it,
  so the account's compile answers `permission denied when opening file`.
  The four everyday actions never meet this because their scripts run as the account (`asTheAccount`).
- The three TypeScript checks run as root with `HOME=/home/ubuntu`,
  and the test harness writes its scratch under `$HOME/temp/agent`,
  making `$HOME/temp` with mode `0700` as root.
  The account then cannot create its own socket directory there:
  `create_dir_all` answers `EACCES`.
  A machine whose first call had left that folder standing is the state the second call met,
  which is why the same step answered 0 of 4 on the first call and 3 of 4 on the second.
- The tree and its `node_modules` were root's for the same reason:
  the script unpacked the tree and ran `pnpm install --frozen-lockfile` as root.

## The mend

`bin/native-rented-gate-script.ts` hands the account's own work to the account through `runuser --user ubuntu --`:

- the tree's folder is `chown`ed to the account before anything is unpacked,
  and the `tar --extract` is the account's;
- `pnpm install --frozen-lockfile` is the account's;
- both `cargo fetch --locked` lines are the account's,
  so `registry` and everything under it are the account's from the start;
- each of the three checks starts as the account,
  so `$HOME/temp` is made by the account with its own mode.

Only the gate's own program stays root,
because the container engine it starts is rootful.
No mode of the home folder and no mode inside the registry changes;
what changes is who creates them.

## Verified workarounds

The controls are `bin/native-rented-gate-script.unit.test.ts`'s
`hands the account its own tree, its dependencies and its registry, and keeps only the engine for root`,
which holds every one of those lines to `runuser --user ubuntu --` and the program's own line to no `runuser`,
and `chown ubuntu:ubuntu` on the tree's folder.
It was red before the mend:

```text
[FAIL] AssertionError: expected -1 to not equal -1
  expect(accountAt,).not.toBe(-1,);  @native-rented-gate-script.unit.test.ts
```

The four controls' own run after the mend is in the round's report,
on a machine that round's gate call made from the same image.

## What this costs and who else meets it

Every gate call on a machine prepared by this script,
which is every rented gate,
and the two actions' own scripts do not meet it,
because they already run as the account.
A workaround that chowns the registry by hand fixes one machine and hides the cause until the next fresh one:
the account's own `cargo fetch`,
run once by hand on this round's machine,
showed the same folder standing as `ubuntu:ubuntu` afterwards.
