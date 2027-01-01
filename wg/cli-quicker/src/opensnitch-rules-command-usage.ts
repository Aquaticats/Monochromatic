/**
 Argument names, options and validated shape of the `opensnitch-rules` subcommand.

 @module
 */

/**
 Usage text shown for any argument error.
 */
export const USAGE: string = 'Usage: wg-quicker opensnitch-rules <apply|status|remove|remove-superseded> '
  + '[--rules-directory <dir>] [--repository-root <dir>]... [--data-home <dir>] [--cargo-home <dir>] '
  + '[--rustup-home <dir>] [--backup-directory <dir>] [--dry-run]\n'
  + '       wg-quicker opensnitch-rules answer [--rules-directory <dir>] [--port <port>] [--host <name>] '
  + '[--address <ip>] [--protocol <tcp|udp|udplite|sctp|icmp>] <program>... '
  + '[--command-line <command>]...';

/**
 Options the subcommand accepts.
 */
export const OPENSNITCH_RULES_OPTIONS = {
  'rules-directory': { type: 'string', },
  'repository-root': {
    type: 'string',
    multiple: true,
  },
  'data-home': { type: 'string', },
  'cargo-home': { type: 'string', },
  'rustup-home': { type: 'string', },
  'backup-directory': { type: 'string', },
  'dry-run': { type: 'boolean', },
  'command-line': {
    type: 'string',
    multiple: true,
  },
  'port': { type: 'string', },
  'host': { type: 'string', },
  'address': { type: 'string', },
  'protocol': { type: 'string', },
} as const;

/**
 Argument-parser configuration whose result type the subcommand reads.
 */
export type OpenSnitchRulesParseConfig = {
  readonly args: string[];
  readonly allowPositionals: true;
  readonly options: typeof OPENSNITCH_RULES_OPTIONS;
};

/**
 Actions the subcommand accepts.
 */
export type RulesAction = 'apply' | 'status' | 'remove' | 'remove-superseded' | 'answer';

/**
 Validated command line.
 */
export type OpenSnitchRulesArgs = {
  /**
   What to do with the daemon rules.
   */
  readonly action: RulesAction;

  /**
   Daemon rules directory,
   defaulting to the daemon config's `Rules.Path`.
   */
  readonly rulesDirectory?: string;

  /**
   Main checkout roots whose `.cache` holds exposure links;
   empty means the checkout containing this bundle.
   */
  readonly repositoryRoots: readonly string[];

  /**
   XDG data home when not `<home>/.local/share`.
   */
  readonly dataHome?: string;

  /**
   Cargo home when not `<home>/.cargo`.
   */
  readonly cargoHome?: string;

  /**
   Rustup home when not `<home>/.rustup`.
   */
  readonly rustupHome?: string;

  /**
   Directory receiving copies of removed rules.
   */
  readonly backupDirectory?: string;

  /**
   Whether to list without changing anything.
   */
  readonly dryRun: boolean;

  /**
   Program names or paths to answer,
   empty for actions other than `answer`.
   */
  readonly programs: readonly string[];

  /**
   Command lines to answer,
   empty for actions other than `answer`.
   */
  readonly commandLines: readonly string[];

  /**
   Destination port of the question.
   */
  readonly port?: number;

  /**
   Destination host name of the question,
   never resolved by this command.
   */
  readonly host?: string;

  /**
   Canonical destination IP address of the question.
   */
  readonly address?: string;

  /**
   Protocol family of the question: `tcp`, `udp`, `udplite`, `sctp`, or `icmp`.
   */
  readonly protocol?: string;
};
