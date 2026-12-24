# Git 2.50.2 to 2.98.0: `git push` with a push option and nothing to send can die of `SIGPIPE` and print nothing

A `git push` that carries a push option and sends no ref update writes to its destination
after telling it that nothing comes.
The destination may be gone by then,
and `SIGPIPE` ends the client without a line of output.
Seen on 2026-12-24 while testing this repository's Git wrapper,
whose question before a push is a `git push --dry-run`.

Files beside this page:

- [`git-push-dry-run-with-push-options-ends-without-a-word.sh`](git-push-dry-run-with-push-options-ends-without-a-word.sh):
  the recreation,
  one plain `sh` file that anyone can run
- [`git-push-dry-run-with-push-options-ends-without-a-word.patch`](git-push-dry-run-with-push-options-ends-without-a-word.patch):
  the change and its test,
  a diff without a commit message
- [`git-push-dry-run-with-push-options-ends-without-a-word-how-to-send-it.md`](git-push-dry-run-with-push-options-ends-without-a-word-how-to-send-it.md):
  how a person sends both from a Fastmail address

The report itself is not written anywhere here:
the person who sends it writes it in their own words.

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

### The recreation anyone can run

```bash
# shell, in the folder of this page
sh git-push-dry-run-with-push-options-ends-without-a-word.sh
```

It exits 1 when the defect is met,
0 when it is not,
2 when it could not test.
Run exactly as it stands on 2026-12-24 in a container without network
(CachyOS,
`sh` being bash 5.3.20,
and again with `dash` 0.5.13.5):

- Git 2.98.0,
  the newest release,
  as the distribution packages it:
  met;
  all three pushes with large options died,
  and 12 (`sh`) and 17 (`dash`) of 200 with a small one
- `master` at `dec13ab65f`,
  built from source,
  which is also the commit `v2.98.0` names:
  met;
  all three,
  and 15 and 15 of 200
- Git 2.50.2,
  built from source:
  met;
  all three,
  and 24 and 16 of 200
- `master` with the patch:
  not met;
  none

Each push that died left 0 bytes of output.
The controls without a push option,
and the large options on a push that updates a ref,
ended 0.

2.50 is the oldest release line still maintained,
as far as the project says:
[`SECURITY.md`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/SECURITY.md?plain=1#L33-L46) promises fixes only for the newest line and names no fixed older ones,
and the newest round of maintenance releases,
tagged 2026-11-03,
holds `v2.50.2` to `v2.55.1` and nothing older.
2.56.1 (2026-10-26) and 2.98.0 are newer.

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
The comment and the test's title are an AI agent's words,
as is the code.

On 2026-12-24,
`master` at `dec13ab65f`,
built with `make`,
in a container,
not as root:

- the new test without the change to `send-pack.c`:
  `not ok 4`,
  five runs of five,
  on `! grep push> asdf workbench/up-to-date`
- the 109 test scripts that name `send-pack` or a `push` command,
  with Apache (`GIT_TEST_HTTPD=true`):
  all pass without the patch (4142 tests) and with it (4143,
  the new one more);
  `t5516`,
  `t5540`,
  `t5541`,
  `t5542` and `t5545` are among them.
  Skipped in both:
  `t5580` (Windows only) and `t9400` to `t9402` (no `cvs`)
- the whole suite,
  once,
  with the patch (1063 scripts,
  34060 tests):
  five scripts did not end clean,
  none of them a push test.
  Run again without the patch,
  `t0021` (test 32),
  `t3910` (11 tests),
  `t7527` (test 66) and `t0050` (exit status 1 with no failed test) ended the same way.
  `t5319` test 22 failed in the full run only:
  it passed once without the patch and three times with it,
  run alone;
  the cause was not looked for
- `git apply --check` accepts the whole patch on `master`,
  `maint` (`v2.56.1`),
  `next`,
  `seen` and `v2.50.2`;
  only `master` was built and tested with it

## Upstream filing decision

No `.out-of-scope/` entry covers Git.
Nothing was filed and nobody was written to.

### Duplicate and work-in-progress search

Run on 2026-12-24,
twice:

- `lore.kernel.org/git`:
  `b:push-option AND b:dry-run AND b:SIGPIPE`,
  `b:push-options AND b:"dry run" AND dfn:send-pack.c`,
  `b:push-options AND b:SIGPIPE`,
  `b:push AND b:"push options" AND b:SIGPIPE`,
  `b:use_push_options AND d:20250101..`,
  `b:"push.pushOption" AND d:20260101..`,
  `dfn:send-pack.c AND d:20260101..`,
  `dfn:send-pack.c AND d:20261224..` (nothing),
  `s:push AND s:SIGPIPE`,
  and `dfhh:use_push_options AND dfn:send-pack.c`,
  `s:push-options AND b:SIGPIPE`,
  `s:"push option" AND d:20260101..` (nothing):
  the titles read show no report or patch of this defect
- `gh search issues` and `gh search prs` on `git/git` for `push-option dry-run`,
  `push options SIGPIPE`,
  `send-pack push options flush` and `push.pushOption up-to-date broken pipe`,
  and on `git-for-windows/git` for `push option dry-run`;
  `gh pr list` for `send-pack`,
  `push-option` and `cmds_sent`:
  no title about this
- newest commit on `master` touching `send-pack.c`:
  `7d2289a23d` (2026-08-21),
  none since 2026-12-24
- in flight:
  `seen` changes `send-pack.c` (flags of pack generation,
  a new reject status),
  nothing at the push options,
  and the patch applies on `seen`

The nearest precedent is commit `b81f8c8dd3`,
"send-pack:
gracefully close the connection for atomic push",
which mended another early return of the same function that left the destination badly closed.

#### The line to run on the day of sending

It prints search titles,
open pull requests,
commits to `send-pack.c` since 2026-12-24,
and the condition on `master`
(the line starting `679:` with a `{` says it is as this page describes;
`&& cmds_sent` in it says it is mended).

```bash
# shell, needs curl and a logged-in gh
for q in 'b:push-options AND b:SIGPIPE' 'b:push AND b:"push options" AND b:SIGPIPE' 'dfn:send-pack.c AND d:20261224..'; do echo "== $q"; curl --silent --user-agent research-client --get --data-urlencode "q=$q" --data x=A https://lore.kernel.org/git/ | grep -o '<title>[^<]*'; done; echo '== open pull requests'; gh search prs --repo git/git --state open --limit 20 -- push-option send-pack; echo '== send-pack.c on master since 2026-12-24'; gh api --method GET repos/git/git/commits -f path=send-pack.c -f since=2026-12-24T00:00:00Z --jq '.[].commit.message|split("\n")[0]'; echo '== the condition on master'; curl --silent https://raw.githubusercontent.com/git/git/master/send-pack.c | grep -n 'if (use_push_options'
```

### Where reports and patches go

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
   yes for a report a person writes,
   with limits on AI help.
   [`SubmittingPatches` on AI](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L581-L606) does not ban it,
   but says "we will reject anything that looks AI generated" or that senders cannot explain,
   and doubts that the sign-off can cover a significant amount of generated content.
   A change waiting in `seen` since 2026-12-21,
   not merged,
   adds [`AGENTS.md`](https://github.com/git/git/blob/fee46e4406b6c4f69591166fdbdeebec56cf1cf2/AGENTS.md?plain=1#L13-L35),
   which forbids an agent to write code before the user has said what should change and why,
   to write commit messages or replies to reviewers,
   and to send anything,
   and warns that breaking these may get a series ignored.
   The patch here was written by an agent without the sender having said so first.
5. Likely to be fixed:
   nothing found leans against it.
6. Prototype:
   done and tested,
   as section "A fix in Git,
   tested" records.

All six hold,
with the limit of the fourth.

### Risk to the sender

The list is public and kept forever,
under the sender's name and address,
with the `Signed-off-by:` line in the project's history;
[the certificate it signs](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L463-L467) says so.
A maintainer who takes a report or a patch for generated filler can say so there
and pay less attention to that person's next one.
No vouch or blocklist system was found on 2026-12-24 at `dec13ab65f`:
searched `.github/` (workflows,
contribution file,
pull request template),
`Documentation/SubmittingPatches`,
`README.md` and the top-level file names.
Check again on the day of sending.

Sending is worth it if the sender writes it themselves,
can explain every line of the patch,
and accepts this risk.
Sending is the sender's decision.

### Readiness, checked 2026-12-24

- reproduced on 2.50.2,
  2.98.0 and `master` by the recreation file as written;
  2.56.1 by the scripts of "Verification"
- prior art and duplicates searched as recorded
- intake:
  plain-text mail;
  the report follows the questions of `git bugreport`;
  the patch needs the sender's own `Signed-off-by:`
- automation on a new mail to the list:
  not looked for
- a public reproduction repository:
  not made,
  the mail carries the script
- not run:
  Windows,
  macOS,
  the `git://` transport,
  a shallow repository over HTTP

## Facts to write from

Notes,
not sentences to copy.

### `git bugreport`'s questions

The questions are [the project's](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/bugreport.c#L65-L85).

#### What did you do before the bug happened? (Steps to reproduce your issue)

- destination:
  bare repository,
  `receive.advertisePushOptions=true`
- push by path (also `file://`,
  ssh:
  same code)
- push option:
  `-o`,
  `--push-option` or `push.pushOption`
- no ref update to send:
  any `--dry-run`;
  up-to-date branch;
  refused non-fast-forward
- every time:
  three options of 60000 bytes (more than a 64 KiB pipe);
  or the client's second write held back with `strace --inject=write:delay_enter=200000:when=2`
- now and then:
  `-o ci.skip`;
  12 to 24 of 200 dry runs in the recreation's runs,
  other rounds 0 to 41 of 1000
- script:
  `git-push-dry-run-with-push-options-ends-without-a-word.sh`

#### What did you expect to happen? (Expected behavior)

- up-to-date and dry run:
  status 0,
  usual output
- refused push:
  status 1,
  `! [rejected]` line and hints

#### What happened instead? (Actual behavior)

- status 141 (`SIGPIPE`)
- 0 bytes on standard output and standard error

#### What's different between what you expected and what actually happened?

- failure without any message
- refused push:
  the rejection is lost with it
- nothing left unpublished:
  there was nothing to send

#### Anything else you want to add

- versions met:
  2.50.2,
  2.56.1,
  2.98.0,
  `master` `dec13ab65f`;
  Linux
- condition in the source:
  [`send-pack.c` L679-L695](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L679-L695):
  options appended whenever `use_push_options`,
  with or without a command
- [`receive-pack` stops reading at the first flush](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2244-L2246)
  and [reads options only after commands](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2616-L2621)
- [the second write, `packet_flush`](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L692-L694) meets the closed pipe
- [`SIGPIPE` is at its default](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/common-init.c#L27-L35),
  so no `die` message
- since [push options came in](https://github.com/git/git/commit/f6a4e61fbb) (2016,
  first in v2.10.0),
  by `git describe --contains`;
  no release that old was run
- suggested change:
  `if (use_push_options && cmds_sent)`

### What the change does, and does not

- does:
  no flush-pkt before options and no options when `cmds_sent` is 0;
  one flush-pkt goes out
- same:
  a push that updates a ref,
  signed or not,
  sends what it sent before
- same:
  "the receiving end does not support push options" still ends a dry run,
  checked before
- same:
  `receive-pack`,
  the protocol,
  HTTP for a repository that is not shallow
- does not:
  protect other writes to a destination that has gone;
  no change to `SIGPIPE` handling

### What a reviewer may ask

- "Does a server wait for options after an empty command list?"
  Git's `receive-pack` does not (links above);
  the protocol ties options to [a capability on the first command](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/gitprotocol-pack.adoc?plain=1#L565-L567);
  JGit [reads them only when it has commands](https://github.com/eclipse-jgit/jgit/blob/66ebc617e2fc3a1646d7da3f6b535b8a2f13838b/org.eclipse.jgit/src/org/eclipse/jgit/transport/ReceivePack.java#L1409-L1411).
  Other servers:
  not checked.
- "Signed push?"
  The certificate is made only [when not a dry run](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L653-L660),
  and with no ref to update [writes nothing and returns 0](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L359-L377),
  so `cmds_sent` is 0 there too.
  Read,
  not run.
- "Why not fix `receive-pack`?"
  It has seen no capability list,
  so cannot know options follow;
  old servers would stay.
- "Why not ignore `SIGPIPE`?"
  The write would still fail;
  nothing should be written.
- "HTTP?"
  `stateless_rpc` with no command [sends none of the request](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/send-pack.c#L687-L691),
  except for a shallow repository,
  where the change leaves the options out too.
  Read,
  not run for the shallow case.
- "Does a hook lose options?"
  With no command [no hook runs](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/builtin/receive-pack.c#L2616-L2621).
- "Is the test deterministic?"
  It reads the client's packet trace,
  not the race;
  five failing runs of five without the change.
- "Full test suite?"
  See "A fix in Git,
  tested".
- "`maint`?"
  [Bug fixes start there](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L180-L183);
  the patch applies to `maint`,
  not built there.

### What a commit message there needs

No message is drafted.

- area prefix:
  `send-pack:`
  (what `git log --no-merges -- send-pack.c` shows;
  [the rule](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L343-L353))
- [problem in present tense, change in imperative mood](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L366-L394)
- one commit holding [change and test together](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L274-L281)
- `Signed-off-by:`,
  which [only the sender can give](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L433-L439)
- tool help:
  `SubmittingPatches` at this commit names no trailer for it
  ([its trailers](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L515-L541),
  [its section on AI](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L581-L606)).
  The project's history uses `Assisted-by: <tool and model>`,
  136 commits of `master` since 2026-01-01,
  [for example](https://github.com/git/git/commit/30d3f4379ea55166a100c7dd8a714031e8ac2005);
  it goes above the sign-off
  ([order](https://github.com/git/git/blob/dec13ab65fd1479d0d70a320aeac692fd289dcf2/Documentation/SubmittingPatches#L550-L554))
