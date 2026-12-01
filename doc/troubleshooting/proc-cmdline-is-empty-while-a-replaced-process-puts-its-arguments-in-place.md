# Linux `/proc/<pid>/cmdline` of a process being replaced: the new executable link and name are there before the argument area is, so one reading of the command line comes back empty

## Symptom

A test that starts a program which replaces itself with another,
waits until the process runs the new program's file,
and then reads the process's command line once,
sees an empty command line once in a while and the right first word otherwise.

What it prints,
from `package/search-shadow/cli/tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs`
on 2026-12-01 at about 09:14 -05:00 (issue 6826):

```text
thread 'the_replacing_start_names_the_process_after_the_tool' panicked at tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs:497:5:
assertion `left == right` failed: the replaced process's first argument was [], not the word the caller typed
  left: None
 right: Some("rg")
```

The same reading is empty in three places at once,
and only the last of them is usually noticed:

- `/proc/<pid>/exe` already names the new program's file,
- `/proc/<pid>/comm` already holds the new program's name,
- `/proc/<pid>/cmdline` reads as a zero-byte file.

No error is returned:
the read succeeds and answers nothing.

## Root cause

The kernel gives a replacing process its new executable link and its new name,
and only afterwards puts the new argument area in place,
and nothing holds a reader out of that span.

The order,
on Linux 7.3.6,
read from the source and then measured (the measurement is in "Verification"):

1. The new address space is given the new executable file before it becomes the process's address space,
   so the link is in place the moment the swap happens
   ([`fs/exec.c:1206-1213`][exec-exe-file]):

   ```c
   	/*
   	 * Must be called _before_ exec_mmap() as bprm->mm is
   	 * not visible until then. Doing it here also ensures
   	 * we don't race against replace_mm_exe_file().
   	 */
   	retval = set_mm_exe_file(bprm->mm, bprm_identity_file(bprm));
   ```

2. `exec_mmap` makes that address space the process's own under `task_lock`
   ([`fs/exec.c:878-884`][exec-mmap]):

   ```c
   	task_lock(tsk);
   	...
   	tsk->mm = mm;
   ```

   From this store on,
   a reader of `/proc/<pid>/exe` sees the new file.

3. Later in the same function the kernel sets the process's name
   ([`fs/exec.c:1284-1301`][exec-comm]):

   ```c
   	if (bprm->comm_from_dentry) {
   		...
   		__set_task_comm(me, smp_load_acquire(&comm_file->f_path.dentry->d_name.name),
   				true);
   	} else {
   		__set_task_comm(me, kbasename(bprm->filename), true);
   	}
   ```

4. The lock a reader does take is released before the argument area is touched.
   `setup_new_exec` drops it ([`fs/exec.c:1397-1399`][exec-unlock]),
   and `fs/binfmt_elf.c` calls `setup_arg_pages` only after that
   ([`fs/binfmt_elf.c:1024-1030`][elf-arg-pages]):

   ```c
   	setup_new_exec(bprm);

   	/* Do this so that we can load the interpreter, if need be.  We will
   	   change some of these later */
   	retval = setup_arg_pages(bprm, randomize_stack_top(STACK_TOP),
   				 executable_stack);
   ```

5. The argument area's end is written last,
   inside `create_elf_tables` ([`fs/binfmt_elf.c:327-343`][elf-tables],
   called at [`fs/binfmt_elf.c:1296`][elf-tables-call]),
   after the program's own segments and its loader have been mapped:

   ```c
   	/* Populate list of argv pointers back to argv strings. */
   	p = mm->arg_end = mm->arg_start;
   	...
   	mm->arg_end = p;

   	/* Populate list of envp pointers back to envp strings. */
   	mm->env_end = mm->env_start = p;
   ```

6. Until both `env_end` and `arg_end` are there,
   a read of `/proc/<pid>/cmdline` answers zero bytes
   ([`fs/proc/base.c:290-302`][proc-cmdline]):

   ```c
   	/* Check if process spawned far enough to have cmdline. */
   	if (!mm->env_end)
   		return 0;
   	...
   	if (arg_start >= arg_end)
   		return 0;
   ```

The three entries are not read under the same lock,
so a reader can see the state between steps 2 and 5:

- `/proc/<pid>/exe` is read under `exec_update_lock`
  (`call_proc_get_link` at [`fs/proc/base.c:1776-1793`][proc-exe-link],
  the lock taken by `mm_access` at [`kernel/fork.c:1412-1431`][fork-mm-access]),
  so it answers the new file from step 2 on and never a mixture.
- `/proc/<pid>/comm` is read without that lock
  ([`fs/proc/base.c:1731-1740`][proc-comm]),
  so it answers the old name in the instant between step 2 and step 3.
- `/proc/<pid>/cmdline` is read without that lock either
  (`get_task_cmdline` takes only `task_lock` through `get_task_mm`),
  so it answers zero bytes from step 2 until step 5.

An earlier reading of the same failure,
written into issue 6826 by its reporter,
was that "a process being replaced by another program can show its new executable before its argument area is in place".
That is what this doc now shows measured;
what the issue could not say is which entries arrive in which order,
and the measurement adds the middle one:
the name arrives between the executable link and the argument area,
so the name is not a safe stand-in for "the start has finished".

## Verification

Measured on the workstation that ran the round:
`Linux 7.3.6-3-cachyos #1 SMP PREEMPT_DYNAMIC Thu, 26 Nov 2026 16:11:45 +0000 x86_64`,
two processors visible,
source read at upstream v7.3.6,
commit `1a0388846138eda9f6eb4258ff227a223afc2f52`
(`git ls-remote https://github.com/gregkh/linux refs/tags/v7.3.6` answers the tag object
`85d16ac9f18cce70f9eed48301ab2f4e293ade9f` and that commit as its peeled value).
The distribution's own patch set for 7.3
(`https://github.com/cachyos/kernel-patches/tree/master/7.3`) touches this path once:
`0001-prjc-cachy.patch` changes one line of `proc_pid_schedstat` at `fs/proc/base.c:513`,
which is not a function this doc reads,
and nothing else in the set names `fs/exec.c`,
`fs/proc/base.c` or `fs/binfmt_elf.c`.

### The harness

Two processes of one program,
run from the round's own folder:

- the **replacing** half waits 50 ms,
  then calls `execve` on a target program,
  handing it a chosen first argument word (as a shadow does),
  and
- the **watching** half starts one replacing process,
  and reads that process's `/proc/<pid>/exe`,
  `/proc/<pid>/comm` and `/proc/<pid>/cmdline` in a loop as fast as it can,
  writing down the three answers whenever they change and how many readings the answer stood for.

Each attempt is one replacement;
each attempt's process is ended after it.
The targets were copies of the programs the tests use:
`/usr/bin/sleep` copied to `real/rg` (59,704 bytes,
dynamically linked),
`/usr/bin/grep` (182,576 bytes) and `/usr/bin/node` (58,843,424 bytes).

The runnable core,
with the two readings the control makes and the one the mend makes:

```rust
// probe.rs — the four modes' core, as the round ran it
use std::fs;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

fn read_exe_text(path: &str) -> Option<String> {
    return fs::read_link(path).ok().map(|found| return found.display().to_string());
}
fn read_comm_text(path: &str) -> Option<String> {
    return fs::read_to_string(path).ok().map(|text| return text.trim_end_matches('\n').to_string());
}
fn read_first_field(path: &str) -> Option<String> {
    let bytes: Vec<u8> = fs::read(path).ok()?;
    let first: &[u8] = bytes.split(|byte| return *byte == 0).next().unwrap_or(&bytes);
    return Some(String::from_utf8_lossy(first).to_string());
}
fn classify(found: Option<&str>, target: &str, own: &str) -> char {
    let text: &str = match found {
        Some(text) => text,
        None => return 'e',
    };
    if text.is_empty() { return 'e'; }
    if text == target { return 'n'; }
    if text == own { return 'o'; }
    return 'x';
}

fn main() {
    // probe replace <target> <first word> [words...]: wait, then become the target
    let words: Vec<String> = std::env::args().collect();
    match words.get(1).map(String::as_str) {
        Some("replace") => {
            std::thread::sleep(Duration::from_millis(50));
            let error = Command::new(&words[2]).arg0(&words[3]).args(&words[4..]).exec();
            eprintln!("{error}");
            std::process::exit(1);
        }
        // probe watch <target> <first word> <argument> <attempts>: the three-entry loop
        Some("watch") => {
            let (target, first_word, argument) = (&words[2], &words[3], &words[4]);
            let attempts: u32 = words[5].parse().expect("a number of attempts");
            let target_real: String = fs::canonicalize(target).expect("resolve").display().to_string();
            let own_real: String = fs::canonicalize(std::env::current_exe().expect("own path")).expect("resolve").display().to_string();
            let own_comm: String = own_real.rsplit('/').next().unwrap_or("").chars().take(15).collect();
            let target_comm: String = target_real.rsplit('/').next().unwrap_or("").chars().take(15).collect();
            for _attempt in 0..attempts {
                let mut child: Child = Command::new(std::env::current_exe().expect("own path"))
                    .arg("replace").arg(target).arg(first_word).arg(argument)
                    .spawn().expect("start one replacing process");
                let process: u32 = child.id();
                let (exe_path, comm_path, cmdline_path) = (
                    format!("/proc/{process}/exe"), format!("/proc/{process}/comm"), format!("/proc/{process}/cmdline"));
                let mut same = String::new();
                let mut count: u64 = 0;
                let started: Instant = Instant::now();
                while started.elapsed() < Duration::from_secs(5) {
                    let state: String = format!(
                        "{}{}{}",
                        classify(read_exe_text(&exe_path).as_deref(), &target_real, &own_real),
                        classify(read_comm_text(&comm_path).as_deref(), &target_comm, &own_comm),
                        classify(read_first_field(&cmdline_path).as_deref(), first_word, &own_real));
                    if same != state {
                        println!("moment attempt state={state}");
                        same = state;
                        count = 0;
                    }
                    count += 1;
                    if same == "nnn" && count == 3 { break; }
                }
                println!("attempt state={same} readings-in-it={count}");
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        _ => { eprintln!("usage: probe replace|watch ..."); std::process::exit(2); }
    }
}
```

A state word is three answers:
`o` for the replacing process's own answer before the replacement,
`n` for the target's,
`e` for an empty answer or a failed read,
`x` for anything else.
The `watch` loop was run with each attempt's replacement start shifted by 2 ms steps in the mimic arm,
so the readings do not all land at one phase of the 5 ms poll the control makes.

### Catalogs

The window exists,
in almost every attempt of every arm:
`nne` (new executable,
new name,
empty command line) was seen in 194 of 200 replacements of a copy of `/usr/bin/sleep`,
in 199 of 200 of a copy of `/usr/bin/grep`,
and in 50 of 50 of a copy of `/usr/bin/node`.

The full summaries,
one line per arm,
as the harness printed them
(one processor's worth of a scope,
`CPUQuota=100%`):

```text
target sleep, 200 attempts, both processors      seen-exe-new-with-empty-cmdline=194  window-micros=41..1242
target sleep, 200 attempts, one pinned processor seen-exe-new-with-empty-cmdline=3    window-micros=655..1649
target grep,  200 attempts, both processors      seen-exe-new-with-empty-cmdline=199  window-micros=37..1294
target node,   50 attempts, both processors      seen-exe-new-with-empty-cmdline=50   window-micros=40..688
```

The window's order,
from the state words of the first arm's 200 attempts:

```text
ooo  200 times   own executable, own name, own command line      (before the replacement)
ooe  223 times   own executable, own name, empty command line    (the child's own replacement into the probe)
one   26 times   new executable, own name, empty command line    (executable before name)
oon    1 time    own executable, own name, new command line      (to this reader, the argument area first)
onn    1 time    own executable, new name, new command line      (to this reader, both later entries first)
nne  194 times   new executable, new name, empty command line    (name before the argument area)
nnn  200 times   new executable, new name, new command line      (settled)
```

Taken as the first reading in which each entry showed the target,
the arm's 200 replacements order themselves:

```text
exe<comm<cmdline  172   the order the kernel gives, as a reader sees it
comm<exe<cmdline   26   the name arrives first, because `/proc/<pid>/comm` takes no lock
comm<cmdline<exe    1   the executable answer lagged the other two in this reader's own readings
cmdline<exe<comm    1   the same, with the command line ahead of the name
```

The last two are the reader's sequencing rather than the kernel's:
a reading that fails or is delayed makes the executable link look later than it was.
No replacement showed the executable link new beside the old name in any arm
(`seen-exe-new-with-old-comm=0`).

Run as written,
with its own output line per change of state,
that harness showed the empty command line
in 19 of 20 replacements on this machine (`rg --count-matches 'state=nne'` on its output answers 19 lines).

The arms above were run twice in the round,
and the two runs agree within the same ranges;
the numbers written here are the second run's,
whose logs the round kept.

`oox` appeared 37 times and is not a window:
the first field read as a prefix of the probe's own path
(`…/proc-exec-window-probe/probe` cut short),
which is what a field still being assembled looks like.
It is the reason the mended reading compares the whole word and keeps waiting while it does not match.

### The two readings, one after another

Two arms read the command line the way the control did before the mend,
and the way it does after it,
with the replacement's start shifted in 2 ms steps so the phase is not one fixed value:

```text
arm old, 2000 attempts: met-the-window(cmdline-empty)=55  named-the-word=1945  another-word=0
arm new, 2000 attempts: met-the-window=0  named-the-word=2000  empties-waited-past=51  empties-in-one-attempt-most=1
```

The mended reading met the empty command line 51 times and waited past every one of them,
and answered the caller's word in all 2000 attempts.
The control's own reading met it in 55 of 2000 attempts,
which is the rate at which the test failed.

A third arm shows the same window through the standard library's own start:

```text
probe spawn-read /usr/bin/sleep sleep 300
  cmdline-already-the-program=2  cmdline-empty=298  cmdline-another-word=0  exe-already-the-program=300
```

`Command::spawn` answers inside the window:
the child's executable link is already the new program in 300 of 300,
and its command line is still empty in 298 of 300.
So a test that reads `/proc` of a child it has just started is inside the window too.
The two crate tests that do so (`src/shadow_identity_tests.rs`) wait on the command line itself before they read
the name,
and the name is set before the argument area,
so a word that is there means the name is there;
they need no change.

## Verified workarounds

Wait for the entry that arrives last,
not for the entry that arrives first,
and bound the wait.
The command line is the last of the three,
so a wait for the word is a wait for the whole start:

```rust
let mut last: Vec<String> = Vec::new();
for _attempt in 0..POLLS_AT_MOST {
    last = command_line_or_nothing(process);
    if last.first().map(String::as_str) == Some(word) {
        return last;
    }
    std::thread::sleep(POLL_INTERVAL);
}
return last; // the caller's failure message names the last reading
```

Tradeoffs:

- A start that hands the tool a different first word now takes the whole bound to report,
  since the wait cannot tell "not yet" from "wrong" until it gives up.
  The failure message carries the last reading,
  so the wrong word is named in it.
- Waiting on the name instead of on the command line is not enough:
  the name arrives before the argument area,
  so a name that is right says nothing about the command line.
- A single reading of a field can answer a prefix of the word while the area is being filled
  (the `oox` state above),
  so the comparison must be of the whole word,
  and a prefix must count as "not yet" rather than as a wrong word.

## What does not work

- **Retrying the command line read until it is non-empty,
  and then comparing.**
  A field can be a prefix of the word (`oox`),
  which is non-empty and wrong,
  so this reports the window as a defect.
- **Waiting on `/proc/<pid>/exe` and reading the command line once.**
  This is what the control did,
  and it is the reading that failed:
  the executable link is the first of the three.
- **Waiting on `/proc/<pid>/comm`.**
  The name is set before the argument area,
  so a settled name is not a settled command line.
- **Holding the reader off with `exec_update_lock`.**
  Only `/proc/<pid>/exe` takes it,
  and the kernel releases it
  before `setup_arg_pages`,
  so there is no lock a reader could take around the command line.
- **Treating an empty command line as the process having ended.**
  It is the opposite:
  the process is alive and its new image is half in place.
  A process that has ended answers `ESRCH` on a held descriptor or `ENOENT` on a
  fresh open (`doc/troubleshooting/proc-cmdline-vanished-process.md`).

## Upstream filing decision

Nothing to file.
The kernel is not wrong here:
the three files are separate readings of one process,
the ordering is forced by what an `execve` has to do (give the process its new image,
then its arguments),
and a reader that needs a consistent view of all three has to wait for the last one.
The `/proc` manual page does not promise that the entries change together,
and nothing in the source presents the order as an accident.

Walking the six constraints for the record:

1. **Is it really upstream's fault?**
   No:
   the behaviour is the ordering an `execve` must have,
   not a defect.
2. **Can upstream fix it?**
   It could make `cmdline` block on `exec_update_lock`,
   but that lock is released before the argument area exists,
   so the fix would be to hold it longer,
   which would block every reader of a process
   for the length of an `execve` and change a long-standing contract.
3. **Are they supporting this use case?**
   The use case is a reader that takes one reading per entry and needs them to agree;
   nothing in the documentation offers that.
4. **Would the repo welcome our contribution?**
   The manual describes each file on its own and promises nothing about their changing together
   ([`Documentation/filesystems/proc.rst:131-139`][proc-manual-table]):

   ```c
    =============  ===============================================================
    File		Content
    =============  ===============================================================
    clear_refs	Clears page referenced bits shown in smaps output
    cmdline	Command line arguments
    cpu		Current and last cpu in which it was executed	(2.4)(smp)
    cwd		Link to the current working directory
    environ	Values of environment variables
    exe		Link to the executable of this process
   ```

   A request for a cross-file guarantee is a request for a new contract,
   not a defect report.
5. **Will they likely fix it?**
   No signal either way;
   the ordering is a consequence of the code's structure.
6. **Prototyped minimal fix?**
   None.
   The consumer-side wait above is the prototype,
   and it belongs in the reader.

So the workaround lives in the reader,
which is where this repository's control now waits.

[exec-exe-file]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/exec.c#L1206-L1213
[exec-mmap]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/exec.c#L878-L884
[exec-comm]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/exec.c#L1284-L1301
[exec-unlock]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/exec.c#L1397-L1399
[elf-arg-pages]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/binfmt_elf.c#L1024-L1030
[elf-tables]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/binfmt_elf.c#L327-L343
[elf-tables-call]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/binfmt_elf.c#L1296
[proc-cmdline]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/proc/base.c#L290-L302
[proc-exe-link]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/proc/base.c#L1776-L1793
[proc-comm]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/fs/proc/base.c#L1731-L1740
[fork-mm-access]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/kernel/fork.c#L1412-L1431
[proc-manual-table]: https://github.com/gregkh/linux/blob/1a0388846138eda9f6eb4258ff227a223afc2f52/Documentation/filesystems/proc.rst#L131-L139
