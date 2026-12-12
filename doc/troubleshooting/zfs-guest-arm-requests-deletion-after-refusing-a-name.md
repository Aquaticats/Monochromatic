# ZFS fixture at `67f155763e` asks to delete a guest after refusing its name

Codex reproduced this with a private provider at 2026-12-12T19:54:43+00:00.
This record awaits owner review.
The control did not request an actual machine.

## Symptom

The wrapper's ZFS binding fixture printed this refusal for `arm`.

```text
# Error from the old arm command in the stand-in check
guest 'occupied-by-another-run' already exists; pass another --name so this run destroys only the guest it creates
```

Its provider log still showed `--backend ovh destroy occupied-by-another-run`.
An unreadable listing produced `mvm --backend ovh list exited 1` and the same deletion request.
Either case could remove a machine the caller did not create.
There is no evidence from these checks that a real machine was lost.

## Cause

At `67f155763e`,
`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:1956`
placed creation inside the list of steps whose cleanup always ran.

```ts
// package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts
arm: (checked: Options): void => {
  runThenDestroy(checked, [create, prepare, step3,]);
},
```

`package/zfs/request-to-openzfs-kernel-device/e2e/create-the-machine-step.ts:261`
refused the occupied name before asking for a machine.

```ts
// package/zfs/request-to-openzfs-kernel-device/e2e/create-the-machine-step.ts
`guest '${name}' already exists; pass another --name so this run destroys only the guest it creates`,
```

`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:1493`
caught the refusal and continued into deletion whenever the caller omitted `--keep-guest`.

```ts
// package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts
try {
  for (const each of ordered) each(checked);
} catch (thrown) {
  failure = thrown;
}
if (checked.keepGuest) {
  console.log(`zfs fixture: --keep-guest kept '${checked.name}' to inspect and destroy`);
} else {
  try {
    destroy(checked);
```

## Verification and recovery

Use the version containing `375e0e006d` and `9376bd49fd`.
In `package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:1492`,
creation must return before the shared cleanup path takes responsibility for the guest.

```ts
// package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts
function runThenDestroy(checked: Options): void {
  create(checked);
```

Run the control with the additions at `1531561328`.

```sh
# From the repository root
mise run //package/zfs/request-to-openzfs-kernel-device:test:guest-ownership
```

- Both `arm` and `all` issued only the listing for an occupied name or a provider error.
  The stand-in still held the original machine.
- Both commands created a machine when the name was free.
  A missing kernel answer during setup caused one deletion request unless `--keep-guest` was present.
- With the provider refusing that request,
  both failures appeared and the provider still held the guest.
  Check the actual backend listing and the creation record before retrying cleanup.

## What does not work

Checking only the process exit or the refusal message missed the attempted deletion.
The check needs the provider's calls and surviving machine store.
Checking `create` alone also missed the outer command's behavior.
The defect was in the local recipe.
No change to the provider was required.
