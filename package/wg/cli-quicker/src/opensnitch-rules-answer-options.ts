/**
 Validation of the destination, protocol and host words of an `answer` command.

 @module
 */

import { CliUsageError, } from './errors.ts';
import { parseIpAddress, } from './opensnitch-network-address.ts';
import {
  parseDestinationPort,
  parseDestinationProtocol,
} from './opensnitch-question.ts';

/**
 Validated connection words of one `answer` command.
 */
export type AnswerQuestionOptions = {
  /**
   Destination port when the caller named one.
   */
  readonly port?: number;

  /**
   Destination host name when the caller named one.
   */
  readonly host?: string;

  /**
   Canonical destination address when the caller named one.
   */
  readonly address?: string;

  /**
   Protocol family when the caller named one.
   */
  readonly protocol?: string;
};

/**
 Validates the raw option strings of an `answer` command.

 @param port - Raw `--port` text when the caller gave one.

 @param host - Raw `--host` text when the caller gave one.

 @param address - Raw `--address` text when the caller gave one.

 @param protocol - Raw `--protocol` text when the caller gave one.

 @returns Validated connection words, with absent options omitted.

 @throws {@link CliUsageError} when a value is not a port, protocol or address,
 a host is empty, or ICMP is combined with a port.

 @example
 ```ts
 parseAnswerQuestionOptions({ port: '8443' }); // { port: 8443 }
 ```
 */
export function parseAnswerQuestionOptions(
  {
    port,
    host,
    address,
    protocol,
  }: {
    readonly port?: string;
    readonly host?: string;
    readonly address?: string;
    readonly protocol?: string;
  },
): AnswerQuestionOptions {
  /**
   Validated destination port when given.
   */
  const parsedPort = port === undefined
    ? undefined
    : parseDestinationPort({ text: port, },);
  if ((parsedPort !== undefined) && (!parsedPort.ok))
    throw new CliUsageError(parsedPort.reason,);
  /**
   Validated protocol family when given.
   */
  const parsedProtocol = protocol === undefined
    ? undefined
    : parseDestinationProtocol({ text: protocol, },);
  if ((parsedProtocol !== undefined) && (!parsedProtocol.ok))
    throw new CliUsageError(parsedProtocol.reason,);
  /**
   Validated destination address when given.
   */
  const parsedAddress = address === undefined
    ? undefined
    : parseIpAddress({ text: address, },);
  if ((parsedAddress !== undefined) && (!parsedAddress.ok))
    throw new CliUsageError(`--address must be an IPv4 or IPv6 address: ${parsedAddress.reason}`,);
  if (host === '')
    throw new CliUsageError('--host must not be empty',);
  if ((protocol === 'icmp') && (parsedPort !== undefined))
    throw new CliUsageError('--port cannot be combined with --protocol icmp: an ICMP connection has no port',);
  return {
    ...((parsedPort === undefined) || (!parsedPort.ok) ? {} : { port: parsedPort.port, }),
    ...(host === undefined ? {} : { host, }),
    ...((parsedAddress === undefined) || (!parsedAddress.ok)
      ? {}
      : { address: parsedAddress.address
        .text, }),
    ...(protocol === undefined ? {} : { protocol, }),
  };
}
