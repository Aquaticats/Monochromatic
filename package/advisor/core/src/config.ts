/**
 Advisor extension config loading and merging.
 
 @module
 */

import * as v from 'valibot';
import {
  piConfigPaths,
  readJsonFileOrAbsent,
} from '@monochromatic-dev/agent-harness-shared-config-file/ts';
import type {
  ForeignBorrowed,
  ForeignHostCapability,
} from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  type AdvisorConfigFile,
  AdvisorConfigFileSchema,
} from './config-schemas.ts';
import {
  CONFIG_FILE_NAME,
  DEFAULT_COLLECTION_GRACE_MS,
  DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS,
  DEFAULT_TIMEOUT_MS,
} from './constants.ts';
import type { AdvisorConfig, } from './types.ts';

/**
 Sentinel returned by {@link loadConfigFile} when a config scope's file is absent.
 A `unique symbol`; callers narrow with `=== NO_CONFIG_FILE`.
 */
const NO_CONFIG_FILE: unique symbol = Symbol('advisor/no-config-file',);

//region Defaults

/**
 Default runtime config before user files are merged.
 */
export const DEFAULT_CONFIG: Omit<AdvisorConfig, 'source'> = {
  enabled: true,
  timeoutMs: DEFAULT_TIMEOUT_MS,
  hedgingEnabled: false,
  collectionGraceMs: DEFAULT_COLLECTION_GRACE_MS,
  maxAdvisorOutputTokens: DEFAULT_MAX_ADVISOR_OUTPUT_TOKENS,
  includePriorAdvisorResults: true,
};

//endregion Defaults

//region Public API

/**
 Options for loading Advisor config.
 */
export type LoadConfigOptions = {
  /**
   Current working directory used for project config lookup.
   */
  readonly cwd: string;
  /**
   Home directory override for tests.
   */
  readonly home?: string;
};

/**
 Load and merge global and project Advisor config files.
 
 @param options - lookup directories for global and project config
 
 @returns merged runtime configuration
 
 @throws when a present config file is invalid JSON or fails schema validation
 
 @example
 ```typescript
 const config = await loadMergedConfig({ cwd: process.cwd() });
 ```
 */
export async function loadMergedConfig(
  options: LoadConfigOptions,
): Promise<AdvisorConfig> {
  /**
   Path metadata for both config scopes.
   */
  const paths = getConfigPaths(options,);
  /**
   Global and project config file contents, when present.
   */
  const [global, project,] = await Promise.all([
    loadConfigFile({
      path: paths.globalPath,
      label: 'global',
    },),
    loadConfigFile({
      path: paths.projectPath,
      label: 'project',
    },),
  ],);
  /**
   Config values merged with project scalar overrides.
   */
  const merged = mergeConfigFiles({
    defaults: DEFAULT_CONFIG,
    configs: [
      global,
      project,
    ],
  },);

  if (merged.hedgingEnabled && (merged.hedgeDelayMs === undefined))
    throw new Error('advisor: hedgingEnabled requires an explicit positive hedgeDelayMs; overlapping requests can both be billed',);

  return {
    ...merged,
    source: {
      globalPath: paths.globalPath,
      projectPath: paths.projectPath,
      globalLoaded: global !== NO_CONFIG_FILE,
      projectLoaded: project !== NO_CONFIG_FILE,
    },
  };
}

/**
 Build absolute global and project config paths.
 
 @param options - lookup directories
 
 @returns config paths
 
 @example
 ```typescript
 getConfigPaths({ cwd: '/repo', home: '~' });
 ```
 */
export function getConfigPaths(
  options: LoadConfigOptions,
): {
  readonly globalPath: string;
  readonly projectPath: string;
} {
  return piConfigPaths({
    ...options,
    extension: true,
    fileName: CONFIG_FILE_NAME,
  },);
}

//endregion Public API

//region Internal loading

/**
 Merge config file overrides without letting explicit undefined erase defaults.
 
 @param defaults - default runtime config
 
 @param configs - config files in merge order, with {@link NO_CONFIG_FILE} entries skipped
 
 @returns merged runtime config without source metadata
 */
function mergeConfigFiles(
  {
    defaults,
    configs,
  }: ForeignBorrowed<Readonly<{
    defaults: Omit<AdvisorConfig, 'source'>;
    configs: readonly (AdvisorConfigFile | typeof NO_CONFIG_FILE)[];
  }>>,
): Omit<AdvisorConfig, 'source'> {
  /**
   Current merged config, replaced for each present override file.
   */
  let merged = defaults;
  for (const config of configs) {
    if (config === NO_CONFIG_FILE)
      continue;
    /**
     Merged context cap, omitted when neither scope configures one.
     */
    const maxContextChars = config.maxContextChars
      ?? merged
        .maxContextChars;
    /**
     Delay inherits across config scopes; explicit disablement remains independent.
     */
    const hedgeDelayMs = config.hedgeDelayMs ?? merged.hedgeDelayMs;
    /**
     Unrelated project overrides must not discard global reviewer instructions.
     */
    const systemPrompt = config.systemPrompt ?? merged.systemPrompt;
    /**
     Configured default reviewer overrides whole across scopes; an explicit
     empty string clears it, and an array replaces a string or another array.
     */
    const defaultReviewerModel = config.defaultReviewerModel
      ?? merged
        .defaultReviewerModel;
    merged = {
      hedgingEnabled: config.hedgingEnabled ?? merged.hedgingEnabled,
      collectionGraceMs: config.collectionGraceMs ?? merged.collectionGraceMs,
      ...(hedgeDelayMs === undefined ? {} : { hedgeDelayMs, }),
      enabled: config.enabled
        ?? merged
          .enabled,
      timeoutMs: config.timeoutMs
        ?? merged
          .timeoutMs,
      maxAdvisorOutputTokens: config.maxAdvisorOutputTokens
        ?? merged
          .maxAdvisorOutputTokens,
      includePriorAdvisorResults: config.includePriorAdvisorResults
        ?? merged
          .includePriorAdvisorResults,
      ...(maxContextChars === undefined ? {} : { maxContextChars, }),
      ...(systemPrompt === undefined ? {} : { systemPrompt, }),
      ...(defaultReviewerModel === undefined ? {} : { defaultReviewerModel, }),
    };
  }
  return merged;
}

/**
 Load one optional config file.
 
 @param path - config file path
 
 @param label - config scope label
 
 @returns parsed config file, or {@link NO_CONFIG_FILE} when absent
 */
async function loadConfigFile(
  {
    path,
    label,
  }: {
    readonly path: string;
    readonly label: string;
  },
): Promise<AdvisorConfigFile | typeof NO_CONFIG_FILE> {
  /**
   Raw JSON data, or `undefined` when file is absent.
   */
  const raw = await readJsonFileOrAbsent({
    noun: 'config',
    errorPrefix: 'advisor',
    path,
    label,
  },);
  if (raw === undefined)
    return NO_CONFIG_FILE;
  /**
   Validation result from valibot for locally parsed JSON value.
   */
  const result = v.safeParse(
    AdvisorConfigFileSchema,
    raw,
  );
  if (result.success)
    return result.output;
  throw new Error(
    `advisor: invalid ${label} config at ${path}: ${JSON.stringify(result.issues,)}`,
  );
}

//endregion Internal loading
