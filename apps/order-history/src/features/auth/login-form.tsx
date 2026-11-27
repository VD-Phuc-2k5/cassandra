'use client';

import { useEffect, useState } from 'react';
import { useRouter } from 'next/navigation';
import { Button, Feedback, Field, Input } from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { useSession } from '@/hooks/use-session';
import { api } from '@/lib/api';
import { sessionStore } from '@/lib/session';

export function LoginForm() {
  const router = useRouter();
  const session = useSession();
  const { busy, error, run } = useAction();
  const [username, setUsername] = useState('admin');
  const [password, setPassword] = useState('');

  // Đã đăng nhập (hoặc vừa đăng nhập xong) => về trang chủ.
  useEffect(() => {
    if (session) router.replace('/');
  }, [session, router]);

  async function submit(event: React.FormEvent) {
    event.preventDefault();
    const res = await run(() => api.system.login(username, password));
    if (res) sessionStore.save(res);
  }

  return (
    <div className="grid min-h-screen place-items-center bg-gradient-to-br from-sidebar to-brand-600 p-4">
      <form
        onSubmit={submit}
        className="w-full max-w-sm rounded-xl bg-white p-7 shadow-2xl"
      >
        <h1>Đăng nhập</h1>
        <p className="text-slate-500">
          Hệ thống quản lý lịch sử đơn hàng (Apache Cassandra)
        </p>
        <div className="mt-4 grid gap-3">
          <Field label="Tên đăng nhập">
            <Input
              value={username}
              onChange={(e) => setUsername(e.target.value)}
              autoComplete="username"
              required
            />
          </Field>
          <Field label="Mật khẩu">
            <Input
              type="password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              autoComplete="current-password"
              required
            />
          </Field>
          <Feedback error={error} />
          <Button type="submit" disabled={busy}>
            {busy ? 'Đang kiểm tra…' : 'Đăng nhập'}
          </Button>
        </div>
      </form>
    </div>
  );
}
