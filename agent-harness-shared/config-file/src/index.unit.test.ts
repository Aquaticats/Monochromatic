/**
 Check the built configuration API without using the account's profile.

 @module
 */

import { inspect, } from 'node:util';
import { mkdtemp, rm, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  piAgentDirectory, piConfigPaths, piExtensionConfigPath, readOptionalConfigJson, readJsonFileOrAbsent,
} from '../dist/final/node/index.mjs';

/** A home containing a space makes URL decoding observable. */
const home = await mkdtemp(join(scratchRoot(), 'pi configuration-',),);

await describe({
  name: 'selecting a Pi profile and reading its files',
  children: [
    it({
      name: 'resolves the active profile on demand while explicit homes and project paths stay isolated',
      fn: async () => {
        const cwd = join(home, 'project',);
        const profile = join(home, 'other profile',);
        const env = { HOME: home, PI_CODING_AGENT_DIR: profile, };
        const fileName = 'example.json';
        expect(piConfigPaths({ env, cwd, extension: true, fileName, },),).toEqual({
          globalPath: join(profile, 'extensions', fileName,),
          projectPath: join(cwd, '.pi', 'extensions', fileName,),
        },);
        expect(piExtensionConfigPath({ home, env, fileName, },),).toBe(
          join(home, '.pi', 'agent', 'extensions', fileName,),
        );
        expect(piConfigPaths({ env, cwd, extension: false, fileName: 'settings.json', },),).toEqual({
          globalPath: join(profile, 'settings.json',),
          projectPath: join(cwd, '.pi', 'settings.json',),
        },);
        for (const [input, output,] of [
          ['~', home,],
          ['~/other profile', profile,],
          [pathToFileURL(profile,).href, profile,],
          ['~other', '~other',],
          ['', join(home, '.pi', 'agent',),],
        ] as const)
          expect(piAgentDirectory({ env: { HOME: home, PI_CODING_AGENT_DIR: input, }, },),).toBe(output,);
        expect(piAgentDirectory({ env: { HOME: home, }, },),).toBe(join(home, '.pi', 'agent',),);
      },
    },),
    it({
      name: 'distinguishes a missing file from null and propagates an injected reader error',
      fn: async () => {
        const configPath = join(home, 'optional.json',);
        const request = { path: configPath, label: 'project', errorPrefix: 'test', noun: 'settings', } as const;
        expect(await readOptionalConfigJson({ configPath, },),).toEqual({ loaded: false, },);
        expect(await readJsonFileOrAbsent(request,),).toBeUndefined();
        await writeFile(configPath, 'null',);
        expect(await readJsonFileOrAbsent(request,),).toBeNull();
        expect(await readOptionalConfigJson({ configPath, readConfigFile: async path => JSON.stringify(path,), },),)
          .toEqual({ loaded: true, value: configPath, },);
        await expect(readOptionalConfigJson({ configPath, readConfigFile: async () => {
          throw new Error('unreadable file',);
        }, },),).rejects.toThrow('unreadable file',);
      },
    },),
    it({
      name: 'keeps the path and scope while omitting parser input from the error and its cause',
      fn: async () => {
        const path = join(home, 'invalid.json',);
        const input = 'invalidSampleMarker';
        await writeFile(path, input,);
        await expect(readOptionalConfigJson({ configPath: path, },),).rejects.toThrow(`invalid.json parsing failed at ${path}`,);
        try {
          await readJsonFileOrAbsent({ path, label: 'global', errorPrefix: 'client', noun: 'config', },);
        }
        catch (error) {
          const rendered = inspect(error, { depth: null, },);
          expect(rendered,).toContain(`client: failed to read global config at ${path}`,);
          expect(rendered,).toContain('SyntaxError',);
          expect(rendered,).not.toContain(input,);
          return;
        }
        throw new Error('the malformed configuration was accepted',);
      },
    },),
  ],
},);
await rm(home, { recursive: true, force: true, },);
