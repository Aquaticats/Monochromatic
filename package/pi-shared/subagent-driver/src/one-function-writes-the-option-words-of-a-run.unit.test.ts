/**
 The whole words each start command wrote by hand before one function wrote them: one fixture per place, recorded from the built
 package on 2026-12-23, so a refactor that changes any option, order, omission or default fails here.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  IDLE_SECONDS_OF_A_RUN,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_STANDARD,
  OPENCODE_GO,
  UNIT_GRACE_SECONDS,
  launcherArgumentsOf,
  retryWordsOf,
  retryWordsOfAReview,
  sendBackLaunchCommandOf,
  unitCommandOf,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: retryWordsOf.name,
      children: [
        it({
          name: 'writes the recorded words of an entry naming no limits or optional fields',
          fn: async () => {
            expect(retryWordsOf({
              entry: {
                name: 'a-round',
                branch: 'feat/a-round',
              },
              runsFolder: '/runs',
              deadlineSeconds: 7_200,
            },),).toEqual([
              '--deadline-seconds=7200',
              '--period-seconds=30',
              '--',
              '--runs-folder=/runs',
              '--name=a-round',
              '--branch=feat/a-round',
              '--prompt=/runs/a-round-prompt.md',
              '--cpu-percent=800',
              '--memory=12G',
              '--tasks=3000',
              '--wall=3600',
            ],);
          },
        },),
        it({
          name: 'writes the recorded words of an entry naming every limit and optional field',
          fn: async () => {
            expect(retryWordsOf({
              entry: {
                name: 'b-round',
                branch: 'feat/b-round',
                base: 'a-base',
                prompt: '/reviews/b/brief.md',
                cpuPercent: 200,
                memory: '4G',
                tasks: 100,
                wall: 1_800,
                noEnforceTaskTimeLimit: true,
                run: 4,
                sessionOf: 'older-1',
                session: '/sessions/b.jsonl',
                provider: 'opencode-go',
                model: 'a-model',
              },
              runsFolder: '/runs-b',
              deadlineSeconds: 60,
            },),).toEqual([
              '--deadline-seconds=60',
              '--period-seconds=30',
              '--',
              '--runs-folder=/runs-b',
              '--name=b-round',
              '--branch=feat/b-round',
              '--prompt=/reviews/b/brief.md',
              '--cpu-percent=200',
              '--memory=4G',
              '--tasks=100',
              '--wall=1800',
              '--no-enforce-task-time-limit',
              '--run=4',
              '--base=a-base',
              '--provider=opencode-go',
              '--model=a-model',
              '--session-of=older-1',
              '--session=/sessions/b.jsonl',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: retryWordsOfAReview.name,
      children: [
        it({
          name: 'writes the recorded words of one review',
          fn: async () => {
            expect(retryWordsOfAReview({
              review: 'a-change',
              commit: 'abc123def',
              briefFile: '/reviews/a-change/brief.md',
              runsFolder: '/runs',
              checkoutFolder: '/repo',
            },),).toEqual([
              '--deadline-seconds=21600',
              '--period-seconds=30',
              '--',
              '--checkout-folder=/repo',
              '--runs-folder=/runs',
              '--name=review-a-change',
              '--branch=test/review-a-change',
              '--base=abc123def',
              '--prompt=/reviews/a-change/brief.md',
              '--cpu-percent=800',
              '--memory=12G',
              '--tasks=3000',
              '--wall=3600',
              '--turn-cap=195',
              '--provider=qwen-token-plan-individual',
              '--model=qwen4-max',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: sendBackLaunchCommandOf.name,
      children: [
        it({
          name: 'writes the recorded launch unit and launcher words of a send-back',
          fn: async () => {
            expect(sendBackLaunchCommandOf({
              run: {
                checkoutFolder: '/repo',
                runsFolder: '/runs',
                name: 'a-round',
                newRunNumber: 2,
                branch: 'feat/a-round',
                promptFile: '/state/a-round.whole.md',
                sessionFile: '/sessions/a-round.jsonl',
                turnCap: 500,
                cpuPercent: 400,
                memory: '6G',
                taskCount: 2_048,
                wallSeconds: 3_600,
                provider: 'rate-limit-fallback',
                model: 'writer',
              },
              unit: {
                name: 'launch-a-round-2',
                cpuPercent: 100,
                memory: '1G',
                taskCount: 256,
                ioWeight: 1,
              },
              sessionPath: '/bin',
              home: '/home',
              node: '/bin/node',
              launcherEntry: '/pkg/src/start-pi-run-in-a-worktree.ts',
            },),).toEqual({
              command: 'systemd-run',
              words: [
                '--user',
                '--unit=launch-a-round-2',
                '--collect',
                '--slice=agent-work.slice',
                '--expand-environment=no',
                '--property=MemoryMax=1G',
                '--property=MemorySwapMax=1G',
                '--property=CPUQuota=100%',
                '--property=TasksMax=256',
                '--property=IOWeight=1',
                '--property=WorkingDirectory=/repo/package/pi-shared/subagent-driver',
                '--property=StandardOutput=truncate:/state/a-round.whole.md.out',
                '--property=StandardError=inherit',
                '--setenv=PATH=/bin',
                '--setenv=HOME=/home',
                '/bin/node',
                '/pkg/src/start-pi-run-in-a-worktree.ts',
                '--name=a-round',
                '--branch=feat/a-round',
                '--prompt=/state/a-round.whole.md',
                '--session=/sessions/a-round.jsonl',
                '--run=2',
                '--cpu-percent=400',
                '--memory=6G',
                '--tasks=2048',
                '--wall=3600',
                '--provider=rate-limit-fallback',
                '--model=writer',
                '--turn-cap=500',
                '--runs-folder=/runs',
                '--checkout-folder=/repo',
              ],
            },);
          },
        },),
      ],
    },),
    describe({
      name: launcherArgumentsOf.name,
      children: [
        it({
          name: 'rewrites the wall clock and appends the recorded pool, runs folder and time-limit exception words',
          fn: async () => {
            expect(launcherArgumentsOf({
              commandLine: ['--name=copy-route', '--wall=3000',],
              pool: NEURALWATT_DEEPSEEK_FLEX,
              movesTheRun: true,
              wallSeconds: 3_000,
              runsFolder: '/runs',
            },),).toEqual({
              words: [
                '--name=copy-route',
                '--wall=6000',
                '--provider=neuralwatt',
                '--model=deepseek-v4.1-flash-flex-10',
                '--runs-folder=/runs',
                '--no-enforce-task-time-limit',
              ],
              addedOptions: '--provider=neuralwatt --model=deepseek-v4.1-flash-flex-10 --runs-folder=/runs --no-enforce-task-time-limit',
            },);
            expect(NEURALWATT_DEEPSEEK_FLEX.wallFactor,).toBe(2,);
          },
        },),
        it({
          name: 'rewrites the provider and model the caller named when the run takes another pool, keeping every other word in place',
          fn: async () => {
            expect(launcherArgumentsOf({
              commandLine: [
                `--provider=${NEURALWATT_STANDARD.provider}`,
                `--model=${NEURALWATT_STANDARD.model}`,
                '--name=a',
                '--wait-for-the-git-wrapper',
              ],
              pool: OPENCODE_GO,
              movesTheRun: true,
              runsFolder: '/runs',
            },),).toEqual({
              words: [
                `--provider=${OPENCODE_GO.provider}`,
                `--model=${OPENCODE_GO.model}`,
                '--name=a',
                '--wait-for-the-git-wrapper',
                '--runs-folder=/runs',
              ],
              addedOptions: '--runs-folder=/runs',
            },);
          },
        },),
        it({
          name: 'rewrites the wall clock for a virtual selection and appends only the time-limit exception when the folder is named',
          fn: async () => {
            expect(launcherArgumentsOf({
              commandLine: ['--name=a', '--wall=3000', '--runs-folder=/elsewhere',],
              movesTheRun: false,
              wallFactor: 2,
              wallSeconds: 3_000,
              runsFolder: '/runs',
            },),).toEqual({
              words: [
                '--name=a',
                '--wall=6000',
                '--runs-folder=/elsewhere',
                '--no-enforce-task-time-limit',
              ],
              addedOptions: '--no-enforce-task-time-limit',
            },);
          },
        },),
        it({
          name: 'turns a resumed run folder into its session file, appends no runs folder the caller named, and writes an empty session word when no session file was given',
          fn: async () => {
            expect(launcherArgumentsOf({
              commandLine: ['--name=a', '--session-of=copy-route-4', '--runs-folder=/elsewhere',],
              movesTheRun: false,
              sessionFile: '/sessions/4.jsonl',
              runsFolder: '/runs',
            },),).toEqual({
              words: [
                '--name=a',
                '--session=/sessions/4.jsonl',
                '--runs-folder=/elsewhere',
              ],
              addedOptions: '',
            },);
            expect(launcherArgumentsOf({
              commandLine: ['--name=a', '--session-of=copy-route-4',],
              movesTheRun: false,
              runsFolder: '/runs',
            },),).toEqual({
              words: [
                '--name=a',
                '--session=',
                '--runs-folder=/runs',
              ],
              addedOptions: '--runs-folder=/runs',
            },);
          },
        },),
      ],
    },),
    describe({
      name: unitCommandOf.name,
      children: [
        it({
          name: 'writes the recorded driver words of a unit, including the exception word the wall clock above the task limit adds',
          fn: async () => {
            expect(unitCommandOf({
              fileSystem: {
                foldersAUnitCannotWrite: ['/repo',],
                foldersAUnitMustWrite: ['/repo/.claude/worktrees/pi-copy-route',],
              },
              runName: 'copy-route',
              cpuPercent: 800,
              memory: '12G',
              taskCount: 3_000,
              wallSeconds: 7_200,
              pathOfSession: '/checkout/.cache/chromapm-bin:/usr/bin',
              home: '/fixture/homedir',
              node: '/checkout/.cache/chromapm-bin/node',
              driverEntry: '/pkg/src/drive-pi-subagent.ts',
              runFolder: '/runs/copy-route-4',
              workingFolder: '/repo/.claude/worktrees/pi-copy-route',
              promptFile: '/runs/copy-route-prompt.md',
              scratchFolder: '/fixture/homedir/temp/agent/copy-route-scratch',
              provider: 'neuralwatt',
              model: 'deepseek-v4.1-flash',
              idleSeconds: IDLE_SECONDS_OF_A_RUN,
              turnCap: 400,
              session: '/sessions/copy-route.jsonl',
            },),).toEqual({
              command: 'systemd-run',
              words: [
                '--user',
                '--slice=agent-work.slice',
                '--wait',
                '--unit=pi-copy-route.service',
                '--collect',
                '--expand-environment=no',
                `--property=RuntimeMaxSec=${String(7_200 + UNIT_GRACE_SECONDS,)}`,
                '--property=MemoryMax=12G',
                '--property=MemorySwapMax=12G',
                '--property=CPUQuota=800%',
                '--property=TasksMax=3000',
                '--property=IOWeight=10',
                '--property=OOMPolicy=continue',
                '--property=ReadOnlyPaths="/repo"',
                '--property=ReadWritePaths="/repo/.claude/worktrees/pi-copy-route"',
                '--setenv=PATH=/checkout/.cache/chromapm-bin:/usr/bin',
                '--setenv=HOME=/fixture/homedir',
                '/checkout/.cache/chromapm-bin/node',
                '/pkg/src/drive-pi-subagent.ts',
                '--run-folder=/runs/copy-route-4',
                '--working-folder=/repo/.claude/worktrees/pi-copy-route',
                '--prompt-file=/runs/copy-route-prompt.md',
                '--scratch-folder=/fixture/homedir/temp/agent/copy-route-scratch',
                '--provider=neuralwatt',
                '--model=deepseek-v4.1-flash',
                '--wall-seconds=7200',
                '--no-enforce-task-time-limit',
                '--idle-seconds=0',
                '--turn-cap=400',
                '--session=/sessions/copy-route.jsonl',
              ],
            },);
          },
        },),
      ],
    },),
  ],
},);
