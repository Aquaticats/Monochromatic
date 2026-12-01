# A rented machine answers no SSH after its preparation builds OpenSSH

Recorded 2026-11-30T20:30:00-05:00.
This document is unapproved and non-final,
and the owner declares completion.
Two machines a round of this repository made on `main`'s `91382461be`
plus that round's own branch answered no SSH after their preparation
built OpenSSH 10.6p2 under `/root`.

## Symptom

Every connection ends the same way from the moment the build starts,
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

`mise exec -- mvm --backend ovh list --prefix zy-` still reports the
machine `active`,
so the provider believes it runs and billing continues.

## What was ruled out

- **The preparation's other steps.**
  The same preparation without the OpenSSH step ran a whole suite of the
  executable's target on a fresh machine,
  end to end,
  with SSH streaming its log the whole time.
  Two machines reached the OpenSSH step and died there.
  Two others never reached it and ran their whole suite.
- **Replacing `/usr/sbin/sshd`.**
  That line comes after `make install`,
  and `make install` never ran on either machine that died,
  so the listener the machine's own SSH depends on was untouched.
- **A provider incident alone.**
  In the same window the provider's API answered
  `500: Internal server error` once,
  and a `curl` of a GitHub release answered `curl: (22) ... 618`,
  so some network trouble was in progress.
  A machine that survives such trouble answers again after minutes,
  and these two did not answer again within 20 and 60 minutes,
  while a third machine made afterwards behaved normally.

## The step it died at

Both machines stopped in the same place,
after printing the digest check's own line:

```sh
# the preparation's step, as the machine's own root shell ran it
curl --fail --location --retry 2 --max-time 300 --output /root/openssh.tar.gz \
  https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-10.6p2.tar.gz
printf '%s  %s\n' 9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b /root/openssh.tar.gz \
  | sha256sum --check --strict -
tar --extract --gzip --file /root/openssh.tar.gz --directory /root
cd /root/openssh-10.6p2
./configure --prefix=/opt/openssh --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth
make --jobs="$(nproc)"
```

The check printed `/root/openssh.tar.gz: OK`.
No line of the call's log came after it,
and the next line can only be read from the machine,
which answers no SSH.

## The reason the build was there

Ubuntu 24.04's own `sshd` is 9.6p1,
and it refuses the keyword four of this crate's terminal controls write,
so their throwaway server fails to start rather than listening:

```sh
# as the account, on the machine, before it became unreachable
/usr/sbin/sshd -f <config with PerSourcePenalties no> -D -e
# <config>: line 8: Bad configuration option: PerSourcePenalties
# <config>: terminating, 1 bad configuration options
```

Without that keyword the same binary starts as the unprivileged account
and listens,
so the guest's privilege separation is not the obstacle.

## What is established, and what is not

Established:
the preparation's OpenSSH build coincides twice with a machine that never
answers again,
and the same preparation without it runs a whole suite on a fresh machine.

Not established:
which instruction of the build,
or which provider-side condition it met,
takes the machine down.
Nothing could be read from the machine afterwards:
`/var/log/audit/audit.log` and the journal need the same SSH,
and the provider's console is not a channel a run of this repository may
use.

## What this repository does meanwhile

The preparation builds no OpenSSH.
Neither does it replace `/usr/sbin/sshd`.
The four terminal controls that need the keyword are named in
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
under "What cannot run there",
and run on a workstation whose OpenSSH reads it,
which is the trade that section already records for the controls needing
a ZFS fixture root.

## Next investigator

Make one machine,
then run that step under a deadline,
with the build's directory on the machine's second disk or a tmpfs,
and read `/root/openssh-configure.log` and `/root/openssh-make.log` after
a `make` that ends.
Build one target at a time (`make sshd`) and check the provider's console
after each.
The newer listener's own helpers are the first thing to vary,
which are `libexec/sshd-session` and `/var/empty`,
one variant at a time.
