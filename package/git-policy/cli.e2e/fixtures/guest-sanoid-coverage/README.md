# Guest snapshot schedule reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit.
Open:
the Rust port,
its test binding and the owner's review.

## Boundary and revision

`cases.json` freezes the deterministic TypeScript behavior of
`package/git-policy/cli/e2e/sanoid-coverage-guest.ts`,
its command steps,
its argument parsing,
its backend resolution,
its guest script arguments and logs,
and its refusals.
The capture worktree was at
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The last change to the captured TypeScript sources was
`96669ef1447167999594c301db8162b73ad57755`.
`index.json` records the SHA-256 digest of each source file and of `cases.json`.

The captured driver file is:

- `package/git-policy/cli/e2e/sanoid-coverage-guest.ts`

The captured helper files are:

- `package/git-policy/cli/bin/mvm-guest-arm-log.ts`
- `package/git-policy/cli/bin/mvm-guest-backend.ts`
- `package/git-policy/cli/bin/mvm-guest-bounds.ts`
- `package/git-policy/cli/bin/mvm-guest-error.ts`
- `package/git-policy/cli/bin/mvm-guest-guest-facts.ts`
- `package/git-policy/cli/bin/mvm-guest-host-command.ts`
- `package/git-policy/cli/bin/mvm-guest-listing.ts`
- `package/git-policy/cli/bin/mvm-guest-options.ts`
- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`
- `package/git-policy/cli/bin/native-rented-machine-listing.ts`

## Terms covered by the TypeScript tests

`e2e/guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts` covers the
`create` step for this driver:

- a listing whose provider refused refuses with the listing command,
  what the provider said and that the same call may be run again,
  and creates nothing;
- a listing that names the guest refuses the name and creates nothing;
- a listing that was read and names another guest asks the recipe for the guest.

`e2e/a-check-gives-its-children-a-home.unit.test.ts` covers the driver as one of
the three drivers a host-side check starts:
its `create` step runs with the check's own home,
the recipe's create is reached only after a readable listing names no guest,
and nothing is written under the account's home.

`e2e/guest-driver-commands-name-env-local-json.unit.test.ts` covers the driver's
printed usage command and requires the secret launcher words before `node`.
The Rust port has no printed usage command,
so this test stays with the TypeScript file.

`bin/mvm-guest-whole-run.unit.test.ts` covers the shared `all` lifecycle:
create,
prepare,
work,
destroy order,
destruction after a prepare or work refusal,
creation refusal without destruction,
`--keep-guest` without destruction,
and a destruction that also refused being reported beside the first refusal.

`bin/mvm-guest-options.unit.test.ts` covers the shared command line scan:
step word,
defaults,
first-occurrence flag values,
empty values,
a flag at the end,
unknown flags,
flags before the step
and the empty command line.

`bin/mvm-guest-arm-log.unit.test.ts` covers the shared arm log terms:
line-start word lookup,
missing markers,
markers inside longer lines,
required marker refusal
and empty-log refusal.

## Normalizations and limits

- Disposable case folders appear as `<case>`.
- The repository copy root appears as `<repo>`.
- The package's default log folder appears as `<default-log-dir>`.
- File modes are recorded as `stat.mode & 0o777`,
  so owner-only `0700` is `448` and `0600` is `384`.
- The capture wrapper catches an uncaught driver error and writes
  `Name: message` on standard error with exit status 1.
  Node's stack frames and their source line numbers are not stored.
- Process identifiers,
  clocks,
  host names and machine addresses do not appear.
- Timeouts,
  signal delivery,
  process groups
  and live-step interruption are not captured;
  the Rust tests reach those through the shared supervisor controls.
- The `env-local-json` usage line is a source-text term,
  not a driver behavior,
  and is not captured.
- No live guest,
  cloud provider,
  network,
  container engine,
  service manager
  or real user state was touched.
  The only programs reached were inert local Node stand-ins named `mvm`,
  `node` and `tar`
  in a fixed `PATH`.
- No hard-wired external runner was found in the executed TypeScript modules,
  so the temporary capture copy needed no runner removal.

## Limitations

- The corpus records the driver's observable CLI behavior,
  its stand-in calls,
  its log files,
  and its snapshot folder's stale entry removal.
- The snapshot copy itself is checked for the named fixture material,
  not for every file of the live repository tree.
- A missing program's `spawn` sentence is not a captured rejection case here;
  the shared guest execution corpus already covers it.
