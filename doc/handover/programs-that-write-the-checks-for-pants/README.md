# The programs that write the checks for Pants

Written by Claude,
kept here on 2027-01-02 because they lay only in a scratch folder.
They belong to the branch `feat/pants-build-checks-run-through-pants-test` and are deleted before it lands.
What they are for:
[the handover](../what-is-open-in-the-work-against-waste.md#every-check-through-pants),
on `main`.

Each file has `.txt` behind its name so that nothing here takes it for a program of the repository.
`@HOME@` stands for the home folder;
put the real one in before running.

- `to-checks-final14.py`:
  reads every `BUILD` file and writes the one-line checks.
  `hook-prelude.py` and `after-apply9.py` belong to it.
- `reapply14.sh.txt`:
  takes the lines out,
  merges `main`,
  writes them anew,
  runs the guard test,
  commits,
  tries a few checks and compares.
- `cmds.py`:
  finds commands a shell cannot read.
- `tasks-jobs-run.ts` and `compare-jobs-with-checks.py`:
  list every task today's jobs run,
  and name those that are no check yet.
- `whole5.sh.txt` and `whole3-inner.sh.txt`:
  rent the big machine,
  and run everything there twice.
  The next run needs `--needs desktop` added.
