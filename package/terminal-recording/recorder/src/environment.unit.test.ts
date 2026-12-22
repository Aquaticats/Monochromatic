/**
 Tests for the environment boundary rules the technology vets require.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ASCIINEMA_PROGRAM,
  buildAsciinemaArguments,
  buildPodmanRunArguments,
  CAPTURED_ENVIRONMENT_VARIABLES,
  DEFAULT_CONTAINER_LIMITS,
  environmentWithoutGithubToken,
  GITHUB_TOKEN_VARIABLE,
  INVENTED_IDENTITY,
  INVENTED_RUNTIME_DIRECTORY,
  isSafeCommandName,
  RECORDED_SHELL_COMMAND,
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
            expect(args,).toContain('--pids-limit=256',);
            expect(args,).not.toContain('--privileged',);
            expect(args.some(function isCapability(argument,): boolean {
              return argument.startsWith('--cap-add',);
            },),).toBe(false,);
            expect(args,).not.toContain('--sysctl',);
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
              },
            },);
            expect(args,).toContain('--cap-add=NET_ADMIN',);
            expect(valueAfter(args, '--sysctl',),).toBe(
              'net.ipv4.conf.all.src_valid_mark=1',
            );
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
