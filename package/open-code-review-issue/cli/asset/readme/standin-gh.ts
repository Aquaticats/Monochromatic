#!/usr/bin/env node
/**
 Stand-in GitHub CLI for the README recordings: answers only the requests the
 scenarios make, with invented issue data.

 @module
 */

import process from 'node:process';

/**
 Lowest HTTP status that is an error.
 */
const HTTP_BAD_REQUEST = 400;

/**
 Host process values used without property chains.
 */
const {
  argv,
  stdout,
} = process;

/**
 Arguments after the executable and script paths.
 */
const args: readonly string[] = argv.slice(2,);

/**
 Index of the `--method` option in an API call.
 */
const methodIndex = args.indexOf('--method',);

/**
 Position of the endpoint in the arguments of an API call.
 */
const ENDPOINT_ARGUMENT_INDEX = 4;

/**
 Writes one included HTTP response and fails on an error status.

 @param status - HTTP status code of the stand-in answer

 @param body - JSON body text of the answer
 */
function respond({
  status,
  body,
}: {
  readonly status: number;
  readonly body: string;
},): void {
  stdout.write(
    `HTTP/2.0 ${String(status)} Stand-in\nContent-Type: application/json\n\n${body}`,
  );
  if (status >= HTTP_BAD_REQUEST)
    process.exitCode = 1;
}

if (args[0] === '--version') {
  stdout.write('gh version 2.97.0 (stand-in)\n',);
}
else {
  /**
   HTTP method named by the API call.
   */
  const method = methodIndex === (-1) ? undefined : args[methodIndex + 1];
  /**
   Endpoint path named by the API call at the fixed argument position.
   */
  const endpoint = args.at(ENDPOINT_ARGUMENT_INDEX,);
  if (endpoint === undefined) {
    respond({
      status: 404,
      body: '{"message":"Unexpected stand-in call"}',
    },);
  }
  else if (endpoint.endsWith('/labels/needs-triage',)) {
    respond({
      status: 404,
      body: '{"message":"Not Found"}',
    },);
  }
  else if ((method === 'GET') && endpoint.includes('/issues?',)) {
    respond({
      status: 200,
      body: '[]',
    },);
  }
  else if ((method === 'POST') && endpoint.endsWith('/issues',)) {
    respond({
      status: 201,
      body: '{"number":1,"html_url":"https://github.com/example/review-demo/issues/1"}',
    },);
  }
  else {
    respond({
      status: 404,
      body: '{"message":"Unexpected stand-in endpoint"}',
    },);
  }
}
