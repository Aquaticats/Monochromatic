/**
 The text of every review's brief, with one `@NAME@` placeholder for each part a review fills.

 Two briefs are read here, and they differ in one paragraph. A change of code is judged by what it does to the data and the waits
 it holds, and a reviewer cannot judge the tests beside it as the change, so the code brief leaves them out. A change to tests
 alone has no code to judge, and the one thing a reviewer can show about a test is whether it still fails when the code it checks
 does the wrong thing, so its brief asks for a break planted under each changed test.

 The backticks around code in the prose are escaped, because the text is a template literal; every other character is the brief
 exactly as a reviewer reads it. `review-brief.ts` fills it, and its test reads the placeholders out of this text so a
 placeholder nobody fills fails a test rather than a run.

 @module
 */

/**
 The part of the brief every review reads first: the rules file, the ban on synthetic host load, the commit the review starts at,
 the ban on a service manager, the folders whose answers are another reviewer's, the ban on changing the worktree and where the
 review's own scratch goes, the change under review with the file that holds its whole diff and the files it reads, and the requirements it is judged by.
 */
const THE_OPENING_EVERY_REVIEW_READS: string = `Read \`@RULES@\` first and follow it.

Never generate synthetic host load in any session or subagent: no \`stress-ng\`, busy loops, \`--stress-count\`, or repeated full test runs; cap the test's own container (\`--cpus\` sized to the test) instead.

You review one change at commit @COMMIT@. The folder you start in is at that commit.

Never start a service manager on this machine (\`systemd --user\`, \`/usr/lib/systemd/systemd\` in any mode), and never request a well-known name on this machine's session bus.

Your review counts only if it is its own. Do not read anything under @EARLIER_REVIEW_FOLDERS@, or \`@REVIEWS_FOLDER@\` outside your own review folder, or any other run's folder under \`@RUNS_FOLDER@\`. Those hold other reviewers' answers. Do not run \`ps\` with \`args\`, or anything else that lists other processes' command lines. Look only at the commit you start on and the diff you are given: no other branch or worktree, no GitHub (\`gh\`), no web search about this repository, no session logs under \`~/.claude\` or \`~/.pi\`. Every claim that you reproduced something must match a command you really ran. Your whole session can be read afterwards.

Change no file in this worktree, and do not commit or push. Scratch goes under \`@SCRATCH_FOLDER@\`, and every command's working folder stays inside \`@SCRATCH_FOLDER@\` or this worktree, so work you leave running is still yours and the launcher resumes you when it ends. You may build and run the code, but only on disposable repositories under a disposable \`HOME\` and \`XDG_RUNTIME_DIR\`, in a command limited with \`systemd-run --user --scope\`. Never print the environment or read a credential file. If the model provider refuses or flags your content, stop and say so.

Review @SUBJECT@. The whole change is the file \`@DIFF_FILE@\`, the diff of @SPANS@. All of that file is the change, also when the last commit is a merge.
Read each of these files in full before you answer:
@FILES@
It must meet these requirements: "never discard user data", "Commits should never fail.", and "nothing should ever wait forever or indefinitely".`;

/**
 The demand only a change to tests alone carries: the break a reviewer plants under each changed test, the run that shows whether
 the test catches it, and the report of both. A test that still passes with a break under it has stopped proving anything, which
 is the finding this brief exists to get.
 */
const THE_BREAK_TO_PLANT_UNDER_EACH_CHANGED_TEST: string =
  'The change is to tests, and what you judge is whether each of them still catches anything. For each changed test file, copy '
    + 'the checkout under `@SCRATCH_FOLDER@`, plant one break under it there, in the code it checks or in a value it expects, run '
    + 'that test by name, and say whether it fails: a test that still passes with a break under it is a finding. Say, for each '
    + 'changed test file, what you broke and what the run answered.';

/**
 The part of the brief every review reads last: how a defect is reported, what is left out, what to look hardest at, the list of
 the diff's files the review read, and the review file that must be written before anything else at the end.
 */
const THE_REPORTING_EVERY_REVIEW_READS: string = `A process can be killed at any instruction, and other commands run at the same time.
Report only concrete defects. For each one give the file and line, the exact sequence of steps, and the wrong result, and say whether you reproduced it or found it by reading. Put each reproduction script in \`@REPRODUCTIONS_FOLDER@\`.
Leave out style, naming, and anything you cannot state as a sequence and a wrong result. Finding nothing is a good result.
Look hardest at: @FOCUS@

End the review with the heading \`## Files of the diff read\`, then one line \`- <path>\` for each file of \`@DIFF_FILE@\` you read, the path as its \`diff --git\` line has it after \`b/\`, and nothing else on the line.
Write your review to \`@REVIEW_FILE@\` as soon as your reading is done, marked at its top as not final, and replace it when the runs you started have finished; write your review file before anything else you do at the end. A review that ends with no file is lost, and nobody can read what it found.`;

/**
 The review brief's text for a change of code: the files a reviewer reads, judged by the project's requirements.
 */
export const REVIEW_OF_A_CHANGE_TEMPLATE: string = `${THE_OPENING_EVERY_REVIEW_READS}
${THE_REPORTING_EVERY_REVIEW_READS}`;

/**
 The review brief's text for a change to tests alone: the changed tests, judged by whether each still fails under a break planted
 beneath it.
 */
export const REVIEW_OF_A_CHANGE_TO_TESTS_TEMPLATE: string = `${THE_OPENING_EVERY_REVIEW_READS}
${THE_BREAK_TO_PLANT_UNDER_EACH_CHANGED_TEST}
${THE_REPORTING_EVERY_REVIEW_READS}`;
