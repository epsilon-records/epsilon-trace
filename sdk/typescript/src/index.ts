/** The API major version this client calls. */
export const API_MAJOR = 'v1';

/** Error codes the API returns. Later 1.x servers may add more. */
export type ApiErrorCode =
  | 'invalid_request'
  | 'unauthorized'
  | 'busy'
  | 'renderer_unavailable'
  | 'timeout';

/** Codes this client adds when it gets no usable API response. */
export type ClientErrorCode =
  | 'connection_failed'
  | 'client_timeout'
  | 'aborted'
  | 'unexpected_response';

export interface RayKitOptions {
  /** Server origin. Defaults to `http://127.0.0.1:8000`. */
  baseUrl?: string;
  /** Needed only if the server was started with `RAYKIT_API_KEY`. */
  apiKey?: string;
  /** Time limit for each attempt in milliseconds. Defaults to 35 000. */
  timeoutMs?: number;
  /** Extra attempts after a busy server, a 429 or a failed connection. Defaults to 2. */
  maxRetries?: number;
  /** Replacement for the global `fetch`. */
  fetch?: typeof globalThis.fetch;
}

export interface RequestOptions {
  signal?: AbortSignal;
}

export interface RenderRequest {
  /** A scene ID from {@link RayKit.scenes}. */
  scene: string;
  /** Integer from 1 through 512. The server defaults to 160. */
  width?: number;
  /** Integer from 1 through 512. The server defaults to 90. */
  height?: number;
}

export interface VersionInfo {
  /** Full API version, such as `1.1.0`. */
  api: string;
  major: 'v1';
  /** Version of the Python package that runs the server. */
  package: string;
}

export class RayKitError extends Error {
  override readonly name = 'RayKitError';
  readonly code: ApiErrorCode | ClientErrorCode | (string & {});
  /** HTTP status, or `undefined` if no response arrived. */
  readonly status: number | undefined;

  constructor(code: string, status?: number, options?: ErrorOptions) {
    super(status === undefined ? code : `${code} (HTTP ${String(status)})`, options);
    this.code = code;
    this.status = status;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

async function toError(response: Response): Promise<RayKitError> {
  const text = await response.text();
  let body: unknown;
  try {
    body = JSON.parse(text);
  } catch {
    // Not JSON, so not from the API.
  }
  const code =
    isRecord(body) && typeof body.error === 'string' ? body.error : 'unexpected_response';
  return new RayKitError(code, response.status);
}

/** Read `Retry-After`, which holds seconds or an HTTP date. */
function retryAfter(response: Response): number {
  const value = response.headers.get('retry-after') ?? '';
  return /^\d+$/.test(value) ? Number(value) * 1000 : Date.parse(value) - Date.now();
}

function pause(ms: number, signal: AbortSignal | undefined): Promise<void> {
  return new Promise((resolve, reject) => {
    const stop = () => {
      clearTimeout(timer);
      reject(new RayKitError('aborted', undefined, { cause: signal?.reason }));
    };
    const timer = setTimeout(() => {
      signal?.removeEventListener('abort', stop);
      resolve();
    }, ms);
    if (signal?.aborted) stop();
    else signal?.addEventListener('abort', stop, { once: true });
  });
}

/** Client for a RayKit server started with `raykit-api`. */
export class RayKit {
  readonly #base: string;
  readonly #key: string | undefined;
  readonly #timeoutMs: number;
  readonly #maxRetries: number;
  readonly #fetch: typeof globalThis.fetch;

  constructor(options: RayKitOptions = {}) {
    const base = new URL(options.baseUrl ?? 'http://127.0.0.1:8000');
    this.#base = base.href.replace(/\/+$/, '');
    this.#key = options.apiKey;
    this.#timeoutMs = options.timeoutMs ?? 35_000;
    this.#maxRetries = options.maxRetries ?? 2;
    this.#fetch = options.fetch ?? ((input, init) => globalThis.fetch(input, init));
  }

  /** List every scene ID. The API returns them all at once, without pages. */
  async scenes(options?: RequestOptions): Promise<string[]> {
    return this.#send('/scenes', undefined, options, async (response) => {
      const body: unknown = await response.json();
      if (Array.isArray(body) && body.every((id) => typeof id === 'string')) return body;
      throw new RayKitError('unexpected_response', response.status);
    });
  }

  /** Render a scene and return JPEG bytes. */
  async render(request: RenderRequest, options?: RequestOptions): Promise<Uint8Array> {
    return this.#send('/render', request, options, async (response) => {
      if (response.headers.get('content-type')?.split(';')[0] !== 'image/jpeg') {
        // An unread body would hold the connection open.
        await response.body?.cancel().catch(() => undefined);
        throw new RayKitError('unexpected_response', response.status);
      }
      return new Uint8Array(await response.arrayBuffer());
    });
  }

  /** Report the server's API and package versions. */
  async version(options?: RequestOptions): Promise<VersionInfo> {
    return this.#send('/version', undefined, options, async (response) => {
      const body: unknown = await response.json();
      if (
        isRecord(body) &&
        typeof body.api === 'string' &&
        body.major === API_MAJOR &&
        typeof body.package === 'string'
      ) {
        return { api: body.api, major: body.major, package: body.package };
      }
      throw new RayKitError('unexpected_response', response.status);
    });
  }

  async #send<T>(
    path: string,
    body: object | undefined,
    options: RequestOptions | undefined,
    read: (response: Response) => Promise<T>,
  ): Promise<T> {
    const signal = options?.signal;
    // Retries must send the original request, even if the caller changes the object.
    let payload: string | undefined;
    try {
      payload = body && JSON.stringify(body);
    } catch (cause) {
      throw new RayKitError('invalid_request', undefined, { cause });
    }
    for (let attempt = 0; ; attempt += 1) {
      let error: RayKitError;
      let status: number | undefined;
      let wait = 250 * 2 ** attempt;
      try {
        const response = await this.#attempt(path, payload, signal);
        status = response.status;
        if (response.ok) return await read(response);
        error = await toError(response);
        const asked = retryAfter(response);
        if (asked > 0) wait = Math.min(asked, 30_000);
      } catch (cause) {
        error = this.#wrap(cause, signal, status);
      }
      // Every endpoint is free of side effects, so a repeat needs no idempotency key.
      const retry =
        error.code === 'busy' || error.code === 'connection_failed' || error.status === 429;
      if (!retry || attempt >= this.#maxRetries) throw error;
      await pause(wait, signal);
    }
  }

  #attempt(path: string, body: string | undefined, signal: AbortSignal | undefined) {
    const headers: Record<string, string> = {};
    if (body) headers['Content-Type'] = 'application/json';
    if (this.#key) headers.Authorization = `Bearer ${this.#key}`;
    const limit = AbortSignal.timeout(this.#timeoutMs);
    return this.#fetch(`${this.#base}/${API_MAJOR}${path}`, {
      method: body ? 'POST' : 'GET',
      headers,
      ...(body && { body }),
      redirect: 'error',
      signal: signal ? AbortSignal.any([signal, limit]) : limit,
    });
  }

  #wrap(cause: unknown, signal: AbortSignal | undefined, status: number | undefined): RayKitError {
    if (cause instanceof RayKitError) return cause;
    if (signal?.aborted) return new RayKitError('aborted', status, { cause });
    if (cause instanceof DOMException && cause.name === 'TimeoutError') {
      return new RayKitError('client_timeout', status, { cause });
    }
    if (cause instanceof SyntaxError) {
      return new RayKitError('unexpected_response', status, { cause });
    }
    return new RayKitError('connection_failed', status, { cause });
  }
}
