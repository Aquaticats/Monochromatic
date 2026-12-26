/**
 The target one `--internal-iap-tunnel` command was asked for.

 @module
 */

/**
 What the tunnel command was asked for.
 */
export type IapTunnelProcessRequest = {
  /**
   Instance name.
   */
  readonly instance: string;
  /**
   Port on the machine.
   */
  readonly port: number;
  /**
   Project id.
   */
  readonly project: string;
  /**
   Zone name.
   */
  readonly zone: string;
};
