# Live billed tests without what they need

The three tests that make a billed machine are `src/backend/{hetzner,gcloud,ovh}/provision.expensive.unit.test.ts`.
The push check `expensive-unit-tests` of `package/monorepo-task/core-exec` leaves all three out with that reason
and selects no expensive file by a pattern.
Each asks first for a person's permission in a variable of its own,
because a key in the encrypted store is there for every run on the computer,
and a run that starts every `*.unit.test.ts` file of the package would make billed machines with it.
Without what it needs,
such a test fails and names what is missing,
so `test.hetzner`,
`test.gcloud` and `test.ovh` cannot end with 0 after making no machine.
Those tasks forward none of the variables of this section.
A run that reaches the files another way,
such as running a file with `node` or unit test discovery with `--all` in this package's folder,
fails too,
and passes a test over only when it states that it knows of the absence,
by setting that variable to anything but the empty text.
The harness then prints a `[SKIP]` line naming the test,
the reason and the variable,
and the suite lists the test on a `[SKIP]` line of its own,
never on its `[PASS]` line.

- `MVM_HCLOUD_TOKEN_ABSENT_ACKNOWLEDGED`:
  there is no `HCLOUD_TOKEN`.
- `MVM_HETZNER_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED`:
  `MVM_HETZNER_LIVE_TEST` is not `1`.
- `MVM_GCLOUD_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED`:
  `MVM_GCLOUD_LIVE_TEST` is not `1`.
- `MVM_OVH_LIVE_PERMISSION_ABSENT_ACKNOWLEDGED`:
  `MVM_OVH_LIVE_TEST` is not `1`.
- `MVM_OVH_KEYS_ABSENT_ACKNOWLEDGED`:
  one of the five OVHcloud names is missing.
