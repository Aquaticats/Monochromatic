// control socket helper for inspect-bundle.
import { createConnection } from 'node:net';

/**
 Build a control-socket caller for one socket path.

 @param socket - The compositor control socket path.

 @returns A function sending one control line and returning its reply.

 @internal
 */
export function createControl(socket: string): (line: string) => Promise<string> {
/**
 The control value.
 
 @param line - The line argument.
 
 @returns The control result.
 */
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
      const reply = { text: '' };
      connection.on(
        'error',
        reject
      );
  // A compositor that is going away may close the connection without a reply; that must not hang the check.
      connection.on(
        'close',
        function valueCallback() {  reject(new Error(`the compositor closed the control connection without replying to ${  line}`)); }
      );
      connection.on(
        'data',
        function chunkCallback(chunk) {
          reply.text += chunk.toString();
          if (reply.text.includes('\n')) {
            connection.end();
            _resolve(reply.text.trim());
          }
        }
      );
      connection.write(`${line  }\n`);
      return promise;
  };
}
