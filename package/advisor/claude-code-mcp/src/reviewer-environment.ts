/**
 Reviewer arguments and environment, built from the measured probe record.

 The flags and environment settings come from
 `doc/planning/claude-code-mcp-advisor.md` ("Starting the reviewer") and
 `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`:
 `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` removes the built-in advisor,
 `--setting-sources ''` removes the owner's auto-mode rules and additional
 folder,
 and every inherited `CLAUDE` variable is dropped because probe four measured
 that a run with every Claude variable removed still answered.

 @module
 */

import { ADVISOR_SYSTEM_PROMPT, } from '@monochromatic-dev/advisor-reviewer-prompt/ts';

//region Constants

/**
 Environment variable that removes the built-in advisor from a reviewer run.

 Measured in `doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md`
 as removing the `advisor` tool and its guidance from the request.
 */
export const REVIEWER_DISABLE_ADVISOR_VARIABLE = 'CLAUDE_CODE_DISABLE_ADVISOR_TOOL';

/**
 Value of {@link REVIEWER_DISABLE_ADVISOR_VARIABLE} that disables the tool.
 */
export const REVIEWER_DISABLE_ADVISOR_VALUE = '1';

/**
 Environment variable marking a process as the advisor's reviewer run.

 The later recursion guard reads this marker to refuse a reviewer calling the
 advisor tool again.
 */
export const ADVISOR_REVIEWER_MARKER_VARIABLE = 'MONOCHROMATIC_DEV_ADVISOR_REVIEWER_RUN';

/**
 Value written to {@link ADVISOR_REVIEWER_MARKER_VARIABLE}.
 */
export const ADVISOR_REVIEWER_MARKER_VALUE = '1';

/**
 Prefix of the inherited Claude Code variables a reviewer run must not carry.

 Probe four listed the server's `CLAUDE` variables
 (`CLAUDECODE`, `CLAUDE_CODE_SESSION_ID`, the messaging socket and token and
 child-session variables among them) and measured a run with every one removed
 answering normally.
 */
const INHERITED_CLAUDE_VARIABLE_PREFIX = 'CLAUDE';

//endregion Constants

//region Public API

/**
 Build the argument list for one reviewer model attempt.

 @param model - model to ask for
 
 @param effort - optional effort level

 @returns argument list handed to the executable without a shell

 @example
 ```ts
 reviewerArguments({ model: 'fable' });
 ```
 */
export function reviewerArguments(
  {
    model,
    effort,
  }: {
    readonly model: string;
    readonly effort?: string;
  },
): readonly string[] {
  /**
   Argument list built in CLI order.
   */
  const arguments_: string[] = [
    '--print',
    '--model',
    model,
    '--setting-sources',
    '',
    '--system-prompt',
    ADVISOR_SYSTEM_PROMPT,
    '--tools',
    '',
    '--safe-mode',
    '--strict-mcp-config',
    '--no-session-persistence',
    '--output-format',
    'json',
  ];
  if (effort !== undefined)
    arguments_.push(
      '--effort',
      effort,
    );
  return arguments_;
}

/**
 Build the reviewer environment from a base environment.

 Every inherited variable whose name starts with `CLAUDE` is removed,
 including the session,
 socket,
 token and child-session variables probe four listed;
 the disable switch and the reviewer marker are then set.

 @param baseEnvironment - base environment to copy and filter

 @returns environment for the reviewer process

 @example
 ```ts
 reviewerEnvironment(process.env);
 ```
 */
export function reviewerEnvironment(baseEnvironment: NodeJS.ProcessEnv,): NodeJS.ProcessEnv {
  /**
   Filtered copy of the base environment.
   */
  const environment: NodeJS.ProcessEnv = {};
  for (const [name, value,] of Object.entries(baseEnvironment,)) {
    if (value === undefined)
      continue;
    if (name.startsWith(INHERITED_CLAUDE_VARIABLE_PREFIX,))
      continue;
    environment[name] = value;
  }
  environment[REVIEWER_DISABLE_ADVISOR_VARIABLE] = REVIEWER_DISABLE_ADVISOR_VALUE;
  environment[ADVISOR_REVIEWER_MARKER_VARIABLE] = ADVISOR_REVIEWER_MARKER_VALUE;
  return environment;
}

//endregion Public API
