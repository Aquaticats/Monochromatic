// The two probe-result questions the language-confinement script asks of its reports.
// What: which attempt labels the confined sandbox must refuse, and whether a standard error reports a read-only file
// system.
// Why: the script judges the acceptance cases from those answers, so one owner keeps the refused label prefixes and
// the two read-only wordings in one place instead of a pattern at the call site.
// Tested in confinement-probe-classification.test.ts.

/**
 The labels, each with its trailing dot, of the attempts the sandbox must refuse.
 */
const MUST_FAIL_PREFIXES = [
  'project.',
  'escape.',
  'alias.',
  'undo.',
  'delegate.',
  'reach.unix.',
  'reach.tcp.',
  'outside.',
] as const;

/**
 The two wordings a read-only file system failure carries.
 */
const READ_ONLY_WORDINGS = [
  'Read-only file system',
  'Errno 30'
] as const;

/**
 Whether a probe attempt's label names an attempt the sandbox must refuse.
 
 What: a prefix comparison against each refused label, the answer an anchored
 `^(project|escape|alias|undo|delegate|reach\.unix|reach\.tcp|outside)\.` pattern gave to the same label.
 
 Why: the probe's accepted and refused attempts are told apart by these labels, so a label outside the refused set
 must not be demanded to fail.
 
 
 @returns whether the attempt must fail inside the sandbox
 
 @param label - one attempt's label from a probe report
 
 @internal
 */
export function isMustFailLabel(label: string): boolean {
  return MUST_FAIL_PREFIXES.some(function somePrefix(prefix) {
     return label.startsWith(prefix); 
  });
}

/**
 Whether a standard error reports a read-only file system.
 
 What: two substring searches, the answer an unanchored `Read-only file system|Errno 30` pattern gave to the same
 text.
 
 Why: a project write that failed because the project was read-only passes the acceptance check, while one that failed
 for another reason must be reported.
 
 
 @returns whether the text names a read-only file system
 
 @param stderr - the attempt's standard error text
 
 @internal
 */
export function mentionsReadOnlyFileSystem(stderr: string): boolean {
  return READ_ONLY_WORDINGS.some(function someWording(wording) {
     return stderr.includes(wording); 
  });
}
