# Rented commit source fixtures

## Boundary and revision

These fixtures freeze the TypeScript behavior of the rented machine commit-source layer for issue 6360.
The captured source revision is `ce365d5d720bc7de3d96568c809fa2a108bbd734`.
The committed sources are:

- `package/git-policy/cli/bin/native-rented-commit-address.ts`
- `package/git-policy/cli/bin/native-rented-commit-checkout.ts`
- `package/git-policy/cli/bin/native-rented-commit-published.ts`
- `package/git-policy/cli/bin/native-rented-commit-remote.ts`
- `package/git-policy/cli/bin/native-rented-commit-source.ts`
- `package/git-policy/cli/bin/native-rented-git-query.ts`
- `package/git-policy/cli/bin/native-rented-machine-error.ts`
- The quoted word helper from `package/git-policy/cli/bin/mvm-guest-command-line.ts`
- The Git program name and promptless settings from `package/git-policy/cli/bin/native-gate-paths.ts`

The fixture groups are:

- `address-cases.json`:
  full commit-hash recognition and anonymous remote URL derivation.
- `checkout-script-cases.json`:
  anonymous Git environment lines,
  checkout lines,
  fetch script text and shell-run results.
- `injected-git-cases.json`:
  published commit,
  setting lookup,
  remote selection and fetch planning through the TypeScript
  functions with a stand-in `git` first on `PATH`.
- `source-and-remote-cases.json`:
  the same areas against disposable local bare and checkout repositories.
- `index.json`:
  the captured file list.

Every fixture was captured twice into separate disposable directories and compared with `diff -r`.
The two runs were byte-identical.

## Normalizations and limits

- Address and checkout text cases have no normalization.
- `injected-git-cases.json` records the TypeScript `NOT_FOUND` sentinel as `{"kind":"not-found"}`.
- A remote-ref sha `Set` is recorded as a sorted JSON array because membership is its only use.
- Stand-in Git answers are the exact scripted exit status and standard output.
- Repository cases replace the disposable root with `<root>`,
  the bare remote path with `<bare>`,
  and the disposable commit hash with `<commit>`.
- The credentialed URL case also asserts that the output holds neither `secret` nor `token` from its input.
- The shell rejection case sorts stderr lines because Git's upload-pack printed its two refusal lines in varying order.
  It also records status and file presence booleans so the fixture does not pin the shell exit status alone.
- The shell success case records status,
  stdout,
  stderr,
  HEAD equality,
  tracked file text and repository presence.
- No timing,
  real host path,
  account name,
  network address,
  credential or machine identifier is recorded.
- The TypeScript generator is not committed.
- The stand-in Git used for capture is disposable and not committed.

## Limitations and gaps

- The shell-run cases use plain `git` from the host toolchain with no network through a `file://` bare remote.
- Timeout and spawn-refusal outcomes that TypeScript turns into status `-1` are not captured by the stand-in script
  fixures because they need a hung or unstartable program.
- `fetchTheCommitInTheMachine`,
  machine creation and gate scripts are outside this corpus.
  They belong to the machine and gate groups.
- WHATWG URL normalization for internationalized host names is captured for the cases in `address-cases.json` only.
  Other URL library behaviors outside those cases are not claimed as fixtures.
- No real rented machine,
  network fetch,
  credential or provider was used.

## Reproduction

See `REPRODUCE.md` for the capture and recheck steps.

Unapproved and non-final:
the owner declares completion.
