# A container build leaves a folder no removal can enter, so a run's scratch folder outlives its run

Observed on 2026-11-20 and 2026-11-21,
three times,
and measured on 2026-11-30 in the round that fixed the driver's side of it (issue 6331):
after a Pi run whose agent built a container image with `podman` (buildah),
`rm -r <the run's scratch folder>` stopped with
`rm: cannot remove '<the folder>/temporary-files-pi-wrote/buildah<number>/mnt': Permission denied`
and exited 1.
The folder's own mode was `d--x------` and the account owned it;
`findmnt` printed nothing for it,
so nothing was mounted there.

This document is unapproved and non-final.
The owner declares it complete.

## Symptom

The launcher clears a run's scratch folder when the run's unit ends,
everything beside `keep/`
(`README.md`,
"The scratch folder of a finished run").
A folder left this way stays in the way of that clear,
and of every removal after it:

- the launcher's own `rm(<the entry>, { recursive: true, force: true })` refused with
  `EACCES: permission denied, scandir '<the folder>/temporary-files-pi-wrote/buildah<number>/mnt'`,
  so the folder was left whole in part and the launcher's line said so;
- `rm -r` by a person refused with `Permission denied` on the same folder and exited 1;
- the same tree with the same mode on an **empty** leaf folder removed cleanly with both,
  because emptying a folder needs write and enter on it,
  and listing what it holds needs read.

## Root cause

Buildah leaves the mount folder of the build's own mount namespace behind in the run's temporary folder,
under `temporary-files-pi-wrote/buildah<number>/mnt`,
and gives it mode `0o100`:
the account may enter it and may read nothing of it.
A removal must list a folder before it can empty it,
so `opendir` answers `EACCES` and the removal stops,
on a folder that is not mounted and whose owner is the account that owns everything beside it.

The mode is buildah's own,
and the driver's folder is where it lands because a brief hands the run's `TMPDIR` there
(rule `ATH` in `doc/rules-every-pi-brief-carries.md`).
Nothing in this package may change what buildah writes;
what it can do is give the folder back the bits a removal needs before it gives up.

## The fix, and what it rests on

`clearScratchFolderOfARun` now reads what a refusal is about
(`src/giving-back-the-owner-bits-of-a-refused-folder.ts`):

- it reads every folder of the entry without following anything,
  so a symbolic link is never made to stand for what it names;
- it adds the owner's own read,
  write and enter bits to a folder that lacks them
  (`0o100` becomes `0o700`),
  and changes nothing else:
  nothing is granted to the group or to another account;
- it does that only for a folder this account owns and only on the filesystem the run's folder is on,
  so a folder a rootless container wrote as another account keeps its mode,
  and a mount inside the run's folder never reaches the filesystem mounted there;
- it tries the removal once more,
  and the line says which folders were given their bits back,
  with the mode before and after,
  and what stands when something does.

The same bits are given to the run's scratch folder itself before anything inside it is read,
which covers a run that left its own folder at `0o500` or `0o000`.

Measured in the round's own scratch folder on 2026-11-30,
with a folder of mode `0o100` holding one file inside two other folders:

- `rm -r` on the tree answered `rm: cannot remove '.../mnt': Permission denied` and exited 1;
- `node`'s `rm(<the tree>, { recursive: true, force: true })` refused with
  `EACCES: permission denied, scandir '.../mnt'`;
- `chmod 0o700` on that one folder made both go;
- the same tree with an empty folder of mode `0o100` removed cleanly with both,
  without any change.

The unit tests that hold the fix are
`src/scratch-folder-of-a-run.unit.test.ts` (a scratch folder built the way the issue found it,
then a person's `rm -r` over what the launcher left),
`src/giving-back-the-owner-bits-of-a-refused-folder.unit.test.ts` (the bits,
the owner check,
the filesystem check,
and a folder the kernel refuses to change)
and `src/an-entry-the-operating-system-refused-to-remove.unit.test.ts` (the sentence a person reads).

## Limits

- A folder of another account cannot be given its bits back by this account,
  and a folder of another filesystem is left alone,
  so both keep their mode.
  The line names which,
  and the command that removes it,
  which needs the account that owns the folder,
  `chmod --recursive u+rwX -- <the path>` followed by `rm --recursive --force -- <the path>`.
- A folder the launcher may not read at all is kept whole,
  with what the operating system answered.
  The folder that holds every run's scratch
  (`${HOME}/temp/agent`) is not any run's own,
  so a mode taken away from it is a coordinator's to give back,
  not the launcher's.
- A folder the kernel refuses to change keeps its mode,
  which is measured with `/proc/<pid>/task` (mode `0o555`,
  owned by the account,
  `chmod` answers `EPERM`).
- The removal is still not atomic against another writer:
  Node has no call that removes an entry relative to an open folder,
  so an entry traded for a symbolic link in the moment between the reading and the removal is followed,
  which is the limit `README.md` states for the folder a run's Pi writes into.
- This was not measured against a real `podman` build in this round:
  the folder was made by hand with the mode the issue reports,
  and the issue's own capture is the evidence for what a build leaves.
