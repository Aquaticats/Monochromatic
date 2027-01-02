/**
 The sign-in at Google without a key, and what a leg decides about its rented machines.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  decisionsOnARentedMachine,
  googleSignInConfigurationOf,
  ideReleaseRentedLegMvmArguments,
  isRentedCheckId,
  isSafeInACommandLine,
  LARGE_MACHINE,
  machineFor,
  machinesOfTheSuite,
  PREPARATION_FAILED_STATUS,
  RENTED_CHECK_IDS,
  RENTED_CHECKS,
  RENTED_MATRIX,
  rentedLinesOf,
  SMALL_MACHINE,
  valuesOfRunnerFile,
  withoutAResult,
} from '../dist/final/node/ci-rented-machine-testing.mjs';

/**
 A provider as Google names one.
 */
const PROVIDER = 'projects/1/locations/global/workloadIdentityPools/pool/providers/provider';

/**
 One check's answer in the plan.

 @param id - the check

 @param run - whether it runs

 @returns the answer

 @example
 ```ts
 decisionOf({ id: 'rust-lint', run: true });
 ```
 */
function decisionOf({
  id,
  run,
}: {
  readonly id: string;
  readonly run: boolean;
},) {
  return {
    id,
    run,
    fail: false,
    start: '',
    record: 'never',
    reason: 'asked for',
    packages: 'package/a/cli',
    matrix: '[]',
  } as const;
}

await describe({
  name: '',
  children: [
    describe({
      name: machinesOfTheSuite.name,
      children: [
        it({
          name: 'takes every machine whose name begins with the suite\'s, and none of another run or attempt',
          fn: async () => {
            const listing = [
              'zfs-suite-5-1-part-1           running  (8 vCPUs, 32 GiB)  in us-west4',
              'zfs-suite-5-1-account          stopping  (8 vCPUs, 32 GiB)  in us-west4',
              'zfs-suite-5-10-part-1          running  (8 vCPUs, 32 GiB)  in us-west4',
              'zfs-suite-55-1-part-1          running  (8 vCPUs, 32 GiB)  in us-west4',
              'ci-rust-tests-5-1-e92dc480b    running  (32 vCPUs, 128 GiB)  in us-west4',
              '4 machines of other rounds',
            ].join('\n',);
            expect(machinesOfTheSuite({ listing, name: 'zfs-suite-5-1', },),).toStrictEqual([
              'zfs-suite-5-1-part-1',
              'zfs-suite-5-1-account',
            ],);
            expect(machinesOfTheSuite({ listing: '', name: 'zfs-suite-5-1', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: ideReleaseRentedLegMvmArguments.name,
      children: [
        it({
          name: 'rents on demand at Google, names the machine and brings a build back, while tests bring nothing back',
          fn: async () => {
            /**
             The arguments for one leg.
             */
            const build = ideReleaseRentedLegMvmArguments({
              leg: 'build',
              version: '1.2.3',
              machineName: 'id-x64-build-9-1',
            },);
            expect(build,).toContain('gcloud',);
            expect(build,).toContain('run-commit',);
            expect(build,).toContain('--again-when-taken-away',);
            expect(build,).toContain('--as-normal-user',);
            expect(build.join(' ',),).toContain('--rental on-demand',);
            expect(build.join(' ',),).toContain('--name id-x64-build-9-1',);
            expect(build.join(' ',),).toContain('--pull .cache/ide-release-x64/ide-assets/ide-1.2.3-linux-x64.tar.gz',);
            expect(build.join(' ',),).toContain('--pull .cache/ide-release-x64/ide-assets/ide-1.2.3-third-party-licenses.txt',);
            expect(build.join(' ',),).toContain('--pull .cache/ide-release-x64/ide-meta/rustc-x64.txt',);
            expect(build.join(' ',),).toContain('--pull package/ide/app/dist/monochromatic-ide',);
            expect(build.at(-1,),).toContain("LEG='build' VERSION='1.2.3'",);
            /**
             The arguments for the tests leg.
             */
            const tests = ideReleaseRentedLegMvmArguments({
              leg: 'tests',
              version: '',
              machineName: 'id-x64-tests-9-1',
            },);
            expect(tests,).not.toContain('--pull',);
            expect(tests.at(-1,),).toContain("LEG='tests'",);
          },
        },),
      ],
    },),
    describe({
      name: decisionsOnARentedMachine.name,
      children: [
        it({
          name: 'gives each check that can be rented for one rented leg and leaves every other check alone',
          fn: async () => {
            const rentable = RENTED_CHECK_IDS.map(function asked(id,) {
              return decisionOf({
                id,
                run: true,
              },);
            },);
            const other = decisionOf({
              id: 'oxlint-packages',
              run: true,
            },);
            expect(decisionsOnARentedMachine({
              decisions: [...rentable, other,],
              rents: true,
            },),).toEqual([
              ...rentable.map(function onItsMachine(decision,) {
                return {
                  ...decision,
                  matrix: RENTED_MATRIX,
                };
              },),
              other,
            ],);
          },
        },),
        it({
          name: 'leaves the plan as it is for a run that does not rent',
          fn: async () => {
            const decisions = RENTED_CHECK_IDS.map(function asked(id,) {
              return decisionOf({
                id,
                run: true,
              },);
            },);
            expect(decisionsOnARentedMachine({
              decisions,
              rents: false,
            },),).toEqual(decisions,);
          },
        },),
      ],
    },),
    describe({
      name: rentedLinesOf.name,
      children: [
        it({
          name: 'says for each check whether a machine is rented, and for none when the run does not rent',
          fn: async () => {
            const decisions = [
              decisionOf({
                id: 'rust-lint',
                run: false,
              },),
              decisionOf({
                id: 'rust-tests',
                run: true,
              },),
            ];
            expect(rentedLinesOf({
              decisions,
              rents: true,
            },),).toBe('check-closure-rust-rented=false\ncheck-rust-lint-rented=false\ncheck-rust-tests-rented=true',);
            expect(rentedLinesOf({
              decisions,
              rents: false,
            },),).toBe('check-closure-rust-rented=false\ncheck-rust-lint-rented=false\ncheck-rust-tests-rented=false',);
          },
        },),
      ],
    },),
    describe({
      name: googleSignInConfigurationOf.name,
      children: [
        it({
          name: 'asks GitHub for a note to Google and keeps what its address already asked',
          fn: async () => {
            const { credential_source: source, } = googleSignInConfigurationOf({
              provider: PROVIDER,
              account: 'account@example.com',
              requestUrl: 'https://github.example/token?api-version=2',
              requestToken: 'asks',
            },);
            const url = new URL(source.url,);
            expect(url.searchParams.get('api-version',),).toBe('2',);
            expect(url.searchParams.get('audience',),).toBe(`https://iam.googleapis.com/${PROVIDER}`,);
            expect(source.headers.Authorization,).toBe('Bearer asks',);
          },
        },),
        it({
          name: 'becomes the named account and holds no key',
          fn: async () => {
            const configuration = googleSignInConfigurationOf({
              provider: PROVIDER,
              account: 'account@example.com',
              requestUrl: 'https://github.example/token',
              requestToken: 'asks',
            },);
            expect(configuration.audience,).toBe(`//iam.googleapis.com/${PROVIDER}`,);
            expect(configuration.service_account_impersonation_url,).toContain('/account@example.com:generateAccessToken',);
            expect(JSON.stringify(configuration,),).not.toContain('private_key',);
          },
        },),
      ],
    },),
    describe({
      name: isRentedCheckId.name,
      children: [
        it({
          name: 'names the closure rule check and the steps, toolchain components and tools its job on GitHub runs',
          fn: async () => {
            expect(isRentedCheckId('closure-rust',),).toBe(true,);
            expect(RENTED_CHECKS['closure-rust'],).toEqual({
              preparation: [
                'ci-push-checks-closure-libraries.ts',
                'ci-push-checks-system-libraries-install.ts',
                'rust-toolchain-setup.ts',
                'repo-tools-setup.ts',
                'ci-push-checks-closure-prepare.ts',
              ],
              check: 'ci-push-checks-closure-changed.ts',
              components: 'rustc-dev',
              tools: 'cargo-dylint dylint-link monochromatic-lint zig',
              startLimitMinutes: '65',
            },);
          },
        },),
      ],
    },),
    describe({
      name: isSafeInACommandLine.name,
      children: [
        it({
          name: 'takes package folders and a shard',
          fn: async () => {
            expect(isSafeInACommandLine('package/fy/cli-rust package/mvm/cli',),).toBe(true,);
            expect(isSafeInACommandLine('1/2',),).toBe(true,);
          },
        },),
        ...["package/a'; id; '", 'package/$(id)', 'package/a\nid', 'package/a;id', 'package/`id`', '',]
          .map(function refused(value,) {
            return it({
              name: `refuses ${JSON.stringify(value,)}`,
              fn: async () => {
                expect(isSafeInACommandLine(value,),).toBe(false,);
              },
            },);
          },),
      ],
    },),
    describe({
      name: machineFor.name,
      children: [
        it({
          name: 'takes the small machine for one crate and the large one for as many crates as that has processors',
          fn: async () => {
            /**
             More crates than either machine tests at once.
             */
            const many = Number(LARGE_MACHINE.processors,);
            expect(machineFor(1,),).toEqual(SMALL_MACHINE,);
            expect(machineFor(many,),).toEqual(LARGE_MACHINE,);
            expect(Number(LARGE_MACHINE.processors,),).toBeGreaterThan(Number(SMALL_MACHINE.processors,),);
          },
        },),
      ],
    },),
    describe({
      name: withoutAResult.name,
      children: [
        it({
          name: 'says when the machine could not be prepared, and otherwise that none brought a result and what helps',
          fn: async () => {
            expect(withoutAResult(PREPARATION_FAILED_STATUS,),).toContain('could not be prepared',);
            expect(withoutAResult(121,),).toContain('(mvm ended with 121)',);
            expect(withoutAResult(121,),).toContain('RENT_MACHINES_FOR_BRANCH_RUNS',);
          },
        },),
      ],
    },),
    describe({
      name: valuesOfRunnerFile.name,
      children: [
        it({
          name: 'keeps a value with spaces and equals signs whole, and the last of two',
          fn: async () => {
            expect(valuesOfRunnerFile('tools=nextest pwsh\nflag=a=b\n\ntools=nextest\n',),).toEqual({
              tools: 'nextest',
              flag: 'a=b',
            },);
          },
        },),
        it({
          name: 'refuses a value over several lines instead of cutting it',
          fn: async () => {
            expect(function readSeveral() {
              valuesOfRunnerFile('note<<END\nfirst\nEND\n',);
            },).toThrow('over several lines',);
          },
        },),
      ],
    },),
  ],
},);
