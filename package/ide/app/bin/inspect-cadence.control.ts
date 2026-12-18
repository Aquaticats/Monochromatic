// control socket helper for inspect-cadence.
import { createConnection } from 'node:net';

/**
 Build a control-socket caller for one socket path.

 @param socket - The compositor control socket path.

 @returns A function sending one control line and returning its reply.

 @internal
 */
export function createControl(socket: string): (line: string) => Promise<string> {
  return function control(line: string): Promise<string> {
    /**
   The control reply promise.
   */
const {
      promise,
      resolve: _resolve,
      reject
    } = Promise.withResolvers<string>();
  /**
   The connection value.
   */
      const connection = createConnection(socket);
  /**
   The reply value.
   */
      let reply = '';
      connection.on(
        'error',
        reject
      );
      connection.on(
        'close',
        function valueCallback() {  reject(new Error(`closed without a reply to ${  line}`)); }
      );
      connection.on(
        'data',
        function chunkCallback(chunk) {
          reply += chunk.toString();
          if (reply.includes('\n')) {
            connection.end();
            _resolve(reply.trim());
          }
        }
      );
      connection.write(`${line  }\n`);
      return promise;
  };
}
