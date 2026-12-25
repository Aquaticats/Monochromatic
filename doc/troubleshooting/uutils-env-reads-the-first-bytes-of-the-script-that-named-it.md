# uutils coreutils 0.10.0 to 0.13.0: `env` named on a script's first line opens that script and reads two bytes

Under `#!/usr/bin/env node`,
where `env` is the one of [uutils coreutils](https://github.com/uutils/coreutils),
the script is opened and two bytes of it are read before the program the line names starts.
A test that counts file work sees one open and two bytes more than on a system with GNU `env`.

## Symptom

The stop hook's disk work test passed on CachyOS,
whose `/usr/bin/env` is GNU coreutils 9.12,
and failed on a GitHub `ubuntu-latest` runner (`ubuntu-26.04`) with:

```text
# failure message of the test, paths shortened
<repo>/package/claude-code-plugin/stop-reminder/bundle/node/index.mjs: opens 2, at most 1 needed
<repo>/package/claude-code-plugin/stop-reminder/bundle/node/index.mjs: bytesRead 159720, at most 159718 needed
```

The first reading was that the shell or Node read the script twice.
A trace on the runner disproved both:
the extra open comes from the process that ran the script,
after its `execve` of the script and before its `execve` of `node`,
which is `env`.

```text
# strace of one hook run on the runner (workflow run 51729799561), paths shortened
4469  execve("<repo>/package/claude-code-plugin/stop-reminder/bundle/node/index.mjs", [...], ...) = 0
4469  openat(..., "<repo>/.../bundle/node/index.mjs", O_RDONLY|O_CLOEXEC) = 3<...>
4469  read(3<<repo>/.../bundle/node/index.mjs>, "#!", 2) = 2
4469  close(3<<repo>/.../bundle/node/index.mjs>) = 0
4469  execve("<fixture>/programs/node", ["node", "<repo>/.../bundle/node/index.mjs"], ...) = 0
```

## Root cause

The uutils programs are one binary that works out which program it is from the name it was started by.
Up to 0.13.0 it compared the kernel's name of the executed file (`AT_EXECFN`) with `argv[0]`,
and when the two differed it opened the executed file to see whether it is a script,
in [`src/common/validation.rs` lines 99 to 119 at 0.10.0][sniff]:

```rust
// src/common/validation.rs, uutils coreutils 28b6856d7b215bf844b4223589cb54ade84f5223 (0.10.0)
let execfn = rustix::param::linux_execfn();
let execfn_bytes = execfn.to_bytes();
let exec_path = Path::new(OsStr::from_bytes(execfn_bytes));
let argv0 = args.next().unwrap();
let mut shebang_buf = [0u8; 2];
// exec_path is wrong when called from shebang or memfd_create (/proc/self/fd/*)
// argv0 is not full-path when called from PATH
if execfn_bytes.rsplit(|&b| b == b'/').next() == argv0.as_bytes().rsplit(|&b| b == b'/').next()
    || execfn_bytes.starts_with(b"/proc/")
    || (File::open(Path::new(exec_path))
        .and_then(|mut f| f.read_exact(&mut shebang_buf))
        .is_ok()
        && &shebang_buf == b"#!")
```

When a script's first line names `env`,
the kernel runs `env` with `AT_EXECFN` still naming the script and `argv[0]` naming `env`.
The names differ,
the path is not under `/proc/`,
so the script is opened and two bytes are read.

## Verification

Under test:

- `env (uutils coreutils) 0.10.0` on the `ubuntu-26.04` runner image,
  workflow run 51729799561 of 2026-12-25.
- `env (uutils coreutils) 0.13.0`,
  installed as `/usr/bin/uu-env` by the CachyOS package `uutils-coreutils 0.13.0-1`,
  2026-12-25.
- `env (GNU coreutils) 9.12` on CachyOS,
  the control.

Reproduction,
run as written on CachyOS on 2026-12-25 in an empty folder:

```sh
# reproduce-in-an-empty-folder.sh
printf '#!/usr/bin/uu-env true\n' > via-uu-env
printf '#!/usr/bin/env true\n' > via-gnu-env
chmod +x via-uu-env via-gnu-env
strace --follow-forks --decode-fds=path --trace=openat,read ./via-uu-env 2>&1 | grep -- -env
strace --follow-forks --decode-fds=path --trace=openat,read ./via-gnu-env 2>&1 | grep -- -env
```

The first `strace` shows the open of `via-uu-env` and `read(3<...>, "#!", 2) = 2`;
the second shows no line.
On Ubuntu 26.04,
where `/usr/bin/env` is the uutils one,
write `#!/usr/bin/env true` in the first file.

Opens the script:

- a script whose first line names the uutils `env` (0.10.0 and 0.13.0).

Does not:

- a script whose first line names GNU `env`;
- the uutils `env` run by its own name,
  where both names end the same.

## Verified workarounds

### Bound the launch by a control

`package/claude-code-plugin/stop-reminder/src/how-much-disk-a-stop-takes.unit.test.ts`
writes a script that does nothing under the bundle's own first line,
counts starting it,
and allows the bundle the opens and reads that script got,
with as many more bytes.

Tradeoffs:

- each run of the test starts one more counted program;
- the control assumes what `env` reads does not grow with the script,
  which holds for a two-byte look.

Verified on CachyOS with GNU `env` on 2026-12-25 and on the `ubuntu-26.04` runner (workflow run 51731622320).
On CachyOS a second read of the transcript or of the bundle,
planted in the bundle,
still fails the test.

## What does not work

- Allowing the bundle a fixed second open:
  on a system with GNU `env` it would let a second read by the hook itself pass.
- Starting the bundle as `node <bundle>` in the test:
  the count would no longer be of what the plugin's manifest starts.

## Upstream filing decision

Nothing to file:
upstream has removed the read.
Commit [3ccd8f75f43f][removed] of 2026-12-12,
"coreutils:
remove broken argv0 protection (#17335)",
dropped the look at the script,
and `main` at 9abc6e47fadc trusts `argv[0]` without opening anything.
The releases up to 0.13.0 still hold it.

No entry of `.out-of-scope/` names uutils.
`gh search issues` and `gh search prs` for "shebang execfn" in `uutils/coreutils` on 2026-12-25
returned only the closed issue 11703 about argument passing under `qemu`.

The six constraints:

1. Upstream's fault:
   the read was deliberate,
   a guard against `env -a` on hard-linked binaries,
   not a slip.
2. Upstream can fix it:
   it has,
   on `main`.
3. Supported use:
   a script whose first line names `env` is ordinary use.
4. Contribution welcome:
   not checked,
   since there is nothing to send.
5. Likely fix:
   done.
6. Prototype:
   none needed.

Filing would put the poster's account in front of strangers for a change that already exists,
so no draft is kept.

[sniff]: https://github.com/uutils/coreutils/blob/28b6856d7b215bf844b4223589cb54ade84f5223/src/common/validation.rs#L99-L119
[removed]: https://github.com/uutils/coreutils/commit/3ccd8f75f43f
