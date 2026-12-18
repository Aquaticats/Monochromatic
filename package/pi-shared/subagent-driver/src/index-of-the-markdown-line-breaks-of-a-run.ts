/**
 The library surface of the step that inserts the missing Markdown line breaks of a run once its unit has ended: which files the
 branch changed, which of them hold uncommitted changes, reading and putting back a file, the words check, the summary line, and the
 step itself. Kept in a file of its own so the package's index stays within the line budget a file is allowed.

 @module
 */

export {
  MARKDOWN_LINE_BREAKS_FIELD,
  addLineToARunsSummary,
  type SummaryLineWritten,
} from './adding-a-line-to-a-runs-summary.ts';
export {
  type MarkdownLineBreaksAnswer,
  type MarkdownLineBreaksRequest,
  fixTheLineBreaksOfARunsMarkdown,
  writeTheMarkdownLineBreaksOfAFinishedRun,
} from './fixing-the-line-breaks-of-a-runs-markdown.ts';
export {
  answerOf,
  fixAndCommitOf,
} from './fixing-and-committing-the-markdown-of-a-run.ts';
export {
  failureOf,
  oneLineOf,
} from './one-line-of-a-programs-output.ts';
export {
  type FileAfterFix,
  type OriginalMarkdownFile,
  type ReadMarkdownFile,
  putBackFilesIn,
  readAfterFixIn,
  readMarkdownFileIn,
} from './reading-and-putting-back-a-markdown-file.ts';
export {
  type MarkdownFilesChanged,
  type UncommittedPaths,
  markdownFilesTheBranchChangedIn,
  uncommittedPathsIn,
} from './the-markdown-files-a-run-changed.ts';
export { holdsSameWords, } from './the-words-of-a-markdown-file.ts';
export {
  holdsSameRustCodeOutsideComments,
  holdsSameRustWords,
} from './the-comments-and-words-of-a-rust-source-file.ts';
