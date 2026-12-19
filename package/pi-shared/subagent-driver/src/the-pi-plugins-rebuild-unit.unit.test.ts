/**
 The two shipped unit templates, the paths they are rendered with, and the values this package fills their placeholders with.

 The cases here read the real files under `systemd/` of this package, so a template naming a placeholder no value fills, or naming no
 placeholder at all where a path has to stand, fails here rather than at an install.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  PATH_UNIT_NAME,
  REFLOG_FILE_PARTS,
  SERVICE_LIMITS,
  SERVICE_UNIT_NAME,
  OOM_POLICY_OF_A_UNIT,
  pathNamedOnPath,
  reflogOf,
  renderUnit,
  renderedUnitsOf,
  requireMainCheckout,
  unitFolderOf,
  valuesOf,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The folder this package's own unit sources are read from, which is beside the sources these tests live in.
 */
const UNIT_SOURCE_FOLDER = new URL('../systemd/', import.meta.url,);

/**
 The checkout these tests run in, which holds this package's unit sources: `renderedUnitsOf` reads the templates from the checkout it is
 asked about, so a case about them names this one.
 */
const REPOSITORY = withoutTrailingSlash({ path: fileURLToPath(new URL('../../../../', import.meta.url,)), },);

/**
 The account's home the fixtures name.
 */
const HOME = '/fixture/homedir';

/**
 The interpreter the fixtures name.
 */
const NODE = '/fixture/homedir/Monochromatic/.cache/chromapm-bin/node';

/**
 The reflog the fixtures watch.
 */
const REFLOG = `${REPOSITORY}/.git/logs/refs/heads/main`;

//endregion

//region Reading the shipped templates

/**
 Drops the trailing slash a folder's URL leaves on a path.

 @param path - the path, which may end in a slash

 @returns the path without one

 @example
 ```ts
 withoutTrailingSlash({ path: '/repo/', },); // '/repo'
 ```
 */
function withoutTrailingSlash({ path, }: { readonly path: string },): string {
  return path.endsWith('/',) ? path.slice(0, -1,) : path;
}

/**
 Reads one shipped unit template.

 @param unitName - the file's name under `systemd/`

 @returns the template's text
 */
async function templateOf(unitName: string,): Promise<string> {
  return await readFile(
    new URL(unitName, UNIT_SOURCE_FOLDER,),
    'utf8',
  );
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: renderUnit.name,
      children: [
        it({
          name: 'replaces every placeholder with its value',
          fn: async () => {
            const rendered = renderUnit({
              template: 'WorkingDirectory=@REPOSITORY@\nExecStart=@NODE@ @PROGRAM@',
              values: { REPOSITORY: '/repo', NODE: '/usr/bin/node', PROGRAM: '/repo/x.ts', },
            },);
            expect(rendered,).toBe('WorkingDirectory=/repo\nExecStart=/usr/bin/node /repo/x.ts',);
          },
        },),
        it({
          name: 'refuses a template whose at signs do not pair up',
          fn: async () => {
            let caught: unknown;
            try {
              renderUnit({ template: 'a @ONE b', values: { ONE: 'x', }, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('does not pair',);
          },
        },),
        it({
          name: 'refuses a placeholder no value fills',
          fn: async () => {
            let caught: unknown;
            try {
              renderUnit({ template: 'a @MISSING@ b', values: {}, },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('@MISSING@',);
          },
        },),
      ],
    },),
    describe({
      name: unitFolderOf.name,
      children: [
        it({
          name: 'derives the folder from the home it is given',
          fn: async () => {
            expect(unitFolderOf({ home: '/fixture/homedir', },),).toBe('/fixture/homedir/.config/systemd/user',);
          },
        },),
        it({
          name: 'takes the folder it is given over the home',
          fn: async () => {
            expect(
              unitFolderOf({ home: '/fixture/homedir', unitDirectory: '/tmp/units', },),
            ).toBe('/tmp/units',);
          },
        },),
      ],
    },),
    describe({
      name: pathNamedOnPath.name,
      children: [
        it({
          name: 'takes the first line of the answer that holds anything',
          fn: async () => {
            expect(
              pathNamedOnPath({ found: '\n/repo/.cache/chromapm-bin/node\n/repo/other/node\n', },),
            ).toBe('/repo/.cache/chromapm-bin/node',);
          },
        },),
        it({
          name: 'refuses an answer that names no program',
          fn: async () => {
            let caught: unknown;
            try {
              pathNamedOnPath({ found: '\n', },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('is not on PATH',);
          },
        },),
      ],
    },),
    describe({
      name: reflogOf.name,
      children: [
        it({
          name: 'names the reflog below the shared Git directory git answers',
          fn: async () => {
            const reflog = await reflogOf({
              repository: REPOSITORY,
              run: async function run() {
                return { status: 0, stdout: '.git\n', stderr: '', };
              },
            },);
            expect(reflog,).toBe(`${REPOSITORY}/.git/${REFLOG_FILE_PARTS.join('/',)}`,);
          },
        },),
        it({
          name: 'refuses when git names no Git directory, keeping what git said',
          fn: async () => {
            let caught: unknown;
            try {
              await reflogOf({
                repository: REPOSITORY,
                run: async function run() {
                  return { status: 128, stdout: '', stderr: 'fatal: not a git repository', };
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('fatal: not a git repository',);
          },
        },),
      ],
    },),
    describe({
      name: requireMainCheckout.name,
      children: [
        it({
          name: 'accepts the checkout whose Git directory is the one every worktree shares',
          fn: async () => {
            await requireMainCheckout({
              repository: REPOSITORY,
              run: async function run(request: { readonly words: readonly string[] },) {
                const answered = request.words.includes('--absolute-git-dir',)
                  ? `${REPOSITORY}/.git\n`
                  : '.git\n';
                return { status: 0, stdout: answered, stderr: '', };
              },
            },);
          },
        },),
        it({
          name: 'refuses a linked worktree, naming the main checkout as the place to run it',
          fn: async () => {
            let caught: unknown;
            try {
              await requireMainCheckout({
                repository: `${REPOSITORY}/.claude/worktrees/one`,
                run: async function run(request: { readonly words: readonly string[] },) {
                  const answered = request.words.includes('--absolute-git-dir',)
                    ? `${REPOSITORY}/.git/worktrees/one\n`
                    : '.git\n';
                  return { status: 0, stdout: answered, stderr: '', };
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('linked worktree',);
            expect((caught as Error).message,).toContain('main checkout',);
          },
        },),
        it({
          name: 'refuses a folder that is not a checkout, keeping what git said',
          fn: async () => {
            let caught: unknown;
            try {
              await requireMainCheckout({
                repository: '/nowhere',
                run: async function run() {
                  return { status: 128, stdout: '', stderr: 'fatal: not a git repository', };
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('is not a Git checkout',);
            expect((caught as Error).message,).toContain('not a git repository',);
          },
        },),
      ],
    },),
    describe({
      name: valuesOf.name,
      children: [
        it({
          name: 'renders both shipped templates with no placeholder left unfilled',
          fn: async () => {
            const units = await renderedUnitsOf({
              repository: REPOSITORY,
              values: valuesOf({ repository: REPOSITORY, home: HOME, node: NODE, reflog: REFLOG, },),
            },);
            expect([...units.keys(),],).toEqual([SERVICE_UNIT_NAME, PATH_UNIT_NAME,],);
            for (const [unitName, text,] of units) {
              expect(text,).not.toContain('@',);
              expect(unitName.length,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'names the program, the checkout, the interpreter and the reflog in the service',
          fn: async () => {
            const units = await renderedUnitsOf({
              repository: REPOSITORY,
              values: valuesOf({ repository: REPOSITORY, home: HOME, node: NODE, reflog: REFLOG, },),
            },);
            const service = units.get(SERVICE_UNIT_NAME,) ?? '';
            expect(service,).toContain(`ExecStart=${NODE} ${REPOSITORY}/package/pi-shared/subagent-driver/src/refresh-the-built-files-while-main-moves.ts --repository ${REPOSITORY}`,);
            expect(service,).toContain(`WorkingDirectory=${REPOSITORY}`,);
            expect(service,).toContain(`MemoryMax=${SERVICE_LIMITS.MEMORY_MAX}`,);
            // A build of a plugin can allocate without bound, so the unit's swap is capped at its own memory value: the whole
            // allowance stays twice what the measurement sized, and no second number exists to keep in step.
            expect(service,).toContain(`MemorySwapMax=${SERVICE_LIMITS.MEMORY_MAX}`,);
            // The build that ran away is the plugin it was for: the pass reports it and rebuilds every other plugin.
            expect(service,).toContain(`OOMPolicy=${OOM_POLICY_OF_A_UNIT}`,);
            expect(service,).toContain(`CPUQuota=${SERVICE_LIMITS.CPU_QUOTA}`,);
            expect(service,).toContain(`TasksMax=${SERVICE_LIMITS.TASKS_MAX}`,);
            expect(service,).toContain(`TimeoutStartSec=${SERVICE_LIMITS.TIMEOUT_START}`,);
            // Several moves of main within seconds start the service as often: systemd's default start limit failed both units on
            // 2026-12-15, and nothing rebuilt a plugin after that.
            expect(service,).toContain('StartLimitIntervalSec=0',);
            // Only the path unit starts the service: a service whose own section is named there would also start at a login.
            expect(service.split('\n',).some(function namesAnInstallSection(line,) {
              return line.trim() === '[Install]';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'watches the reflog of main and starts the service from the path unit',
          fn: async () => {
            const units = await renderedUnitsOf({
              repository: REPOSITORY,
              values: valuesOf({ repository: REPOSITORY, home: HOME, node: NODE, reflog: REFLOG, },),
            },);
            const path = units.get(PATH_UNIT_NAME,) ?? '';
            expect(path,).toContain(`PathChanged=${REFLOG}`,);
            expect(path,).toContain(`Unit=${SERVICE_UNIT_NAME}`,);
            expect(path,).toContain('WantedBy=paths.target',);
          },
        },),
        it({
          name: 'keeps the service out of the folder this repository installs its git wrapper into',
          fn: async () => {
            const service = await templateOf(SERVICE_UNIT_NAME,);
            const pathLine = service.split('\n',)
              .find(function namesThePath(line,) {
                return line.startsWith('Environment=PATH=',);
              },);
            expect(pathLine,).toBeDefined();
            expect(pathLine,).not.toContain('.local/bin',);
          },
        },),
        it({
          name: 'names the same limits in both the module and the service template',
          fn: async () => {
            const service = await templateOf(SERVICE_UNIT_NAME,);
            for (const placeholder of ['@MEMORY_MAX@', '@CPU_QUOTA@', '@TASKS_MAX@', '@TIMEOUT_START@', '@OOM_POLICY@',]) {
              expect(service,).toContain(placeholder,);
            }
          },
        },),
      ],
    },),
  ],
},);
