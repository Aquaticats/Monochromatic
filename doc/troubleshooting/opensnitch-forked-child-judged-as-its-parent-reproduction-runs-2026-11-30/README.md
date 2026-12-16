# The runs behind the reproduction, 2026-11-30

Unapproved and non-final.
The owner declares completion.

This folder holds the whole output of every run that made,
or mended,
[the reproduction](../opensnitch-forked-child-judged-as-its-parent-reproduction/README.md).
The record it belongs to is
[the OpenSnitch record](../opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md),
and its "Readiness check" item 7 says what these runs settle.

Each machine these ran on was rented from OVHcloud through `mise exec -- mvm --backend ovh`,
of the size `b3-8-flex`,
created from the image `Ubuntu 26.04`,
and destroyed by this round.
Its name,
its addresses and the identifiers OVHcloud gives it are replaced here by `<machine>`,
`<address>` and `<identifier>`,
and the workstation's own paths by `<local path>`,
because a pushed branch is public at once.
One more replacement is in these logs:
a Debian package version of four dotted numbers,
such as the version the apt transcript gives `build-essential`,
is one the branch-scan tool reads as one of a machine's addresses,
as its own source describes the class,
so those numbers stand here as `<version>`.
Fourteen of them stand in these files.
Nothing else of any log was changed.

## What the harness did in place of a runner

A GitHub runner does four things this round had to stand in for,
and each stand-in is named here so a reader can weigh the runs:

- the first checkout was a copy of `doc/troubleshooting/opensnitch-forked-child-judged-as-its-parent-reproduction/` into the workspace,
  because no repository holds that folder yet;
  `actions/checkout` would have made a clone of one;
- the second checkout was `git clone --depth 1 --branch v1.8.0 https://github.com/evilsocket/opensnitch upstream`,
  which is what `actions/checkout` does for the same inputs;
- `echo ... >> "$GITHUB_PATH"` became a `PATH` entry the harness exported in every step,
  and the log shows the plugin it had to find
  (`command -v protoc-gen-go` answers with its path);
- `sudo` is the passwordless `sudo` of a `runner` account this round created on the machine,
  because the image's login account is `ubuntu`;
  each step ran as `runner` in a session of its own,
  which is how a workflow's steps are separate shells.

## The two arms of a fresh machine

- `arm-stock-whole-output.txt`,
  one machine created fresh from the image,
  every step of the workflow's `stock` job in a session of its own,
  as the account `runner` with passwordless `sudo`:
  `checkout` exited 0,
  `sha` 0,
  `install` 0,
  `build` 0,
  and `assert` exited 1.
- `arm-patched-whole-output.txt`,
  the same on a second machine created fresh from the image,
  with the patch given to the build step:
  `checkout` 0,
  `sha` 0,
  `install` 0,
  `build` 0,
  and `assert` exited 0.

What the asserting step printed on each:

- the stock arm:
  `the table holds 1024 entries (hash max_entries=1024)`,
  the child's `connect failed: errno 103 (Software caused connection abort)`,
  the daemon's `[eBPF exec event] type: 1, ppid: 8317, pid: 8318, uid: 0, /tmp/probe/parent -> [/tmp/probe/child 18080]`,
  and its verdict `(10-reject-parent)`;
  then,
  after the 1100 filling programs ended,
  `the table holds 7 entries`,
  `connect ok`,
  and `(20-allow-child)`.
- the patched arm:
  `the table holds 851 entries (lru_hash max_entries=1024)`,
  `connect ok`,
  the exec event naming `/tmp/probe/child`,
  and its verdict `(20-allow-child)`,
  on both tries.

The process identifiers,
ports and counts in these two files differ between the arms,
as they do between any two runs;
the two lines each arm turns on are the table's count and type,
and the verdict's rule name.

## What a reading of the workflow claimed, and what each run answered

`what-reading-the-workflow-claimed.txt` is one script,
run as the account `ubuntu` with `sudo` on a third machine created fresh from the image,
that tries each point a reading of the first workflow made.
Its `##[check]` lines are numbered as the claims are:

1. the image's package manager knows `bpftool`,
   `nftables`,
   `bc`,
   `libelf-dev` and `linux-headers-$(uname -r)` by those names:
   `apt-cache policy` answers each with a candidate and exits 0.
   The claim that the names were unchecked is refuted for those five;
   what the first workflow got wrong was leaving `nftables` out,
   which the daemon needs for its own table,
   and `bpftool`,
   which the count reads.
2. nothing put a file under `/etc/opensnitchd`:
   `ls --directory /etc/opensnitchd` exits 2,
   `No such file or directory`.
   Confirmed.
3. the script read `/etc/opensnitchd/default-config.json` and the failure went on with an empty configuration:
   `jq` on that path exits 2 and writes 0 bytes.
   Confirmed:
   the configuration the arm measured was empty.
4. the three objects were installed into a folder nothing creates:
   `ls --directory /usr/lib/opensnitchd/ebpf` exits 2,
   and `install -m644 ... /usr/lib/opensnitchd/ebpf/check.o` exits 1.
   Confirmed.
5. the tools install by those names:
   `apt-get install` exits 0.
   This is the mended step,
   and it passes on the image.
6. the daemon does not build before its protocol messages are generated:
   `go build` exits 1 with `no required module provides package github.com/evilsocket/opensnitch/daemon/ui/protocol`,
   and `daemon/ui/protocol/ui.pb.go` is absent.
   Confirmed.
7. the release's own `ebpf_prog/Makefile` does not build on this kernel:
   `make all` exits 2 with `no member named '__ns_ref_active' in 'struct ns_common'`.
   With `EXTRA_FLAGS=-Wno-microsoft-anon-tag -fms-extensions`,
   the same command exits 0 the same sources.
   Confirmed,
   and the mend is the two flags rather than replacing the Makefile.
8. one command generates the protocol messages,
   and the daemon then builds:
   `make ../daemon/ui/protocol/ui.pb.go` exits 0 and `go build` exits 0.
9. the script built and asserted in one step,
   so a failed build and the fault were both a red job:
   this is a reading of the file the round started from and is answered by the two arms above,
   whose setup steps pass and whose asserting step alone fails.

`the-daemon-with-only-its-own-configuration.txt` answers the last open question:
a daemon started with `-config-file` at a copy of the release's own configuration,
and no file under `/etc/opensnitchd` at all,
makes its table (`table inet opensnitch`) and only warns
`Error loading network aliases: open /etc/opensnitchd/network_aliases.json: no such file or directory`.
So no second file is needed to start it.

## The earlier iterations, kept because they found a mend

- `earlier-attempt-1-whole-output.txt`:
  the first harness pushed the probe's folder to `/root/` as the account `ubuntu`,
  and `scp` was refused with `Permission denied`.
  That is a limit of the harness and not of the reproduction,
  and it is why the later harness runs as a runner account with `sudo`.
- `earlier-attempt-2-whole-output.txt`:
  the setup step reached the machine.
- `earlier-attempt-3-whole-output.txt` and `earlier-attempt-4-whole-output.txt`:
  a step was started through `su --login`,
  which gave no output and never returned,
  because `su` asked for a password the account does not have.
  The mended harness starts each step with `sudo -u runner -H bash`,
  and every step's output reaches the log.
- `earlier-iteration-stock-whole-output.txt`:
  the first arm that ran the asserting step end to end.
  The fault appeared there,
  and three defects of the scripts with it:
  a `jq` program written across two lines printed nothing and left the table's type blank,
  the daemon's own lines were filtered out by a pattern that matched no line
  whose path was `/tmp/probe/parent -> [/tmp/probe/child ...]`,
  and the harness's step markers ran into the last line of a step's output.
  All three mends are in `scripts/assert.sh` and in the harness.
- `earlier-iteration-patched-whole-output.txt`:
  the patched arm on the same machine,
  before those mends,
  passing.

## What these runs did not run

- No GitHub runner ran any of this.
  The label the workflow names is `ubuntu-26.04`,
  and these machines were of the image `Ubuntu 26.04` with the kernel `7.0.0-28-generic`,
  where a GitHub runner of that label runs `7.0.0-1020-azure`.
  The difference is the kernel's flavour and the preinstalled software,
  not the distribution.
- Nothing was run on any release other than `v1.8.0`.
