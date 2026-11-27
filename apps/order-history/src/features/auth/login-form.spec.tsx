import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { sessionStore } from '@/lib/session';
import { LoginForm } from './login-form';

const replace = jest.fn();
jest.mock('next/navigation', () => ({ useRouter: () => ({ replace }) }));

/** jsdom không có `Response` — chỉ cần các trường mà HttpClient đọc. */
const respond = (status: number, body: unknown) =>
  Promise.resolve({
    ok: status >= 200 && status < 300,
    status,
    statusText: '',
    json: async () => body,
  } as Response);

describe('LoginForm', () => {
  const fetchMock = jest.fn();

  beforeEach(() => {
    window.localStorage.clear();
    sessionStore.clear();
    replace.mockReset();
    fetchMock.mockReset();
    global.fetch = fetchMock;
  });

  function submit(password: string) {
    fireEvent.change(screen.getByLabelText('Mật khẩu'), {
      target: { value: password },
    });
    fireEvent.click(screen.getByRole('button', { name: 'Đăng nhập' }));
  }

  it('hiển thị thông báo lỗi của backend khi sai mật khẩu', async () => {
    fetchMock.mockReturnValue(
      respond(401, {
        error: {
          code: 'UNAUTHORIZED',
          message: 'Sai tên đăng nhập hoặc mật khẩu',
        },
      }),
    );
    render(<LoginForm />);
    submit('sai');
    expect((await screen.findByRole('alert')).textContent).toBe(
      'Sai tên đăng nhập hoặc mật khẩu',
    );
    expect(sessionStore.getSnapshot()).toBeNull();
    expect(replace).not.toHaveBeenCalled();
  });

  it('lưu phiên và chuyển về trang chủ khi đăng nhập đúng', async () => {
    fetchMock.mockReturnValue(
      respond(200, {
        token: 'abc',
        user: { user_id: '1', username: 'admin', role: 'ADMIN', active: true },
      }),
    );
    render(<LoginForm />);
    submit('admin123');
    await waitFor(() => expect(replace).toHaveBeenCalledWith('/'));
    expect(sessionStore.token()).toBe('abc');
    const [url, init] = fetchMock.mock.calls[0];
    expect(url).toBe('/api/auth/login');
    expect(JSON.parse(init.body)).toEqual({
      username: 'admin',
      password: 'admin123',
    });
  });
});
