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
 Milliseconds in one hour.
 */
const HOUR_MS = 3_600_000;

/**
 Age of the sample version that the strict refusal is about,
 below the day that the sample workspace asks for in `minimumReleaseAge`.
 */
const TOO_NEW_AGE_HOURS = 2;

/**
 Age of the sample version before it, which passes that limit.
 */
const OLD_ENOUGH_AGE_HOURS = 72;

/**
 Publish time of a version of the given age, counted from the start of this
 stand-in, so that the sample is as new on every replay as pnpm says it is.

 @param ageHours - age of the version in hours

 @returns publish time as the registry writes it
 */
function publishedHoursAgo(ageHours: number,): string {
  return new Date(Date.now() - (ageHours * HOUR_MS),).toISOString();
}

/**
 Sample packument the diagnosis reads publish times from.
 */
const PACKUMENT = {
  name: '@invented/rocket',
  description: 'stand-in packument for the recording',
  time: {
    '1.3.0': publishedHoursAgo(OLD_ENOUGH_AGE_HOURS,),
    '1.4.0': publishedHoursAgo(TOO_NEW_AGE_HOURS,),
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
