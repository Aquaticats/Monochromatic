/**
 Tests for the environment boundary rules the technology vets require.
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  ASCIINEMA_PROGRAM,
  buildAsciinemaArguments,
  buildPodmanRunArguments,
  buildPreparationExecArguments,
  buildRecorderExecArguments,
  CAPTURED_ENVIRONMENT_VARIABLES,
  DEFAULT_CONTAINER_LIMITS,
  environmentWithoutGithubToken,
  GITHUB_TOKEN_VARIABLE,
  INVENTED_IDENTITY,
  INVENTED_RUNTIME_DIRECTORY,
  isSafeCommandName,
  RECORDED_SHELL_COMMAND,
  recordingContainerName,
  stageInputs,
  type Scenario,
} from '../dist/final/node/index.mjs';

/**
 The arguments of the default container run.

 @returns argument list after the podman program name
 */
function defaultPodmanArgs(): readonly string[] {
  return buildPodmanRunArguments({
    image: 'localhost/monochromatic/terminal-recording:latest',
    imageReference:
      'localhost/monochromatic/terminal-recording:latest@sha256:0',
    stagingDirectory: '/cache/staging',
    castFileName: 'demo.cast',
    limits: DEFAULT_CONTAINER_LIMITS,
  },);
}

/**
 Reads the value after one flag in an argument list.

 @param args - argument list
 @param flag - flag to find

 @returns the value, or an empty string when absent
 */
function valueAfter(args: readonly string[], flag: string,): string {
  const at = args.indexOf(flag,);
  return at === (-1) ? '' : args[at + 1] ?? '';
}

await describe({
  name: '',
  children: [
    describe({
      name: buildAsciinemaArguments.name,
      children: [
        it({
          name: 'records non-headless with a fixed window, controlled environment and exit status',
          fn: async () => {
            const scenario: Scenario = {
              name: 'demo',
              title: 'Demo title',
              steps: [{ kind: 'waitForExit', },],
            };
            const args = buildAsciinemaArguments({
              scenario,
              castPath: '/recording/output/demo.cast',
            },);
            expect(args[0],).toBe('rec',);
            expect(args,).not.toContain('--headless',);
            expect(valueAfter(args, '--window-size',),).toBe('100x30',);
            expect(valueAfter(args, '--capture-env',),).toBe(
              CAPTURED_ENVIRONMENT_VARIABLES.join(',',),
            );
            expect(CAPTURED_ENVIRONMENT_VARIABLES,).toEqual([
              'RECORDING_IMAGE',
              'SHELL',
              'TERM',
              'USER',
            ],);
            expect(valueAfter(args, '--title',),).toBe('Demo title',);
            expect(args,).toContain('--return',);
            expect(args.at(-1,),).toBe('/recording/output/demo.cast',);
            expect(ASCIINEMA_PROGRAM,).toBe('/usr/local/bin/asciinema',);
            expect(RECORDED_SHELL_COMMAND,).toContain('--rcfile',);
            expect(RECORDED_SHELL_COMMAND,).toContain('recording-bashrc',);
          },
        },),
        it({
          name: 'uses the shell command the scenario names',
          fn: async () => {
            const scenario: Scenario = {
              name: 'demo',
              title: 'Demo title',
              shell: 'fish',
              steps: [{ kind: 'waitForExit', },],
            };
            const args = buildAsciinemaArguments({
              scenario,
              castPath: '/recording/output/demo.cast',
            },);
            const command = valueAfter(args, '--command',);
            expect(command,).toContain('recording-setup.bash /usr/bin/fish ',);
            expect(command,).toContain('--init-command',);
            expect(command,).toContain('/recording/input/recording-fish',);
          },
        },),
        it({
          name: 'uses the zsh command with its staged ZDOTDIR and no global rcs',
          fn: async () => {
            const scenario: Scenario = {
              name: 'demo',
              title: 'Demo title',
              shell: 'zsh',
              steps: [{ kind: 'waitForExit', },],
            };
            const args = buildAsciinemaArguments({
              scenario,
              castPath: '/recording/output/demo.cast',
            },);
            const command = valueAfter(args, '--command',);
            expect(command,).toBe(
              '/bin/bash /recording/input/recording-setup.bash /usr/bin/env ZDOTDIR=/recording/input/recording-zsh /usr/bin/zsh --no-globalrcs --interactive',
            );
          },
        },),
        it({
          name: 'uses the pwsh command with its staged XDG_CONFIG_HOME and no logo',
          fn: async () => {
            const scenario: Scenario = {
              name: 'demo',
              title: 'Demo title',
              shell: 'pwsh',
              steps: [{ kind: 'waitForExit', },],
            };
            const args = buildAsciinemaArguments({
              scenario,
              castPath: '/recording/output/demo.cast',
            },);
            const command = valueAfter(args, '--command',);
            expect(command,).toBe(
              '/bin/bash /recording/input/recording-setup.bash /usr/bin/env XDG_CONFIG_HOME=/recording/input/recording-pwsh /usr/local/bin/pwsh -NoLogo -Interactive',
            );
          },
        },),
      ],
    },),
    describe({
      name: buildPodmanRunArguments.name,
      children: [
        it({
          name: 'isolates the container with no network, a read-only root and only invented variables',
          fn: async () => {
            const args = defaultPodmanArgs();
            expect(args.slice(0, 2,),).toEqual(['run', '--rm',],);
            expect(args,).toContain('--network=none',);
            expect(args,).toContain('--read-only',);
            expect(valueAfter(args, '--hostname',),).toBe(INVENTED_IDENTITY.hostname,);
            expect(valueAfter(args, '--workdir',),).toBe(INVENTED_IDENTITY.home,);
            expect(valueAfter(args, '--user',),).toBe('1000:1000',);
            const envValues = args.flatMap(function envAfter(argument, index,): string[] {
              return argument === '--env' ? [args[index + 1] ?? '',] : [];
            },);
            expect(envValues,).toContain(`HOME=${INVENTED_IDENTITY.home}`,);
            expect(envValues,).toContain(`USER=${INVENTED_IDENTITY.user}`,);
            expect(envValues,).toContain(`SHELL=${INVENTED_IDENTITY.shell}`,);
            expect(envValues,).toContain(
              `XDG_RUNTIME_DIR=${INVENTED_RUNTIME_DIRECTORY}`,
            );
            expect(INVENTED_RUNTIME_DIRECTORY.startsWith(`${INVENTED_IDENTITY.home}/`,),)
              .toBe(true,);
            expect(
              envValues.some(function mentionsRecordingImage(value,): boolean {
                return value.startsWith('RECORDING_IMAGE=',);
              },),
            ).toBe(true,);
            const forbiddenHostMarkers = [
              '/home/elsewhere',
              '/tmp',
              '/run/user',
              'DISPLAY',
              'WAYLAND_DISPLAY',
              'DBUS_SESSION_BUS_ADDRESS',
            ];
            for (const marker of forbiddenHostMarkers) {
              expect(
                envValues.some(function hasMarker(value,): boolean {
                  return value.includes(marker,);
                },),
              ).toBe(false,);
            }
            const mounts = args.flatMap(function volumeAfter(argument, index,): string[] {
              return argument === '--volume' ? [args[index + 1] ?? '',] : [];
            },);
            expect(mounts,).toEqual([
              '/cache/staging/input:/recording/input:ro',
              '/cache/staging/output:/recording/output:rw',
            ],);
            expect(args,).toContain('--cpus=2',);
            expect(args,).toContain('--memory=1g',);
            expect(args,).toContain(`--pids-limit=${String(DEFAULT_CONTAINER_LIMITS.pidsLimit,)}`,);
            expect(args,).not.toContain('--privileged',);
            expect(args.some(function isCapability(argument,): boolean {
              return argument.startsWith('--cap-add',);
            },),).toBe(false,);
            expect(args,).not.toContain('--sysctl',);
          },
        },),
        it({
          name: 'sets SHELL to the executable of the shell the scenario names',
          fn: async () => {
            const args = buildPodmanRunArguments({
              image: 'localhost/monochromatic/terminal-recording:latest',
              imageReference:
                'localhost/monochromatic/terminal-recording:latest@sha256:0',
              stagingDirectory: '/cache/staging',
              castFileName: 'demo.cast',
              limits: DEFAULT_CONTAINER_LIMITS,
              shell: 'fish',
            },);
            const envValues = args.flatMap(function envAfter(argument, index,): string[] {
              return argument === '--env' ? [args[index + 1] ?? '',] : [];
            },);
            expect(envValues,).toContain('SHELL=/usr/bin/fish',);
          },
        },),
        it({
          name: 'sets SHELL to /usr/bin/zsh when the scenario names zsh',
          fn: async () => {
            const args = buildPodmanRunArguments({
              image: 'localhost/monochromatic/terminal-recording:latest',
              imageReference:
                'localhost/monochromatic/terminal-recording:latest@sha256:0',
              stagingDirectory: '/cache/staging',
              castFileName: 'demo.cast',
              limits: DEFAULT_CONTAINER_LIMITS,
              shell: 'zsh',
            },);
            const envValues = args.flatMap(function envAfter(argument, index,): string[] {
              return argument === '--env' ? [args[index + 1] ?? '',] : [];
            },);
            expect(envValues,).toContain('SHELL=/usr/bin/zsh',);
          },
        },),
        it({
          name: 'sets SHELL to /usr/local/bin/pwsh when the scenario names pwsh',
          fn: async () => {
            const args = buildPodmanRunArguments({
              image: 'localhost/monochromatic/terminal-recording:latest',
              imageReference:
                'localhost/monochromatic/terminal-recording:latest@sha256:0',
              stagingDirectory: '/cache/staging',
              castFileName: 'demo.cast',
              limits: DEFAULT_CONTAINER_LIMITS,
              shell: 'pwsh',
            },);
            const envValues = args.flatMap(function envAfter(argument, index,): string[] {
              return argument === '--env' ? [args[index + 1] ?? '',] : [];
            },);
            expect(envValues,).toContain('SHELL=/usr/local/bin/pwsh',);
          },
        },),
        it({
          name: 'gives each concurrent replay its own container name, mounts and no published port',
          fn: async () => {
            const names = ['/cache/staging-one', '/cache/staging-two',];
            const argsFor = names.map(function argsOf(stagingDirectory,): readonly string[] {
              return buildPodmanRunArguments({
                image: 'localhost/monochromatic/terminal-recording:latest',
                imageReference:
                  'localhost/monochromatic/terminal-recording:latest@sha256:0',
                stagingDirectory,
                castFileName: 'demo.cast',
                limits: DEFAULT_CONTAINER_LIMITS,
              },);
            },);
            const [first, second,] = argsFor;
            if ((first === undefined) || (second === undefined))
              throw new Error('expected two argument lists',);
            const firstName = valueAfter(first, '--name',);
            const secondName = valueAfter(second, '--name',);
            expect(firstName,).toBe(recordingContainerName(names[0] ?? '',),);
            expect(secondName,).toBe(recordingContainerName(names[1] ?? '',),);
            expect(firstName,).not.toBe('',);
            expect(firstName,).not.toBe(secondName,);
            expect(recordingContainerName('/cache/a b',),).toBe(
              'terminal-recording-a-b',
            );
            function mountsOf(args: readonly string[],): readonly string[] {
              return args.flatMap(function volumeAfter(argument, index,): string[] {
                return argument === '--volume' ? [args[index + 1] ?? '',] : [];
              },);
            }
            expect(mountsOf(first,),).not.toEqual(mountsOf(second,),);
            expect(mountsOf(first,).every(function underFirst(mount,): boolean {
              return mount.startsWith(`${names[0] ?? ''}/`,);
            },),).toBe(true,);
            expect(mountsOf(second,).every(function underSecond(mount,): boolean {
              return mount.startsWith(`${names[1] ?? ''}/`,);
            },),).toBe(true,);
            for (const args of argsFor) {
              expect(args,).toContain('--network=none',);
              for (const flag of ['--publish', '-p', '--publish-all', '-P',]) {
                expect(args,).not.toContain(flag,);
              }
            }
          },
        },),
        it({
          name: 'starts a requested systemd container detached with a writable root and its own start command',
          fn: async () => {
            const args = buildPodmanRunArguments({
              image: 'localhost/monochromatic/terminal-recording:latest',
              imageReference:
                'localhost/monochromatic/terminal-recording:latest@sha256:0',
              stagingDirectory: '/cache/staging',
              castFileName: 'demo.cast',
              limits: DEFAULT_CONTAINER_LIMITS,
              container: {
                serviceManager: 'systemd',
                beforeRecording: [
                  { program: '/usr/bin/true', arguments: [], },
                ],
              },
            },);
            expect(args.slice(0, 3,),).toEqual(['run', '--detach', '--rm',],);
            expect(args,).toContain('--systemd=always',);
            expect(args,).toContain('--cgroupns=private',);
            expect(args,).toContain('--cap-add=SYS_ADMIN',);
            expect(args,).toContain('--network=none',);
            expect(args,).not.toContain('--read-only',);
            expect(valueAfter(args, '--user',),).toBe('0:0',);
            expect(valueAfter(args, '--hostname',),).toBe(INVENTED_IDENTITY.hostname,);
            expect(args,).toContain('/run:rw',);
            expect(args.indexOf('--entrypoint',),).toBeGreaterThan(-1,);
            expect(args.at(-1,),).toContain('/etc/machine-id',);
            expect(args.at(-1,),).toContain('/sbin/init',);
            expect(args,).not.toContain('run-in-container',);
          },
        },),
        it({
          name: 'builds podman exec arguments for preparation and the recorder',
          fn: async () => {
            const recorded = buildPreparationExecArguments({
              containerName: 'terminal-recording-demo',
              step: { program: '/recording/input/bin/secret', arguments: ['status',], },
              recordedUser: '1000:1000',
            },);
            expect(recorded,).toEqual([
              'exec',
              '--user',
              '1000:1000',
              'terminal-recording-demo',
              '/recording/input/bin/secret',
              'status',
            ],);
            const rootStep = buildPreparationExecArguments({
              containerName: 'terminal-recording-demo',
              step: {
                program: '/usr/bin/tee',
                arguments: ['/home/recorder/rules.jsonc',],
                asRoot: true,
              },
              recordedUser: '1000:1000',
            },);
            expect(rootStep.slice(0, 4,),).toEqual([
              'exec',
              '--user',
              '0:0',
              'terminal-recording-demo',
            ],);
            expect(buildRecorderExecArguments({
              containerName: 'terminal-recording-demo',
              castFileName: 'demo.cast',
              recordedUser: '1000:1000',
            },),).toEqual([
              'exec',
              '--user',
              '1000:1000',
              '--workdir',
              '/home/recorder',
              'terminal-recording-demo',
              '/usr/local/bin/node',
              '/recording/input/recorder.mjs',
              'run-in-container',
              '--scenario',
              '/recording/input/scenario.ts',
              '--cast',
              '/recording/output/demo.cast',
            ],);
          },
        },),
        it({
          name: 'adds only the named rights a scenario asks for and keeps the network off',
          fn: async () => {
            const args = buildPodmanRunArguments({
              image: 'localhost/monochromatic/terminal-recording:latest',
              imageReference:
                'localhost/monochromatic/terminal-recording:latest@sha256:0',
              stagingDirectory: '/cache/staging',
              castFileName: 'demo.cast',
              limits: DEFAULT_CONTAINER_LIMITS,
              container: {
                capabilities: ['NET_ADMIN',],
                sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
                packages: ['wireguard-tools',],
                kernelModules: ['wireguard',],
                writableFolders: ['/usr/lib/modules',],
              },
            },);
            expect(args,).toContain('--cap-add=NET_ADMIN',);
            expect(valueAfter(args, '--sysctl',),).toBe(
              'net.ipv4.conf.all.src_valid_mark=1',
            );
            expect(args,).toContain('--tmpfs',);
            expect(args,).toContain('/usr/lib/modules:rw,mode=1777',);
            expect(args,).toContain('--network=none',);
            expect(args,).toContain('--read-only',);
            expect(args,).not.toContain('--privileged',);
            expect(args,).not.toContain('--network=host',);
          },
        },),
      ],
    },),
    describe({
      name: environmentWithoutGithubToken.name,
      children: [
        it({
          name: 'removes GITHUB_TOKEN from child environments and keeps other values',
          fn: async () => {
            /**
             Environment with a token and ordinary values.
             */
            const childEnvironment = environmentWithoutGithubToken({
              GITHUB_TOKEN: 'secret-workflow-token',
              PATH: '/usr/bin',
              HOME: '/home/example',
            },);
            expect(GITHUB_TOKEN_VARIABLE,).toBe('GITHUB_TOKEN',);
            expect(childEnvironment,).toEqual({
              PATH: '/usr/bin',
              HOME: '/home/example',
            },);
            expect(Object.hasOwn(childEnvironment, 'GITHUB_TOKEN',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: stageInputs.name,
      children: [
        it({
          name: 'stages the built CLI under its command name and each alias',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'stage-inputs-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'fake-cli', version: '1.0.0', },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("ran");\n', 'utf8',);
            const scenarioFilePath = join(directory.path, 'demo.scenario.ts',);
            await writeFile(scenarioFilePath, 'export default {};\n', 'utf8',);
            const recorderBundlePath = join(directory.path, 'recorder.mjs',);
            await writeFile(recorderBundlePath, '// recorder\n', 'utf8',);
            const stagingDirectory = join(directory.path, 'staging',);
            await mkdir(stagingDirectory, { recursive: true, },);
            const scenario: Scenario = {
              name: 'demo',
              title: 'Demo',
              steps: [{ kind: 'waitForExit', },],
            };
            await stageInputs({
              scenario,
              promptProgramPath: cliPath,
              scenarioFilePath,
              cliExecutablePath: cliPath,
              commandName: 'demo',
              commandAliases: ['demo-alias',],
              castFileName: 'demo.cast',
              stagingDirectory,
              recorderBundlePath,
            },);
            const stagedContents = await Promise.all(
              ['demo', 'demo-alias',].map(async function readStaged(stagedName,): Promise<{
                readonly text: string;
                readonly mode: number;
              }> {
                const staged = join(stagingDirectory, 'input', 'bin', stagedName,);
                return {
                  text: await readFile(staged, 'utf8',),
                  mode: (await stat(staged,)).mode,
                };
              },),
            );
            for (const staged of stagedContents) {
              expect(staged.text,).toBe('console.log("ran");\n',);
              expect(staged.mode & 0o777,).toBe(0o755,);
            }
            const badRequests = [
              {
                commandName: 'demo',
                commandAliases: ['../escape',],
              },
              {
                commandName: 'demo',
                commandAliases: ['demo',],
              },
              {
                commandName: 'demo',
                commandAliases: ['demo-alias',],
                installInHome: true,
              },
            ];
            const failures = await Promise.all(badRequests.map(async function stageBad(bad,): Promise<string> {
              try {
                await stageInputs({
                  scenario,
                  promptProgramPath: cliPath,
                  scenarioFilePath,
                  cliExecutablePath: cliPath,
                  ...bad,
                  castFileName: 'demo.cast',
                  stagingDirectory,
                  recorderBundlePath,
                },);
                return '';
              }
              catch (error) {
                return caughtValueText(error,);
              }
            },),);
            expect(failures[0],).toContain('plain file name',);
            expect(failures[1],).toContain('repeats a command name',);
            expect(failures[2],).toContain('cannot be combined',);
          },
        },),
        it({
          name: 'stages the start file of the shell the scenario names',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'stage-fish-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'fake-cli', version: '1.0.0', },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("ran");\n', 'utf8',);
            const scenarioFilePath = join(directory.path, 'fish.scenario.ts',);
            await writeFile(scenarioFilePath, 'export default {};\n', 'utf8',);
            const recorderBundlePath = join(directory.path, 'recorder.mjs',);
            await writeFile(recorderBundlePath, '// recorder\n', 'utf8',);
            const stagingDirectory = join(directory.path, 'staging',);
            await mkdir(stagingDirectory, { recursive: true, },);
            const scenario: Scenario = {
              name: 'fish',
              title: 'Fish',
              shell: 'fish',
              steps: [{ kind: 'waitForExit', },],
            };
            await stageInputs({
              scenario,
              promptProgramPath: cliPath,
              scenarioFilePath,
              cliExecutablePath: cliPath,
              commandName: 'demo',
              castFileName: 'demo.cast',
              stagingDirectory,
              recorderBundlePath,
            },);
            const inputFiles = await readdir(join(stagingDirectory, 'input',),);
            expect(inputFiles,).toContain('recording-fish',);
            expect(inputFiles,).not.toContain('recording-bashrc',);
            const startup = await readFile(
              join(stagingDirectory, 'input', 'recording-fish',),
              'utf8',
            );
            expect(startup,).toContain('async-prompt init fish',);
            expect(startup,).toContain('$HOME/.config/fish/config.fish',);
          },
        },),
        it({
          name: 'stages the pwsh profile under the XDG_CONFIG_HOME the command names',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'stage-pwsh-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'fake-cli', version: '1.0.0', },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("ran");\n', 'utf8',);
            const scenarioFilePath = join(directory.path, 'pwsh.scenario.ts',);
            await writeFile(scenarioFilePath, 'export default {};\n', 'utf8',);
            const recorderBundlePath = join(directory.path, 'recorder.mjs',);
            await writeFile(recorderBundlePath, '// recorder\n', 'utf8',);
            const stagingDirectory = join(directory.path, 'staging',);
            await mkdir(stagingDirectory, { recursive: true, },);
            const scenario: Scenario = {
              name: 'pwsh',
              title: 'PowerShell',
              shell: 'pwsh',
              steps: [{ kind: 'waitForExit', },],
            };
            await stageInputs({
              scenario,
              promptProgramPath: cliPath,
              scenarioFilePath,
              cliExecutablePath: cliPath,
              commandName: 'demo',
              castFileName: 'demo.cast',
              stagingDirectory,
              recorderBundlePath,
            },);
            const inputFiles = await readdir(join(stagingDirectory, 'input',),);
            expect(inputFiles,).toContain('recording-pwsh',);
            expect(inputFiles,).not.toContain('recording-bashrc',);
            const startup = await readFile(
              join(
                stagingDirectory,
                'input',
                'recording-pwsh',
                'powershell',
                'Microsoft.PowerShell_profile.ps1',
              ),
              'utf8',
            );
            expect(startup,).toContain('async-prompt init pwsh',);
            expect(startup,).toContain('-PredictionSource None',);
            expect(startup,).toContain(
              '$HOME/.config/powershell/Microsoft.PowerShell_profile.ps1',
            );
          },
        },),
        it({
          name: 'stages the zsh start file under the ZDOTDIR the command names',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'stage-zsh-',),
            );
            const packageDirectory = join(directory.path, 'pkg',);
            const cliPath = join(packageDirectory, 'dist', 'final', 'node', 'cli.mjs',);
            await mkdir(join(packageDirectory, 'dist', 'final', 'node',), { recursive: true, },);
            await writeFile(
              join(packageDirectory, 'package.json',),
              JSON.stringify({ name: 'fake-cli', version: '1.0.0', },),
              'utf8',
            );
            await writeFile(cliPath, 'console.log("ran");\n', 'utf8',);
            const scenarioFilePath = join(directory.path, 'zsh.scenario.ts',);
            await writeFile(scenarioFilePath, 'export default {};\n', 'utf8',);
            const recorderBundlePath = join(directory.path, 'recorder.mjs',);
            await writeFile(recorderBundlePath, '// recorder\n', 'utf8',);
            const stagingDirectory = join(directory.path, 'staging',);
            await mkdir(stagingDirectory, { recursive: true, },);
            const scenario: Scenario = {
              name: 'zsh',
              title: 'Zsh',
              shell: 'zsh',
              steps: [{ kind: 'waitForExit', },],
            };
            await stageInputs({
              scenario,
              promptProgramPath: cliPath,
              scenarioFilePath,
              cliExecutablePath: cliPath,
              commandName: 'demo',
              castFileName: 'demo.cast',
              stagingDirectory,
              recorderBundlePath,
            },);
            const inputFiles = await readdir(join(stagingDirectory, 'input',),);
            expect(inputFiles,).toContain('recording-zsh',);
            expect(inputFiles,).not.toContain('recording-bashrc',);
            const startup = await readFile(
              join(stagingDirectory, 'input', 'recording-zsh', '.zshrc',),
              'utf8',
            );
            expect(startup,).toContain('async-prompt init zsh',);
            expect(startup,).toContain('unsetopt PROMPT_SP',);
            expect(startup,).toContain('source "$HOME/.zshrc"',);
          },
        },),
      ],
    },),
    describe({
      name: isSafeCommandName.name,
      children: [
        it({
          name: 'accepts one plain command file name and refuses paths',
          fn: async () => {
            expect(isSafeCommandName('terminal-recorder',),).toBe(true,);
            expect(isSafeCommandName('a_b.c',),).toBe(true,);
            expect(isSafeCommandName('',),).toBe(false,);
            expect(isSafeCommandName('..',),).toBe(false,);
            expect(isSafeCommandName('../escape',),).toBe(false,);
            expect(isSafeCommandName('bin/tool',),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
