/**
 Constants and defaults for the Claude Code advisor settings file.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import type { AdvisorSettings, } from './advisor-settings-types.ts';

//region Constants

/**
 Whether the advisor starts enabled when the owner sets nothing.
 */
const DEFAULT_ENABLED = true;

/**
 Ordered reviewer models asked when the owner sets nothing.
 */
const DEFAULT_REVIEWER_MODELS = [
  'fable',
  'opus',
] as const;

/**
 Settings keys this server honors, which is also the rejection boundary.
 */
export const SETTINGS_KEYS = [
  'enabled',
  'reviewerModels',
] as const;

/**
 Set of honored settings keys for unknown-key refusal.
 */
export const SETTINGS_KEY_SET: ReadonlySet<string> = new Set<string>(SETTINGS_KEYS,);

/**
 Keys named in an unknown-key or root-shape diagnostic.
 */
export const VALID_KEYS_TEXT: string = '"enabled" and "reviewerModels"';

/**
 Valid values named in a `reviewerModels` diagnostic.
 */
export const VALID_MODELS_TEXT: string = 'an ordered list of one or more non-empty model names, such as "fable" or "opus"';

/**
 Valid values named in an `enabled` diagnostic.
 */
export const VALID_ENABLED_TEXT: string = 'true or false';

/**
 Valid values named in a whole-file parse or shape diagnostic.
 */
export const VALID_SETTINGS_TEXT: string = `one JSON object holding "enabled" (${VALID_ENABLED_TEXT}) and "reviewerModels" (${VALID_MODELS_TEXT}), with optional comments and trailing commas`;

/**
 Module logger root for settings reads and parsing.
 */
export const settingsLogger: Logger = tagged({ tag: 'advisor-claude-code-mcp/advisor-settings', },);

/**
 Default settings returned when the settings file is absent.
 */
export const DEFAULT_ADVISOR_SETTINGS: AdvisorSettings = Object.freeze({
  enabled: DEFAULT_ENABLED,
  reviewerModels: Object.freeze([...DEFAULT_REVIEWER_MODELS,],),
},);

//endregion Constants
