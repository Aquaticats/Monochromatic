/**
 Reads the Claude Code advisor server's global settings file.

 The settings live in one file under the owner's configuration folder and
 there is no project file. Absence means the defaults: the advisor is on and
 asks `fable` then `opus`. A present file must parse as JSON with comments and
 trailing commas and must hold only `enabled` and `reviewerModels`; any fault
 throws {@link AdvisorSettingsError} naming the file, the key and its valid
 values.

 @module
 */

export { AdvisorSettingsError, } from './advisor-settings-error.ts';
export { DEFAULT_ADVISOR_SETTINGS, } from './advisor-settings-constants.ts';
export { parseAdvisorSettings, } from './advisor-settings-parse.ts';
export { readAdvisorSettings, } from './advisor-settings-read.ts';
export type { AdvisorSettings, } from './advisor-settings-types.ts';
