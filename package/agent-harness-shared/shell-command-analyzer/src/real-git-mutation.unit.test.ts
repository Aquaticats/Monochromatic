import { resolveRealGit, } from '@monochromatic-dev/git-executable-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  invokesMutatingGitThroughRealGitPath,
  REAL_GIT_MUTATION_BAN_REASON,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

//region Fixtures

/**
 Absolute real-Git spelling used by string fixtures,
 so the predicate is exercised without touching this host's installation.
 */
const FIXTURE_REAL_GIT_PATH = '/usr/bin/git';

/**
 Executable name that marks a path word as the real Git binary.
 */
const FIXTURE_REAL_GIT_BASENAME = 'git';

/**
 Folder holding the fixture real-Git executable,
 the folder a search-path assignment must name to reach the real binary.
 */
const FIXTURE_REAL_GIT_DIRECTORY = '/usr/bin';

/**
 Folder holding no real-Git executable,
 so a search-path assignment naming it still finds the wrapper.
 */
const FIXTURE_UNRELATED_DIRECTORY = '/opt/unrelated/bin';

/**
 Wrapper layers in the deep-nesting fixture.
 
 Chosen above any fixed recursion bound the guard could carry,
 so the fixture proves wrapper stripping keeps no layer limit.
 */
const DEEP_WRAPPER_LAYER_COUNT = 12;

/**
 Repository root passed to the `-C` remedy in fixture commands.
 */
const FIXTURE_REPOSITORY_ROOT = '/repo';

/**
 Read-only subcommands that must stay allowed through an absolute real-Git path.
 */
const READ_ONLY_SUBCOMMANDS = [
  'for-each-ref',
  'rev-parse',
  'log',
  'show',
  'status',
  'ls-remote',
  'diff',
  'cat-file',
  'ls-files',
  'merge-base',
] as const;

/**
 Runs the guard on a fixture command whose real-Git executable name and folder are injected.
 
 Keeps every string fixture independent of this host's Git installation.
 
 @param command - shell command under test
 
 @returns whether the guard reports a mutating real-Git path invocation
 */
function fixtureMutates(command: string,): Promise<boolean> {
  return invokesMutatingGitThroughRealGitPath({
    command,
    realGitBasenames: [FIXTURE_REAL_GIT_BASENAME,],
    realGitDirectories: [FIXTURE_REAL_GIT_DIRECTORY,],
  },);
}

/**
 Runs the guard on a command that spells the executable this host resolves.
 
 @param commandSuffix - words after the quoted real-Git executable path
 
 @returns whether the guard reports a mutating real-Git path invocation
 */
async function resolvedGitMutates(commandSuffix: string,): Promise<boolean> {
  /**
   Real Git this host exposes, quoted so spaced install paths stay one word.
   */
  const realGit = JSON.stringify(await resolveRealGit(),);
  return await invokesMutatingGitThroughRealGitPath({ command: `${realGit} ${commandSuffix}`, },);
}

//endregion Fixtures

await describe({
  name: 'real-Git mutation guard helpers',
  children: [
    describe({
      name: invokesMutatingGitThroughRealGitPath.name,
      children: [
        describe({
          name: 'mutations through an absolute real-Git path',
          children: [
            it({
              name: 'denies a direct commit',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} commit -m x`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a quoted real-Git path',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`"${FIXTURE_REAL_GIT_PATH}" commit -m x`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind an env assignment prefix',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`env X=1 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a reset behind sudo',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`sudo ${FIXTURE_REAL_GIT_PATH} reset --hard`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a reset behind a sudo option with a value',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`sudo -u root ${FIXTURE_REAL_GIT_PATH} reset --hard`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies an add chained after another command',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`cd x && ${FIXTURE_REAL_GIT_PATH} add .`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a shell -c script string',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`bash -c '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a shell flag cluster',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`bash -lc "${FIXTURE_REAL_GIT_PATH} commit -m x"`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a shell started by env',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`env X=1 bash -c '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a function body',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`f(){ ${FIXTURE_REAL_GIT_PATH} push; }; f`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a mutation after Git global options',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `${FIXTURE_REAL_GIT_PATH} -C ${FIXTURE_REPOSITORY_ROOT} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a mutation after a config override',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} -c user.name=x commit -m x`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies an unqualified stash save',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} stash`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a mutation behind many wrapper layers',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `${'env '.repeat(DEEP_WRAPPER_LAYER_COUNT,)}${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies branch creation',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} branch new-branch`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies branch deletion',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} branch -D old-branch`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies tag creation',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} tag v1.0.0`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a subcommand whose effect is unknown',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} frobnicate`,),).toBe(true,);
              },
            },),
          ],
        },),
        describe({
          name: 'mutations behind a reassigned search path',
          children: [
            it({
              name: 'denies a commit after PATH prepends the real-Git folder',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`PATH=${FIXTURE_REAL_GIT_DIRECTORY}:$PATH git commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit when PATH holds only the real-Git folder',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`PATH=${FIXTURE_REAL_GIT_DIRECTORY} git commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit after PATH appends the real-Git folder',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`PATH=$PATH:${FIXTURE_REAL_GIT_DIRECTORY} git commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit after an env PATH assignment',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`env PATH=${FIXTURE_REAL_GIT_DIRECTORY} git commit -m x`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit after a standalone PATH assignment statement',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`PATH=${FIXTURE_REAL_GIT_DIRECTORY}; git commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit after an exported PATH assignment',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`export PATH=${FIXTURE_REAL_GIT_DIRECTORY}; git commit -m x`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a mutation behind a wrapper and a PATH assignment',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `sudo -u root PATH=${FIXTURE_REAL_GIT_DIRECTORY} git reset --hard`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a shell started with a reassigned PATH',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `PATH=${FIXTURE_REAL_GIT_DIRECTORY} bash -c 'git commit -m x'`,
                  ),
                ).toBe(true,);
              },
            },),
          ],
        },),
        describe({
          name: 'commands a reassigned search path must not block',
          children: [
            it({
              name: 'allows the wrapper when PATH is assigned its own value',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('PATH=$PATH git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'allows the wrapper when PATH adds a folder holding no real Git',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`PATH=${FIXTURE_UNRELATED_DIRECTORY}:$PATH git commit -m x`,),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe with the real-Git folder on PATH',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`PATH=${FIXTURE_REAL_GIT_DIRECTORY}:$PATH git rev-parse HEAD`,),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows a program that is not Git under a reassigned PATH',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`PATH=${FIXTURE_REAL_GIT_DIRECTORY} ls`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows a commit that runs before a later PATH assignment',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`git commit -m x; PATH=${FIXTURE_REAL_GIT_DIRECTORY}`,),)
                  .toBe(false,);
              },
            },),
          ],
        },),
        describe({
          name: 'split-string payloads attached to their option',
          children: [
            it({
              name: 'denies a commit inside an attached split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S'${FIXTURE_REAL_GIT_PATH} commit -m x'`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside an attached split-string payload after another option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(`env -u X -S'${FIXTURE_REAL_GIT_PATH} commit -m x'`,),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a separated split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit whose arguments follow an attached split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S'${FIXTURE_REAL_GIT_PATH}' commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit whose arguments follow a separated split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S '${FIXTURE_REAL_GIT_PATH}' commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows a read-only probe whose arguments follow a split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S'${FIXTURE_REAL_GIT_PATH}' rev-parse HEAD`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'denies a commit inside an attached long split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env --split-string='${FIXTURE_REAL_GIT_PATH} commit -m x'`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows a read-only probe inside an attached split-string payload',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S'${FIXTURE_REAL_GIT_PATH} rev-parse HEAD'`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows an attached split-string payload that runs no Git',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -S'echo hi'`,),).toBe(false,);
              },
            },),
          ],
        },),
        describe({
          name: 'mutations behind a program that starts another program',
          children: [
            it({
              name: 'denies a commit behind the systemd-run scope options',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --user --scope -- ${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind a systemd-run option with a value',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --user --scope -p MemoryMax=8G -- ${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind an attached systemd-run option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --unit=build --user ${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind a separated systemd-run option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --unit build --user ${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind a systemd-run started by timeout',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `timeout 600 systemd-run --user --scope -- ${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper through the systemd-run scope options',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('systemd-run --user --scope -- git commit -m x',),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe through systemd-run',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --user --scope -- ${FIXTURE_REAL_GIT_PATH} rev-parse HEAD`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind a lock file',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`flock /tmp/repo.lock ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind a lock option with a value',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `flock -w 5 /tmp/repo.lock ${FIXTURE_REAL_GIT_PATH} commit -m x`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside the command string flock runs',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`flock -c '${FIXTURE_REAL_GIT_PATH} commit -m x' /tmp/repo.lock`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind a lock file',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('flock /tmp/repo.lock git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit in a command string that follows the lock file',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `flock /tmp/repo.lock -c '${FIXTURE_REAL_GIT_PATH} commit -m x'`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'allows a read-only probe whose words follow a lock command string',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`flock -c '${FIXTURE_REAL_GIT_PATH} branch' /tmp/repo.lock`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows a watch program whose argument spells a command separator',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `watch --exec printf '%s\\n' '; ${FIXTURE_REAL_GIT_PATH} commit'`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind the watch exec option',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`watch -x ${FIXTURE_REAL_GIT_PATH} commit`,),).toBe(true,);
              },
            },),
            it({
              name: 'allows a command word after a mask that looks hexadecimal',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`taskset 1 cc ${FIXTURE_REAL_GIT_PATH} commit`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows a find command whose arguments spell a batching word',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    String.raw`find . -exec printf '%s\n' + -exec ${FIXTURE_REAL_GIT_PATH} commit \;`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit inside a shell a unit starts without a search path',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --user -E PATH=${FIXTURE_REAL_GIT_DIRECTORY} -- sh -c 'git commit -m x'`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a shell a unit starts without a search path by long option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `systemd-run --user --setenv=PATH=${FIXTURE_REAL_GIT_DIRECTORY} -- sh -c 'git commit -m x'`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'allows a commit inside a shell a unit starts with another variable set',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    "systemd-run --user -E HOME=/root -- sh -c 'git commit -m x'",
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit inside the command string watch runs',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`watch '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit watch runs after an interval option',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`watch -n 2 '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows a read-only probe watch runs',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`watch '${FIXTURE_REAL_GIT_PATH} rev-parse HEAD'`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'denies a commit inside an eval argument',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`eval '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit spelled as several eval arguments',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`eval ${FIXTURE_REAL_GIT_PATH} commit -m x`,),).toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper inside an eval argument',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`eval 'git commit -m x'`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe inside an eval argument',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`eval '${FIXTURE_REAL_GIT_PATH} rev-parse HEAD'`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind a find command option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    String.raw`find . -name '*.ts' -exec ${FIXTURE_REAL_GIT_PATH} commit -m x {} \;`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind a find directory command option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `find . -type f -execdir ${FIXTURE_REAL_GIT_PATH} add {} +`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit behind the second find command option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    String.raw`find . -exec echo {} \; -exec ${FIXTURE_REAL_GIT_PATH} push \;`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind a find command option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    String.raw`find . -name '*.ts' -exec git commit -m x {} \;`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe behind a find command option',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    String.raw`find . -exec ${FIXTURE_REAL_GIT_PATH} rev-parse HEAD {} \;`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows a find expression that runs no program',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`find . -name '*.ts' -print`,),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit inside a shell busybox starts',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`busybox sh -c '${FIXTURE_REAL_GIT_PATH} commit -m x'`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper inside a shell busybox starts',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`busybox sh -c 'git commit -m x'`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows a busybox applet that runs no Git',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('busybox ls -la',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit spelled as a path on another host',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`ssh build-host ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit inside a quoted command string on another host',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `ssh build-host 'cd ${FIXTURE_REPOSITORY_ROOT} && ${FIXTURE_REAL_GIT_PATH} commit -m x'`,
                  ),
                ).toBe(true,);
              },
            },),
            it({
              name: 'allows a read-only probe inside a quoted command string on another host',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `ssh build-host '${FIXTURE_REAL_GIT_PATH} status --short'`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows the wrapper inside a quoted command string on another host',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `ssh build-host 'cd ${FIXTURE_REPOSITORY_ROOT} && git commit -m x'`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows the wrapper named on another host',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('ssh build-host git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a commit on another host after a local search-path assignment',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `PATH=${FIXTURE_REAL_GIT_DIRECTORY}:$PATH ssh build-host git commit -m x`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit after a cpu list',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`taskset -c 0-3 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'denies a commit after a bare affinity mask',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`taskset 0x3 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper after a cpu list',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('taskset -c 0-3 git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit after a scheduling priority',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`chrt -f 50 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper after a scheduling priority',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('chrt -f 50 git commit -m x',),).toBe(false,);
              },
            },),
          ],
        },),
        describe({
          name: 'wrapper forms the table already carries',
          children: [
            it({
              name: 'denies a commit behind xargs',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`xargs -n 1 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind xargs',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('xargs -n 1 git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind timeout',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`timeout 600 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind timeout',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('timeout 600 git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind nice',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`nice -n 5 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind nice',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('nice -n 5 git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind ionice',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`ionice -c 2 -n 7 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind ionice',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('ionice -c 2 -n 7 git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind stdbuf',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`stdbuf -o 0 ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind stdbuf',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('stdbuf -o 0 git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind nohup',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`nohup ${FIXTURE_REAL_GIT_PATH} commit -m x`,),).toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind nohup',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('nohup git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind setsid',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`setsid --wait ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind setsid',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('setsid --wait git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind the time keyword',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`time -p ${FIXTURE_REAL_GIT_PATH} commit -m x`,),).toBe(true,);
              },
            },),
            it({
              name: 'allows the wrapper behind the time keyword',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('time -p git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'denies a commit behind an env argv0 option',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`env -a git ${FIXTURE_REAL_GIT_PATH} commit -m x`,),)
                  .toBe(true,);
              },
            },),
          ],
        },),
        describe({
          name: 'commands that run on a search path the wrapper is absent from',
          children: [
            it({
              name: 'denies a commit run on the default search path',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('command -p git commit -m x',),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit run inside a shell started on the default search path',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`command -p bash -c 'git commit -m x'`,),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit run with no inherited environment',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env -i git commit -m x',),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit run with no inherited environment by long option',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env --ignore-environment git commit -m x',),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit run after PATH is unset',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env -u PATH git commit -m x',),).toBe(true,);
              },
            },),
            it({
              name: 'denies a commit run after PATH is unset by attached long option',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env --unset=PATH git commit -m x',),).toBe(true,);
              },
            },),
            it({
              name: 'allows a read-only probe run on the default search path',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('command -p git rev-parse HEAD',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a name lookup that runs no program at all',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('command -v git commit -m x',),).toBe(false,);
                e(await fixtureMutates(`command -V ${FIXTURE_REAL_GIT_PATH} commit -m x`,),).toBe(false,);
                e(await fixtureMutates('command -pv git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe run with no inherited environment',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env -i git rev-parse HEAD',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a commit run after a variable other than PATH is unset',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env -u HOME git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a commit run with the inherited environment',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('env git commit -m x',),).toBe(false,);
              },
            },),
          ],
        },),
        describe({
          name: 'read-only probes through an absolute real-Git path',
          children: [
            ...READ_ONLY_SUBCOMMANDS.map(function readOnlySubcommandCase(subcommand,) {
              return it({
                name: `allows ${subcommand}`,
                fn: async ({ expect: e, },) => {
                  e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} ${subcommand}`,),)
                    .toBe(false,);
                },
              },);
            },),
            it({
              name: 'allows version output without a subcommand',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} --version`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe after Git global options',
              fn: async ({ expect: e, },) => {
                e(
                  await fixtureMutates(
                    `${FIXTURE_REAL_GIT_PATH} -C ${FIXTURE_REPOSITORY_ROOT} status --short`,
                  ),
                ).toBe(false,);
              },
            },),
            it({
              name: 'allows branch listing',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} branch --list`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows branch listing filtered by a contained commit',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} branch --contains HEAD`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows tag listing',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} tag --list 'v*'`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows stash listing',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} stash list`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows remote listing',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} remote -v`,),).toBe(false,);
              },
            },),
            it({
              name: 'allows a config read',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} config --get user.name`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows a worktree listing',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`${FIXTURE_REAL_GIT_PATH} worktree list`,),).toBe(false,);
              },
            },),
          ],
        },),
        describe({
          name: 'commands that are not a real-Git path invocation',
          children: [
            it({
              name: 'allows the wrapper selected from PATH',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('git commit -m x',),).toBe(false,);
              },
            },),
            it({
              name: 'allows the wrapper with the root passed through -C',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`git -C ${FIXTURE_REPOSITORY_ROOT} commit -m x`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows a document path that only contains the directory word git',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('cat /usr/share/doc/git/RelNotes',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a script stored in a directory named git',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('bash /fixture/homedir/git/check-notes.sh',),).toBe(false,);
              },
            },),
            it({
              name: 'allows a differently named binary in the same directory',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates('/usr/bin/gitk --version',),).toBe(false,);
              },
            },),
            it({
              name: 'allows the real-Git path quoted inside prose',
              fn: async ({ expect: e, },) => {
                e(await fixtureMutates(`echo "${FIXTURE_REAL_GIT_PATH} commit -m x"`,),)
                  .toBe(false,);
              },
            },),
            it({
              name: 'allows a read-only probe through the resolver executable',
              fn: async ({ expect: e, },) => {
                e(await resolvedGitMutates('rev-parse HEAD',),).toBe(false,);
              },
            },),
          ],
        },),
        describe({
          name: 'resolver-derived executable names',
          children: [
            it({
              name: 'denies a mutation through the executable the resolver returns',
              fn: async ({ expect: e, },) => {
                e(await resolvedGitMutates('commit -m x',),).toBe(true,);
              },
            },),
          ],
        },),
      ],
    },),
    describe({
      name: 'REAL_GIT_MUTATION_BAN_REASON',
      children: [
        it({
          name: 'names the wrapper invocation to run instead',
          fn: async ({ expect: e, },) => {
            e(REAL_GIT_MUTATION_BAN_REASON.includes('git -C <repository-root>',),)
              .toBe(true,);
          },
        },),
        it({
          name: 'names the read-only probes that stay allowed',
          fn: async ({ expect: e, },) => {
            e(REAL_GIT_MUTATION_BAN_REASON.includes('rev-parse',),).toBe(true,);
            e(REAL_GIT_MUTATION_BAN_REASON.includes('for-each-ref',),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
