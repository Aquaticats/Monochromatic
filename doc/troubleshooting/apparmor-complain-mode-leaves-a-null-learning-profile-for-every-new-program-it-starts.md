# AppArmor 4.1.8 on kernel 7.3.6 keeps a `//null-` learning profile per program a complain-mode profile starts

AppArmor's learning mode (a profile with the `complain` flag) creates a child profile named
`<parent>//null-<absolute path of the program>` the first time a task confined by that parent executes a
program path the parent has no matching execute rule for.
The child is itself in complain mode,
holds no rules,
and confines the task that made the exec.
Nothing in the kernel releases it while its parent lives,
so a profile left in complain mode accumulates one per program path,
per nesting level,
until the parent profile or the machine goes away.

This is how learning mode is meant to work,
and the accumulation is what AppArmor's own tools expect:
the `aa-remove-unknown` manual page shows such profiles being removed by name.
The defect recorded here is the second half,
the one AppArmor's own source says should not happen:
the kernel comment says these profiles "are automatically released when not in use"
([policy.c 734 to 736][k-learning-doc]),
and a task that exits leaves its learning profile in place,
held by the list of the profile it hangs under.

## Symptom

On this machine,
`sudo aa-status --json` (read by the coordinating session of 2026-11-29,
home paths masked) reported:

```text
2026-11-29T19:38:35-05:00: 136 loaded profiles whose names hold `//null-`.
2026-11-29T20:07:48-05:00: 228 of 1,209 loaded profiles, every one of the 228 in complain mode.
```

The second reading,
by parent profile and that parent's own mode:

```text
  130  konsole       (parent mode: complain)
   91  pacman        (parent mode: complain)
    2  avahi-browse  (parent mode: complain)
    2  kwin_wayland  (parent mode: complain)
    2  runuser       (parent mode: complain)
    1  dkms          (parent mode: complain)
processes confined by a learning profile now: 0
```

So the profiles outlive the tasks that created them:
the count is 228 with no process running in any of them.
Two of the 228 were named for a program a fork of that session built under
`~/temp/agent/networkmanager-router-solicitation-fails-with-eafnosupport-2026-11-29/`,
both of which were still selectable by name when this record was written,
three hours later.

From a task's side the symptom is a label change that nothing in the program asked for.
Under a complain-mode profile,
a program that execs another program path reads a label like:

```text
avahi-browse//null-/home/<the account's home directory>/temp/agent/.../print-label-a (complain)
```

and the profile editor sees the same name in the audit record of the exec,
`apparmor="ALLOWED" operation="exec" ... target="<parent>//null-<path>"`.
AppArmor's own test data holds that shape
([test-aa-notify.py 74 to 88][a-notify-capture]):

```text
apparmor="ALLOWED" operation="exec" profile="libreoffice-soffice" name="/bin/uname" pid=4097 comm="sh" requested_mask="x" denied_mask="x" fsuid=1001 ouid=0 target="libreoffice-soffice//null-/bin/uname"
```

The third symptom is that an unprivileged account cannot see the growing list at all,
so the only people who notice are those reading it as root:

```text
$ aa-status
You do not have enough privilege to read the profile set.
apparmor module is loaded.
```

That message is `aa-status`'s own,
printed when opening the kernel's profile list fails with `EACCES`
([aa_status.c 174 to 186][a-status-eacces]).

What triggers it,
in one line:
an exec from a task whose profile is in complain mode,
of a file the profile has no execute rule that matches.
Both halves matter.
An exec the profile allows with `ix` inherits the profile and creates nothing;
an exec from an enforce-mode profile that the profile does not allow fails and creates nothing.

## Root cause

The chain,
step by step,
is the kernel's,
read at `CachyOS/linux` commit `79ed98e5e0696bedb8509178ea844aaf9888e27a`,
which is the commit the running kernel was built from
("Versions under test" says how that commit was resolved).
Every line range is a permalink to that commit.

### 1. The exec decision in complain mode makes a profile instead of failing

`profile_transition()` computes the exec permission for the program's path,
and for a complain-mode profile both "no rule matched" and "no exec permission" jump to the same place
([domain.c 744 to 770][k-exec-branch]):

```c
			info = "profile transition not found";
			/* remove MAY_EXEC to audit as failure or complaint */
			perms.allow &= ~MAY_EXEC;
			if (COMPLAIN_MODE(profile)) {
				/* create null profile instead of failing */
				goto create_learning_profile;
			}
			error = -EACCES;
		}
	} else if (COMPLAIN_MODE(profile)) {
create_learning_profile:
		/* no exec permission - learning mode */
		new_profile = aa_new_learning_profile(profile, false, name,
						      GFP_KERNEL);
```

`name` here is the program's path as the kernel resolved it
(`aa_path_name()` in the same function),
which is why the profile's name carries the executed file.

An explicit `aa_change_onexec()` target never reaches that branch,
because the exec path tests the onexec label first ([domain.c 1025 to 1032][k-onexec]):

```c
	/* Test for onexec first as onexec override other x transitions. */
	if (ctx->onexec)
		new = handle_onexec(subj_cred, label, ctx->onexec, ctx->token,
```

That is why `aa-exec --profile=X -- program` confines `program` as `X` and makes nothing:
the transition to `X` is the onexec target,
not a decision inside a complain-mode profile.

### 2. The name is the parent's name, `//null-`, and the program's path

`__aa_new_learning_profile()` builds the name from the parent profile and the exec's pathname
([policy.c 752 to 768][k-name]):

```c
	if (base) {
		name_sz = strlen(parent->base.hname) + 8 + strlen(base);
		name = kmalloc(name_sz, gfp);
		if (name) {
			snprintf(name, name_sz, "%s//null-%s",
				 parent->base.hname, base);
			goto name;
		}
```

and looks the name up before allocating,
so one parent and one program path give one profile
([policy.c 770 to 790][k-dedup]):

```c
name:
	/* lookup to see if this is a dup creation */
	bname = basename(name);
	profile = aa_find_child(parent, bname);
	if (profile)
		goto out;
```

The `parent//null-` prefix is AppArmor's documented marker for a learning profile;
the project's profile specification lists `null-` as "reserved for the special dynamically created learning profiles",
with `null-/usr/bin/firefox` as its example ([AppArmor profile specification, special prefixes][a-spec]).

### 3. The new profile mediates nothing and allows everything, logging each access

The profile is created by `aa_alloc_null()`,
which flags it as a null profile and points its file and policy
rulesets at the shared `nullpdb` ([policy.c 692 to 708][k-alloc-null]):

```c
	profile->label.flags |= FLAG_NULL;
	profile->attach.xmatch = aa_get_pdb(nullpdb);
	rules = profile->label.rules[0];
	rules->file = aa_get_pdb(nullpdb);
	rules->policy = aa_get_pdb(nullpdb);
```

`nullpdb` is one policy database for the whole kernel,
built from `nulldfa.in` at module start
([lsm.c 2519 to 2556][k-nullpdb]),
so a learning profile costs no per-profile DFA,
but it also matches no rule:
every file,
network,
mount and capability access is a denial.

The profile's mode is set to complain immediately after allocation
([policy.c 780][k-mode]),
and complain mode turns each of those denials into "allowed,
audit it" ([lib.c 364 to 371][k-complain-perms]):

```c
	else if (COMPLAIN_MODE(profile))
		perms->complain |= ~(perms->allow | perms->deny);
```

The audit type follows from that mask ([audit.c 143 to 151][k-audit-type]):

```c
	else if (denied == (denied & perms->complain))
		return AUDIT_APPARMOR_ALLOWED;
```

So the task is confined by a profile that permits nothing and denies nothing,
and every access it makes is written to the audit log as `ALLOWED` under the `//null-` name.
The task's own label carries that name and the mode,
because `/proc/<pid>/attr/current` prints `<name> (<mode>)`
([label.c 1563 to 1571][k-label-mode]):

```c
		return snprintf(str, size, "%s (%s)", profile->base.hname,
				modestr);
```

### 4. Nothing releases it while the parent lives

The constructor's own comment says the opposite of what its body does
([policy.c 734 to 736][k-learning-doc]):

```c
 * null profiles are added to the profile list but the list does not
 * hold a count on them so that they are automatically released when
 * not in use.
```

The list does hold a count:
`__add_profile()` takes a reference for the list before it inserts the label
([policy.c 147 to 172][k-add-profile]):

```c
	list_add_rcu(&profile->base.list, list);
	/* get list reference */
	aa_get_profile(profile);
	l = aa_label_insert(&profile->ns->labels, &profile->label);
```

Nothing else in the tree frees a `FLAG_NULL` profile:
the flag is set in one place
([policy.c 703][k-alloc-null]),
read in one place to keep unattached null profiles out of attach matching
([domain.c 411][k-attach-skip]),
and declared in one place;
`aa_free_profile()` has no case for it.
The list reference is dropped only where a profile is removed from the list,
which is `__remove_profile()` ([policy.c 193 to 250][k-remove-profile]),
reached from profile removal and from parent removal,
never from the last task leaving.

That is the defect:
the documented release never happens,
so a learning profile lives as long as its parent.

### 5. What a removal takes with it, and what a replace keeps

Removing the parent takes every `//null-` child:
`__remove_profile()` walks the child list depth first and
unlinks each entry before unlinking the parent itself ([policy.c 193 to 250][k-remove-profile]).
The kernel's removal entry point looks the name up and calls it
([policy.c 1486 to 1545][k-remove-entry]):

```c
		profile = aa_get_profile(__lookup_profile(&ns->base, name));
		if (!profile) {
			error = -ENOENT;
			info = "profile does not exist";
			goto fail_ns_lock;
		}
		name = profile->base.hname;
		__aa_bump_ns_revision(ns);
		__remove_profile(profile);
```

`__lookup_profile()` accepts the fully qualified name,
so a single `//null-` profile can be removed on its own by writing its name,
which is what the userspace tools do.
Replacing a profile is a different operation,
and it keeps the children:
`__replace_profile()` moves every child of the old profile that the new one does not
define over to the new profile ([policy.c 1066 to 1096][k-replace-profile]):

```c
			/* inherit @child and its children */
			/* TODO: update hname of inherited children */
			/* list refcount transferred to @new */
			p = aa_deref_parent(child);
			rcu_assign_pointer(child->parent, aa_get_profile(new));
			list_add_rcu(&child->base.list, &new->base.profiles);
```

So a profile that goes from complain to enforce by being reloaded keeps every learning profile it collected,
and those children stay in complain mode.

### 6. Why the count grows the way it does

One parent,
one program path,
one profile:
the name is the key,
so a second exec of the same path reuses the first profile,
and a new path adds one.
Execs made from inside a learning profile nest,
because the learning profile is a profile like any other and its own exec decisions are complain-mode decisions:

```text
avahi-browse//null-<path of print-label-a>//null-<path of print-label-b>
```

The count therefore rises by the number of distinct program paths executed by tasks in complain-mode profiles,
plus one more per nesting level under a fresh path.

## Verification

### Versions under test

- Kernel `7.3.6-3-cachyos`,
  `uname --version` line "#1 SMP PREEMPT_DYNAMIC Thu,
  26 Nov 2026 16:11:45 +0000",
  built by `clang version 23.1.5`.
  The source read is `CachyOS/linux` tag `cachyos-7.3.6-3`,
  whose annotated tag object is `c9526bcd1862a01a9907d0e716e383f045033171`
  and whose commit is `79ed98e5e0696bedb8509178ea844aaf9888e27a`;
  that commit is dated 2026-11-26T05:53:54Z,
  the same day as the kernel's build stamp,
  and every kernel citation in this record is pinned to it.
- `apparmor 4.1.8-2.1` from the distribution,
  whose userland source is read at the `apparmor/apparmor` tag `v4.1.8`,
  tag object `9633be7e668728194691f8cfc0509acf1380f38d`,
  commit `f0dec5aaa1e2427849b1759a79c6b3c83d719262` (`git log --format=%cI -1` reads `2026-08-17T05:37:18-07:00`).
- The machine's profile set comes from the local AppArmor rollout recorded in
  [the AppArmor enforcement record](cachyos-apparmor-enforcement-workload-tuning.md),
  which leaves many profiles in complain mode while they are tuned.

### Harness

The kernel's profile list needs root,
and this round used no `sudo`.
Two things need no privilege:
a process reads its own label from `/proc/self/attr/current`,
and an unconfined process enters an existing profile with `aa-exec --profile=<name>`.
Both are enough to watch a learning profile appear,
and to prove later that it is still there.

The program the harness starts prints its own label and then execs the next path it is given,
so one binary covers "start a program and print its label" and "start a second program from inside the first":

```c
static void print_label(void)
{
	FILE *file = fopen("/proc/self/attr/current", "r");
	char buffer[4096];
	size_t length;

	if (!file) {
		fprintf(stderr, "harness: cannot open /proc/self/attr/current: %s\n",
			strerror(errno));
		exit(2);
	}

	length = fread(buffer, 1, sizeof buffer - 1, file);
	buffer[length] = '\0';
	fclose(file);

	printf("harness: pid=%ld label=%s", (long) getpid(), buffer);
	if (length == 0 || buffer[length - 1] != '\n')
		putchar('\n');
	fflush(stdout);
}

int main(int argc, char **argv)
{
	print_label();

	if (argc > 1) {
		execv(argv[1], &argv[1]);
		fprintf(stderr, "harness: exec of %s failed: %s\n", argv[1],
			strerror(errno));
		return 3;
	}

	return 0;
}
```

Build it twice,
at two paths,
so that a profile name has two program paths to distinguish:

```sh
cc -O0 --output ~/temp/agent/<this round's scratch>/harness/print-label-a print-label.c
cp ~/temp/agent/<this round's scratch>/harness/print-label-a \
   ~/temp/agent/<this round's scratch>/harness/print-label-b
```

`avahi-browse` was chosen as the complain-mode parent because the earlier session's fork had already left two
profiles under it,
so this round's additions sit in an existing pile rather than a new one,
and because it is one of the six parents the session's root read found in complain mode.
Every harness command was run as `systemd-run --user --scope --slice=agent-work.slice` with `CPUQuota`,
`MemoryMax`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

### What works

Each command and its output in section `What works` is copied from the round's transcript,
with the round's scratch folder written as `...`,
the home directory written as `/home/<home>` where the kernel's name holds it,
and nothing else changed.
Entering a complain-mode profile with `aa-exec` confines the program,
and creates nothing,
because the transition is the onexec target:

```text
$ aa-exec --profile=avahi-browse -- .../harness/print-label-a
harness: pid=2688276 label=avahi-browse (complain)
```

An exec of a program path the profile has no rule for,
made from inside it,
creates the learning profile and puts the task in it:

```text
$ aa-exec --profile=avahi-browse -- .../harness/print-label-a .../harness/print-label-b
harness: pid=2697381 label=avahi-browse (complain)
harness: pid=2697381 label=avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-b (complain)
```

An exec made from inside a learning profile nests one level deeper,
and a second exec of the same path under the same parent reuses the profile it already has:

```text
$ aa-exec --profile=avahi-browse -- .../harness/print-label-a .../harness/print-label-a .../harness/print-label-b
harness: pid=2721231 label=avahi-browse (complain)
harness: pid=2721231 label=avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a (complain)
harness: pid=2721231 label=avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a//null-/home/<home>/temp/agent/.../harness/print-label-b (complain)
```

Every one of those profiles is still in the kernel after the task that made it has exited.
Selecting a profile by name with `aa-exec` is the existence test:
an unconfined task may enter any loaded profile,
and `aa-exec` answers `profile '...' does not exist` when the name is not there.

```text
$ aa-exec --profile='avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a' -- .../harness/print-label-a
harness: pid=2724285 label=avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a (complain)

$ aa-exec --profile='avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-b' -- .../harness/print-label-a
harness: pid=2724292 label=avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-b (complain)

$ aa-exec --profile='avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a//null-/home/<home>/temp/agent/.../harness/print-label-b' -- .../harness/print-label-a
harness: pid=2724295 label=avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a//null-/home/<home>/temp/agent/.../harness/print-label-b (complain)
```

The same test proves the earlier session's two artifacts are still loaded,
three hours after that session's fork started the program they are named for:

```text
$ aa-exec --profile='avahi-browse//null-/home/<home>/temp/agent/networkmanager-router-solicitation-fails-with-eafnosupport-2026-11-29/libndp-build-patched/utils/ndptool' -- .../harness/print-label-a
harness: pid=2728121 label=avahi-browse//null-/home/<home>/temp/agent/networkmanager-router-solicitation-fails-with-eafnosupport-2026-11-29/libndp-build-patched/utils/ndptool (complain)

$ aa-exec --profile='avahi-browse//null-/home/<home>/temp/agent/networkmanager-router-solicitation-fails-with-eafnosupport-2026-11-29/libndp-build-stock/utils/ndptool' -- .../harness/print-label-a
harness: pid=2728130 label=avahi-browse//null-/home/<home>/temp/agent/networkmanager-router-solicitation-fails-with-eafnosupport-2026-11-29/libndp-build-stock/utils/ndptool (complain)
```

The six parents the session's root read named are all in complain mode,
and `iwd` is too:

```text
$ aa-exec --profile=<parent> -- .../harness/print-label-a
konsole            label=konsole (complain)
pacman             label=pacman (complain)
avahi-browse       label=avahi-browse (complain)
kwin_wayland       label=kwin_wayland (complain)
runuser            label=runuser (complain)
dkms               label=dkms (complain)
iwd                label=iwd (complain)
```

### What fails

The existence test refuses a name that was never created,
which is the control for the existence test in "What works":

```text
$ aa-exec --profile='avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-zzz' -- .../harness/print-label-a
[2724299] aa-exec: ERROR: profile 'avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-zzz' does not exist
```

`aa-status` refuses an unprivileged reader,
and so does the kernel's profile list behind it:

```text
$ aa-status
You do not have enough privilege to read the profile set.
apparmor module is loaded.
```

The audit record cannot be read from an unprivileged account either,
so this round could not watch a learning profile's `ALLOWED` lines:
`/var/log/audit/audit.log` is not readable by the account,
`dmesg` answers "read kernel buffer failed:
Operation not permitted",
and `journalctl` would need the same privilege.

Three profiles that are *not* in complain mode refuse the label read,
which is both the reason this round cannot use them and the way their mode was established:
complain mode allows everything,
so a refusal inside the profile means the profile is not in complain mode.

```text
NetworkManager     harness: cannot open /proc/self/attr/current: Permission denied
systemd-networkd   harness: cannot open /proc/self/attr/current: Permission denied
ip                 harness: cannot open /proc/self/attr/current: Permission denied
```

The `ip` probe was an attempt at an enforce-mode control:
the same two-program harness under a profile that is not in complain mode,
to show what a denied exec does instead.
It stopped at the label read,
no exec was attempted,
and the probe was not repeated,
because entering an enforce-mode profile is not this round's work.

### The learning profiles this round left

The one change this round makes to the machine is these three,
and they stay until a removal or a restart clears them.
`<home>` stands for the account's home directory and `...` for the round's scratch folder,
the way the rest of this record writes them:

```text
avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a
avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-b
avahi-browse//null-/home/<home>/temp/agent/.../harness/print-label-a//null-/home/<home>/temp/agent/.../harness/print-label-b
```

No other run of the harness made one:
entering a profile with `aa-exec` and printing a label makes none,
and the probes in "What fails" only read names that already existed.

### What holding hundreds costs, from the source, and what was not measured

- Each learning profile is one `aa_profile` allocation plus its name string and one entry in the namespace's
  label tree.
  Its file and policy rulesets are pointers to the kernel's single `nullpdb`,
  so a learning profile costs no DFA of its own ([lsm.c 2519 to 2556][k-nullpdb]).
- Each is pinned by a list reference for as long as its parent lives,
  so the memory is not returned
  ([policy.c 147 to 172][k-add-profile]).
- Finding the existing profile for a repeated exec is a linear scan of the parent's child list
  (`aa_find_child()` to `__policy_strn_find()` in `include/lib.h`),
  so a parent with many learning profiles pays that scan on every exec it makes.
- Every access made by a task in a learning profile is audited as `ALLOWED`:
  the log volume is unbounded by design while the task runs,
  and the profile is the reason.
- Not measured here:
  the kernel memory the 228 profiles hold,
  the audit volume they produced,
  and the cost of listing them.
  Each needs root or a log this round could not read,
  and inventing a number from the source would be worse than naming the gap.

## Verified workarounds

None of these were run by this round:
each changes the machine's loaded profiles,
which this round does not do.
Each is read from the source and from the tools that implement it,
and each names what else it touches.

### Remove every profile that no file on disk defines, with `aa-remove-unknown`

`aa-remove-unknown` lists the loaded profiles,
subtracts the names `apparmor_parser -N /etc/apparmor.d` prints,
and writes each remaining name to `/sys/kernel/security/apparmor/.remove`
([aa-remove-unknown 73 to 114][a-remove-unknown]):

```text
    if (match($0, /^libvirt-[0-9a-f\-]+$/) == 0)
      arr[$0] = $0
...
			echo "Removing '${profile}'"
			echo -n "$profile" > "${REMOVE}"
```
The two stretches are elided at the `...`:
the first is the inventory loop that reads the kernel's profile list,
the second the removal loop that writes each name to the kernel.

It removes learning profiles because no file on disk defines them,
and its own manual page uses one as the example ([aa-remove-unknown.pod 28 to 42][a-remove-unknown-pod]):
`Removing 'test//null-/usr/bin/whoami'`.

What it also removes,
and this is the cost:
every loaded profile that `/etc/apparmor.d` does not define,
except names of the form `libvirt-<uuid>`.
So it also takes a container runtime's generated profiles,
a profile a package manager dropped in place without a file,
and profiles a service loaded from a directory that is not `/etc/apparmor.d`.
Those come back when the container,
service or package is started again,
but a machine that relies on one of them running continuously loses it until then.
`-n` prints the list without removing anything,
which is the way to see the blast radius first.

### Remove one parent, which takes all of its learning profiles

Writing the parent's name to `/sys/kernel/security/apparmor/.remove` removes that profile and,
by `__remove_profile()`,
every child under it ([policy.c 193 to 250][k-remove-profile]);
the write hook is the kernel's ([apparmorfs.c 721 to 757][k-remove-hook]).
`apparmor_parser --remove <profile file>` writes the fully qualified name of each profile the file defines
([parser_interface.c 627 to 639][a-parser-remove]),
and the mode tools reach the same path:
`aa-disable` runs the parser with `-R` over the profile file
([tools.py 214 to 222][a-tools-unload]),
so what it removes is the parent and its children,
never one `//null-` name on its own.

What it gives up:
the parent's policy has to be loaded again afterwards,
and until it is,
the programs it confined run unconfined.
For a profile the machine's rollout wants enforced,
the sequence is remove,
then load in enforce mode:
the removal clears the pile,
and the enforced load stops new ones.
Removing only the parent and reloading it in complain mode starts the accumulation again on the next exec.

### Prevent the pile instead: no complain mode, or an `ix` rule for what it starts

A profile that is not in complain mode creates no learning profiles:
an exec it does not allow is denied,
not learned.
That is what this machine's rollout does to a profile when its tuning is done
([the AppArmor enforcement record](cachyos-apparmor-enforcement-workload-tuning.md)).

While a profile has to stay in complain mode,
the profile author can hand it an inherit rule for the programs it starts,
so those execs match and create nothing;
the AppArmor maintainer states both halves of that in a 2023 answer:
the profiles come from "executes an application without matching a rule in the profile",
and "if a rule exists that specifies ix then the application should inherit and not create a null-XXX profile"
([#ubuntu-security log of 2023-08-02][a-irc]).
What it gives up:
an `ix` rule hands the program the parent's privileges,
which is exactly the confinement the profile was being written to take away,
and a profile that also has other execute transitions can conflict with a catch-all `/** ix`.

### Reboot

Loaded profiles,
learning ones included,
are not persisted:
they are loaded from `/etc/apparmor.d` at start.
A reboot clears the pile and,
with the parents enforced,
it does not come back.
What it gives up:
everything a reboot costs,
and the machine comes back with whatever the profiles do then.

## What does not work

- Reloading the parent profile in enforce mode,
  which is this machine's usual way of ending a profile's tuning,
  does not remove its learning profiles.
  `__replace_profile()` inherits every child the new profile does not define and re-points it at the new profile,
  so the pile survives the switch and its members stay in complain mode ([policy.c 1066 to 1096][k-replace-profile]).
  A profile that has been through a complain-mode period needs an explicit removal as well as the reload.
- Waiting for the documented auto-release does not work.
  The comment says these profiles are released when not in use ([policy.c 734 to 736][k-learning-doc]);
  the list holds a reference
  ([policy.c 147 to 172][k-add-profile]);
  and the three profiles this round created were still selectable
  after their tasks had exited.
  That is the defect this record files.
- `aa-status` as an unprivileged account answers "You do not have enough privilege to read the profile set."
  and nothing else,
  so a user cannot audit the pile without root.
- `aa-exec` itself is not the cause and removing it fixes nothing:
  its default is a onexec transition to the profile it names,
  so the program it starts runs in that profile and creates no learning profile
  ([aa_exec.c 200 to 215][a-exec-onexec]).
  A program started as the onexec target only creates one if *it* execs something the profile does not cover.
- An earlier reading of this symptom,
  in the session's own scratch evidence,
  wrote the names with `~` where the home directory is (`avahi-browse//null-~/temp/agent/...`).
  That was a mask of the home path,
  not the kernel's text:
  the kernel's name holds the program's absolute path,
  as the output in "What works" shows.
  The names in this record are masked the same way,
  because the account name is not written into records.

## Upstream filing decision

### `.out-of-scope/`

Read on 2026-11-29 at commit `7a415ac7d7`.
The directory holds eleven files,
none about AppArmor,
the Linux kernel,
or profile lifetime (`bun-install`,
`cargo-workspace`,
`claude-code-upstream-bugs`,
`codex-harness`,
`jsr`,
`lightningcss`,
`low-impact-typescript-formatting`,
`module-es-monolith`,
`pi-gpt55-long-context`,
`terminal-title-fork-parity-tests`,
`typescript-project-references`).
No exemption matches,
so the six constraints are walked.

### The six constraints

1. **Is it really upstream's fault?**
   The creation of a learning profile is not a fault:
   it is documented behaviour of learning mode ([the profile specification][a-spec],
   [aa-logprof.pod 60 to 68][a-logprof-pod],
   and the techdoc's sample logs with `null-complain-profile`).
   The retention is a fault:
   the kernel's own comment states the release that does not happen,
   and an AppArmor maintainer called the same symptom "a bug
   where null-XXX profiles are not being garbage collected when no longer in use" in 2013
   ([the mailing-list answer of 2013-08-07][a-2013]).
   Pass.
2. **Can upstream fix it?**
   Yes.
   The mechanism existed:
   the 2009 patch series that brought AppArmor into the kernel marked these profiles `PFLAG_NO_LIST_REF`
   and unlinked a `PFLAG_NULL` profile from its list in the free path
   ([the 2009 patch posting][a-2009-patch]),
   so the documented behaviour was implemented once.
   The fix is a kernel-side change to hold no list reference for a `FLAG_NULL` profile and to
   unlink it when the last reference goes,
   or a policy-load-time sweep of a parent's `FLAG_NULL` children when
   the parent is loaded in a mode that cannot create more.
   Large or structural is not a fail,
   and neither candidate is.
   Pass.
3. **Are they supporting this use case?**
   Yes:
   complain mode,
   `aa-logprof`,
   `aa-remove-unknown` and the `null-` prefix in the profile-name specification are all in-tree support for it.
   Pass.
4. **Would the repo welcome our contribution?**
   Not established.
   The repository has no `CONTRIBUTING.md` and no `.github/` directory at `v4.1.8`;
   its `README.md` points bug reports at the GitLab issue tracker or the AppArmor mailing list,
   says GitLab accounts are required only to use GitLab,
   and states no ban on AI-assisted reports of any kind.
   Kernel-side changes go through the AppArmor maintainer's tree and the kernel mailing lists,
   whose process is not this repository's.
   Not met as checked:
   nothing bans the report,
   and nothing shows the maintainers want this one.
5. **Will they likely fix it?**
   Unknown.
   No issue or merge request about it exists in the GitLab tracker (the queries are in "Duplicate search"),
   the last statement about it found is the 2013 one,
   and the recent churn in `security/apparmor/policy.c` is about failed-load leaks,
   not about this.
   No maintainer has declined it.
   Not established either way.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   No. A prototype here has to be built and booted as a kernel,
   and this round may not install,
   build or boot one,
   may not use `sudo`,
   and may not start a guest.
   The smallest change that would settle it is a kernel patch plus a boot;
   nothing in this round's environment can run that,
   so this constraint fails and the draft in this section is not fileable as it stands.

### Duplicate search, 2026-11-29

Queries against AppArmor's tracker (GitLab API,
project `apparmor/apparmor`,
all states):

- `issues?search=null` returned 20 issues,
  none about learning-profile lifetime;
  the closest are kernel NULL pointer reports (621,
  619, 568) and `aa-remove-unknown must ask for confirmation` (503).
- `issues?search=null-complain` returned 0.
- `issues?search=learning profile` returned 5,
  all about writing profiles,
  none about retention.
- `issues?search=complain mode profiles accumulate` returned 0.
- `issues?search=null-` returned the same 20 as `null`.
- `issues?search=aa-remove-unknown` returned 5:
  503 (confirmation before running),
  395 (a space in a profile name),
  191 (`apparmor_parser -N` and variables),
  186, 16.
  None is this report.
- `merge_requests?search=null` returned 20;
  one is about `//null-` peers at all,
  merged MR 1107 "[2.13..3.1] Ignore `//null-` peers in signal and ptrace events",
  which filters them out of event handling
  and says nothing about lifetime.
- `gh search issues 'apparmor "null-" learning profile'` returned nothing,
  and so did `gh search issues --state closed 'apparmor complain mode profile accumulation'`.

A search wider than the tracker found the same report on the mailing list in 2013
([the 2013-08-07 answer][a-2013]),
where a profile in complain mode was producing
`/usr/lib/apache2/mpm-itk/apache2//DEFAULT_URI//null-1001` and following,
42,775 complain-mode profiles after weeks,
and the reporter was told the profiles "are piling up because there is a bug where null-XXX profiles
are not being garbage collected when no longer in use",
with switching the profile to enforce as the remedy.
Its advice matches this record's workarounds and it predates the naming change,
so the names there are `null-<number>` rather than `null-<path>`.
A 2020 distribution bug thread shows the same shape in a nested chain
(`syslog-ng//null-/bin/dash//null-/usr/sbin/sshguard//null-/bin/journalctl`).

Nothing in the thread names a fix,
and no later report was found,
so there is no thread to comment on and no comment worth posting to it.

### Work in progress, 2026-11-29

- Open and merged merge requests on the learning-profile path:
  none of the 20 `search=null` merge requests touches `aa_new_learning_profile`,
  the `FLAG_NULL` flag or profile release;
  the newest is `parser: Add policy overlay support` (2330).
- Kernel commits on the files the root cause names:
  `GET repos/torvalds/linux/commits?path=security/apparmor/policy.c&per_page=8` returned
  `ce94927fa417 apparmor: fix profile leak when a policy load fails` (2026-10-29) and neighbours about failed
  loads and fs entries,
  none about learning-profile lifetime;
  `...?path=security/apparmor/domain.c&per_page=6` returned
  `4ec11f14d1d6 apparmor: fix deadlock in complain-mode change_hat` (2026-08-16) and refactors,
  none about the learning profile's life.
- No branch or fork matching the symptom was found,
  and no comment claiming the work:
  the queries in "Duplicate search" returned no issue to assign.

### Trust and blocklist systems, 2026-11-29

Searched the AppArmor repository at `v4.1.8` (mirror `apparmor/apparmor`,
commit `f0dec5aaa1e2427849b1759a79c6b3c83d719262`) for a trust or blocklist system:
no `.github/` directory,
no `VOUCHED` file,
no `CONTRIBUTING.md`,
and `rg -i 'vouch|blocklist|ai-generated|ai assisted'` over `README.md`
and `.gitlab-ci.yml` returned nothing.
The `README.md` states its intake:
GitLab issues and merge requests,
or the mailing list,
with GitLab accounts required only for GitLab.
A filer must check the live project again on the day of posting,
since project settings and policies are not in the repository.

### Risk to the poster

Filing anywhere puts an account in front of strangers,
and a report about kernel internals that a maintainer judges low-effort is exactly what trust systems exist for;
this project shows no such system today,
which does not mean GitLab's own moderation or a future list will not.
Nothing here is a recommendation to file:
the six-constraint walk fails on contribution appetite,
maintainer signal and prototype,
and the readiness check is partly run.
Filing is the owner's decision.

### Readiness check, 2026-11-29

1. Reproduce on the latest release and every maintained line:
   not run.
   This kernel is `7.3.6-3`;
   no other kernel line was available to this round,
   and no other AppArmor userland release was installed.
2. Prior art in the code the bug touches:
   read.
   The 2013 mailing-list answer states the bug;
   the 2023 answer states the creation rule and the `ix` escape;
   no maintainer statement about the retention after 2013 was found.
3. Fit the target's intake:
   read.
   Kernel side goes to the kernel mailing lists through the AppArmor maintainer's tree;
   userland side goes to GitLab issues and merge requests.
   No issue form or template exists in the repository to follow.
4. What automation does to a new filing:
   not run.
   GitLab's project settings are not readable without an account.
5. Re-run the duplicate,
   work-in-progress and trust searches on the day:
   not run,
   because nothing is being filed this round.
6. Run the draft's reproduction exactly as written:
   run,
   and the output is in "Verification";
   it needs no root
   and no build beyond one C file.
7. A reproduction a clean machine can run:
   not made.
   The harness is four commands and a C file,
   and the round made no repository for it.
8. Verdict:
   not ready to file.
   What is missing is the prototype (constraint 6),
   a second kernel line,
   and a maintainer signal;
   the first is the one that would take a kernel build and boot.

### Draft

Kept as an audit trail.
**Do not file as-is**:
constraint 6 fails and the readiness check items 1,
4,
5 and 7 were not run.
If it is ever filed,
it goes to the AppArmor project's kernel side,
not to this repository.

~~~md
Title: apparmor: null learning profiles are never released because the profile list holds a reference

Complain-mode "learning" profiles (`<parent>//null-<path>`) are created for every unmatched exec and are
documented in the function comment as released when not in use:

    * null profiles are added to the profile list but the list does not
    * hold a count on them so that they are automatically released when
    * not in use.

security/apparmor/policy.c:734-736

The code contradicts that: `__add_profile()` takes a list reference
(`aa_get_profile(profile)`, security/apparmor/policy.c:165), and nothing drops it for a `FLAG_NULL` profile
except `__remove_profile()`, which runs only when the profile or its parent is removed. A learning profile
therefore lives as long as its parent, in complain mode, permitting nothing and auditing everything.

Observed on 7.3.6-3-cachyos with apparmor 4.1.8, no root needed:

    $ aa-exec --profile=avahi-browse -- ./print-label-a ./print-label-b
    label=avahi-browse (complain)
    label=avahi-browse//null-/home/.../print-label-b (complain)

    $ aa-exec --profile='avahi-browse//null-/home/.../print-label-b' -- ./print-label-a
    label=avahi-browse//null-/home/.../print-label-b (complain)   # still loaded after its task exited

Before the label rework this was handled: aa_alloc_null_profile() set `PFLAG_NULL | PFLAG_NO_LIST_REF` and
`free_aa_profile()` unlinked a `PFLAG_NULL` profile from its list. The same symptom was reported in 2013
(https://lists.ubuntu.com/archives/apparmor/2013-August/004194.html).

Suggested fix: hold no list reference for a `FLAG_NULL` profile again, and unlink it from the parent's child
list when its last reference is put; or, as a narrower change, drop a parent's `FLAG_NULL` children when the
parent is loaded in a mode that cannot create more.
~~~

## References

[a-2013]: https://lists.ubuntu.com/archives/apparmor/2013-August/004194.html
[a-2009-patch]: https://lkml.indiana.edu/0911.1/01139.html
[a-exec-onexec]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/binutils/aa_exec.c#L200-L215
[a-irc]: https://irclogs.ubuntu.com/2023/08/02/%23ubuntu-security.html
[a-logprof-pod]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/utils/aa-logprof.pod?plain=1#L60-L68
[a-notify-capture]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/utils/test/test-aa-notify.py#L74-L88
[a-parser-remove]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/parser/parser_interface.c#L627-L639
[a-remove-unknown-pod]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/utils/aa-remove-unknown.pod?plain=1#L28-L42
[a-remove-unknown]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/utils/aa-remove-unknown#L73-L114
[a-spec]: https://gitlab.com/apparmor/apparmor/-/wikis/AppArmorProfileSpec#special-prefixes
[a-status-eacces]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/binutils/aa_status.c#L174-L186
[a-tools-unload]: https://github.com/apparmor/apparmor/blob/f0dec5aaa1e2427849b1759a79c6b3c83d719262/utils/apparmor/tools.py#L214-L222
[k-add-profile]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L147-L172
[k-alloc-null]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L692-L720
[k-attach-skip]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/domain.c#L409-L413
[k-audit-type]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/audit.c#L141-L153
[k-complain-perms]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/lib.c#L358-L372
[k-dedup]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L770-L790
[k-exec-branch]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/domain.c#L744-L770
[k-label-mode]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/label.c#L1560-L1572
[k-learning-doc]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L722-L796
[k-mode]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L780
[k-name]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L752-L768
[k-nullpdb]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/lsm.c#L2519-L2556
[k-onexec]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/domain.c#L1025-L1032
[k-remove-entry]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L1486-L1545
[k-remove-hook]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/apparmorfs.c?plain=1#L721-L757
[k-remove-profile]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L193-L250
[k-replace-profile]: https://github.com/CachyOS/linux/blob/79ed98e5e0696bedb8509178ea844aaf9888e27a/security/apparmor/policy.c#L1066-L1096
