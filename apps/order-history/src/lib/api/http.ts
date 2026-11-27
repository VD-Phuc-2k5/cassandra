/**
 * HttpClient: nơi DUY NHẤT gọi `fetch`.
 * Gom các việc lặp lại ở mọi request: gắn token, serialize JSON, đọc lỗi `ErrorBody`,
 * xử lý token hết hạn. Phụ thuộc (token, fetch) được truyền vào => kiểm thử được không cần mạng.
 */
import type { ErrorBody } from './types';

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;

  constructor(status: number, code: string, message: string) {
    super(message);
    this.name = 'ApiError';
    this.status = status;
    this.code = code;
  }
}

export type QueryValue = string | number | boolean | null | undefined;
export type QueryParams = Record<string, QueryValue>;

/** `{ a: 1, b: undefined, c: '' }` => `?a=1` (bỏ giá trị rỗng). */
export function buildQuery(params?: QueryParams): string {
  if (!params) return '';
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== '') {
      search.set(key, String(value));
    }
  }
  const query = search.toString();
  return query ? `?${query}` : '';
}

export interface HttpClientOptions {
  /** Lấy token hiện tại (null nếu chưa đăng nhập). */
  getToken: () => string | null;
  /** Gọi khi server từ chối token đã gửi (401) — thường là xóa phiên. */
  onUnauthorized?: () => void;
  baseUrl?: string;
  fetchFn?: typeof fetch;
}

interface RequestOptions {
  query?: QueryParams;
  json?: unknown;
  form?: FormData;
}

export class HttpClient {
  private readonly options: HttpClientOptions;

  constructor(options: HttpClientOptions) {
    this.options = options;
  }

  get<T>(path: string, query?: QueryParams): Promise<T> {
    return this.json<T>('GET', path, { query });
  }

  post<T>(path: string, body?: unknown): Promise<T> {
    return this.json<T>('POST', path, { json: body });
  }

  put<T>(path: string, body: unknown): Promise<T> {
    return this.json<T>('PUT', path, { json: body });
  }

  patch<T>(path: string, body: unknown): Promise<T> {
    return this.json<T>('PATCH', path, { json: body });
  }

  delete(path: string): Promise<void> {
    return this.json<void>('DELETE', path, {});
  }

  upload<T>(path: string, form: FormData): Promise<T> {
    return this.json<T>('POST', path, { form });
  }

  async blob(path: string, query?: QueryParams): Promise<Blob> {
    const res = await this.send('GET', path, { query });
    return res.blob();
  }

  private async json<T>(
    method: string,
    path: string,
    options: RequestOptions,
  ): Promise<T> {
    const res = await this.send(method, path, options);
    if (res.status === 204) return undefined as T;
    return (await res.json()) as T;
  }

  private async send(
    method: string,
    path: string,
    { query, json, form }: RequestOptions,
  ): Promise<Response> {
    const {
      getToken,
      onUnauthorized,
      baseUrl = '',
      fetchFn = fetch,
    } = this.options;
    const token = getToken();
    const headers: Record<string, string> = {};
    if (token) headers.Authorization = `Bearer ${token}`;
    if (json !== undefined) headers['Content-Type'] = 'application/json';

    const res = await fetchFn(`${baseUrl}${path}${buildQuery(query)}`, {
      method,
      headers,
      body: form ?? (json === undefined ? undefined : JSON.stringify(json)),
      cache: 'no-store',
    });

    if (res.ok) return res;
    // Chỉ coi là "phiên hết hạn" khi đã gửi token mà bị từ chối (đăng nhập sai mật khẩu thì không).
    if (res.status === 401 && token) onUnauthorized?.();
    throw await toApiError(res);
  }
}

async function toApiError(res: Response): Promise<ApiError> {
  const fallback = res.statusText || 'Lỗi không xác định';
  try {
    const body = (await res.json()) as Partial<ErrorBody>;
    return new ApiError(
      res.status,
      body.error?.code ?? `HTTP_${res.status}`,
      body.error?.message ?? fallback,
    );
  } catch {
    return new ApiError(res.status, `HTTP_${res.status}`, fallback);
  }
}

/** Thông điệp hiển thị cho người dùng từ một lỗi bất kỳ. */
export function errorMessage(error: unknown): string {
  if (error instanceof Error) return error.message;
  return String(error);
}
