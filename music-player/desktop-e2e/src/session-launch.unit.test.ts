/**
 Tests for the session launch: unit names, environment, the `systemd-run` command line, and the two guards that keep a
 run away from processes that are not its own.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  cgroupBelongsToUnit,
  DEFAULT_UNIT_LIMITS,
  type DisplayMode,
  HOST_DISPLAY_VARIABLES,
  hostEnvironment,
  runRefusal,
  SESSION_IO_WEIGHT,
  SESSION_RUNTIME_MAX,
  sessionEnvironment,
  sessionLaunchArguments,
  type SessionOptions,
  systemdRunArguments,
  unitNameOf,
  UNIT_PREFIX,
} from './session-launch.ts';

/**
 Window and appearance used by the tests.
 */
const OPTIONS: SessionOptions = {
  width: 1_000,
  height: 800,
  scheme: 'dark',
  accent: '3B82F6',
  library: '/lib',
  label: 'wide',
};

/**
 The display mode of a run that asked for a visible window.
 */
const VISIBLE: DisplayMode = { kind: 'visible', };

/**
 The display mode of a run that asked for nothing: headless on a named render node.
 */
const HEADLESS: DisplayMode = { kind: 'headless', gpu: '/dev/dri/renderD129', };

/**
 Highest `IOWeight` a per-command cgroup may carry: the owner's rule in `CLAUDE.md` (RXI) says never above 10.
 The test states it itself so a change to the implementation's own constant cannot move it.
 */
const OWNER_MAXIMUM_IO_WEIGHT = 10;

/**
 Values a unit's arguments give one `--property` name, in order.

 @param args - arguments after `systemd-run`
 @param property - systemd property name such as `TasksMax`
 @returns the text after `--property=<name>=` of every argument that sets the property
 */
function propertyValues({ args, property, }: { readonly args: readonly string[]; readonly property: string; },): readonly string[] {
  const prefix = `--property=${property}=`;
  return args
    .filter((argument,) => argument.startsWith(prefix,),)
    .map((argument,) => argument.slice(prefix.length,),);
}

/**
 Restores the host variables a test changed from a snapshot, deleting the ones that were unset.

 @param saved - the variables as they were before the test
 */
function restoreHostEnvironment(saved: NodeJS.ProcessEnv,): void {
  process.env.WAYLAND_DISPLAY = saved.WAYLAND_DISPLAY ?? '';
  process.env.XDG_RUNTIME_DIR = saved.XDG_RUNTIME_DIR ?? '';
  process.env.PATH = saved.PATH ?? '';
  if (saved.WAYLAND_DISPLAY === undefined)
    delete process.env.WAYLAND_DISPLAY;
  if (saved.XDG_RUNTIME_DIR === undefined)
    delete process.env.XDG_RUNTIME_DIR;
  if (saved.PATH === undefined)
    delete process.env.PATH;
}

await describe({
  name: unitNameOf.name,
  children: [
    it({
      name: 'joins the prefix, the run id and the label',
      fn: async ({ expect, }) => {
        expect(unitNameOf({ runId: 4_242, label: 'wide', },),).toBe('music-player-e2e-4242-wide',);
        expect(unitNameOf({ runId: 1, label: 'visual-dark-3B82F6', },).startsWith(UNIT_PREFIX,),).toBe(true,);
      },
    },),
  ],
},);

await describe({
  name: hostEnvironment.name,
  concurrency: 1,
  children: [
    it({
      name: 'reads display, runtime directory and path, and falls back for the first two',
      fn: async ({ expect, }) => {
        const saved = { ...process.env, };
        process.env.WAYLAND_DISPLAY = 'wayland-9';
        process.env.XDG_RUNTIME_DIR = '/run/test';
        process.env.PATH = '/usr/bin';
        expect(hostEnvironment(1_234,),).toEqual({ waylandDisplay: 'wayland-9', runtimeDir: '/run/test', path: '/usr/bin', },);
        delete process.env.WAYLAND_DISPLAY;
        delete process.env.XDG_RUNTIME_DIR;
        expect(hostEnvironment(1_234,),).toEqual({
          waylandDisplay: 'wayland-0',
          runtimeDir: '/run/user/1234',
          path: '/usr/bin',
        },);
        restoreHostEnvironment(saved,);
      },
    },),
    it({
      name: 'restores each host variable as it was, deleting the ones that were unset and keeping the set ones',
      fn: async ({ expect, }) => {
        const saved = { ...process.env, };
        /**
         Restores the host environment when the case ends.
         */
        await using _restored = {
          async [Symbol.asyncDispose](): Promise<void> {
            restoreHostEnvironment(saved,);
          },
        };
        process.env.WAYLAND_DISPLAY = 'wayland-7';
        process.env.XDG_RUNTIME_DIR = '/run/user/7';
        process.env.PATH = '/usr/bin';
        restoreHostEnvironment({
          ...saved,
          WAYLAND_DISPLAY: undefined,
          XDG_RUNTIME_DIR: undefined,
          PATH: undefined,
        },);
        expect(process.env.WAYLAND_DISPLAY,).toBeUndefined();
        expect(process.env.XDG_RUNTIME_DIR,).toBeUndefined();
        expect(process.env.PATH,).toBeUndefined();
        process.env.WAYLAND_DISPLAY = 'wayland-8';
        process.env.XDG_RUNTIME_DIR = '/run/user/8';
        process.env.PATH = '/bin';
        restoreHostEnvironment({
          ...saved,
          WAYLAND_DISPLAY: 'wayland-9',
          XDG_RUNTIME_DIR: '/run/user/9',
          PATH: '/sbin',
        },);
        expect(process.env.WAYLAND_DISPLAY,).toBe('wayland-9',);
        expect(process.env.XDG_RUNTIME_DIR,).toBe('/run/user/9',);
        expect(process.env.PATH,).toBe('/sbin',);
      },
    },),
  ],
},);

await describe({
  name: sessionEnvironment.name,
  children: [
    it({
      name: 'points the app at the private sink and into scratch XDG directories',
      fn: async ({ expect, }) => {
        const env = sessionEnvironment({
          display: VISIBLE,
          sinkName: 'music_player_e2e_7',
          xdg: '/scratch/wide-xdg',
          binDir: '/scratch/bin',
          host: { waylandDisplay: 'wayland-0', runtimeDir: '/run/user/1000', path: '/usr/bin', },
        },);
        expect(env.PIPEWIRE_NODE,).toBe('music_player_e2e_7',);
        expect(env.XDG_CONFIG_HOME,).toBe('/scratch/wide-xdg/config',);
        expect(env.XDG_DATA_HOME,).toBe('/scratch/wide-xdg/data',);
        expect(env.XDG_CACHE_HOME,).toBe('/scratch/wide-xdg/cache',);
        expect(env.XDG_STATE_HOME,).toBe('/scratch/wide-xdg/state',);
        expect(env.PATH,).toBe('/scratch/bin:/usr/bin',);
        expect(env.WAYLAND_DISPLAY,).toBe('wayland-0',);
        expect(env.XDG_RUNTIME_DIR,).toBe('/run/user/1000',);
        expect(env.MUSIC_PLAYER_ACCENT,).toBe('',);
        expect(env.MUSIC_PLAYER_COLOR_SCHEME,).toBe('',);
      },
    },),
    it({
      name: 'lets a session add and replace variables',
      fn: async ({ expect, }) => {
        const env = sessionEnvironment({
          display: VISIBLE,
          sinkName: 's',
          xdg: '/x',
          binDir: '/b',
          host: { waylandDisplay: 'wayland-0', runtimeDir: '/r', path: '/p', },
          extraEnv: { RUST_LOG: 'trace', EXTRA: '1', },
        },);
        expect(env.RUST_LOG,).toBe('trace',);
        expect(env.EXTRA,).toBe('1',);
      },
    },),
  ],
},);

await describe({
  name: systemdRunArguments.name,
  children: [
    it({
      name: 'starts a user unit that holds the compositor and the app, with a memory cap and the log as output',
      fn: async ({ expect, }) => {
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'music-player-e2e-1-wide',
          logPath: '/scratch/wide.log',
          environment: { PIPEWIRE_NODE: 'sink', },
          compositorPath: '/bin/compositor',
          socket: '/scratch/wide.sock',
          options: OPTIONS,
          releaseBinary: '/app/music-player',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        expect(args.slice(0, 5,),).toEqual([
          '--user',
          '--unit=music-player-e2e-1-wide',
          '--collect',
          '--expand-environment=no',
          `--property=MemoryMax=${DEFAULT_UNIT_LIMITS.memoryMax}`,
        ],);
        expect(args,).toContain('--property=StandardOutput=append:/scratch/wide.log',);
        expect(args,).toContain('--property=StandardError=append:/scratch/wide.log',);
        expect(args,).toContain('--setenv=PIPEWIRE_NODE=sink',);
        expect(
          args.slice(args.indexOf('/bin/compositor',),),
        ).toEqual([
          '/bin/compositor',
          '--socket',
          '/scratch/wide.sock',
          '--size',
          '1000x800',
          '--color-scheme',
          'dark',
          '--accent-color',
          '3B82F6',
          '--',
          '/app/music-player',
          '/lib',
        ],);
      },
    },),
    it({
      name: 'passes the output scale the caller asks for, and none when it asks for none',
      fn: async ({ expect, }) => {
        /**
         The compositor arguments of a session at the given scale.
         */
        const compositorArguments = (scale?: number,) => {
          const args = systemdRunArguments({
            display: VISIBLE,
            unit: 'u',
            logPath: '/l',
            environment: {},
            compositorPath: '/compositor',
            socket: '/s',
            options: { ...OPTIONS, ...scale === undefined ? {} : { scale, }, },
            releaseBinary: '/app',
            limits: DEFAULT_UNIT_LIMITS,
          },);
          return args.slice(args.indexOf('/compositor',),);
        };
        expect(compositorArguments(3,),).toContain('--scale',);
        expect(compositorArguments(3,).at(compositorArguments(3,).indexOf('--scale',) + 1,),).toBe('3',);
        expect(compositorArguments(),).not.toContain('--scale',);
      },
    },),
    it({
      name: 'sets memory, CPU, task, disk-weight and deadline limits on the unit, one of each',
      fn: async ({ expect, }) => {
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'u',
          logPath: '/l',
          environment: {},
          compositorPath: '/c',
          socket: '/s',
          options: OPTIONS,
          releaseBinary: '/app',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        for (const property of ['MemoryMax', 'CPUQuota', 'TasksMax', 'IOWeight', 'RuntimeMaxSec',])
          expect(propertyValues({ args, property, },),).toHaveLength(1,);
        expect(propertyValues({ args, property: 'RuntimeMaxSec', },),).toEqual([SESSION_RUNTIME_MAX,],);
      },
    },),
    it({
      name: 'never sets a disk weight above the owner limit',
      fn: async ({ expect, }) => {
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'u',
          logPath: '/l',
          environment: {},
          compositorPath: '/c',
          socket: '/s',
          options: OPTIONS,
          releaseBinary: '/app',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        const [weight,] = propertyValues({ args, property: 'IOWeight', },);
        expect(Number(weight,),).toBeGreaterThan(0,);
        expect(Number(weight,),).toBeLessThanOrEqual(OWNER_MAXIMUM_IO_WEIGHT,);
        expect(SESSION_IO_WEIGHT,).toBeLessThanOrEqual(OWNER_MAXIMUM_IO_WEIGHT,);
      },
    },),
    it({
      name: 'passes the limits it is given',
      fn: async ({ expect, }) => {
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'u',
          logPath: '/l',
          environment: {},
          compositorPath: '/c',
          socket: '/s',
          options: OPTIONS,
          releaseBinary: '/app',
          limits: { memoryMax: '3G', cpuQuota: '700%', tasksMax: '77', },
        },);
        expect(propertyValues({ args, property: 'MemoryMax', },),).toEqual(['3G',],);
        expect(propertyValues({ args, property: 'CPUQuota', },),).toEqual(['700%',],);
        expect(propertyValues({ args, property: 'TasksMax', },),).toEqual(['77',],);
      },
    },),
    it({
      name: 'passes explicit app arguments instead of the library',
      fn: async ({ expect, }) => {
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'u',
          logPath: '/l',
          environment: {},
          compositorPath: '/c',
          socket: '/s',
          options: { ...OPTIONS, appArgs: ['--flag', '/other',], },
          releaseBinary: '/app',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        expect(args.slice(-3,),).toEqual(['/app', '--flag', '/other',],);
      },
    },),
    it({
      name: 'never carries a command that signals a process',
      fn: async ({ expect, }) => {
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'u',
          logPath: '/l',
          environment: {},
          compositorPath: '/c',
          socket: '/s',
          options: OPTIONS,
          releaseBinary: '/app',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        expect(['kill', 'pkill', 'signal',].some((word,) => args.join(' ',).includes(word,),),).toBe(false,);
      },
    },),
    it({
      name: 'hands a braced name, a whole bare name and a double dollar to the app unchanged, with the expansion switched off in front of them',
      fn: async ({ expect, }) => {
        /**
         The three forms `systemd-run` reads as a grammar of its own, one per app argument.
         */
        /** Dollar sign used to build the three expansion-grammar forms without a template string. */
        const DOLLAR = String.fromCodePoint(0x24,);
        const forms = [`${DOLLAR}{NAME}`, `${DOLLAR}NAME`, `${DOLLAR}${DOLLAR}`,];
        const args = systemdRunArguments({
          display: VISIBLE,
          unit: 'music-player-e2e-1-wide',
          logPath: '/scratch/wide.log',
          environment: {},
          compositorPath: '/bin/compositor',
          socket: `/scratch/${forms[0]}.sock`,
          options: { ...OPTIONS, appArgs: forms, },
          releaseBinary: '/app/music-player',
          limits: DEFAULT_UNIT_LIMITS,
        },);
        expect(args,).toContain('--expand-environment=no',);
        expect(args.indexOf('--expand-environment=no',),).toBeLessThan(args.indexOf('/bin/compositor',),);
        expect(args,).toContain(`/scratch/${forms[0]}.sock`,);
        expect(
          args.slice(args.indexOf('/app/music-player',),),
        ).toEqual(['/app/music-player', ...forms,],);
      },
    },),
  ],
},);

await describe({
  name: cgroupBelongsToUnit.name,
  children: [
    it({
      name: 'accepts a process in the unit service',
      fn: async ({ expect, }) => {
        const cgroup = '0::/user.slice/user-1000.slice/user@1000.service/app.slice/music-player-e2e-12-wide.service\n';
        expect(cgroupBelongsToUnit({ cgroup, unit: 'music-player-e2e-12-wide', },),).toBe(true,);
      },
    },),
    it({
      name: 'rejects the user own player, another run and a unit whose name only ends the same',
      fn: async ({ expect, }) => {
        expect(cgroupBelongsToUnit({ cgroup: '0::/user.slice/app-music-player-1234.scope\n', unit: 'music-player-e2e-12-wide', },),).toBe(false,);
        expect(cgroupBelongsToUnit({ cgroup: '0::/a/music-player-e2e-13-wide.service\n', unit: 'music-player-e2e-12-wide', },),).toBe(false,);
        expect(cgroupBelongsToUnit({ cgroup: '0::/a/music-player-e2e-112-wide.service\n', unit: 'music-player-e2e-12-wide', },),).toBe(false,);
        expect(cgroupBelongsToUnit({ cgroup: '', unit: 'music-player-e2e-12-wide', },),).toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: runRefusal.name,
  children: [
    it({
      name: 'gives the empty string when no run is active',
      fn: async ({ expect, }) => {
        expect(runRefusal('',),).toBe('',);
        expect(runRefusal('  \n',),).toBe('',);
      },
    },),
    it({
      name: 'refuses while another run is listed, naming its units',
      fn: async ({ expect, }) => {
        const listing = 'music-player-e2e-99-wide.service loaded active running x\n';
        expect(runRefusal(listing,),).toBe(
          `another end-to-end run is active, and this one must run alone:\n${listing.trim()}`,
        );
      },
    },),
  ],
},);

/**
 What the display variables of the host are named in the environment of a process that would open a window on it.
 The test states them itself, so a change to the implementation's own list cannot shrink the claim.
 */
const HOST_DISPLAY_NAMES = ['WAYLAND_DISPLAY', 'DISPLAY', 'WAYLAND_SOCKET', 'XAUTHORITY',] as const;

/**
 Parts of a full launch that the tests below inspect.
 */
function launchOf(display: DisplayMode,): readonly string[] {
  return sessionLaunchArguments({
    display,
    unit: 'music-player-e2e-1-wide',
    logPath: '/scratch/wide.log',
    sinkName: 'sink',
    xdg: '/scratch/wide-xdg',
    binDir: '/scratch/bin',
    host: { waylandDisplay: 'wayland-0', runtimeDir: '/run/user/1000', path: '/usr/bin', },
    compositorPath: '/bin/compositor',
    socket: '/scratch/wide.sock',
    options: OPTIONS,
    releaseBinary: '/app/music-player',
    limits: DEFAULT_UNIT_LIMITS,
  },);
}

await describe({
  name: 'a headless launch',
  children: [
    it({
      name: 'starts the compositor headless on the chosen node, before the app command',
      fn: async ({ expect, }) => {
        const args = launchOf(HEADLESS,);
        const compositor = args.indexOf('/bin/compositor',);
        const separator = args.indexOf('--',);
        expect(args.slice(compositor + 1, compositor + 4,),).toEqual(['--headless', '--gpu', '/dev/dri/renderD129',],);
        expect(compositor,).toBeGreaterThan(-1,);
        expect(args.indexOf('--headless',),).toBeLessThan(separator,);
        expect(args.slice(separator + 1,),).toEqual(['/app/music-player', '/lib',],);
      },
    },),
    it({
      name: 'gives the unit no variable that names the display of the host, and removes the ones the user manager holds',
      fn: async ({ expect, }) => {
        const args = launchOf(HEADLESS,);
        for (const name of HOST_DISPLAY_NAMES)
          expect(args.some((argument,) => argument.startsWith(`--setenv=${name}=`,),),).toBe(false,);
        const [unset,] = propertyValues({ args, property: 'UnsetEnvironment', },);
        expect(unset,).toBeDefined();
        for (const name of HOST_DISPLAY_NAMES)
          expect((unset ?? '').split(' ',),).toContain(name,);
        expect([...HOST_DISPLAY_VARIABLES,].toSorted(),).toEqual([...HOST_DISPLAY_NAMES,].toSorted(),);
      },
    },),
    it({
      name: 'keeps the runtime directory, where the nested socket lives',
      fn: async ({ expect, }) => {
        expect(launchOf(HEADLESS,),).toContain('--setenv=XDG_RUNTIME_DIR=/run/user/1000',);
      },
    },),
  ],
},);

await describe({
  name: 'a visible launch, which only an explicit request gives',
  children: [
    it({
      name: 'names the display of the host and starts the compositor without --headless',
      fn: async ({ expect, }) => {
        const args = launchOf(VISIBLE,);
        expect(args,).toContain('--setenv=WAYLAND_DISPLAY=wayland-0',);
        expect(args,).not.toContain('--headless',);
        expect(args,).not.toContain('--gpu',);
        expect(propertyValues({ args, property: 'UnsetEnvironment', },),).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: `${sessionEnvironment.name} without a visible window`,
  children: [
    it({
      name: 'carries none of the display variables of the host, even when the host has them',
      fn: async ({ expect, }) => {
        const env = sessionEnvironment({
          display: HEADLESS,
          sinkName: 's',
          xdg: '/x',
          binDir: '/b',
          host: { waylandDisplay: 'wayland-0', runtimeDir: '/r', path: '/p', },
        },);
        for (const name of HOST_DISPLAY_NAMES)
          expect(Object.keys(env,),).not.toContain(name,);
        expect(env.XDG_RUNTIME_DIR,).toBe('/r',);
      },
    },),
    it({
      name: 'does not let a session variable bring the host display back',
      fn: async ({ expect, }) => {
        const env = sessionEnvironment({
          display: HEADLESS,
          sinkName: 's',
          xdg: '/x',
          binDir: '/b',
          host: { waylandDisplay: 'wayland-0', runtimeDir: '/r', path: '/p', },
          extraEnv: { WAYLAND_DISPLAY: 'wayland-5', DISPLAY: ':0', },
        },);
        for (const name of HOST_DISPLAY_NAMES)
          expect(Object.keys(env,),).not.toContain(name,);
      },
    },),
  ],
},);
