'use client';

import { useCallback, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import {
  Button,
  ButtonLink,
  Feedback,
  KeyValueList,
  Loading,
  PageHeader,
  Panel,
} from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { useAsync } from '@/hooks/use-async';
import { api, type Customer } from '@/lib/api';
import { formatDateTime, orDash } from '@/lib/format';
import { CustomerForm } from './customer-form';
import { CustomerOrders } from './customer-orders';

export function CustomerDetailView({ customerId }: { customerId: string }) {
  const router = useRouter();
  const loader = useCallback(() => api.customers.get(customerId), [customerId]);
  const { data: customer, error, setData } = useAsync(loader);
  const [editing, setEditing] = useState(false);
  const remove = useAction();

  if (!customer) return error ? <Feedback error={error} /> : <Loading />;

  async function handleDelete(c: Customer) {
    if (!window.confirm(`Xóa khách hàng ${c.full_name}?`)) return;
    const done = await remove.run(() =>
      api.customers.remove(c.customer_id).then(() => true),
    );
    if (done) router.push('/customers');
  }

  return (
    <>
      <PageHeader
        breadcrumb={
          <Link className="text-brand-600" href="/customers">
            Khách hàng /
          </Link>
        }
        title={customer.full_name}
        description={
          <span className="font-mono text-xs">{customer.customer_id}</span>
        }
        actions={
          <>
            <ButtonLink href={`/customers/${customer.customer_id}/new-order`}>
              + Tạo đơn hàng
            </ButtonLink>
            <Button variant="ghost" onClick={() => setEditing((v) => !v)}>
              {editing ? 'Đóng' : 'Sửa'}
            </Button>
            <Button
              variant="danger"
              disabled={remove.busy}
              onClick={() => handleDelete(customer)}
            >
              Xóa
            </Button>
          </>
        }
      />
      <Feedback error={remove.error} />

      <Panel>
        {editing ? (
          <CustomerForm
            initial={customer}
            submitLabel="Lưu thay đổi"
            onCancel={() => setEditing(false)}
            onSubmit={async (input) => {
              setData(await api.customers.update(customer.customer_id, input));
              setEditing(false);
            }}
          />
        ) : (
          <CustomerProfile customer={customer} />
        )}
      </Panel>

      <CustomerOrders customerId={customer.customer_id} />
    </>
  );
}

function CustomerProfile({ customer: c }: { customer: Customer }) {
  const address = [c.address, c.city].filter(Boolean).join(', ');
  return (
    <KeyValueList
      items={[
        ['Email', c.email],
        ['Điện thoại', orDash(c.phone)],
        ['Địa chỉ', orDash(address)],
        ['Ngày tạo', formatDateTime(c.created_at)],
        ['Cập nhật', formatDateTime(c.updated_at)],
      ]}
    />
  );
}
