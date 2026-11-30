/**
 What this plugin's install of Pi says for the Qwen Token Plan route: the
 route's catalog rows, the version that carries them, and the window and output
 cap Pi composes for a model that declares neither.

 The shared listing core's build step reads this module and writes the facts
 into `src/generated/pi-owned-model-facts.ts` there, so no limit Pi owns is typed
 by a person in that package (`OLR`). The read lives here because an ES module
 exports map is resolved against the importing file's own URL: this package is
 where the workspace installs Pi, and the shared listing core declares no Pi
 dependency at all.

 Nothing else imports this module, so no line of it reaches this plugin's
 bundle. @module
 */

import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import { InMemoryCredentialStore, } from '@earendil-works/pi-ai';
import { QWEN_TOKEN_PLAN_INDIVIDUAL_MODELS, } from '@earendil-works/pi-ai/providers/qwen-token-plan-individual.models';
import { ModelRuntime, } from '@earendil-works/pi-coding-agent';

//region Types

/**
 One answer of this read: everything the listing core's build writes down.

 @example
 ```ts
 const { installedPiVersion, catalogRows, defaultLimits } = await readInstalledPiFacts({
   scratchDirectory: '/path/to/an/ignored/folder',
 });
 ```
 */
export type InstalledPiFacts = {
  readonly installedPiVersion: string;
  readonly catalogSpecifier: string;
  readonly catalogRows: Readonly<Record<string, unknown>>;
  readonly defaultLimits: PiDefaultModelLimits;
};

/**
 Window and output cap Pi gives a model that declares neither limit.
 */
export type PiDefaultModelLimits = {
  readonly contextWindow: number;
  readonly maxTokens: number;
};

//endregion Types

//region The probe model

/**
 Provider id the probe's own `models.json` declares, which nothing else reads.
 */
const PROBE_PROVIDER = 'qwen-token-plan-individual-build-probe';

/**
 Model id the probe declares with no window and no output cap of its own, the
 case Pi's own fallback exists for.
 */
const PROBE_MODEL = 'declares-no-limits';

/**
 Base URL the probe declares; no request is ever made, so it names a port
 nothing listens on.
 */
const PROBE_BASE_URL = 'http://127.0.0.1:0/v1';

/**
 Wire protocol the probe declares, which a `models.json` provider requires
 beside its base URL.
 */
const PROBE_API = 'openai-completions';

/**
 The export this read takes the route's catalog rows from: pi-ai's
 `./providers/*` subpath, whose generated `.models` module carries the flattened
 rows of `dist/providers/data/qwen-token-plan-individual.json`.

 The JSON file behind that module is not itself an exported subpath, so a build
 that reached it by file path would read a layout no export promises. A Pi
 release that moved this module makes the build fail naming it.
 */
const CATALOG_MODULE_SPECIFIER =
  '@earendil-works/pi-ai/providers/qwen-token-plan-individual.models';

//endregion The probe model

//region Public API

/**
 Read what this install of Pi says for the route.

 Both reads go through Pi's own public surface: the catalog is the export
 pi-ai's `./providers/*` subpath publishes for this route, and the default pair
 is whatever Pi composes when its own `models.json` reader sees a model that
 declares neither limit.

 @param scratchDirectory - folder this read may create and remove inside

 @returns the catalog rows, the Pi version, and Pi's default window and cap

 @throws Error when Pi composes no model, or no positive pair, for a model that
 declares neither limit
 */
export async function readInstalledPiFacts({
  scratchDirectory,
}: {
  readonly scratchDirectory: string;
}): Promise<InstalledPiFacts> {
  return {
    installedPiVersion: installedPiVersionOf(),
    catalogSpecifier: CATALOG_MODULE_SPECIFIER,
    catalogRows: QWEN_TOKEN_PLAN_INDIVIDUAL_MODELS as Readonly<Record<string, unknown>>,
    defaultLimits: await defaultModelLimitsOf({ scratchDirectory, },),
  };
}

//endregion Public API

//region The installed version

/**
 The version of the pi-ai install this module was resolved from, read from its
 own manifest, so the generated file records which Pi answered.

 @returns the manifest's `version`

 @throws Error when no manifest above the entry names pi-ai, which means the
 read is looking at a module the workspace did not install
 */
function installedPiVersionOf(): string {
  /**
   Entry the bare `@earendil-works/pi-ai` specifier resolves to from this module.
   */
  const entryPath = fileURLToPath(import.meta.resolve('@earendil-works/pi-ai',),);
  for (let directory = dirname(entryPath,);; directory = dirname(directory,)) {
    /**
     Candidate manifest beside the entry or one of its ancestors.
     */
    const manifestPath = join(
      directory,
      'package.json',
    );
    if (existsSync(manifestPath,)) {
      /**
       Parsed candidate, whose `name` decides whether it is Pi's own.
       */
      const manifest = JSON.parse(readFileSync(
        manifestPath,
        'utf8',
      ),) as { readonly name?: unknown; readonly version?: unknown; };
      if (
        (manifest.name === '@earendil-works/pi-ai')
        && ((typeof manifest.version) === 'string')
      ) {
        return manifest.version;
      }
    }
    if (dirname(directory,) === directory) {
      throw new Error(
        `no package.json naming @earendil-works/pi-ai sits above ${entryPath}, so the build cannot record which Pi answered`,
      );
    }
  }
}

//endregion The installed version

//region Pi's default pair

/**
 Ask Pi what it composes for a model that declares neither limit, through its
 own `models.json` reader: one disposable models file, composed through
 `ModelRuntime.create` with an in-memory credential store, and removed before
 this returns. No credential is read and no request leaves the process.

 @param scratchDirectory - folder this read may create and remove inside

 @returns the window and output cap Pi composes for such a model

 @throws Error when Pi composes no model, or no positive pair, for one
 */
async function defaultModelLimitsOf({
  scratchDirectory,
}: {
  readonly scratchDirectory: string;
}): Promise<PiDefaultModelLimits> {
  await mkdir(
    scratchDirectory,
    { recursive: true, },
  );
  /**
   One disposable folder holding the probe's models file and Pi's model store.
   */
  const probeDirectory = await mkdtemp(join(
    scratchDirectory,
    'pi-default-limits-',
  ),);
  try {
    /**
     Models file the probe declares its window-less model in.
     */
    const modelsPath = join(
      probeDirectory,
      'models.json',
    );
    await writeFile(
      modelsPath,
      `${JSON.stringify(
        {
        providers: {
          [PROBE_PROVIDER]: {
            baseUrl: PROBE_BASE_URL,
            api: PROBE_API,
            models: [{ id: PROBE_MODEL, },],
          },
        },
        },
        null,
        2,
      )}\n`,
    );
    /**
     Registry composed from Pi's own reader, with no network and no credential.
     */
    const runtime = await ModelRuntime.create({
      credentials: new InMemoryCredentialStore(),
      modelsPath,
      refreshOnCreate: false,
      allowModelNetwork: false,
    },);
    /**
     The model Pi composed for the window-less declaration.
     */
    const composed = runtime.getModel(
      PROBE_PROVIDER,
      PROBE_MODEL,
    );
    if (composed === undefined) {
      throw new Error(
        'Pi composed no model for a declaration that carries neither a window nor an output cap, so the build read no default pair',
      );
    }
    if (!(Number.isInteger(composed.contextWindow) && (composed.contextWindow > 0))) {
      throw new Error(
        `Pi composed no positive window for a model that declares none (got ${String(composed.contextWindow,)}), so the build read no default window`,
      );
    }
    if (!(Number.isInteger(composed.maxTokens) && (composed.maxTokens > 0))) {
      throw new Error(
        `Pi composed no positive output cap for a model that declares none (got ${String(composed.maxTokens,)}), so the build read no default cap`,
      );
    }
    return {
      contextWindow: composed.contextWindow,
      maxTokens: composed.maxTokens,
    };
  }
  finally {
    await rm(
      probeDirectory,
      {
        recursive: true,
        force: true,
      },
    );
  }
}

//endregion Pi's default pair
