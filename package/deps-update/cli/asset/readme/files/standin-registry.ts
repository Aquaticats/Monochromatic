/**
 Stand-in registry for the README recordings: serves only the packument the
 diagnosis asks for, with sample publish times.

 @module
 */

import {
  createServer,
} from 'node:http';

/**
 HTTP status for the stand-in packument answer.
 */
const HTTP_OK_STATUS = 200;

/**
 Loopback port the stand-in registry listens on.
 */
const REGISTRY_PORT = 8_123;

/**
 Loopback address the stand-in registry binds.
 */
const REGISTRY_HOST = '127.0.0.1';

/**
 Sample packument the diagnosis reads publish times from.
 */
const PACKUMENT = {
  name: '@invented/rocket',
  description: 'stand-in packument for the recording',
  time: {
    '1.3.0': '2026-10-04T08:15:00.000Z',
    '1.4.0': '2026-10-05T08:15:00.000Z',
  },
};

/**
 Server answering every packument request with the sample answer.
 */
const server = createServer(function answerPackument(
  _request,
  response,
) {
  response.writeHead(
    HTTP_OK_STATUS,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify(PACKUMENT,),);
},);
server.listen(
  REGISTRY_PORT,
  REGISTRY_HOST,
);
