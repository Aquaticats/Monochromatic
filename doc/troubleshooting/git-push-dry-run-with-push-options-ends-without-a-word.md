# Git 2.56.1 and 2.98.0: `git push` with a push option and nothing to send can die of `SIGPIPE` and print nothing

A `git push` that carries a push option and sends no ref update writes to its destination
after telling it that nothing comes.
The destination may be gone by then,
and `SIGPIPE` ends the client without a line of output.
Seen on 2026-12-24 while testing this repository's Git wrapper,
whose question before a push is a `git push --dry-run`.

## Symptom

`git push` exits with status 141 in a shell (a parent that reads the wait status sees signal 13,
`SIGPIPE`),
and writes nothing to standard output or standard error.
It happens now and then,
against a destination that has `receive.advertisePushOptions=true`,
when the push carries `-o`,
`--push-option` or a configured `push.pushOption`,
and has no ref update to send:

- `git push --dry-run -o ci.skip origin topic`,
  whatever the branch holds
- a real push of a branch that is already up to date
- a real push that the client itself refuses,
  such as a non-fast-forward:
  the `! [rejected]` line and its hints are lost with the status 1

The second and third were not part of the first sighting.
They follow from the same code and were measured here.

A push that updates a ref does not take this path:
its commands precede the first flush packet,
and the destination then reads the options.

## Root cause

### The client writes options that no command announced

`send_pack` builds the request in `req_buf`.
Ref update commands go in only when the push is not a dry run
([`send-pack.c:657-677`, 2.98.0](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L657-L677)),
and each ref that needs no update is skipped,
so `cmds_sent` stays 0.
The options go in whether or not a command did
([`send-pack.c:679-695`, 2.98.0](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L679-L695),
[the same lines in 2.56.1](https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/send-pack.c#L679-L695)):

```c
// send-pack.c:679-695
	if (use_push_options) {
		struct string_list_item *item;

		packet_buf_flush(&req_buf);
		for_each_string_list_item(item, args->push_options)
			packet_buf_write(&req_buf, "%s", item->string);
	}

	if (args->stateless_rpc) {
		if (!args->dry_run && (cmds_sent || is_repository_shallow(r))) {
			packet_buf_flush(&req_buf);
			send_sideband(out, -1, req_buf.buf, req_buf.len, LARGE_PACKET_MAX);
		}
	} else {
		write_or_die(out, req_buf.buf, req_buf.len);
		packet_flush(out);
	}
```

With no command,
`req_buf` is a flush packet (`0000`) followed by the options,
written by `write_or_die`,
and `packet_flush` writes a second flush packet in a second `write`.

### The destination leaves at the first flush

`git receive-pack` reads commands until a packet that is not ordinary data
([`builtin/receive-pack.c:2244-2246`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2244-L2246)):

```c
// builtin/receive-pack.c:2244-2246
		if (packet_reader_read(reader) != PACKET_READ_NORMAL)
			break;

```

It learns that the client uses push options only from the capability list on the first command
([`builtin/receive-pack.c:2274-2276`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2274-L2276)),
and reads options only when there were commands
([`builtin/receive-pack.c:2616-2621`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2616-L2621)):

```c
// builtin/receive-pack.c:2616-2621
	if ((commands = read_head_info(&reader, &shallow, &version))) {
		struct string_list push_options = STRING_LIST_INIT_DUP;
		struct strbuf unpack_status = STRBUF_INIT;

		if (use_push_options)
			read_push_options(&reader, &push_options);
```

So it reads four bytes and exits.
The protocol text agrees with the destination:
options follow only when
["the client has specified 'push-options' as part of the capability list"](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/gitprotocol-pack.adoc?plain=1#L565-L567),
and a client with no command has sent no capability list.

### The second write meets a closed pipe

Git sets `SIGPIPE` back to its default action when it starts,
whatever its parent had
([`common-init.c:27-35`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/common-init.c#L27-L35),
called at
[`common-init.c:65`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/common-init.c#L65)):

```c
// common-init.c:27-35
static void restore_sigpipe_to_default(void)
{
	sigset_t unblock;

	sigemptyset(&unblock);
	sigaddset(&unblock, SIGPIPE);
	sigprocmask(SIG_UNBLOCK, &unblock, NULL);
	signal(SIGPIPE, SIG_DFL);
}
```

The signal therefore ends the process inside `write`,
and the message in `packet_flush` is never printed
([`pkt-line.c:93-98`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/pkt-line.c#L93-L98)):

```c
// pkt-line.c:93-98
void packet_flush(int fd)
{
	packet_trace("0000", 4, 1);
	if (write_in_full(fd, "0000", 4) < 0)
		die_errno(_("unable to write flush packet"));
}
```

For a path,
`file://` or ssh destination,
`send_pack` runs inside the `git push` process itself
([`transport.c:985`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/transport.c#L985)),
so it is `git push` that dies.

One run under `strace` with the second write held back,
where the first process is the destination and the second the client:

```text
# strace --follow-forks --trace=write,exit_group with the second write held, Git 2.98.0; advertisement line left out
4064371 write(1, "0000", 4)             = 4 (DELAYED)
4064366 write(4, "0000000bci.skip", 15) = 15
4064366 write(4, "0000", 4 <unfinished ...>
4064371 exit_group(0)                   = ?
4064371 +++ exited with 0 +++
4064366 <... write resumed>)            = -1 EPIPE (Broken pipe) (DELAYED)
4064366 --- SIGPIPE {si_signo=SIGPIPE, si_code=SI_USER, si_pid=4064366, si_uid=1000} ---
4064366 +++ killed by SIGPIPE +++
```

### `push.pushOption` leads to the same code

The configured list is used when the command line names no option
([`builtin/push.c:749-751`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/push.c#L749-L751)):

```c
// builtin/push.c:749-751
	push_options = (push_options_cmdline.nr
		? &push_options_cmdline
		: &push_options_config);
```

This is also why `--no-push-option` alone does not help a configured option:
it empties the command line's list,
and the configured list is then taken.

### HTTP takes another branch, and ssh hides the race

The HTTP helper runs `git send-pack --stateless-rpc` and hands it the options
([`remote-curl.c:1405-1407`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/remote-curl.c#L1405-L1407)).
That takes the `stateless_rpc` branch,
which with no command in a repository that is not shallow writes nothing of `req_buf`,
skips the flush of the other branch,
and writes one flush packet at the end
([`send-pack.c:748-749`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L748-L749)):

```c
// send-pack.c:748-749
	if (args->stateless_rpc)
		packet_flush(out);
```

A trace of `send-pack` over HTTP shows exactly one write toward the helper's request,
`write(1, "0000", 4)`,
followed by its status line.
A shallow repository takes the other arm of that `if` only for a real push,
and was not measured.

Over ssh the client writes the same two packets as for a path,
into a pipe to the local `ssh`.
`ssh` closes that pipe only after the far side's exit has come back over the network,
which the client's next write normally beats.

## Verification

Versions under test,
on 2026-12-24:
Git 2.56.1 (`git 2.56.1-2`,
the maintenance line's newest release,
tag `v2.56.1`) and Git 2.98.0 (the newest release,
tag `v2.98.0`),
on Linux 7.3.9-2-cachyos.
`master`,
`next`,
`seen` and `maint` of `git/git` held the same `if (use_push_options)` block that day.
2.98.0 ran from an extracted package bound over `/usr/bin/git`,
`/usr/lib/git-core` and `/usr/share/git-core` with `bwrap`.
The image `docker.io/cachyos/cachyos-v4:latest` as pulled that week carries 2.98.0 too.

The fixture makes throwaway repositories and puts only the system folders in `PATH`,
so that plain `git` is not this repository's wrapper.
Save the scripts in one folder and run them as `REPRO_PARENT=<empty folder> bash <script>`.

```bash
# fixture.sh
# throwaway repositories for the reproduction, sourced by the other scripts.
# PATH holds only the system folders, so plain `git` is the distribution's (or the bound 2.98.0), not a wrapper.
set -u
root=$(mktemp --directory "${REPRO_PARENT:?}/repro.XXXXXXXX")
export HOME="$root" PATH="${REPRO_PATH:-/usr/bin:/bin}" GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME=a GIT_AUTHOR_EMAIL=a@example.invalid GIT_COMMITTER_NAME=a GIT_COMMITTER_EMAIL=a@example.invalid
cd "$root" || exit 1
git init --quiet --bare --initial-branch=topic destination.git
git -C destination.git config receive.advertisePushOptions true
git init --quiet --initial-branch=topic work
cd work || exit 1
git commit --quiet --allow-empty --message=first
git remote add origin "$root/destination.git"
git push --quiet origin topic
git commit --quiet --allow-empty --message=second
```

### How often it fails on its own

```bash
# rates.sh
. "$(dirname "$0")/fixture.sh"
git --version
tries=${TRIES:-1000}
count() { label=$1; shift; printf '%s: ' "$label"; for ((i = 0; i < tries; i++)); do "$@" >/dev/null 2>&1; echo $?; done | sort | uniq --count | tr '\n' ' '; echo; }
count 'dry run with -o' git push --dry-run -o ci.skip origin topic
count 'dry run with push.pushOption' git -c push.pushOption=ci.skip push --dry-run origin topic
count 'dry run with no option (control)' git push --dry-run origin topic
count 'dry run, option configured, --no-push-option only' git -c push.pushOption=ci.skip push --no-push-option --dry-run origin topic
count 'dry run, option typed, -c push.pushOption= only' git -c push.pushOption= push -o ci.skip --dry-run origin topic
count 'workaround, configured and typed' git -c push.pushOption=ci.skip -c push.pushOption= push -o ci.skip --no-push-option --dry-run origin topic
git push --quiet origin topic
count 'real push of an up-to-date branch with -o' git push -o ci.skip origin topic
count 'real push of an up-to-date branch, no option (control)' git push origin topic
git commit --quiet --allow-empty --message=third
git push --quiet origin topic
count 'real push of a refused non-fast-forward with -o' git push -o ci.skip origin HEAD~1:topic
```

Status 141 in 1000 tries,
in three rounds taking turns between the versions,
on a machine busy with other work
(the rate depends on scheduling,
so read it as "now and then",
not as a figure):

- dry run with `-o`:
  2.56.1 15,
  9,
  32;
  2.98.0 0,
  5,
  8
- dry run with `push.pushOption`:
  2.56.1 14,
  0,
  41;
  2.98.0 1,
  5,
  7
- real push of an up-to-date branch with `-o`:
  2.56.1 0,
  1,
  12;
  2.98.0 11,
  0,
  4
- real push of a refused non-fast-forward with `-o`:
  2.56.1 1,
  5,
  11;
  2.98.0 16,
  9,
  0
- dry run with the option configured and `--no-push-option` only:
  2.56.1 9,
  0,
  15;
  2.98.0 0,
  0,
  7
- dry run with the option typed and `-c push.pushOption=` only:
  2.56.1 6,
  1,
  10;
  2.98.0 0,
  5,
  6

### Patterns that work

No failure in any of the three rounds of either version:

- dry run with no option
- real push of an up-to-date branch with no option
- dry run with both parts of the workaround

### Two ways that fail every time

Three large options keep the client in its first `write` until the destination is gone.
Holding back the second `write` with `strace` does the same for a small option.

```bash
# every-time.sh
. "$(dirname "$0")/fixture.sh"
git --version
# Three options of 60000 bytes are more than a pipe holds,
# so the client is still writing them when the destination leaves.
big=$(head --bytes=60000 /dev/zero | tr '\0' x)
for ((i = 0; i < 100; i++)); do git push --dry-run -o "$big" -o "$big" -o "$big" origin topic >/dev/null 2>&1; echo $?; done |
  sort | uniq --count
# The usual small option, with the client's second write held back.
held() { strace --follow-forks --quiet=all --trace=write --inject=write:delay_enter=200000:when=2 --output=/dev/null "$@" >/dev/null 2>&1; echo $?; }
printf 'with -o ci.skip: '; for ((i = 0; i < 100; i++)); do held git push --dry-run -o ci.skip origin topic; done | sort | uniq --count
printf 'with no option (control): '; for ((i = 0; i < 100; i++)); do held git push --dry-run origin topic; done | sort | uniq --count
```

Both versions:
status 141 in 100 of 100 with the large options,
141 in 100 of 100 with `-o ci.skip` held back,
and 0 in 100 of 100 for the control with no option.

### Over ssh and HTTP

The script runs as root in a throwaway container with no network but its loopback,
with a real `sshd` and `git http-backend` behind the server that follows.
The image was CachyOS with `git`,
`openssh`,
`strace` and `python3`,
the fixtures stood in `/work`
(this machine's AppArmor `git` profile refused `git init` under the container's `/tmp` that morning,
and allows it since 09:30),
and 2.98.0 was mounted over the image's `git`.

```bash
# network.sh
# run as root inside a throwaway container with no network but its loopback: a real sshd and `git http-backend`.
. "$(dirname "$0")/fixture.sh"
git --version
tries=${TRIES:-300}
count() { label=$1; shift; printf '%s: ' "$label"; for ((i = 0; i < tries; i++)); do "$@" >/dev/null 2>&1; echo $?; done | sort | uniq --count | tr '\n' ' '; echo; }
# only the client is traced, so only its second write (the flush after the options) is held back
held() { strace --quiet=all --trace=write --inject=write:delay_enter=500000:when=2 --output=/dev/null "$@"; }
big=$(head --bytes=60000 /dev/zero | tr '\0' x)

mkdir --parents /run/sshd /root/.ssh
ssh-keygen -q -t ed25519 -N '' -f "$root/host-key"
ssh-keygen -q -t ed25519 -N '' -f "$root/client-key"
cp "$root/client-key.pub" "$root/authorized-keys"
"$(command -v sshd)" -D -f /dev/null -h "$root/host-key" -p 2222 -o ListenAddress=127.0.0.1 -o "AuthorizedKeysFile=$root/authorized-keys" \
  -o StrictModes=no -o PermitRootLogin=yes -o UsePAM=no -o LogLevel=ERROR & sshd_pid=$!
export GIT_SSH_COMMAND="ssh -F /dev/null -i $root/client-key -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR"
git remote add over-ssh "ssh://root@127.0.0.1:2222$root/destination.git"

python3 -I "$(dirname "$0")/http-server.py" "$root" "$root/port" & http_pid=$!
for ((i = 0; i < 100; i++)); do [ -s "$root/port" ] && break; sleep 0.1; done
git remote add over-http "http://127.0.0.1:$(cat "$root/port")/destination.git"

for remote in over-ssh over-http; do
  echo "== $remote"
  git push "$remote" HEAD:topic --dry-run -o ci.skip >/dev/null 2>&1 || { echo 'setup failed'; git push "$remote" HEAD:topic --dry-run -o ci.skip; }
  count 'dry run with -o' git push --dry-run -o ci.skip "$remote" topic
  git push --quiet "$remote" topic || echo 'push failed'
  count 'real push of an up-to-date branch with -o' git push -o ci.skip "$remote" topic
  git commit --quiet --allow-empty --message="next for $remote"
  printf 'dry run with -o, second write of the client held: '; for ((i = 0; i < 20; i++)); do held git push --dry-run -o ci.skip "$remote" topic >/dev/null 2>&1; echo $?; done | sort | uniq --count | tr '\n' ' '; echo
  printf 'dry run with three options of 60000 bytes: '; for ((i = 0; i < 20; i++)); do git push --dry-run -o "$big" -o "$big" -o "$big" "$remote" topic >/dev/null 2>&1; echo $?; done | sort | uniq --count | tr '\n' ' '; echo
done
echo '== writes of send-pack in one dry run with -o over http'
strace --follow-forks --trace=write,execve --string-limit=60 --output="$root/strace" git push --dry-run -o ci.skip over-http topic >/dev/null 2>&1; echo "status $?"
sender=$(grep --max-count=1 'execve.*"send-pack", "--stateless-rpc"' "$root/strace" | cut --delimiter=' ' --fields=1)
grep "^$sender " "$root/strace"
kill "$sshd_pid" "$http_pid"
```

```python
# http-server.py
# serves the bare repositories under argv[1] through `git http-backend`, on a free port it writes to argv[2]
import subprocess, sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

class Backend(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def answer(self):
        path, _, query = self.path.partition("?")
        body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
        env = {
            "PATH": "/usr/bin:/bin", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
            "GIT_PROJECT_ROOT": sys.argv[1], "GIT_HTTP_EXPORT_ALL": "1", "REMOTE_USER": "a",
            "REQUEST_METHOD": self.command, "PATH_INFO": path, "QUERY_STRING": query,
            "CONTENT_TYPE": self.headers.get("Content-Type", ""), "CONTENT_LENGTH": str(len(body)),
            "HTTP_CONTENT_ENCODING": self.headers.get("Content-Encoding", ""),
            "GIT_PROTOCOL": self.headers.get("Git-Protocol", ""),
        }
        out = subprocess.run(["git", "http-backend"], input=body, env=env, capture_output=True).stdout
        head, _, payload = out.partition(b"\r\n\r\n")
        status, headers = 200, []
        for line in head.decode().split("\r\n"):
            name, _, value = line.partition(": ")
            if name == "Status":
                status = int(value.split()[0])
            else:
                headers.append((name, value))
        self.send_response(status)
        for name, value in headers:
            self.send_header(name, value)
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    do_GET = do_POST = answer

server = ThreadingHTTPServer(("127.0.0.1", 0), Backend)
with open(sys.argv[2], "w") as port_file:
    port_file.write(str(server.server_port))
server.serve_forever()
```

Both versions gave the same results:

- ssh,
  dry run with `-o`,
  and real push of an up-to-date branch with `-o`:
  status 0 in 300 of 300 each
- ssh,
  the client's second write held back:
  status 141 in 20 of 20
- ssh,
  three large options:
  status 0 in 20 of 20
- HTTP,
  dry run and up-to-date real push:
  status 0 in 300 of 300 each
- HTTP,
  second write held back and three large options:
  status 0 in 20 of 20 each

So over ssh the defect is there in the client,
and a real network round trip hides it;
300 tries on one machine's loopback do not show that it never strikes.
The `git://` transport was not tested.

## Verified workarounds

### Ask the dry run without any push option

This repository's wrapper does so since commit `099f0933c2`
(2026-12-24T08:57:01-05:00),
on `main` since merge `44678bbcb5f` (2026-12-24T09:24:18-05:00),
in `package/git-policy/cli/src/pushing_after_a_commit_and_pushing_by_hand/`
`working_out_what_a_typed_push_would_send/manual_push_probe_arguments.rs`.
Release 0.6.1-alpha.140 does not hold it;
the one after it does.

```bash
# shell, the two parts around the typed words
git -c push.pushOption= push -o ci.skip --no-push-option --dry-run origin topic
```

`-c push.pushOption=` empties the configured list
([`transport.c:1198-1199`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/transport.c#L1198-L1199)),
and `--no-push-option` empties the typed one.
Both are needed.
The test `the_probe_sends_no_push_option` in `what_a_dry_run_push_would_send_tests.rs` beside that file
checks that the destination is told `0000` and nothing else.

Tradeoff:
a dry run no longer finds out that a destination takes no push options.
The push itself does.
Measured with `receive.advertisePushOptions=false`,
on both versions:

```bash
# tradeoff.sh
. "$(dirname "$0")/fixture.sh"
git --version
git -C ../destination.git config receive.advertisePushOptions false
echo '--- destination takes no push options: plain dry run'
git push --dry-run -o ci.skip origin topic 2>&1; echo "status $?"
echo '--- the same with the workaround'
sleep 1
git -c push.pushOption= push -o ci.skip --no-push-option --dry-run origin topic 2>&1; echo "status $?"
echo '--- the real push'
git push -o ci.skip origin topic 2>&1; echo "status $?"
```

The plain dry run and the real push exit 128 with `fatal: the receiving end does not support push options`,
and the dry run with the workaround exits 0.
The wrapper's question never sent the options to the destination's hooks,
dry run or not,
so nothing else it answers changes.
The question's answer also plans the Git LFS upload,
so by the wrapper's source an upload can now run before the push itself is refused;
that was not measured.

This covers the dry run only.
A real push with nothing to send keeps its option in the wrapper as in Git.

### For a person or a script

- On status 141 with no output from a push that carried an option,
  run the push again,
  or run it without the option to read Git's answer.
  In the failing shape the client had no ref update to send,
  so nothing was left unpublished.
  Tradeoff:
  a script has to tell this status from a push cut off for another reason,
  and running it again can fail the same way.
- Leave the option off a `--dry-run`,
  with the tradeoff named for the wrapper.

## What does not work

- `--no-push-option` alone:
  a configured `push.pushOption` comes back.
- `-c push.pushOption=` alone:
  a typed `-o` remains.
- Ignoring `SIGPIPE` in the caller to get an error message:
  Git resets it,
  and the push still exits 141 (measured on both versions with `trap '' PIPE`).
- Forcing it over ssh or HTTP with large options:
  status 0 in 20 of 20.
- A `--receive-pack` program that reads the four bytes of the flush and leaves was not measured with a released Git:
  written as a script under the scratch folder,
  it was refused with `/bin/sh: bad interpreter: Permission denied`.
  This machine's AppArmor `git` profile did that,
  as `/var/log/audit/audit.log.1` shows,
  and [allows such scripts since](cachyos-apparmor-enforcement-workload-tuning.md).
  It would still race the client's second write,
  and the two ways of the section on failures that come every time need no such program.

## A fix in Git, tested

[`git-push-dry-run-with-push-options-ends-without-a-word.patch`](git-push-dry-run-with-push-options-ends-without-a-word.patch)
writes the options only when a command was sent:

```diff
# send-pack.c
-	if (use_push_options) {
+	/* The receiver reads push options only after a command. */
+	if (use_push_options && cmds_sent) {
```

With `cmds_sent` 0 the destination has been sent no capability list,
so no destination that follows the protocol can be waiting for options.
The patch also adds a test to `t/t5545-push-options.sh`
that reads the client's packet trace for an up-to-date push and a dry run,
and for an updating push as the control that the trace shows the option.

Made in a fresh clone of `git/git` at `dec13ab65f` (`v2.98.0`,
also `master` that day),
built with `make`:

- `./t5545-push-options.sh` with the test and without the fix:
  `not ok 4`,
  with `push> asdf` in the up-to-date push's trace
- with the fix:
  all 11 tests pass
- `t5504`,
  `t5509`,
  `t5516`,
  `t5522`,
  `t5523`,
  `t5531`,
  `t5532`,
  `t5534`,
  `t5535`,
  `t5543`,
  `t5545`,
  `t5547`,
  `t5548`:
  pass with the fix
- `t5541-http-push-smart.sh` and `t5545` with `GIT_TEST_HTTPD=true`,
  Apache,
  in a container:
  43 and 14 tests pass with the fix
- `t5540-http-push-webdav.sh` and the rest of Git's suite:
  not run
- the scripts of this page with the built `git` in `PATH`:
  status 0 in 100 of 100 with the large options and in 100 of 100 held back,
  and no status 141 in 1000 tries of any case of `rates.sh`

`git apply --check` accepts the `send-pack.c` hunk on the 2.56.1 file.
2.56.1 was not built with it.

## Upstream filing decision

No `.out-of-scope/` entry covers Git.
Nothing was filed and nobody was written to.

### Duplicate and work-in-progress search

Run on 2026-12-24:

- `lore.kernel.org/git` searches `b:push-option AND b:dry-run AND b:SIGPIPE`,
  `b:push-options AND b:"dry run" AND dfn:send-pack.c`,
  `b:push AND b:"push options" AND b:SIGPIPE`,
  `dfhh:use_push_options AND dfn:send-pack.c`,
  and `s:push-options AND b:SIGPIPE`:
  the result titles read show no report or patch of this defect
- `gh search issues` and `gh search prs` on `git/git` for `push-option dry-run`,
  `push options SIGPIPE`,
  `send-pack push options flush` and `push.pushOption up-to-date broken pipe`,
  and on `git-for-windows/git` for `push option dry-run`:
  no hit
- `gh pr list --repo git/git --state all --search send-pack`:
  no title about push options
- the newest commits touching `send-pack.c`:
  none about this;
  the newest is `7d2289a23d` (2026-08-21)

The nearest precedent is commit `b81f8c8dd3`,
"send-pack:
gracefully close the connection for atomic push",
which mended another early return of the same function that left the destination badly closed.

Git takes bug reports and patches on `git@vger.kernel.org`,
[not on GitHub](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/.github/CONTRIBUTING.md?plain=1#L3-L6).

### The constraints

1. Upstream's fault:
   yes.
   The client sends what its own protocol text says follows a capability it did not send.
2. Can upstream fix it:
   yes,
   one condition.
3. Supported use:
   yes.
   `--push-option` and `--dry-run` are documented options of `git push`,
   and `t5545` tests push options.
4. Welcome:
   yes,
   with a condition on who writes.
   Bug reports are asked for.
   [`SubmittingPatches`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L581-L606) does not ban AI help,
   but says "we will reject anything that looks AI generated" or that senders cannot explain,
   and doubts that the sign-off can cover a significant amount of generated content.
   The poster has to write the message in their own words,
   understand the change,
   and say what help they had.
5. Likely to be fixed:
   nothing found leans against it.
6. Prototype:
   done and tested,
   as section `A fix in Git, tested` records.

All six hold.

### Risk and recommendation

Filing puts a person's name and address on a public,
permanently archived mailing list,
where a maintainer who takes a report for generated filler can say so there
and pay less attention to that person's next one.
No vouch or blocklist system was found:
searched `.github/` (workflows,
contribution file,
pull request template) and `Documentation/SubmittingPatches` of `git/git` at `dec13ab65f` on 2026-12-24.
Check again on the day of sending.

Sending the report,
with the patch,
is worth it if the poster writes it themselves and accepts that risk.
Sending is the poster's decision.

Readiness,
checked 2026-12-24:

- reproduced on 2.56.1 and 2.98.0;
  older maintenance lines not tested
- prior art and duplicates searched as recorded
- intake:
  plain-text mail;
  the bug report follows the questions of `git bugreport`,
  the patch needs the poster's own `Signed-off-by`,
  which only they can give
- automation on a new mail:
  none looked for beyond the files named;
  not run
- the draft's commands,
  taken from this page and run in an empty folder:
  status 141 for both pushes,
  both versions
- a public reproduction repository:
  not made,
  because the mail carries the script and needs no runner

### Draft bug report

A draft for the poster to rewrite,
not text to send as it stands.

~~~text
Subject: push: -o with nothing to send can die of SIGPIPE without a message

What did you do before the bug happened? (Steps to reproduce your issue)

git init --quiet --bare destination.git
git -C destination.git config receive.advertisePushOptions true
git init --quiet work && cd work
git commit --quiet --allow-empty -m first
git push --quiet ../destination.git HEAD:refs/heads/topic
big=$(head -c 60000 /dev/zero | tr '\0' x)
git push -o "$big" -o "$big" -o "$big" ../destination.git HEAD:refs/heads/topic
echo $?
git push --dry-run -o "$big" -o "$big" -o "$big" ../destination.git HEAD:refs/heads/topic
echo $?

The large options only make it happen every time.
With "-o ci.skip" it happens now and then.

What did you expect to happen? (Expected behavior)

"Everything up-to-date" and status 0.

What happened instead? (Actual behavior)

No output, and the client is killed by SIGPIPE (status 141), with 2.56.1 and 2.98.0.

What's different between what you expected and what actually happened?

The push fails and says nothing.
A rejected non-fast-forward push with -o can lose its rejection message the same way.

Anything else you want to add:

send_pack() adds a flush-pkt and the push options to the request whenever use_push_options is set:
https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L679-L695
With cmds_sent == 0 (dry run, or no ref to update) receive-pack takes that first flush as
the end of an empty command list and exits:
https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2244-L2246
https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2616-L2621
so the packet_flush() that follows can hit a closed pipe:
https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L693-L694
SIGPIPE is at its default, so nothing is printed:
https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/common-init.c#L27-L35
push.pushOption does the same. I did not see it over HTTP, where send-pack writes a single flush-pkt.

Suggested fix: send the options only when a command was sent,
"if (use_push_options && cmds_sent)" in send-pack.c. A patch with a test in t5545 can follow.
~~~
