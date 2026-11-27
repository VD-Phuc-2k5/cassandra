/**
 * @jest-environment node
 */
// Môi trường node có sẵn `Response` chuẩn (fetch API) để giả lập server.
import { ApiError, buildQuery, HttpClient } from './http';

const jsonResponse = (status: number, body: unknown) =>
  new Response(body === undefined ? null : JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });

function client(response: Response, token: string | null = 'tkn') {
  const fetchFn = jest.fn().mockResolvedValue(response);
  const onUnauthorized = jest.fn();
  const http = new HttpClient({
    getToken: () => token,
    onUnauthorized,
    fetchFn,
  });
  return { http, fetchFn, onUnauthorized };
}

describe('buildQuery', () => {
  it('bỏ giá trị rỗng và mã hóa tham số', () => {
    expect(buildQuery({ a: 1, b: undefined, c: '', d: null, e: 'x y' })).toBe(
      '?a=1&e=x+y',
    );
    expect(buildQuery({})).toBe('');
    expect(buildQuery()).toBe('');
  });
});

describe('HttpClient', () => {
  it('gắn token, gửi JSON và đọc kết quả', async () => {
    const { http, fetchFn } = client(jsonResponse(200, { ok: true }));
    await expect(http.post('/api/x', { a: 1 })).resolves.toEqual({ ok: true });

    const [url, init] = fetchFn.mock.calls[0];
    expect(url).toBe('/api/x');
    expect(init.method).toBe('POST');
    expect(init.headers).toEqual({
      Authorization: 'Bearer tkn',
      'Content-Type': 'application/json',
    });
    expect(init.body).toBe('{"a":1}');
  });

  it('trả undefined với 204 No Content', async () => {
    const { http } = client(new Response(null, { status: 204 }));
    await expect(http.delete('/api/x')).resolves.toBeUndefined();
  });

  it('đổi ErrorBody của backend thành ApiError', async () => {
    const body = {
      error: { code: 'CONFLICT', message: 'Email đã được sử dụng' },
    };
    const { http } = client(jsonResponse(409, body));
    const error = await http.get('/api/x').catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({
      status: 409,
      code: 'CONFLICT',
      message: 'Email đã được sử dụng',
    });
  });

  it('vẫn báo lỗi khi body không phải JSON', async () => {
    const { http } = client(
      new Response('Bad Gateway', { status: 502, statusText: 'Bad Gateway' }),
    );
    await expect(http.get('/api/x')).rejects.toMatchObject({
      code: 'HTTP_502',
    });
  });

  it('gọi onUnauthorized khi token bị từ chối', async () => {
    const { http, onUnauthorized } = client(jsonResponse(401, {}));
    await expect(http.get('/api/x')).rejects.toBeInstanceOf(ApiError);
    expect(onUnauthorized).toHaveBeenCalledTimes(1);
  });

  it('không xóa phiên khi đăng nhập sai (chưa có token)', async () => {
    const { http, onUnauthorized, fetchFn } = client(
      jsonResponse(401, {}),
      null,
    );
    await expect(http.post('/api/auth/login', {})).rejects.toBeInstanceOf(
      ApiError,
    );
    expect(onUnauthorized).not.toHaveBeenCalled();
    expect(fetchFn.mock.calls[0][1].headers.Authorization).toBeUndefined();
  });
});
