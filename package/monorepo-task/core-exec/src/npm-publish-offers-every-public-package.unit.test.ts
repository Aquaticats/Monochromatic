/**
 Holds the choice of `.github/workflows/npm-publish.yml` to the packages themselves: every workspace package that is not private
 is offered, and no private one is, so a package made public, made private, renamed or removed is a failure here until the
 workflow's list says the same. GitHub reads the choices of a manual run from the workflow file, which is why the list is written
 there and checked here.

 A workspace package is one `pnpm-workspace.yaml` names; it is private when its manifest says `"private": true`, which is
 what npm and pnpm read.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { parse, } from 'yaml';

/**
 The repository's root.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The folder every package of the choice is written from.
 */
const PACKAGE_FOLDER = 'package/';

/**
 A workspace package as far as this suite reads it.
 */
type Package = {
  /**
   Its folder under `package/`, which is how the choice names it.
   */
  readonly path: string;

  /**
   Whether its manifest forbids publishing.
   */
  readonly isPrivate: boolean;
};

/**
 The one input of the workflow's manual run.
 */
type PackageInput = {
  readonly default: string;
  readonly options: readonly string[];
};

/**
 Every workspace package, read from the folders `pnpm-workspace.yaml` names.
 */
async function workspacePackages(): Promise<readonly Package[]> {
  /**
   The workspace's own list of package folders.
   */
  const workspace = parse(await readFile(
    join(repositoryRoot, 'pnpm-workspace.yaml',),
    'utf8',
  ),) as { readonly packages: readonly string[]; };
  /**
   Every manifest of those folders.
   */
  const manifests = await Array.fromAsync(glob(
    workspace.packages.map(function manifestOf(folder,) {
      return `${folder}/package.json`;
    },),
    { cwd: repositoryRoot, },
  ),);
  return await Promise.all(manifests.toSorted()
    .map(async function read(manifest,): Promise<Package> {
      const { private: isPrivate, } = JSON.parse(await readFile(
        join(repositoryRoot, manifest,),
        'utf8',
      ),) as { readonly private?: boolean; };
      return {
        path: dirname(manifest,).slice(PACKAGE_FOLDER.length,),
        isPrivate: isPrivate === true,
      };
    },),);
}

/**
 The package input of the workflow as GitHub reads it.
 */
async function packageInput(): Promise<PackageInput> {
  const workflow = parse(await readFile(
    join(repositoryRoot, '.github/workflows/npm-publish.yml',),
    'utf8',
  ),) as { readonly on: { readonly workflow_dispatch: { readonly inputs: { readonly package: PackageInput; }; }; }; };
  return workflow.on.workflow_dispatch.inputs.package;
}

/**
 What is wrong with a list of choices for the packages there are: a public package it lacks, a choice that is a private package or
 no package, and a choice listed twice.

 @param choices - the workflow's list

 @param packages - the workspace packages

 @returns one line for each fault, none for a list that says what the packages say
 */
function faultsOfTheChoices({
  choices,
  packages,
}: {
  readonly choices: readonly string[];
  readonly packages: readonly Package[];
},): readonly string[] {
  const offered = new Set(choices,);
  const publicPaths = new Set(packages.filter(function isPublic({ isPrivate, },) {
    return !isPrivate;
  },)
    .map(function pathOf({ path, },) {
      return path;
    },),);
  return [
    ...[...publicPaths,].filter(function isMissing(path,) {
      return !offered.has(path,);
    },)
      .map(function line(path,) {
        return `public package ${path} is not offered; add it to the options of npm-publish.yml`;
      },),
    ...choices.filter(function isNoPublicPackage(choice,) {
      return !publicPaths.has(choice,);
    },)
      .map(function line(choice,) {
        return `choice ${choice} is no public package; remove it from the options of npm-publish.yml`;
      },),
    ...choices.filter(function isRepeated(choice, index,) {
      return choices.indexOf(choice,) !== index;
    },)
      .map(function line(choice,) {
        return `choice ${choice} is listed twice`;
      },),
  ];
}

const [packages, input,] = await Promise.all([
  workspacePackages(),
  packageInput(),
],);

await describe({
  name: 'the choice of npm-publish.yml',
  children: [
    it({
      name: 'is compared with public and private packages of the workspace, so the rule cannot pass on nothing',
      fn: async () => {
        expect(packages.filter(function isPublic({ isPrivate, },) {
          return !isPrivate;
        },).length,).toBeGreaterThan(1,);
        expect(packages.some(function isPrivatePackage({ isPrivate, },) {
          return isPrivate;
        },),).toBe(true,);
      },
    },),
    it({
      name: 'offers every public package and nothing else, each once',
      fn: async () => {
        expect(faultsOfTheChoices({ choices: input.options, packages, },).join('\n',),).toBe('',);
      },
    },),
    it({
      name: 'starts with one of its own choices',
      fn: async () => {
        expect(input.options,).toContain(input.default,);
      },
    },),
    it({
      name: 'would report a public package left out, a private one offered, a folder that is no package and a repeat',
      fn: async () => {
        expect(faultsOfTheChoices({
          choices: ['a/public', 'a/private', 'a/gone', 'a/public',],
          packages: [
            { path: 'a/public', isPrivate: false, },
            { path: 'a/other', isPrivate: false, },
            { path: 'a/private', isPrivate: true, },
          ],
        },),).toStrictEqual([
          'public package a/other is not offered; add it to the options of npm-publish.yml',
          'choice a/private is no public package; remove it from the options of npm-publish.yml',
          'choice a/gone is no public package; remove it from the options of npm-publish.yml',
          'choice a/public is listed twice',
        ],);
      },
    },),
  ],
},);
