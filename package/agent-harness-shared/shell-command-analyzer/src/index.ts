/**
 Shared shell-command analyzer exports.
 
 @module
 */

export { analyzeShellCommand, } from './analyzer.ts';
export {
  parseShellReviewStructure,
  ShellReviewSyntaxError,
} from './review-structure.ts';
export {
  BUN_TEST_BAN_REASON,
  invokesBunTest,
} from './bun-test.ts';
/**
 Splits shell source the parser rejected into runs of command words,
 exposed for built-artifact verification.

 @internal
 */
export { rawCommandWordRuns, } from './raw-command-word-runs.ts';
export {
  invokesMutatingGitThroughRealGitPath,
  REAL_GIT_MUTATION_BAN_REASON,
} from './real-git-mutation.ts';
export type { RealGitMutationCheck, } from './real-git-mutation.ts';
export { checkPowerShellCommand, } from './powershell-checks.ts';
export type {
  PowerShellCommandCheck,
  PowerShellViolation,
} from './powershell-checks.ts';
export {
  readPowerShellCommands,
} from './powershell-command-reader.ts';
export type { PowerShellSourceRead, } from './powershell-command-reader.ts';
export {
  powerShellLiteralRmPathRefusal,
} from './powershell-deletion-refusal.ts';
export {
  PROCESS_NAME_WAIT_BAN_REASON,
  waitsOnProcessName,
} from './process-name-wait.ts';
export {
  hasNotUnderstoodShellSyntax,
  NOT_UNDERSTOOD_SHELL_SYNTAX_BAN_REASON,
} from './not-understood-shell-syntax.ts';
export {
  changeAddsHereDocument,
  editAddsHereDocument,
  hereDocumentInScriptRefusal,
  writeAddsHereDocument,
} from './here-document-a-file-call-adds.ts';
export {
  HERE_DOCUMENT_BAN_REASON,
  holdsHereDocument,
} from './here-document-in-command.ts';
export {
  extractParamRefs,
  looksLikePath,
} from './refs.ts';
export {
  findLiteralRmPaths,
  findLiteralRmPathsInScriptFile,
  readSources,
} from './literal-rm-paths.ts';
export { findLiteralRmPathsInCommand, } from './literal-rm-paths-in-command.ts';
export {
  GUARD_FILE_READ_MAX_BYTES,
  pastTheGuardReadBoundNote,
  readGuardFileText,
} from './guard-file-read.ts';
export type { GuardFileRead, } from './guard-file-read.ts';
export {
  literalRmPathFindingsAnEditWouldAdd,
  literalRmPathFindingsAWriteWouldAdd,
} from './literal-rm-paths-a-file-call-adds.ts';
export { textBeforeAFileChange, } from './text-before-a-file-change.ts';
export {
  findingIdentity,
  findingsNotPresentBefore,
  literalRmPathFindingsAddedToScriptFile,
} from './literal-rm-paths-added-to-script-file.ts';
export {
  CHECK_PHRASES,
  findingReason,
  findingSentence,
  LITERAL_RM_PATH_BAN_REASON,
  literalRmPathRefusal,
} from './literal-rm-path-refusal.ts';
export type {
  LiteralRmPathCheck,
  LiteralRmPathFinding,
} from './literal-rm-path-finding.ts';
export {
  DELETION_PROGRAMS,
  deletionProgramOf,
  deletionTargetsOf,
  FIND_DELETE_ACTION,
  findDeletesThePathsItFound,
  NO_DELETION_PROGRAM,
} from './deletion-programs.ts';
export type {
  DeletionProgram,
  DeletionTarget,
} from './deletion-programs.ts';
export {
  collapsedTargetReason,
  isEmptySegmentName,
  isTopLevelFolder,
  NOT_COLLAPSED,
  withoutTrailingSeparators,
} from './deletion-target-collapse.ts';
export type { CollapsedTargetReason, } from './deletion-target-collapse.ts';
export {
  deletionFindingDrafts,
} from './deletion-target-findings.ts';
export type { DeletionFindingDraft, } from './deletion-target-findings.ts';
export { shellWordCarriesExpansion, } from './shell-word-carries-expansion.ts';
export {
  fileExtensionOf,
  NO_SHEBANG_PROGRAM,
  shellShebangProgramName,
} from './shell-script-file.ts';
export {
  isShellScriptFile,
  shellScriptLanguageOf,
} from './shell-script-language.ts';
export {
  NO_SCRIPT_FILE_OPERAND,
  scriptFilesACommandRuns,
  shellFileOperand,
} from './script-files-a-command-runs.ts';
export type { ScriptFileCandidate, } from './script-files-a-command-runs.ts';
export {
  textAfterEdits,
  textAfterOneEdit,
} from './text-after-edits.ts';
export type { TextEdit, } from './text-after-edits.ts';
export type {
  ShellCommandAnalysis,
  ShellCommandContext,
  ShellCommandInfo,
  ShellEnvAssignment,
  ShellLoopBinding,
  ShellParseError,
  ShellRedirect,
  ShellRedirectKind,
  ShellSourceSpan,
  ShellWordSource,
} from './types.ts';
