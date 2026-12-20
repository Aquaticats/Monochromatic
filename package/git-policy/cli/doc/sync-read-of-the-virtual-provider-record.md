# The guest backend's synchronous read of the virtual provider record

Recorded 2026-12-19T22:12:29-05:00.

`bin/mvm-guest-backend.ts` reads the provider record `mvm` writes for a virtual provider machine,
inside `recordedProviderOf`,
which `local-beam-gcloud.hostnameOf` calls.
`GuestBackend.hostnameOf` is a synchronous member of the record every guest step reads while it builds a host command,
so the read cannot use the asynchronous `node:fs/promises` API without widening `hostnameOf` to a promise through every
guest driver and recipe step.
The read is one small JSON record,
under `~/.local/share/mvm/provider-records/<name>.json` or `MVM_PROVIDER_RECORDS_DIR`,
made once per guest command.

The lint rule `no-restricted-syntax/no-sync` is an error in `package/config/oxlint/src/rule/restriction.ts`,
and only test and bench files turn it off in `package/config/oxlint/src/overrides.ts`.
No allow-list or configuration covers this production helper,
so the one `readFileSync` call carries a justified `oxlint-disable-next-line` comment there.

The same read in `package/zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts` carries the same suppression,
and cites this page.
