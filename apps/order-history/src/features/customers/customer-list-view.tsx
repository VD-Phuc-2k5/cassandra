'use client';

import { useCallback, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import {
  Button,
  CqlHint,
  EmptyRow,
  Feedback,
  Field,
  Input,
  PageHeader,
  Pager,
  Panel,
  Table,
  Td,
  Th,
  Toolbar,
} from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { useCursorPager } from '@/hooks/use-cursor-pager';
import { api } from '@/lib/api';
import { CQL } from '@/lib/cql';
import { formatDateTime } from '@/lib/format';
import { isUuid, looksLikeEmail } from '@/lib/validation';
import { CustomerForm } from './customer-form';

const PAGE_SIZE = 15;

export function CustomerListView() {
  const router = useRouter();
  const [creating, setCreating] = useState(false);
  const fetchPage = useCallback(
    (token: string | null) => api.customers.list(PAGE_SIZE, token),
    [],
  );
  const pager = useCursorPager(fetchPage);

  return (
    <>
      <PageHeader
        title="Khách hàng"
        description="Tra cứu theo mã hoặc email; danh sách duyệt theo trang"
        actions={
          <Button onClick={() => setCreating((v) => !v)}>
            {creating ? 'Đóng' : '+ Thêm khách hàng'}
          </Button>
        }
      />

      {creating && (
        <Panel title="Thêm khách hàng">
          <CqlHint>{CQL.customerCreate}</CqlHint>
          <CustomerForm
            submitLabel="Tạo khách hàng"
            onCancel={() => setCreating(false)}
            onSubmit={async (input) => {
              const created = await api.customers.create(input);
              router.push(`/customers/${created.customer_id}`);
            }}
          />
        </Panel>
      )}

      <Panel>
        <CustomerLookup onFound={(id) => router.push(`/customers/${id}`)} />
        <Feedback error={pager.error} />
        <CqlHint>{CQL.customerList(PAGE_SIZE)}</CqlHint>
        <Table>
          <thead>
            <tr>
              <Th>Họ tên</Th>
              <Th>Email</Th>
              <Th>Điện thoại</Th>
              <Th>Thành phố</Th>
              <Th>Ngày tạo</Th>
            </tr>
          </thead>
          <tbody>
            {pager.items.map((c) => (
              <tr key={c.customer_id} className="hover:bg-brand-50">
                <Td>
                  <Link
                    className="text-brand-600 hover:underline"
                    href={`/customers/${c.customer_id}`}
                  >
                    {c.full_name}
                  </Link>
                </Td>
                <Td>{c.email}</Td>
                <Td>{c.phone}</Td>
                <Td>{c.city}</Td>
                <Td>{formatDateTime(c.created_at)}</Td>
              </tr>
            ))}
            {!pager.loading && pager.items.length === 0 && (
              <EmptyRow colSpan={5}>Không có dữ liệu</EmptyRow>
            )}
          </tbody>
        </Table>
        <Pager
          page={pager.page}
          canPrev={pager.canPrev}
          canNext={pager.canNext}
          onPrev={pager.prev}
          onNext={pager.next}
        />
      </Panel>
    </>
  );
}

/** Tra cứu 1 khách: chứa '@' => customers_by_email; dạng UUID => customers_by_id. */
function CustomerLookup({ onFound }: { onFound: (id: string) => void }) {
  const [value, setValue] = useState('');
  const { busy, error, run } = useAction();

  async function submit(event: React.FormEvent) {
    event.preventDefault();
    const query = value.trim();
    if (!query) return;
    const customer = await run(() => {
      if (looksLikeEmail(query)) return api.customers.findByEmail(query);
      if (isUuid(query)) return api.customers.get(query);
      return Promise.reject(
        new Error('Nhập email hoặc mã khách hàng dạng UUID'),
      );
    });
    if (customer) onFound(customer.customer_id);
  }

  return (
    <>
      <Toolbar onSubmit={submit}>
        <Field label="Mã khách hàng (UUID) hoặc email" className="flex-1">
          <Input
            value={value}
            onChange={(e) => setValue(e.target.value)}
            placeholder="vd: mai.lyg@example.vn"
          />
        </Field>
        <Button type="submit" disabled={busy}>
          Tra cứu
        </Button>
      </Toolbar>
      <Feedback error={error} />
    </>
  );
}
