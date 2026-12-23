# A rented machine answers no SSH after its preparation builds OpenSSH

Recorded 2026-11-30T20:30:00-05:00,
and its cause found on 2026-12-01.
This document is unapproved and non-final,
and the owner declares completion.
Two machines a round of this repository made on `main`'s `91382461be`
plus that round's own branch answered no SSH after their preparation built OpenSSH 10.6p2 under `/root`.

## Symptom

Every connection ends the same way from the moment the preparation's OpenSSH step reaches its last line,
and it never recovers:

```text
kex_exchange_identification: read: Connection reset by peer
```

`mvm exec <name> -- 'echo alive'` prints that.
`mvm shell <name>` prints that.
A raw TCP connect to port 22 succeeds and yields no protocol banner:

```sh
# a raw connect answers an empty banner line and closes
exec 3<>/dev/tcp/<address>/22; read -t 3 line <&3; echo "banner=[${line}]"
banner=[]
```

`mise exec -- mvm --backend ovh list --prefix <round>` still reports the machine `active`,
because that read asks the provider's API and not the machine,
so billing continues for a machine nothing can reach.

## The cause

The preparation linked its own build of `sshd` over the path the machine's own SSH is installed at,
and Ubuntu's own `sshd` re-executes that path for every connection it accepts.

The step,
as the module produced it at `64900dfe48`,
which is `git show 64900dfe48:package/git-policy/cli/bin/native-rented-machine-prepare.ts`
through its own `prepare_script_of`:

```sh
# package/git-policy/cli/bin/native-rented-machine-prepare.ts, at 64900dfe48
if test ! -x /opt/openssh/sbin/sshd; then
  echo "RENTED-MACHINE: building OpenSSH 10.6p2"
  curl --fail --location --retry 2 --max-time 300 --output /root/openssh.tar.gz https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-10.6p2.tar.gz
  printf '%s  %s\n' 9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b /root/openssh.tar.gz | sha256sum --check --strict -
  tar --extract --gzip --file /root/openssh.tar.gz --directory /root
  cd /root/openssh-10.6p2
  ./configure --prefix=/opt/openssh --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth > /root/openssh-configure.log 2>&1
  make --jobs="$(nproc)" > /root/openssh-make.log 2>&1
  make install > /root/openssh-install.log 2>&1
  cd /
  rm --force /root/openssh.tar.gz
  rm --recursive --force /root/openssh-10.6p2
fi
if ! test /usr/sbin/sshd -ef /opt/openssh/sbin/sshd; then
  ln --force --symbolic /opt/openssh/sbin/sshd /usr/sbin/sshd
fi
/opt/openssh/sbin/sshd -V
/usr/sbin/sshd -V
```

This record's first version quoted the same step up to the `make`,
and ruled the link out on that quotation:

> **Replacing `/usr/sbin/sshd`.**
> That line comes after `make install`,
> and `make install` never ran on either machine that died,
> so the listener the machine's own SSH depends on was untouched.

That reading was wrong,
and the reason is the shape of the evidence.
The log the round was reading is written by a detached script inside the machine,
and every page of it is read over the same SSH the machine's own daemon serves.
So the last page the round saw is the last page written before the link,
and `make install`,
the link and the rest of the preparation ran inside a machine
whose next connection could not be served.

The machine's own journal,
on the connections that follow the link,
with its own identifiers masked:

```text
# ssh.service on the machine of this round, 2026-12-01T10:29:1x+00:00
2026-12-01T10:29:10+00:00 sshd[25021]: -R not supported here
2026-12-01T10:29:14+00:00 sshd[25039]: -R not supported here
2026-12-01T10:29:17+00:00 sshd[25064]: -R not supported here
2026-12-01T10:29:19+00:00 sshd[25070]: -R not supported here
```

One line per connection,
and no line from a server that served it.
Both ends of that mechanism are in the releases' own sources:

- Ubuntu 24.04's `sshd` (9.6p1) builds a re-exec of its own path and its own arguments plus `-R`
  (`sshd.c:2025`,
  `rexec_argv[rexec_argc] = "-R";`),
  and the child that handles an accepted connection executes it
  (`sshd.c:2133`,
  `execv(rexec_argv[0], rexec_argv);`).
  So a connection is served by a fresh process image,
  read from `/usr/sbin/sshd` at the moment of the connection,
  whatever the running daemon is.
- OpenSSH 10.6p2's `sshd` refuses that flag:
  `sshd.c:1407`,
  `fatal("-R not supported here");`.

So the link makes every connection's server die before it writes a banner,
and the client sees a reset.
Nothing restarts the machine's SSH and nothing needs to:
the path is read again for each connection.

A second way the same link takes the machine down was measured too,
and it is what a restart of the unit does.
Ubuntu's `ssh.socket` is `Accept=no` and hands the listening socket to `ssh.service`,
whose `ExecStart` is `/usr/sbin/sshd -D`.
The machine's own `sshd` takes that socket because Debian and Ubuntu carry
`debian/patches/systemd-socket-activation.patch`,
which upstream does not have.
So the upstream release built from the tarball ignores the socket it was given,
and it tries to bind port 22 itself:

```text
# ssh.service on the machine of this round, 2026-12-01T10:18:15+00:00
sshd[19460]: error: Bind to port 22 on 0.0.0.0 failed: Address already in use.
sshd[19460]: error: Bind to port 22 on :: failed: Address already in use.
sshd[19460]: fatal: Cannot bind any address.
systemd[1]: ssh.service: Main process exited, code=exited, status=255/EXCEPTION
systemd[1]: ssh.service: Failed with result 'exit-code'.
systemd[1]: ssh.service: Start request repeated too quickly.
systemd[1]: ssh.socket: Failed with result 'service-start-limit-hit'.
```

After that the machine answers `Connection refused`,
so a machine prepared this way cannot be recovered by restarting `ssh.service` either.

## What was ruled out, and what stands

- **The preparation's other steps.**
  The same preparation without the OpenSSH step ran a whole suite of the executable's target on a fresh machine,
  end to end,
  with SSH streaming its log the whole time.
  Two machines reached the OpenSSH step and died there.
  Two others never reached it and ran their whole suite.
  That still holds:
  it names the step,
  and the step names the link.
- **`make` itself,
  and `make install`.**
  Neither writes what the machine's own SSH reads.
  The release's `all` target is its own programs and manual pages
  (`Makefile.in`,
  `all: $(CONFIGFILES) $(MANPAGES) $(TARGETS)`),
  and its install targets write under the prefix the configure line named,
  with one exception the mend removes:
  `install-files` also makes the compiled-in privilege separation directory,
  which was `/var/empty` for the withdrawn step,
  and that directory is measured to have appeared on the machine.
  Measured on 2026-12-01 with a build of this release:
  the sizes and modification times of `/usr/bin/ssh`,
  `/usr/sbin/sshd` and every entry of `/etc/ssh` were identical before and after `make install-nokeys`,
  and the release's own `ssh-keygen -A` writes its host keys into its own prefix,
  not into `/etc/ssh`.
- **A provider incident alone.**
  In the same window the provider's API answered `500: Internal server error` once,
  and a `curl` of a GitHub release answered `curl: (22) ... 618`.
  That is not this:
  the machine of this round reproduced the reset with the provider answering normally.

## The mend

The preparation builds the same release into `/opt/openssh` and writes nothing of the machine's own SSH:

```sh
# package/git-policy/cli.container-tests/src/remote_prepare_prepare_script.rs
if test ! -x /opt/openssh/sbin/sshd; then
  echo "RENTED-MACHINE: building OpenSSH 10.6p2 into /opt/openssh"
  curl --fail --location --retry 2 --max-time 300 --output /root/openssh.tar.gz https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-10.6p2.tar.gz
  printf '%s  %s\n' 9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b /root/openssh.tar.gz | sha256sum --check --strict -
  tar --extract --gzip --file /root/openssh.tar.gz --directory /root
  cd /root/openssh-10.6p2
  ./configure --prefix=/opt/openssh --with-privsep-path=/opt/openssh/var/empty --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth
  make --jobs="$(nproc)"
  make install-nokeys
  rm --force /root/openssh.tar.gz
  rm --recursive --force /root/openssh-10.6p2
fi
/opt/openssh/sbin/sshd -V
/usr/sbin/sshd -V
```

Three things make it a mend rather than a move:

- `--with-privsep-path` inside the prefix,
  so the whole install stays there,
  where the withdrawn step's `install-files` wrote `/var/empty` on the machine.
- `install-nokeys`,
  the release's own install target without `host-key` and `check-config`:
  the four controls make their own throwaway host key and need no generated one.
- No link,
  no copy and no restart of anything the machine's own SSH reads.
  A unit test holds the preparation's text to exactly one line naming `/usr/sbin/sshd`,
  the one that prints that file's version
  (`prepare_script_covers_the_machine_unit_terms` in
  `package/git-policy/cli.container-tests/tests/remote_prepare_script_terms_tests.rs`).

The controls are told where the release is,
rather than the machine being told to start it.
The action exports `CLI_GIT_OPENSSH_DIRECTORY=/opt/openssh`
(`action_script_of` in `package/git-policy/cli.container-tests/src/remote_machine_script.rs`),
and `program()` looks in that prefix's `bin` and `sbin` before the directories a distribution uses
(`src/native/binary/binary_ssh_terminal_tests.rs`).

A workaround stays,
and it is labelled as one:
a rented machine still builds an OpenSSH for these controls at preparation time,
which costs one download of 2.3 MB and about a minute of compilation on a fresh machine.
What removes it is an image whose own `sshd` reads `PerSourcePenalties`,
which arrived in OpenSSH 9.8.
The guide's list of facts the image lacks says so
(`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
"What a rented machine is prepared with").

## Verification

Measured on 2026-12-01 on one `c3-16-flex` machine
(Ubuntu 24.04.4,
8 vCPUs,
16 GiB) this round made.

**The reproduction.**
The withdrawn step was run on the machine,
line for line as `64900dfe48` produced it,
with each step's own state written beside it.
`configure` ended 0 at 10:18:09Z,
`make` 0 at 10:18:14Z,
`make install` 0 at 10:18:15Z,
and the link 0 at 10:18:15Z.
The machine's own banner probe was empty from the link on.
The machine's readings taken every five seconds show the banner answering at 10:18:13Z,
the path `/opt/openssh/sbin/sshd` at 10:18:18Z,
and no banner afterwards until the way back.
Run again with nothing but the link and no restart,
the machine answered no banner for the whole minute that followed,
with `ssh.socket` and `ssh.service` both `active` and both listening,
and one `sshd[<pid>]: -R not supported here` line per connection in the journal.

**The way back.**
A detached job restored the machine's own SSH after a fixed delay:
`/etc/ssh` whole,
`/etc/default/ssh`,
`/etc/pam.d/sshd`,
`/usr/lib/openssh`,
`/usr/sbin/sshd` with the link removed first,
`/run/sshd`,
and a restart of `ssh.socket` and `ssh.service`.
It was rehearsed twice before the reproduction,
with a 90 second and a 150 second delay,
and both times the connection came back by itself at the delay,
and the banner with it.

**The mended preparation,
on the machine.**
A state record of what the machine's own SSH reads,
taken before and after a preparation that built the release into `/opt/openssh`,
is identical in every line:
`/usr/sbin/sshd` and its digest,
`/etc/ssh` with each host key and the `sshd_config` digest,
`/etc/default/ssh`,
`/etc/pam.d/sshd`,
`/usr/lib/openssh`,
`/run/sshd`,
and the two units' active state.
`/var/empty`,
which the withdrawn step's `make install` created,
was absent afterwards.

**The four controls.**
`native:rented:test:binary` with the filter `ssh_terminal::` passed all four on the machine:

```text
     Summary [   2.182s] 4 tests run: 4 passed, 1449 skipped
```

**A second connection after the preparation.**
The call that ran those four controls is itself an SSH connection opened after the preparation ended,
and the next `mvm exec` answered too.

## What does not work

- Linking a built release over `/usr/sbin/sshd`,
  which is the cause above.
  A machine's own `sshd` re-executes that path for each connection,
  so the replacement must be a release the same server can re-exec as its own monitor,
  and a newer upstream release cannot.
- Restarting `ssh.service` with such a release at that path.
  The upstream release does not take the socket `ssh.socket` hands it,
  so it binds nothing,
  exits 255,
  and the unit's start limit leaves the machine with no listener.
- `make install` in place of `install-nokeys` for a release whose host keys the controls make themselves:
  it generates a host key the controls never use,
  and writes the privilege separation directory its configure compiled in.

## Upstream filing decision

Nothing to file,
and no draft is kept.
Each release behaved as its own source says it does:
9.6 re-execs its own path with `-R`,
10.6 refuses `-R`,
and the socket activation the machine depends on is the distribution's patch.
Both faults were in this repository's preparation.

## Next investigator

Nothing here is open.
A preparation that writes any path a machine's boot or its service manager reads is the shape to look for:
this record's two machines were lost by one line that looked like giving a control the program it needed.
