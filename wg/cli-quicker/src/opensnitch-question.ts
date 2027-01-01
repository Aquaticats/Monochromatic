/**
 The connection one OpenSnitch question asks about, and the subject fields built from it.

 With no destination words the question is the everyday case:
 TCP to the public documentation address `203.0.113.10` on port 443,
 by the account that asks.
 `--port`, `--host`, `--address` and `--protocol` name the others.
 The command never resolves a host name: `--host` gives `dest.host` and leaves `dest.ip` and
 `dest.network` undecided until `--address` gives the address.

 @module
 */

import { userInfo, } from 'node:os';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  CliUsageError,
  OpenSnitchConfigError
} from './errors.ts';
import {
  type IpAddress,
  IPV4_FAMILY,
  IPV6_FAMILY,
  parseIpAddress,
  parseUnsignedDecimal,
} from './opensnitch-network-address.ts';

/**
 Module logger for question resolution.
 */
const l = tagged({ tag: 'opensnitch-question', },);

/**
 Destination port of the everyday question.
 */
export const DEFAULT_DESTINATION_PORT = 443;

/**
 Protocol of the everyday question.
 */
export const DEFAULT_DESTINATION_PROTOCOL = 'tcp';

/**
 Public documentation address of the everyday question,
 not loopback, private, link-local or another reserved range.
 */
export const DEFAULT_PUBLIC_ADDRESS = '203.0.113.10';

/**
 Highest UDP or TCP port number.
 */
export const MAX_DESTINATION_PORT = 65_535;

/**
 Protocol family names OpenSnitch's `parseDirection` builds a connection string from.
 */
export const PROTOCOL_BASES: readonly string[] = [
  'tcp',
  'udp',
  'udplite',
  'sctp',
  'icmp',
];

/**
 Protocol name whose connections have no port.
 */
const ICMP_PROTOCOL = 'icmp';

/**
 Options that name the connection a question asks about.
 */
export type QuestionOptions = {
  /**
   Destination port when the caller names one.
   */
  readonly port?: number;

  /**
   Host name the caller named,
   compared by `dest.host` and never resolved here.
   */
  readonly host?: string;

  /**
   Canonical IP address the caller named.
   */
  readonly address?: string;

  /**
   Protocol family name the caller named.
   */
  readonly protocol?: string;

  /**
   Account UID for tests; defaults to the account that asks.
   */
  readonly userId?: string;

  /**
   Account name for tests; defaults to the account that asks.
   */
  readonly accountName?: string;
};

/**
 Connection a question asks about.
 */
export type ConnectionQuestion = {
  /**
   Daemon protocol strings possible for the question:
   one when the address family is known, both when not.
   */
  readonly protocols: readonly string[];

  /**
   Protocol family name the caller asked for.
   */
  readonly baseProtocol: string;

  /**
   Destination port the daemon reads,
   zero for ICMP.
   */
  readonly port: number;

  /**
   Host name given to `dest.host` and `dest.host` rules,
   absent when the caller gave only an address.
   */
  readonly host?: string;

  /**
   Destination address,
   absent only when a host was named without an address.
   */
  readonly address?: IpAddress;

  /**
   Decimal UID the daemon compares for `user.id` and `user.name` simple rules.
   */
  readonly userId: string;

  /**
   Account name `user.name` simple rules compare against.
   */
  readonly accountName: string;
};

/**
 Rule subject fields that come from the connection.
 */
export type ConnectionSubjectFields = {
  /**
   Daemon protocol strings possible for the connection.
   */
  readonly protocols: readonly string[];

  /**
   Destination port.
   */
  readonly destPort: number;

  /**
   Destination host text.
   */
  readonly destHost: string;

  /**
   Destination address when known.
   */
  readonly destAddress?: IpAddress;

  /**
   Decimal UID.
   */
  readonly userId: string;

  /**
   Account name.
   */
  readonly accountName: string;
};

/**
 Result of parsing a destination port word.
 */
export type PortParse =
  | {
    /**
     Port is valid.
     */
    readonly ok: true;

    /**
     Numeric port.
     */
    readonly port: number;
  }
    | {
    /**
     Port is invalid.
     */
      readonly ok: false;

    /**
     Why the word is not a port.
     */
      readonly reason: string;
    };

/**
 Parses a `--port` value.

 @param text - Port text.

 @returns Port number, or why the text is not a port.

 @example
 ```ts
 parseDestinationPort({ text: '8443' }); // { ok: true, port: 8443 }
 ```
 */
export function parseDestinationPort({ text, }: { readonly text: string; },): PortParse {
  /**
   Numeric value of the text.
   */
  const value = parseUnsignedDecimal({ text, },);
  if ((value < 0) || (value > MAX_DESTINATION_PORT)) {
    return {
      ok: false,
      reason: `--port must be an integer from 0 to ${String(MAX_DESTINATION_PORT,)}: ${text}`,
    };
  }
  return {
    ok: true,
    port: value,
  };
}

/**
 Result of parsing a protocol family word.
 */
export type ProtocolParse =
  | {
    /**
     Protocol is valid.
     */
    readonly ok: true;
  }
    | {
    /**
     Protocol is invalid.
     */
      readonly ok: false;

    /**
     Why the word is not a protocol.
     */
      readonly reason: string;
    };

/**
 Parses a `--protocol` value.

 @param text - Protocol family name.

 @returns Success, or why the name is not one OpenSnitch builds a connection string from.

 @example
 ```ts
 parseDestinationProtocol({ text: 'udp' }); // { ok: true }
 ```
 */
export function parseDestinationProtocol({ text, }: { readonly text: string; },): ProtocolParse {
  if (!PROTOCOL_BASES.includes(text,)) {
    return {
      ok: false,
      reason: `--protocol must be one of ${PROTOCOL_BASES.join(', ',)}: ${text}`,
    };
  }
  return { ok: true, };
}

/**
 Name of the account running this command,
 the sudo caller's name when sudo started it.

 @returns Account name, or empty text when the system has none.

 @example
 ```ts
 currentAccountName(); // 'user'
 ```
 */
function currentAccountName(): string {
  try {
    /**
     Account name from the system user database.
     */
    const { username, } = userInfo();
    return username;
  }
  catch (error) {
    l.debug(`cannot read account name: ${String(error,)}`,);
    return '';
  }
}

/**
 Account that asks a question.
 */
type QuestionAccount = {
  /**
   Decimal UID.
   */
  readonly userId: string;

  /**
   Account name.
   */
  readonly accountName: string;
};

/**
 Account that asks the question,
 the sudo caller when sudo started this command.

 @returns Decimal UID and account name.

 @example
 ```ts
 currentAccount(); // { userId: '1000', accountName: 'user' }
 ```
 */
function currentAccount(): QuestionAccount {
  /**
   UID sudo recorded for its caller,
   or negative one when this is not a sudo run.
   */
  const sudoUid = parseUnsignedDecimal({
    text: process.env
      .SUDO_UID
      ?? '',
  },);
  if (sudoUid > 0) {
    /**
     Name sudo recorded for its caller.
     */
    const sudoName = process.env
      .SUDO_USER
      ?? '';
    return {
      userId: String(sudoUid,),
      accountName: sudoName !== '' ? sudoName : currentAccountName(),
    };
  }
  /**
   Real UID of this process,
   falling back to the effective UID and then root.
   */
  const uid = process.getuid?.()
    ?? process.geteuid?.()
    ?? 0;
  return {
    userId: String(uid,),
    accountName: currentAccountName(),
  };
}

/**
 Builds the connection question from caller options and defaults.

 @param options - Destination, protocol and test account options.

 @returns Effective question.

 @throws {@link CliUsageError} when an option value is invalid or contradicts another.

 @throws {@link OpenSnitchConfigError} when the built-in default address does not parse.

 @example
 ```ts
 buildConnectionQuestion({ options: { port: 8443 } });
 ```
 */
export function buildConnectionQuestion(
  { options = {}, }: { readonly options?: QuestionOptions; } = {},
): ConnectionQuestion {
  /**
   Protocol family name the caller asked for.
   */
  const baseProtocol = options.protocol ?? DEFAULT_DESTINATION_PROTOCOL;
  /**
   Validation of the protocol family name.
   */
  const protocolParsed = parseDestinationProtocol({ text: baseProtocol, },);
  if (!protocolParsed.ok)
    throw new CliUsageError(protocolParsed.reason,);
  /**
   Requested port before ICMP sets it to zero.
   */
  const requestedPort = options.port ?? DEFAULT_DESTINATION_PORT;
  if ((!Number.isSafeInteger(requestedPort,))
    || (requestedPort < 0)
    || (requestedPort > MAX_DESTINATION_PORT))
    throw new CliUsageError(
      `--port must be an integer from 0 to ${String(MAX_DESTINATION_PORT,)}: ${String(requestedPort,)}`,
    );
  if ((baseProtocol === ICMP_PROTOCOL) && (options.port !== undefined))
    throw new CliUsageError('--port cannot be combined with --protocol icmp: an ICMP connection has no port',);
  if ((options.host !== undefined) && (options.host === ''))
    throw new CliUsageError('--host must not be empty',);
  /**
   Parsed destination address when one is known.
   */
  const addressFields = (function resolveAddress(): { readonly address?: IpAddress; } {
    if (options.address !== undefined) {
      /**
       Parsed caller address.
       */
      const parsed = parseIpAddress({ text: options.address, },);
      if (!parsed.ok)
        throw new CliUsageError(`--address must be an IPv4 or IPv6 address: ${parsed.reason}`,);
      return { address: parsed.address, };
    }
    if (options.host !== undefined)
      return {};
    /**
     Parsed built-in default address.
     */
    const parsedDefault = parseIpAddress({ text: DEFAULT_PUBLIC_ADDRESS, },);
    if (!parsedDefault.ok)
      throw new OpenSnitchConfigError(`Default public address does not parse: ${parsedDefault.reason}`,);
    return { address: parsedDefault.address, };
  })();
  /**
   Account that asks,
   overridden by test options.
   */
  const account = currentAccount();
  /**
   Daemon protocol strings the connection can have:
   `parseDirection` appends `4` or `6` except to IPv4 ICMP,
   and the address family is unknown when the caller named only a host.
   */
  const protocols = (function resolveProtocols(): readonly string[] {
    /**
     Parsed destination address when known.
     */
    const { address, } = addressFields;
    if (address === undefined) {
      if (baseProtocol === ICMP_PROTOCOL) {
        return [
          ICMP_PROTOCOL,
          `${ICMP_PROTOCOL}6`,
        ];
      }
      return [
        `${baseProtocol}4`,
        `${baseProtocol}6`,
      ];
    }
    if (address.family === IPV4_FAMILY) {
      /**
       Protocol string parseDirection builds on IPv4,
       where ICMP has no family suffix.
       */
      const protocol = baseProtocol === ICMP_PROTOCOL ? ICMP_PROTOCOL : `${baseProtocol}4`;
      return [protocol,];
    }
    return [`${baseProtocol}6`,];
  })();
  return {
    baseProtocol,
    protocols,
    port: baseProtocol === ICMP_PROTOCOL ? 0 : requestedPort,
    ...(options.host === undefined ? {} : { host: options.host, }),
    ...(addressFields.address === undefined ? {} : { address: addressFields.address, }),
    userId: options.userId ?? account.userId,
    accountName: options.accountName ?? account.accountName,
  };
}

/**
 Builds the rule subject fields a connection question supplies.

 @param question - Effective connection question.

 @returns Subject fields for the answer walk.

 @example
 ```ts
 connectionSubjectFields({ question: buildConnectionQuestion() });
 ```
 */
export function connectionSubjectFields(
  { question, }: { readonly question: ConnectionQuestion; },
): ConnectionSubjectFields {
  return {
    protocols: question.protocols,
    destPort: question.port,
    destHost: question.host ?? '',
    userId: question.userId,
    accountName: question.accountName,
    ...(question.address === undefined ? {} : { destAddress: question.address, }),
  };
}

/**
 Formats the address part of the question line.

 @param address - Parsed destination address.

 @returns IPv4 text, or bracketed IPv6 text.

 @example
 ```ts
 formatAddressForQuestion({ address }); // '[2001:db8::1]'
 ```
 */
function formatAddressForQuestion({ address, }: { readonly address: IpAddress; },): string {
  return address.family === IPV6_FAMILY ? `[${address.text}]` : address.text;
}

/**
 Formats the first output line that says what connection was asked about.

 @param question - Effective connection question.

 @returns One line describing protocol, destination, port and account.

 @example
 ```ts
 describeQuestion({ question: buildConnectionQuestion() });
 // 'question: tcp to 203.0.113.10:443 as uid 1000'
 ```
 */
export function describeQuestion(
  { question, }: { readonly question: ConnectionQuestion; },
): string {
  /**
   Destination text shown before the port.
   */
  const destination = question.host !== undefined
    ? `${question.host} (${
      question.address === undefined
        ? 'address not resolved'
        : formatAddressForQuestion({ address: question.address, },)
    })`
    : question.address === undefined
      ? 'address not resolved'
      : formatAddressForQuestion({ address: question.address, },);
  /**
   Port suffix,
   empty for ICMP which has no port.
   */
  const portText = question.baseProtocol === ICMP_PROTOCOL ? '' : `:${String(question.port,)}`;
  /**
   Protocol strings joined for display.
   */
  const protocolText = question.protocols
    .join('/',);
  return `question: ${protocolText} to ${destination}${portText} as uid ${question.userId}`;
}
