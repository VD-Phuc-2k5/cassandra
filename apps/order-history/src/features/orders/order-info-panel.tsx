'use client';

import { useState } from 'react';
import Link from 'next/link';
import {
  Button,
  Field,
  Input,
  KeyValueList,
  Panel,
  Select,
} from '@/components/ui';
import type { Order, PaymentMethod, UpdateOrderInput } from '@/lib/api';
import { isEditable } from '@/lib/domain/order-status';
import {
  PAYMENT_LABEL,
  PAYMENT_METHODS,
  paymentLabel,
} from '@/lib/domain/payment';
import { formatDateTime, formatVnd, orDash } from '@/lib/format';

interface EditState {
  shipping_address: string;
  note: string;
  payment_method: PaymentMethod;
}

const toEdit = (o: Order): EditState => ({
  shipping_address: o.shipping_address ?? '',
  note: o.note ?? '',
  payment_method: o.payment_method ?? 'COD',
});

export function OrderInfoPanel({
  order,
  busy,
  onSave,
}: {
  order: Order;
  busy: boolean;
  onSave: (input: UpdateOrderInput) => Promise<boolean>;
}) {
  const [edit, setEdit] = useState<EditState | null>(null);

  return (
    <Panel title="Thông tin đơn">
      {edit ? (
        <form
          className="grid gap-3 md:grid-cols-2"
          onSubmit={async (e) => {
            e.preventDefault();
            if (await onSave(edit)) setEdit(null);
          }}
        >
          <Field label="Địa chỉ giao hàng" className="md:col-span-2">
            <Input
              value={edit.shipping_address}
              onChange={(e) =>
                setEdit({ ...edit, shipping_address: e.target.value })
              }
            />
          </Field>
          <Field label="Thanh toán">
            <Select
              value={edit.payment_method}
              onChange={(e) =>
                setEdit({
                  ...edit,
                  payment_method: e.target.value as PaymentMethod,
                })
              }
            >
              {PAYMENT_METHODS.map((p) => (
                <option key={p} value={p}>
                  {PAYMENT_LABEL[p]}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Ghi chú">
            <Input
              value={edit.note}
              onChange={(e) => setEdit({ ...edit, note: e.target.value })}
            />
          </Field>
          <div className="flex gap-2 md:col-span-2">
            <Button type="submit" disabled={busy}>
              Lưu
            </Button>
            <Button variant="ghost" onClick={() => setEdit(null)}>
              Hủy
            </Button>
          </div>
        </form>
      ) : (
        <>
          <KeyValueList
            items={[
              [
                'Khách hàng',
                <Link
                  key="customer"
                  className="text-brand-600 hover:underline"
                  href={`/customers/${order.customer_id}`}
                >
                  {order.customer_name ?? order.customer_id}
                </Link>,
              ],
              ['Thanh toán', paymentLabel(order.payment_method)],
              ['Giao tới', orDash(order.shipping_address)],
              ['Ghi chú', orDash(order.note)],
              [
                'Tổng tiền',
                <span key="total">
                  <b>{formatVnd(order.total_amount)}</b> ({order.item_count} sản
                  phẩm)
                </span>,
              ],
              ['Cập nhật', formatDateTime(order.updated_at)],
            ]}
          />
          {isEditable(order.status) && (
            <Button
              variant="ghost"
              size="sm"
              className="mt-3"
              onClick={() => setEdit(toEdit(order))}
            >
              Sửa thông tin giao hàng
            </Button>
          )}
        </>
      )}
    </Panel>
  );
}
