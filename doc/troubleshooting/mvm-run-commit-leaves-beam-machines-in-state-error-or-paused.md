# mvm run-commit leaves a Beam machine standing in state error or paused when Beam refuses or the run ends

Sibling records:
[what run-commit removes when its create fails or its run ends](../../package/mvm/cli/doc/what-run-commit-removes-when-its-create-fails-or-its-run-ends.md),
[what the Beam backend learns from Beam](../../package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md),
and
[what a paused Beam machine keeps and costs](../../package/mvm/cli/doc/what-a-paused-beam-machine-keeps-and-costs.md).
The OVHcloud destroy records describe another provider's machine and are not this failure.

## Symptom

On 2026-12-18 at 10:47 -05:00,
`mvm --backend beam list` showed 460 machines under the two-letter prefix `go`
(issue #7045):
419 in state `error` and 41 `paused`,
each listed at 4 vCPUs and 8 GiB.
Only two agent runs had passed `run-commit --prefix go`,
one for the Pants category fixtures that landed at 03:31
and one for the second part of the removal-folder closure share,
and both had ended hours before.

The machines were what those `run-commit` calls left behind.
A creation that Beam refused,
met repeatedly that night when the account was full,
left a machine in state `error` that nothing removed.
A machine of a run that ended without its teardown was later listed `paused`,
because every create asks for `--idle-action pause` and the default idle limit is
fifteen minutes.
The coordinating session destroyed the 460 machines on 2026-12-18,
from 10:50 to 11:00 -05:00 (issue #7045 comment).

What a person saw on the pre-fix code when a create failed:

```text
# package/mvm/cli/src/backend/beam/create.ts before commit 0cccd98d5f8 -- stderr
mvm: creating dev-failed failed on Beam's spot tier: Error: VM failed to start. This create removed no machine because it cannot know whether a machine of that name is its own: run `mvm --backend beam list` to see the machines this backend holds, and `mvm --backend beam destroy dev-failed` to end it if it is yours.
```

A signal during the create printed the same shape:

```text
# package/mvm/cli/src/backend/beam/create.ts before commit 0cccd98d5f8 -- stderr
mvm: the create of mvm-dev-interrupted was interrupted by SIGTERM, and no machine was removed because this call cannot know whether the machine is its own; run `mvm --backend beam list` to see the machines this backend holds, and `mvm --backend beam destroy dev-interrupted` to end it if it is yours
```

`mvm --backend beam list` then still named the machine as `error` or `paused`,
and it stood until someone ran `mvm --backend beam destroy <name>`.

## Root cause

### What Beam's command does when a create fails or is refused

The installed `beam-client` 0.2.245
(`beam, version 0.2.245`,
with `beta9` 0.1.303)
creates the VM record before it learns whether the machine becomes usable.
`beta9/cli/vm.py:440-447` runs `vm.create()`:

```python
# beta9/cli/vm.py:440-447, installed beta9 0.1.303
    with StoredStdoutInterceptor(capture_logs=as_json):
        with _progress("Creating VM", "VM ready", as_json):
            vm.create()
            _ready(vm)
        if sync_dir:
            with _progress("Syncing files", "Files synced", as_json):
                _sync(vm, sync_dir, False)
    _show(vm.info, as_json)
```

`beta9/abstractions/vm/__init__.py:498-506` posts the creation request and then
waits for exec readiness:

```python
# beta9/abstractions/vm/__init__.py:498-506, installed beta9 0.1.303
    def _submit_creation(self, wait):
        kwargs = {"params": {"wait": "exec"}} if wait else {}
        self._set(self._api("POST", json=self._creation_body, **kwargs))
        return self._wait_for_exec_ready(wait)

    def _wait_for_exec_ready(self, wait):
        # Server-confirmed readiness avoids a second idle-lease transaction;
        # older gateways still use the ordinary client wait path.
        return self.wait() if wait and not self.info.get("exec_ready") else self
```

`wait()` raises a `RuntimeError` naming the record's error when the state reads
`error` (`beta9/abstractions/vm/__init__.py:539-546`):

```python
# beta9/abstractions/vm/__init__.py:539-546, installed beta9 0.1.303
    def wait(self, timeout: float = 180, *, services: bool = False) -> "VM":
        """Wait for exec; services=True also waits for SSH, terminal and desktop readiness."""
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if not self.info:
                self.refresh()
            if self.info["status"] == "error":
                raise RuntimeError(self.info.get("error") or "VM failed to start")
```

`VMGroup.invoke` turns that `RuntimeError` into a click error line
(`beta9/cli/vm.py:56-57`),
and the CLI prints `Error: <message>` and exits nonzero
(`beam/cli/main.py:82-84`):

```python
# beta9/cli/vm.py:56-57, installed beta9 0.1.303
        except (RuntimeError, TimeoutError, OSError, ValueError) as exc:
            raise click.ClickException(str(exc)) from exc
```

```python
# beam/cli/main.py:82-84, installed beam-client 0.2.245
    except click.exceptions.ClickException as e:
        e.show()
        sys.exit(e.exit_code)
```

The package record
[what run-commit removes when its create fails or its run ends](../../package/mvm/cli/doc/what-run-commit-removes-when-its-create-fails-or-its-run-ends.md)
cites `beta9/cli/vm.py:54-55` for this click conversion;
in the installed file those lines catch `CalledProcessError`,
and `RuntimeError` is caught at lines 56-57 above.
Beam's Lifecycle page lists `error` among the VM states:
"States include `starting`,
`running`,
`stopping`,
`stopped`,
`paused`,
and `error`."
So a nonzero `beam vm new` does not mean Beam made no machine;
it can mean Beam made the record and reported its `error` state,
and the record stayed until someone removed it.

The `github.com/beam-cloud/beta9` repository that Beam's documentation links
answers 404 through the GitHub API on 2026-12-18,
so those installed-package lines have no commit-pinned selection link that
could be loaded.

### What mvm did before the fix

`beamCreate` treated a failed create as proof that no machine was its own.
The pre-fix `package/mvm/cli/src/backend/beam/create.ts`
(commit `c78c8815c6e3c6beb92f79a4ae028f726dedcbb1`)
threw on an unreadable answer (`:330-344`),
on every refusal (`:413-422`),
and on an interruption (`:424-438`) without reading Beam's listing or removing the
machine of the requested name:

```ts
// package/mvm/cli/src/backend/beam/create.ts:413-422 at c78c8815c6e3c6beb92f79a4ae028f726dedcbb1
    const reason = beamFailureText(answer,);
    detachSignals();
    throw new Error(
      `creating ${name} failed on Beam's ${tier} tier: ${reason}. ${createMayStandSentence({
        name,
      },)}`,
    );
```

```ts
// package/mvm/cli/src/backend/beam/create.ts:424-437 at c78c8815c6e3c6beb92f79a4ae028f726dedcbb1
  if (state.interrupted !== undefined) {
    const signal = state.interrupted;
    rl.info(`received ${signal} while creating ${fullName}; leaving any machine of that name standing`,);
    process.stderr
      .write(`mvm: the create of ${fullName} was interrupted by ${signal}, and no machine was removed because this call cannot know whether the machine is its own; ...\n`,);
    detachSignals();
    process.kill(
      process.pid,
      signal,
    );
    return { sizeLine: '', };
  }
```

A create that timed out,
whose JSON answer could not be read,
or that was answered with a record in state `error` reached the same throw
without a removal.
`run-commit` installed its own guard and signal handler only after
`beamCreate` returned (`package/mvm/cli/src/backend/beam/run-commit.ts:348-437`),
so an interrupted or timed-out create was entirely `beamCreate`'s to clean up.
It cleaned up nothing.

Every create asks Beam for `--idle-action pause`,
`--auto-resume` and the idle
limit (`package/mvm/cli/src/backend/beam/create-failure.ts:277-302`):

```ts
// package/mvm/cli/src/backend/beam/create-failure.ts:288-292
    '--ttl',
    String(beamTtlSeconds(),),
    '--idle-action',
    'pause',
    '--auto-resume',
```

An abandoned running machine therefore pauses after its idle limit,
keeps its disk and saved RAM,
and stops holding compute.
It is not deleted by the TTL.
That is how a machine left by a create whose run ended became one of the
`paused` ones.

### What mvm does now

The fix is in commits `13331109d0ab85d5e37302fa12f4181429ddcb1e` and
`0cccd98d5f8a825519fd01831bdfd8cb9ce5604e`.
Every create route that can leave a machine under the requested name now calls
`discardFailedCreate` (`package/mvm/cli/src/backend/beam/create-failure.ts:48-70`),
which calls `discardBeamMachine`
(`package/mvm/cli/src/backend/beam/machine-presence.ts:296-370`).
That function reads Beam's listing,
runs `beam vm rm` when the listing holds the name,
and waits until two reads an interval apart find it gone
(`machine-presence.ts:156-254`).

```ts
// package/mvm/cli/src/backend/beam/create-failure.ts:60-69
  const removal = await discardBeamMachine({
    fullName,
    rl,
  },);
  if (removal.failure === '') {
    return removal.removed
      ? ` ${fullName} was removed, so nothing is left billed.`
      : '';
  }
  return ` Removing ${fullName} also failed: ${removal.failure}. The machine may still stand and bill; run \`mvm --backend beam list\` to see the machines this backend holds, and \`mvm --backend beam destroy ${name}\` to end it.`;
```

```ts
// package/mvm/cli/src/backend/beam/machine-presence.ts:322-343
  const present = listing.machines
    .some(function sameName(machine,) {
      return machine.fullName === fullName;
    },);
  if (!present) {
    return {
      failure: '',
      removed: false,
    };
  }
  rl.info(`removing ${fullName}, which the failed create left`,);
  const answer = await runBeam({
    args: [
      'vm',
      'rm',
      fullName,
    ],
    deadlineMs: RM_TIMEOUT_MS,
  },);
```

The routes in `package/mvm/cli/src/backend/beam/create.ts` are:

- an unreadable answer on a zero status (`:281-309`);
- an answer whose machine state is `error` (`:313-328`);
- the account quota refusal (`:332-345`);
- a capacity refusal before the next tier (`:347-361`);
- the shared tier's size refusal before performance (`:362-380`);
- any other refusal or a timed-out create (`:381-411`);
- `SIGINT` or `SIGTERM` during the create (`:413-435`).

A refusal saying the name already exists is the one route that removes nothing
(`create.ts:388-408`,
`package/mvm/cli/src/backend/beam/failure.ts:135-141`),
because a machine of that name belongs to another caller:

```ts
// package/mvm/cli/src/backend/beam/failure.ts:135-141
export function isNameTakenRefusal(answer: BeamAnswer,): boolean {
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  return text.includes('already exists',);
}
```

```ts
// package/mvm/cli/src/backend/beam/create.ts:388-396
    const nameTaken = (!answer.timedOut) && isNameTakenRefusal(answer,);
    detachSignals();
    let removed = '';
    if (nameTaken) {
      removed = ` ${createMayStandSentence({ name, },)}`;
    }
```

When removal succeeds,
the error line appends `<full name> was removed, so nothing is left billed.`.
When removal fails,
it names the full name,
`beam vm rm`'s masked words,
and both commands a person acts with
(`create-failure.ts:60-69`).

`run-commit` installs its guard and its teardown only after `beamCreate`
returns,
and keeps one teardown shared by its guard,
its signal handler and its own answer
(`package/mvm/cli/src/backend/beam/run-commit.ts:348-437`,
`:481-485`):

```ts
// package/mvm/cli/src/backend/beam/run-commit.ts:348-365
  await beamCreate({
    name: machineName,
    ...(memoryGiB === undefined ? {} : { memoryGiB, }),
    ...(templatePresent ? { template: templateName, } : {}),
    ...(vcpus === undefined ? {} : { vcpus, }),
  },);
  const abort = new AbortController();
  const teardown: {
    started?: Promise<void>;
    failure?: unknown;
  } = {};
```

So a success,
a failed command,
a thrown failure in result or template work,
and a signal all destroy the machine once.
`beamCreate` is the create every Beam command uses,
including the one-shot run in
`package/mvm/cli/src/backend/beam/exec.ts:522`,
so each also removes what a refused create left.

### Error-state machines and the account processor limit

The issue's first reading suspected that the 419 `error` machines caused the
night's waits.
That was corrected in issue #7045:
Beam's pricing page defines the limit by running vCPUs and excludes paused and
stopped machines.
The quotes and the real 30-vCPU refusal of 2026-12-17 are in
[what the Beam backend learns from Beam](../../package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md).
`create-failure.ts:211-223` counts only machines whose status is `running`:

```ts
// package/mvm/cli/src/backend/beam/create-failure.ts:211-215
  /**
   Running machines in the account, which are the ones holding processors.
   */
  const running = machines.filter(function isRunning(machine,) {
    return machine.status === 'running';
  },);
```

So the 460 machines held no processors;
they were still left resources,
and a paused machine keeps its disk and saved memory
([what a paused Beam machine keeps and costs](../../package/mvm/cli/doc/what-a-paused-beam-machine-keeps-and-costs.md)).
The waits of up to 81 minutes were other runs filling the account's 30 processors,
not the error-state record.

## Verification

### Version under test and what it rests on

- mvm after the fix:
  commit `20c4663f9f74c3f426f449283bc68c05a2792041`,
  with the fix commits
  `13331109d0ab85d5e37302fa12f4181429ddcb1e` and
  `0cccd98d5f8a825519fd01831bdfd8cb9ce5604e`.
- mvm before the fix:
  parent commit `c78c8815c6e3c6beb92f79a4ae028f726dedcbb1`.
- Beam command:
  `beam-client` 0.2.245 (`beam, version 0.2.245`,
  with `beta9` 0.1.303).
- The real observations are issue #7045's listing (460 machines,
  419 `error`,
  41 `paused`) and the captured refusal
  `Error: concurrency_limit_reached: cpu quota exceeded` of 2026-12-17 in
  [what the Beam backend learns from Beam](../../package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md).
- No real Beam machine was made for this verification or for the fix.
  Every command in this verification ran against the hand-written stand-in
  `package/mvm/cli/src/backend/beam/fixture.beam-cli-stand-in.ts`,
  which reaches no provider and is not a capture of a provider answer
  (`fixture.beam-cli-stand-in.ts:1-15`).
  Claims about Beam's real behavior rest on issue #7045 and the package records
  above;
  claims about mvm's cleanup rest on the stand-in and the controls.

### Runnable harness

The package's own controls drive the built `mvm` against that stand-in with a
disposable home and state directory:

```sh
# package/mvm/cli: build, then run the three suites named here
task-run //package/mvm/cli:build
node package/mvm/cli/src/backend/beam/beam-parts.unit.test.ts
node package/mvm/cli/src/backend/beam/beam-backend.unit.test.ts
node package/mvm/cli/src/run-commit.unit.test.ts
```

One scenario by hand,
with the world file the stand-in reads:

```sh
# package/mvm/cli: one refused create against the stand-in
state=<a fresh state folder>
mkdir --parents "$state" <a fresh home folder>
printf '%s' '{"machines":{},"newEndsInError":{"message":"concurrency_limit_reached: cpu quota exceeded"}}' \
  > "$state/world.json"
MVM_FAKE_BEAM_DIR="$state" HOME=<a fresh home folder> \
  MVM_BEAM_COMMAND='["node", "<checkout>/package/mvm/cli/src/backend/beam/fixture.beam-cli-stand-in.ts"]' \
  node package/mvm/cli/dist/final/node/cli.mjs --backend beam create --vcpus 4 --memory 8 dev-refused
cat "$state/world.json"
```

The run behind this record also extracted the pre-fix
`package/mvm/cli/src` and `package/mvm/cli/package.json` with `git archive` at
`c78c8815c6e3c6beb92f79a4ae028f726dedcbb1`
and ran its `src/cli.ts` beside the current built launcher on the same
scenarios.
Both ran inside a disposable container,
with the worktree mounted read-only,
the container's own scratch and home folders,
and no network.
The controls and the direct scenarios gave these results.

### Patterns that work cleanly on the fixed commit

- `beam-parts.unit.test.ts` passed:
  `removes the machine a create that reached its deadline left` and
  `removes the machine a create left when its answer cannot be read`.
- `beam-backend.unit.test.ts` passed:
  `removes the error-state machine a create Beam refused left on the account quota refusal`,
  `removes the error-state machine a generic refused create left and says when that removal failed`,
  `removes the error-state machine a create answer reports on a zero status`,
  `removes the machine a capacity refusal left before trying the next tier`,
  `leaves a standing machine alone when a same-name create is refused`,
  and `removes the machine it made when a create is ended by SIGTERM midway`.
- `run-commit.unit.test.ts` passed:
  `removes the error-state machine a refused run-commit create left`,
  `names the destroy command when a refused run-commit create cannot remove its error-state machine`,
  `removes the machine it made when SIGTERM ends a run-commit create midway`,
  `removes the machine it made when SIGTERM ends a running run-commit`,
  and its existing teardown and destroy controls.
- The direct scenarios against the current launcher:
  a successful `create` left its running machine;
  a same-name refusal left the other caller's machine and its message said why;
  a quota refusal and a generic refusal each ran `beam vm rm` and left no machine;
  an unreadable answer ran `beam vm rm` and left no machine;
  a capacity refusal on all three tiers ran `beam vm rm` three times and left no
  machine;
  `SIGTERM` during a create ran `beam vm rm` and left no machine;
  a refusal whose `rm` failed left the error machine and named
  `mvm --backend beam list` and `mvm --backend beam destroy dev-stuck`.

### Failing patterns before the fix

Each pre-fix scenario below left the machine standing and logged no `beam vm rm`:

- Account quota refusal:
  the stand-in recorded `mvm-dev-refused` in state `error` before answering
  `Error: concurrency_limit_reached: cpu quota exceeded`;
  mvm printed the pre-fix "removed no machine" sentence and left `error`.
- Generic refusal:
  `Error: VM failed to start` left `mvm-dev-failed` in state `error`.
- Unreadable answer:
  the stand-in recorded `mvm-dev-unreadable` in state `running` and printed
  `not json`;
  mvm failed with "an answer this code could not read" and left the machine
  `running`.
- Capacity refusal on every tier:
  the stand-in recorded `mvm-dev-capacity` in state `error` on spot;
  the shared attempt then answered `Error: name already exists`;
  the machine stayed `error`.
- `SIGTERM` during the create:
  `mvm-dev-interrupted` stayed `running`,
  mvm exited by `SIGTERM`,
  and its line said "leaving any machine of that name standing".
- Deadline and a zero-status error answer:
  before the fix,
  the package record says
  `removes the machine a create that reached its deadline left` and the
  zero-status `error` control were red;
  this run reran them green on the fixed commit.

### What the controls do not prove

No real Beam machine was created,
so no real provider listing was read and no claim is made that Beam's gateway
answers these scenarios identically.
The stand-in's `newEndsInError` and `newUnreadableAnswer` scenarios are its own
shapes;
only the message `concurrency_limit_reached: cpu quota exceeded` is copied from
a real capture.
The fix's real-world evidence is the issue's listing and the existing package
records that named the routes.

## Verified workarounds

- On an older mvm or for a machine already left:
  read the machines with `mvm --backend beam list`
  (or `mvm --backend beam list --prefix <two letters>` for one round),
  then run `mvm --backend beam destroy <name>`.
  The destroy confirms the machine gone from two listing reads an interval apart
  and removes a paused machine whole
  ([what a paused Beam machine keeps and costs](../../package/mvm/cli/doc/what-a-paused-beam-machine-keeps-and-costs.md)).
  Tradeoff:
  `beam vm rm` and `mvm destroy` delete the VM and its root disk,
  discarding the machine's data and saved memory;
  snapshots,
  templates and additional named disks are separate
  (Beam's [Lifecycle page](https://docs.beam.cloud/v2/vm/lifecycle)).
- The fix itself is the durable workaround for every route through
  `beamCreate`:
  it removes the machine of the requested name after a refusal,
  unreadable answer,
  error-state answer,
  deadline,
  capacity fallback,
  or `SIGINT`/`SIGTERM` during the create,
  and names the manual commands when the removal fails.
  Tradeoff:
  a refusal whose words say the name already exists removes nothing,
  because removing it could end another caller's machine.
- A maker killed outright by `SIGKILL` cannot run its removal.
  Its machine's `--idle-action pause` and idle limit stop compute and keep its
  disk and RAM;
  removal still takes `mvm --backend beam destroy <name>`.
  Tradeoff:
  a pause is not a delete and the disk stays.

## What does not work

- Treating a nonzero `beam vm new` as proof that Beam made no machine.
  Four hundred nineteen machines in state `error` stood from exactly that
  reading.
- Treating an unreadable answer or a deadline as proof that no machine exists.
  Both left machines in the pre-fix scenarios above.
- Removing the machine on a name-already-exists refusal.
  The machine belongs to another caller;
  the fixed command leaves it and says
  why.
- Waiting for TTL or idle pause to clean up a leftover machine.
  TTL pauses or stops it and keeps its disk and memory;
  the 41 `paused` machines stood until they were destroyed.
- Relying on `run-commit`'s guard to cover the create.
  The guard was installed after `beamCreate` returned;
  the create's own failure paths had no removal.
- Blaming the `error` machines for the account's processor waits.
  The issue's correction and `create-failure.ts:211-223` count only `running`
  machines;
  the 460 held no processors,
  though they were still left resources.

## What is not answered

- Whether Beam's gateway or CLI should delete a VM record it made when the
  machine ends in state `error`,
  or whether keeping it for `beam vm get --json` inspection is intended.
  Beam's Lifecycle page tells a person to inspect `beam vm get NAME --json` for
  the error and configuration,
  which suggests keeping the record may be deliberate.
- Whether a machine in state `error` counts against Beam's account processor
  limit.
  Beam's pricing page defines concurrent vCPUs as the total CPU running at once
  and says paused and stopped VMs do not count;
  Beam publishes no direct sentence about `error`.
  The 2026-12-18 reading of 29 of 30 vCPUs running beside 460 `error` and
  `paused` machines is consistent with their not counting,
  not a direct provider statement.
- Which route left each of the 41 `paused` machines.
  The listing gave states and counts,
  not each machine's create or signal
  history.
- Whether a real `mvm run-commit` on Beam now removes every route.
  This verification made no real Beam machine;
  only the stand-in controls and the direct scenarios ran.
- Whether an `error` machine holds a billed disk.
  A paused machine keeps its disk and saved memory,
  and Beam's pricing page says storage billing is planned,
  not current;
  the issue's comment groups the `error` and `paused` machines as left
  resources without measuring the `error` state's disk.

## Upstream filing decision

### Check `.out-of-scope/`

The files under `.out-of-scope/` were checked on 2026-12-18;
none covers Beam,
`beam-client`,
`beta9`,
or VM cleanup.
No exemption applies.

### Duplicate search and work in progress

Searches run on 2026-12-18:

- `gh search issues --repo beam-cloud/beam-client` for
  `vm error paused`,
  `vm left behind`,
  `concurrency_limit_reached`,
  `paused VM cleanup`,
  and `vm new failure`:
  no results.
  `gh issue list --repo beam-cloud/beam-client --state all` showed only
  issue #61 (a deploy traceback) and #58 (a PyPI version question).
- `gh search prs --repo beam-cloud/beam-client` for
  `vm cleanup`,
  `pause error state`,
  and `idle_action`:
  no results.
  A `run-commit` search returned unrelated PRs.
- `gh api repos/beam-cloud/beta9` and `gh repo view beam-cloud/beta9` answer
  404,
  although Beam's documentation footer links that repository;
  its issues,
  PRs,
  branches and commits could not be searched.
- `gh search issues 'concurrency_limit_reached beam.cloud'` globally:
  no results.
- Work in progress:
  `gh api 'repos/beam-cloud/beam-client/commits?path=python&per_page=5'` showed
  f581b81c on 2026-12-17 (`End errors with the beam feedback command`),
  60375ec3 on 2026-12-09 (`Expose CPU capacity tiers`),
  and earlier feedback and version commits.
  None touches failed-create cleanup or paused or error machine removal.
- No trust or blocklist system was found in the accessible repository:
  its tree has no `vouch`,
  `blocklist`,
  `contributing` or issue-template file,
  and `.github` holds only `workflows`.

### The 6-constraint check

1.  Is it really upstream's fault?
    No.
    The machine record is made before readiness,
    Beam's Lifecycle page exposes `vm rm` and names the `error` state,
    and the defect was mvm throwing away the name of the machine it had asked
    for without reading Beam's listing.
2.  Can upstream fix it?
    Upstream could add automatic deletion,
    but that would remove a record the Lifecycle page tells users to inspect,
    so this is not an architectural limitation and not needed for our defect.
3.  Are they supporting this use case?
    Beam's documentation tells users to inspect an error state and remove VMs
    explicitly;
    no page promises automatic removal of a failed create.
4.  Would the repo welcome our contribution?
    `beam-cloud/beam-client` has issues enabled,
    no issue templates,
    no `CONTRIBUTING` file,
    and no contribution ban found in its tree.
    `beam-cloud/beta9` answered 404,
    so its policy could not be read.
5.  Will they likely fix it?
    No matching issue or pull request appears in the accessible repository,
    and the inaccessible tracker gives no signal either way.
6.  Have we prototyped a minimal fix compatible with their architecture?
    Not attempted.
    The fix belongs in mvm and has already landed there;
    no upstream change is requested.

Decision:
nothing to add upstream.
No upstream issue,
comment or draft is kept,
because the defect is mvm's.
The risk to any future poster is that a public filing exposes their account to
the project's maintainers and any trust system;
filing is the poster's decision.
No recommendation to file is made.

### Readiness check

Recorded on 2026-12-18 against the installed `beam-client` 0.2.245 and
`beta9` 0.1.303:

- Latest and other maintained release lines:
  the installed releases were tested only by reading their source;
  no live reproduction was run against Beam,
  and no other release line was tested.
- Prior art:
  searched the accessible tracker and commit history as above;
  `beam-cloud/beta9` was not readable.
- Intake:
  `beam-cloud/beam-client` has no issue forms or pull-request template;
  its `.github` holds only workflows;
  `beam-cloud/beta9` answered 404.
- Automation:
  the accessible workflows are `ci.yml`,
  `release-cli.yml`,
  `release-go.yml` and `release-js.yml`;
  no triage or trust-list automation was found.
- Duplicate,
  work-in-progress and trust-system searches:
  run on 2026-12-18 as recorded under "Readiness check".
- Draft reproduction:
  not run,
  because no upstream draft exists.
- Runnable reproduction repository:
  not created,
  because no upstream draft is recommended and no permission to
  create one exists.
- Verdict:
  not an upstream report;
  the fix is in mvm.

## Status

Unapproved and non-final:
a Pi run wrote this on 2026-12-18,
and its report cites no owner acceptance.
What is done:
the missing Beam troubleshooting record for issue #7045,
covering the leftover machines in state `error` or `paused`,
the rooted call chain in mvm and Beam's CLI,
the landed fix's routes,
the verification against the stand-in,
and why no upstream report is made.
What is checked:
the pre-fix and fixed mvm sources and commits,
installed `beam-client` 0.2.245 and `beta9` 0.1.303,
Beam's Lifecycle page read on 2026-12-18,
the three focused mvm test files on the fixed commit,
and the direct before-fix and after-fix scenarios against the stand-in.
What is open:
whether Beam should auto-remove an error-state record,
whether `error` machines count against the processor limit,
and which route left each paused machine.
The owner declares completion.
