# OpenSSH 9.6p1 `scp` says `No such file or directory` for an existing file in a folder the login account may not enter

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-25 by the round that made Google Cloud pull and push read and write as root below `/root`.
This record is the diagnosis of the external tool,
not a claim that the owner approved it.

## Symptom

On a Google Compute Engine Ubuntu 24.04.5 machine,
with the login account `ubuntu` and a file that exists below `/root`,
`scp` refuses a download with the words it uses for a file that is not there:

```text
scp: /root/mvm-run-commit/repository/small.txt: No such file or directory
```

The file exists:
root's `stat` shows it,
and the login account's own `stat` says the way is closed:

```text
# as root
drwx------ root:root 4096 /root
-rw-r--r-- root:root 6 small.txt
# as ubuntu through sudo
stat: cannot statx '/root/nothing': Permission denied
```

On 2026-12-25 the machine printed
`OpenSSH_9.6p1 Ubuntu-3ubuntu13.20, OpenSSL 3.0.13 30 Jan 2024`,
on `Ubuntu 24.04.5 LTS`.

- Download of a file below `/root` that exists:
  `scp: <path>: No such file or directory`.
- Download of a file that is not there:
  `scp: <path>: No such file or directory`.
- Upload to a path below `/root`:
  `scp: dest open "/root/mvm-real-test/old-push.bin": Permission denied`,
  then `failed to upload file <source> to <target>`.

## Root cause

OpenSSH's `scp` uses the SFTP protocol by default since 9.0.
The default mode is `MODE_SFTP` (`scp.c:477`),
and only `-O` selects the old SCP protocol (`scp.c:545`).
The source read for this record is `openssh/openssh-portable` at commit `8241b9c0529228b4b86d88b1a6076fb9f97e4a99`,
tag `V_9_6_P1`:

- `scp.c:477`:
  `enum scp_mode_e mode = MODE_SFTP;`
  ([source](https://github.com/openssh/openssh-portable/blob/8241b9c0529228b4b86d88b1a6076fb9f97e4a99/scp.c#L477)).
- `scp.c:545`:
  `-O` sets `mode = MODE_SCP;`
  ([source](https://github.com/openssh/openssh-portable/blob/8241b9c0529228b4b86d88b1a6076fb9f97e4a99/scp.c#L545)).
- The server does map `EACCES` to a permission refusal,
  `SSH2_FX_PERMISSION_DENIED`,
  in `errno_to_portable`
  (`sftp-server.c:221-252`,
  and `process_do_stat` at `sftp-server.c:911-920`):
  ([source][sftp-server]).
- The client's `sftp_stat` is called with `quiet = 1` from the download path.
  With `quiet` set,
  the real SFTP status is only a `debug` line:
  `debug("stat remote: %s", fx2txt(status))`
  (`sftp-client.c:371-374`).
  ([source][sftp-client-quiet-stat]).
- `sink_sftp` then tests that stat and prints its own fixed `ENOENT` text for any failure,
  whether the path is absent or its folder refused the way:
  `if (sftp_stat(conn, g.gl_pathv[0], 1, NULL) != 0) { error("%s: %s", src, strerror(ENOENT)); ... }`
  (`scp.c:1588-1592`,
  and the same in `scp.c:1571-1579`,
  `scp.c:2012-2020`,
  `scp.c:2029-2033`).
  ([source][scp-sink-sftp]).
- The upload path asks the server for a handle with `send_open(..., "dest", ...)`
  (`sftp-client.c:2102-2107`),
  and its `get_handle` does report the server's
  `fx2txt(status)` (`sftp-client.c:327-332`).
  ([source][sftp-client-open]).
- `mvm`'s Google Cloud transfer entered the machine as the login account `ubuntu`,
  so before commit `cabf6a6c938` (run-commit pull) and this record's branch (plain pull and push),
  both a download and an upload met that port and either read the misleading download text
  or could not enter the folder.
- The same words for both conditions is what makes a missing file and a folder only root may enter
  indistinguishable without a root look (`namei --long` and `ls -l`).

The earlier reading that `scp`'s message is always the server's own `strerror` was wrong:
in SFTP download mode the client replaces every stat failure with `strerror(ENOENT)` at `scp.c:1589`;
the server's own status is only logged at debug level.

## Verification

Version under test:
`OpenSSH_9.6p1 Ubuntu-3ubuntu13.20`,
Ubuntu 24.04.5 LTS on one Compute Engine machine,
2026-12-25.
A runnable harness with any OpenSSH server that has a folder the login account may not enter:

```sh
# on the machine: a file below /root that exists and one that does not
ssh ubuntu@<host> 'sudo --non-interactive -- sh -c "echo there > /root/a.txt"'
ssh ubuntu@<host> 'echo readable > /home/ubuntu/readable.txt'
ssh ubuntu@<host> 'sudo --non-interactive -- install --mode=0600 --owner="$(id --user)" /root/a.txt /home/ubuntu/a-copy.txt'

# download of an existing file below /root: fails as if missing
scp ubuntu@<host>:/root/a.txt ./a.txt
# scp: /root/a.txt: No such file or directory

# download of a missing path: same words
scp ubuntu@<host>:/root/missing.txt ./missing.txt
# scp: /root/missing.txt: No such file or directory

# download of a file the login account may read: works
scp ubuntu@<host>:/home/ubuntu/readable.txt ./readable.txt

# upload below /root: fails naming permission denied (source path)
scp ./a-copy.txt ubuntu@<host>:/root/uploaded.txt
# dest open "/root/uploaded.txt": Permission denied
# failed to upload file ./a-copy.txt to /root/uploaded.txt
```

Working catalog (login account may reach the path):
`/home/ubuntu/readable.txt` and any readable path in the machine's own home,
and a missing path in a readable folder still says `No such file or directory`.
Failing catalog (login account may not enter `/root`):
an existing file below `/root` and a missing file below `/root` both print `scp: <path>: No such file or directory`;
an upload below `/root` prints `Permission denied` from the SFTP open.

On the same class of machine on 2026-12-25,
the branch's own `mvm` showed the
mended calls in the log:

```text
# old plain pull of an existing file below /root
mvm: pulling /root/mvm-real-test/payload.bin from <the machine> failed: scp exited 1: scp: /root/mvm-real-test/payload.bin: No such file or directory (machine <the machine>)
# old plain push below /root
mvm: pushing <host file> into <the machine> at /root/mvm-real-test/old-push.bin failed: scp exited 1: scp: dest open "/root/mvm-real-test/old-push.bin": Permission denied
scp: failed to upload file <host file> to /root/mvm-real-test/old-push.bin (machine <the machine>)
# new plain push and pull below /root
pushed <host file> -> /root/mvm-real-test/payload.bin in VM <the machine>
pulled /root/mvm-real-test/payload.bin -> <host file> from VM <the machine>
```

The host file and the copy pulled back had equal SHA-256 sums.
The machine was destroyed after that check.

The workaround in `mvm` was checked on the same class of machine:
root stages a copy in a folder of the login account for `scp` to fetch,
or root reads base64 over SSH;
`mvm` pushes by staging into the account's folder for root to install,
or streams base64 to root.
Its stand-in controls are in
`package/mvm/cli/src/backend/gcloud/a-run-commit-pull-brings-back-a-file-only-root-may-read.unit.test.ts`
and
`package/mvm/cli/src/backend/gcloud/a-gcloud-pull-and-push-of-a-file-only-root-may-read.unit.test.ts`;
they are stand-ins,
not captures of OpenSSH.

## Verified workarounds

- Read or write the file as root over SSH in the command itself,
  for example `sudo --non-interactive -- base64 --wrap=0 -- /root/a.txt`,
  and decode on the host.
  Tradeoff:
  the whole file is held as one base64 text,
  so V8's string bound ends this around 400 MB.
- Root copies the file into a folder of the login account (mode `0600` and owned by that account),
  `scp` fetches that copy as the login account,
  and root removes the folder.
  Tradeoff:
  two commands and a temporary copy on the machine's disk;
  a failed removal leaves the copy.
- For a push below `/root`,
  the login account creates a staging folder,
  `scp` puts the file in it,
  and root installs it at the target.
  Tradeoff:
  the same extra connection and staging folder,
  and the target mode comes from the host file.
- None of these changes OpenSSH;
  each is a workaround in the caller.

## What does not work

- Running `scp` as the login account against `/root/...` and retrying:
  the refusal is a folder permission,
  so every retry repeats it.
- `scp -O` (legacy SCP) on a stock Ubuntu machine:
  legacy SCP runs the remote `scp -f`/`-t` as the same login account and still cannot enter `/root`;
  it changes which text is printed,
  not whether the folder is reachable.
- Reading `scp`'s `No such file or directory` as proof the file is absent:
  in SFTP download mode that text stands for every stat failure,
  including `EACCES`.
- Moving the transfer to `/tmp` only:
  `/tmp` is a different path;
  the named path below `/root` is still the one the caller wants.

## Upstream filing decision

Nothing was filed,
and nothing is recommended to be filed.
Checked on 2026-12-25:

- The source shows this is deliberate error reporting in `scp.c:1589` (`strerror(ENOENT)` for any `sftp_stat` failure),
  with the real SFTP status sent to debug.
- `openssh/openssh-portable` issue and pull-request searches for the symptom and symbols
  (`scp No such file or directory permission denied`,
  `scp sftp_glob`) returned no matching report in open or closed issues or pull requests.

[sftp-server]: https://github.com/openssh/openssh-portable/blob/8241b9c0529228b4b86d88b1a6076fb9f97e4a99/sftp-server.c#L221-L252
[sftp-client-quiet-stat]: https://github.com/openssh/openssh-portable/blob/8241b9c0529228b4b86d88b1a6076fb9f97e4a99/sftp-client.c#L371-L374
[scp-sink-sftp]: https://github.com/openssh/openssh-portable/blob/8241b9c0529228b4b86d88b1a6076fb9f97e4a99/scp.c#L1581-L1592
[sftp-client-open]: https://github.com/openssh/openssh-portable/blob/8241b9c0529228b4b86d88b1a6076fb9f97e4a99/sftp-client.c#L327-L332
- No `.out-of-scope/` entry names OpenSSH.
- The caller-side workaround is enough for mvm's use;
  the reporter would need to propose the message change and carry the risk of filing publicly,
  which this round does not do.
