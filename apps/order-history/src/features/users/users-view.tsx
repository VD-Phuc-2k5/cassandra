'use client';

import { useCallback, useState } from 'react';
import { useCurrentUser } from '@/components/layout/auth-guard';
import {
  Button,
  CqlHint,
  Feedback,
  Field,
  Input,
  PageHeader,
  Panel,
  Select,
  Table,
  Td,
  Th,
  Toolbar,
} from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { useAsync } from '@/hooks/use-async';
import { api, type CreateUserInput, type Role, type User } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { formatDateTime } from '@/lib/format';

const ROLES: readonly Role[] = ['STAFF', 'ADMIN'];
const EMPTY: CreateUserInput = {
  username: '',
  full_name: '',
  role: 'STAFF',
  password: '',
};

export function UsersView() {
  const me = useCurrentUser();
  const loader = useCallback(() => api.users.list(), []);
  const users = useAsync(loader);
  const action = useAction();

  /** Chạy thao tác ghi rồi tải lại danh sách. */
  async function act(
    write: () => Promise<unknown>,
    message: string,
  ): Promise<boolean> {
    const done = await action.run(() => write().then(() => true), message);
    if (done) users.reload();
    return done === true;
  }

  return (
    <>
      <PageHeader
        title="Người dùng"
        description="Vai trò ADMIN / STAFF, khóa / mở khóa, đặt lại mật khẩu"
      />
      <Feedback error={users.error ?? action.error} success={action.success} />

      <Panel title="Thêm người dùng">
        <CreateUserForm
          busy={action.busy}
          onCreate={(input) =>
            act(() => api.users.create(input), `Đã tạo ${input.username}`)
          }
        />
        <CqlHint>{CQL.userCreate}</CqlHint>
      </Panel>

      <Panel>
        <Table>
          <thead>
            <tr>
              <Th>Tên đăng nhập</Th>
              <Th>Họ tên</Th>
              <Th>Vai trò</Th>
              <Th>Trạng thái</Th>
              <Th>Cập nhật</Th>
              <Th>Thao tác</Th>
            </tr>
          </thead>
          <tbody>
            {(users.data ?? []).map((u) => (
              <UserRow
                key={u.username}
                user={u}
                isSelf={u.username === me.username}
                busy={action.busy}
                act={act}
              />
            ))}
          </tbody>
        </Table>
      </Panel>
    </>
  );
}

function CreateUserForm({
  busy,
  onCreate,
}: {
  busy: boolean;
  onCreate: (input: CreateUserInput) => Promise<boolean>;
}) {
  const [form, setForm] = useState<CreateUserInput>(EMPTY);
  const patch = (p: Partial<CreateUserInput>) =>
    setForm((f) => ({ ...f, ...p }));

  return (
    <Toolbar
      onSubmit={async (e) => {
        e.preventDefault();
        if (await onCreate(form)) setForm(EMPTY);
      }}
    >
      <Field label="Tên đăng nhập">
        <Input
          value={form.username}
          onChange={(e) => patch({ username: e.target.value })}
          required
        />
      </Field>
      <Field label="Họ tên">
        <Input
          value={form.full_name}
          onChange={(e) => patch({ full_name: e.target.value })}
          required
        />
      </Field>
      <Field label="Vai trò">
        <Select
          value={form.role}
          onChange={(e) => patch({ role: e.target.value as Role })}
        >
          {ROLES.map((r) => (
            <option key={r} value={r}>
              {r}
            </option>
          ))}
        </Select>
      </Field>
      <Field label="Mật khẩu">
        <Input
          type="password"
          autoComplete="new-password"
          value={form.password}
          onChange={(e) => patch({ password: e.target.value })}
          required
        />
      </Field>
      <Button type="submit" disabled={busy}>
        Tạo
      </Button>
    </Toolbar>
  );
}

function UserRow({
  user: u,
  isSelf,
  busy,
  act,
}: {
  user: User;
  isSelf: boolean;
  busy: boolean;
  act: (write: () => Promise<unknown>, message: string) => Promise<boolean>;
}) {
  const toggleActive = () =>
    act(
      () => api.users.update(u.username, { active: !u.active }),
      u.active ? `Đã khóa ${u.username}` : `Đã mở khóa ${u.username}`,
    );

  const resetPassword = () => {
    const password = window.prompt(
      `Mật khẩu mới cho ${u.username} (≥ 6 ký tự)`,
    );
    if (password)
      void act(
        () => api.users.update(u.username, { password }),
        'Đã đặt lại mật khẩu',
      );
  };

  const remove = () => {
    if (window.confirm(`Xóa ${u.username}?`)) {
      void act(() => api.users.remove(u.username), `Đã xóa ${u.username}`);
    }
  };

  return (
    <tr>
      <Td mono>{u.username}</Td>
      <Td>{u.full_name}</Td>
      <Td>{u.role}</Td>
      <Td>
        {u.active ? 'Hoạt động' : <span className="text-red-700">Đã khóa</span>}
      </Td>
      <Td>{formatDateTime(u.updated_at)}</Td>
      <Td>
        {/* Backend chặn tự khóa / tự xóa; giao diện tắt sẵn các nút đó. */}
        <div className="flex flex-wrap gap-1.5">
          <Button
            variant="ghost"
            size="sm"
            disabled={busy || isSelf}
            onClick={toggleActive}
          >
            {u.active ? 'Khóa' : 'Mở khóa'}
          </Button>
          <Button
            variant="ghost"
            size="sm"
            disabled={busy}
            onClick={resetPassword}
          >
            Đặt lại MK
          </Button>
          <Button
            variant="danger"
            size="sm"
            disabled={busy || isSelf}
            onClick={remove}
          >
            Xóa
          </Button>
        </div>
      </Td>
    </tr>
  );
}
