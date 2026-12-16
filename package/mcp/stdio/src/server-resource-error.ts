// Error class for a resource URI the provider does not serve.
// Thrown by a ResourceProvider read and converted to a JSON-RPC invalid-params response.

//region Resource not found: the URI asked for is not one the provider serves

/**
 Thrown by a resource provider's `read` when it serves no resource under the requested URI.
 Distinguishes a client's bad URI from a server-side read failure, which the dispatcher
 reports as an internal error instead of blaming the request parameters.

 @example
 ```ts
 throw new ResourceNotFoundError('search-fetch://response/1');
 ```
 */
export class ResourceNotFoundError extends Error {
  /**
   URI the provider has no resource for, echoed to help the client correct its request.
   */
  readonly uri: string;

  /**
   Builds the error naming the URI that has no resource.

   @param uri - resource URI the provider does not serve
   */
  constructor(uri: string,) {
    super(`Resource not readable: ${uri}`,);
    this.name = 'ResourceNotFoundError';
    this.uri = uri;
  }
}

//endregion
