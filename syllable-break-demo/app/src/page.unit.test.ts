/**
 Regression coverage for issue 3325: client JavaScript inlined into the page
 must not end its script element early when it contains a closing-script
 sequence in a string, template, comment, or already escaped form.
 */

import { execFile, } from 'node:child_process';
import {
  copyFile,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import { runInNewContext, } from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures

/**
 Package folder holding the build sources and installed dependencies.
 */
const packageFolder = join(import.meta.dirname, '..',);

/**
 Ceiling for a child build process, so a hung build fails this case instead of
 the suite.
 */
const BUILD_DEADLINE_MS = 60_000;

/**
 Adapter keeping Node's declared `execFile` promise contract for the build
 child.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promised `execFile`, so one case awaits the build instead of a callback.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Fixture package and its async dispose, removed when the case ends.
 */
type BuildFixture = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Client script source carrying boundary cases for HTML's raw-text script end
 tag: lower case, upper case, mixed case, whitespace before the closing angle,
 a slash after the tag name, an absent closing angle, an injected second
 script element, an already source-escaped slash, and a template literal
 spanning lines.
 */
const ADVERSARIAL_CLIENT_SOURCE = [
  "const closing = '</script>';",
  "const upper = '</SCRIPT>';",
  "const mixed = '</ScRiPt >';",
  String.raw`const tabbed = '</script\t>';`,
  "const withoutAngle = '</script';",
  "const withSlash = '</script/';",
  "const injection = '</script><script>alert(\"x\")</script>';",
  String.raw`const escapedAlready = '<\/script>';`,
  "const template = `before\n</script>\nafter`;",
  'globalThis.result = { closing, upper, mixed, tabbed, withoutAngle, withSlash, injection, escapedAlready, template };',
  '',
].join('\n',);

/**
 The string each client constant must still hold after the page escapes the
 closing-script sequence in its source.
 */
const EXPECTED_CLIENT_VALUES = {
  closing: '</script>',
  upper: '</SCRIPT>',
  mixed: '</ScRiPt >',
  tabbed: '</script\t>',
  withoutAngle: '</script',
  withSlash: '</script/',
  injection: '</script><script>alert("x")</script>',
  escapedAlready: '</script>',
  template: 'before\n</script>\nafter',
} as const;

/**
 Creates a disposable copy of the package's build sources with an adversarial
 client bundle, so the real build script renders the generated page.

 @param clientSource - text the fixture's client bundle holds

 @returns fixture folder and its async dispose
 */
async function makeBuildFixture(clientSource: string,): Promise<BuildFixture> {
  const path = await mkdtemp(join(scratchRoot(), 'syllable-page-script-escape-',),);
  await mkdir(join(path, 'src',), { recursive: true, },);
  await mkdir(join(path, 'dist', 'client',), { recursive: true, },);
  await Promise.all([
    copyFile(join(packageFolder, 'src', 'build.ts',), join(path, 'src', 'build.ts',),),
    copyFile(join(packageFolder, 'src', 'page.ts',), join(path, 'src', 'page.ts',),),
    copyFile(join(packageFolder, 'src', 'styles.ts',), join(path, 'src', 'styles.ts',),),
    symlink(join(packageFolder, 'node_modules',), join(path, 'node_modules',), 'dir',),
    writeFile(
      join(path, 'package.json',),
      `${JSON.stringify({ private: true, type: 'module', }, undefined, 2,)}\n`,
      'utf8',
    ),
    writeFile(join(path, 'dist', 'client', 'main.js',), clientSource, 'utf8',),
  ],);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { force: true, recursive: true, },);
    },
  };
}

//endregion Fixtures

await describe({
  name: 'generated page script escaping',
  children: [
    it({
      name: 'keeps closing-script sequences inside the client script and preserves their JavaScript values',
      fn: async () => {
        await using fixture = await makeBuildFixture(ADVERSARIAL_CLIENT_SOURCE,);
        await execFileAsync(
          process.execPath,
          ['src/build.ts',],
          {
            cwd: fixture.path,
            timeout: BUILD_DEADLINE_MS,
          },
        );
        const html = await readFile(join(fixture.path, 'dist', 'final', 'index.html',), 'utf8',);
        /**
         Every closing-script sequence in the complete document, case-insensitive;
         the page's own closing tag must be the only one.
         */
        const closingSequences = html.toLowerCase()
          .split('</script',)
          .length - 1;
        expect(closingSequences,).toBe(1,);

        const scriptOpen = '<script type="module">';
        const contentStart = html.indexOf(scriptOpen,) + scriptOpen.length;
        const contentEnd = html.indexOf('</script>', contentStart,);
        expect(contentStart >= scriptOpen.length,).toBe(true,);
        expect(contentEnd,).not.toBe(-1,);
        /**
         Script text the browser receives.
         */
        const scriptContent = html.slice(contentStart, contentEnd,);
        expect(scriptContent,).not.toContain('</script',);

        /**
         Evaluated script context, proving the escaped source is still valid
         JavaScript and keeps the original text values.
         */
        const context: { result?: unknown; } = {};
        runInNewContext(scriptContent, context,);
        expect(context.result,).toStrictEqual(EXPECTED_CLIENT_VALUES,);
      },
    },),
  ],
},);
