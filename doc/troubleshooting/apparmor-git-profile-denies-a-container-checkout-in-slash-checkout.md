# Git 2.47.3 in a rootless Podman container fails with "/checkout/.git: Permission denied" under the host's AppArmor `git` profile

## Symptom

The rented check and Clippy commands of `package/git-policy/cli` run in a container.
Their first real runs ended with exit 1,
because `mvm` had chosen this workstation's Podman
and the container's `git init` printed:

```text
/checkout/.git: Permission denied
```

The container's user is root and had just made `/checkout` itself,
so nothing inside the container explains the refusal.
The same commands on Cloud Run have no such profile.

## Root cause

A rootless Podman container's processes are unconfined on this workstation,
so a program they start gets a host profile by its path.
`/etc/apparmor.d/git:16` attaches the `git` profile to `/usr/bin/git`,
also inside the container:

```text
# /etc/apparmor.d/git:16
profile git /{{,usr/}bin/git,{,usr/}bin/git-*,...} flags=(attach_disconnected,attach_disconnected.path=@{att}) {
```

The profile names the folders Git may write.
`/etc/apparmor.d/local/git` named `/work`,
where the container gate keeps its tree,
and no rule named `/checkout`.
`/var/log/audit/audit.log` has the refusal:

```text
apparmor="DENIED" operation="mkdir" class="file" profile="git" name="/checkout/.git/" comm="git" requested_mask="c"
```

## Verification

Versions under test:
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`,
`podman 6.2.1-1.1`,
and Git 2.47.3 in `docker.io/library/rust:latest` as pulled on 2026-12-22.

```bash
# host shell; replace /checkout to try another folder
podman run --rm --cpus 2 --memory 1g --pids-limit 256 --blkio-weight 10 --network none \
  docker.io/library/rust:latest sh -c '
    set -e
    mkdir /checkout
    cd /checkout
    git init --quiet
    git config user.name fixture
    git config user.email fixture@example.invalid
    echo one > a
    git add a
    git commit --quiet --message one
    git log --format=%s
    git gc --quiet
    echo git-worked
  '
```

### Patterns that fail

- `/checkout` before the rule was loaded:
  `/checkout/.git: Permission denied`.
- `/source-tree`,
  which no rule names,
  after the rule was loaded:
  `/source-tree/.git: Permission denied`.
  Any other new folder at the container's root fails the same way.

### Patterns that work

- `/checkout` after the rule was loaded:
  `git-worked`,
  exit 0,
  and no new denial in the audit log.
- `/work`,
  which had its rule already:
  `git-worked`,
  exit 0.

## Verified workarounds

One rule in the profile's local file,
loaded at 2026-12-22T14:23:18-05:00:

```text
# /etc/apparmor.d/local/git
owner /checkout{,/**} rwlk -> /checkout{,/**},
```

```bash
# host shell
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

The file from before the rule is
`/etc/apparmor.d/local/git.before-the-slash-checkout-rule-2026-12-22`.

Tradeoffs:
Git may now read,
write,
lock and link anything its own user owns under `/checkout`,
in every container and on the host,
where no such folder exists.
The rule lets Git start no program from there,
so a repository hook in `/checkout` still has no grant.

## What does not work

- Moving the checkout to a folder the profile already names.
  Commit `e378f046d74` did that first,
  with `/work`.
  It got the rented commands past the refusal and left `/checkout` refused for the next container.
  The commands keep `/work`,
  the folder this package's other containers use.
- Looking for the denial in the kernel log.
  This workstation's denials go to `/var/log/audit/audit.log`.

## Upstream filing decision

Nothing to file:
the missing grant is in this workstation's own profile file.

1. **Is it really upstream's fault?**
   No.
   The profile confines Git to the folders it names,
   as it is meant to.
2. **Can upstream fix it?**
   Not reached,
   because the fault is not upstream's.
3. **Are they supporting this use case?**
   Not reached.
4. **Would the repo welcome our contribution?**
   Not reached.
5. **Will they likely fix it?**
   Not reached.
6. **Have we prototyped a minimal fix?**
   The local rule is the whole fix,
   and it is loaded.

`.out-of-scope/` was checked and has no entry for AppArmor.
`.out-of-scope/cargo-workspace.md` names Podman,
only to say that app packages with system dependencies build in it.
