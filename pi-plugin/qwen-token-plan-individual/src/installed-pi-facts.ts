/**
 What this plugin's install of Pi says for the Qwen Token Plan route: the
 route's catalog rows, the version that carries them, and the window and output
 cap Pi composes for a model that declares neither.

 The shared listing core's build step reads this module and writes the facts into
 `src/generated/pi-owned-model-facts.generated.ts` there, so no limit Pi owns is
 typed by a person in that package (`OLR`). The read lives here because an ES
 module's exports map is resolved against the importing file's own URL: this
 package is where the workspace installs Pi, and the shared listing core declares
 no Pi dependency at all.

 Nothing else imports this module, so no line of it reaches this plugin's
 bundle. @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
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

/**
 One directory's answer to "does the pi-ai manifest sit here": the manifest
 itself, or the statement that this directory holds none.
 */
type ManifestLookup =
  | {
    readonly kind: 'manifest';
    readonly manifest: PackageManifest;
  }
    | { readonly kind: 'none'; };

/**
 One `package.json` as this read needs it: a name and a version.
 */
type PackageManifest = {
  readonly name: string;
  readonly version: string;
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

 @example
 ```ts
 const facts = await readInstalledPiFacts({ scratchDirectory: '/an/ignored/folder' });
 ```
 */
export async function readInstalledPiFacts({
  scratchDirectory,
}: {
  readonly scratchDirectory: string;
}): Promise<InstalledPiFacts> {
  return {
    installedPiVersion: await installedPiVersionOf(),
    catalogSpecifier: CATALOG_MODULE_SPECIFIER,
    catalogRows: QWEN_TOKEN_PLAN_INDIVIDUAL_MODELS as Readonly<Record<string, unknown>>,
    defaultLimits: await defaultModelLimitsOf({ scratchDirectory, },),
  };
}

//endregion Public API

//region The installed version

/**
 The version of the pi-ai install this module was resolved from, read from its
 own manifest, so the generated file records which Pi answered without a person
 typing a version.

 @returns the manifest's `version`

 @throws Error when no manifest above the entry names pi-ai, which means the
 read is looking at a module the workspace did not install
 */
async function installedPiVersionOf(): Promise<string> {
  /**
   Entry the bare `@earendil-works/pi-ai` specifier resolves to from this module.
   */
  const entryPath = fileURLToPath(import.meta.resolve('@earendil-works/pi-ai',),);
  /**
   Every directory from the entry's own up to the file system root, in the order
   this read looks at them.
   */
  const directories: string[] = [];
  for (let directory = dirname(entryPath,);; directory = dirname(directory,)) {
    directories.push(directory,);
    if (dirname(directory,) === directory) {
      break;
    }
  }
  /**
   The pi-ai manifest these directories hold, read in one pass.
   */
  const manifests = await Promise.all(directories.map(function readOne(directory,) {
    return manifestAt({ directory, },);
  },),);
  /**
   The first directory among them that answers with the pi-ai manifest.
   */
  const found = manifests.find(function namesPi(candidate,) {
    return candidate.kind === 'manifest';
  },);
  if ((found === undefined) || (found.kind !== 'manifest')) {
    throw new Error(
      `no package.json naming @earendil-works/pi-ai sits above ${entryPath}, so the build cannot record which Pi answered`,
    );
  }
  /**
   The version the manifest states, which is what the generated file records.
   */
  const { version, } = found.manifest;
  return version;
}

/**
 The pi-ai manifest in one directory, when that directory holds one.

 @param directory - directory to read from

 @returns the manifest this directory holds, or the statement that it holds none naming pi-ai

 @example
 ```ts
 const lookup = await manifestAt({ directory: '/a/pi/ai/install' });
 ```
 */
async function manifestAt({
  directory,
}: {
  readonly directory: string;
},): Promise<ManifestLookup> {
  try {
    /**
     The manifest's own text, parsed once.
     */
    const parsed: unknown = JSON.parse(await readFile(
      join(
        directory,
        'package.json',
      ),
      'utf8',
    ),);
    if (((typeof parsed) !== 'object') || (parsed === null)) {
      return { kind: 'none', };
    }
    /**
     The candidate's name, read without asserting a shape over the file.
     */
    const name: unknown = Reflect.get(
      parsed,
      'name',
    );
    /**
     The candidate's version, read the same way.
     */
    const version: unknown = Reflect.get(
      parsed,
      'version',
    );
    if ((name !== '@earendil-works/pi-ai') || ((typeof version) !== 'string')) {
      return { kind: 'none', };
    }
    return {
      kind: 'manifest',
      manifest: {
        name,
        version,
      },
    };
  }
  catch (error) {
    if (isMissingFile(error,)) {
      return { kind: 'none', };
    }
    throw error;
  }
}

/**
 Whether a caught read failed because the file is not there: the only failure this
 walk reads as "this directory holds no manifest".

 @param error - the thrown value

 @returns `true` when the file system reported the file's absence

 @example
 ```ts
 if (isMissingFile(error)) { return null; }
 ```
 */
function isMissingFile(error: unknown,): boolean {
  return ((typeof error) === 'object') && (error !== null)
    && (Reflect.get(
      error,
      'code',
    ) === 'ENOENT');
}

//endregion The installed version

//region Pi's default pair

/**
 Ask Pi what it composes for a model that declares neither limit, through its own
 `models.json` reader: one disposable models file, composed through
 `ModelRuntime.create` with an in-memory credential store, and removed when this
 returns. No credential is read and no request leaves the process.

 @param scratchDirectory - folder this read may create folders inside

 @returns the window and output cap Pi composes for such a model

 @throws Error when Pi composes no model, or no positive pair, for one
 */
async function defaultModelLimitsOf({
  scratchDirectory,
}: {
  readonly scratchDirectory: string;
}): Promise<PiDefaultModelLimits> {
  await mkdirUnder({ scratchDirectory, },);
  /**
   One disposable folder holding the probe's models file and Pi's model store,
   removed when this block ends however it ends.
   */
  await using probeDirectory = await mkdtempDisposable(join(
    scratchDirectory,
    'pi-default-limits-',
  ),);
  /**
   Models file the probe declares its window-less model in.
   */
  const modelsPath = join(
    probeDirectory.path,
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
  if (!(Number.isInteger(composed.contextWindow,) && (composed.contextWindow > 0))) {
    throw new Error(
      `Pi composed no positive window for a model that declares none (got ${String(composed.contextWindow,)}), so the build read no default window`,
    );
  }
  if (!(Number.isInteger(composed.maxTokens,) && (composed.maxTokens > 0))) {
    throw new Error(
      `Pi composed no positive output cap for a model that declares none (got ${String(composed.maxTokens,)}), so the build read no default cap`,
    );
  }
  return {
    contextWindow: composed.contextWindow,
    maxTokens: composed.maxTokens,
  };
}

/**
 Create the folder the probe's own folder goes in, which a fresh checkout's
 ignored cache folder may not have yet.

 @param scratchDirectory - folder to create

 @example
 ```ts
 await mkdirUnder({ scratchDirectory: '/an/ignored/folder' });
 ```
 */
async function mkdirUnder({
  scratchDirectory,
}: {
  readonly scratchDirectory: string;
}): Promise<void> {
  await mkdir(
    scratchDirectory,
    { recursive: true, },
  );
}

//endregion Pi's default pair
