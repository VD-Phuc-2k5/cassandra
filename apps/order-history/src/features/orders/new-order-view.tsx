'use client';

import { useCallback, useMemo, useReducer, useState } from 'react';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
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
  Textarea,
  Th,
} from '@/components/ui';
import { useAction } from '@/hooks/use-action';
import { useAsync } from '@/hooks/use-async';
import { api, type PaymentMethod, type Product } from '@/lib/api';
import { CQL } from '@/lib/cql';
import {
  draftReducer,
  emptyDraft,
  lineTotal,
  MAX_LINES,
  MAX_QUANTITY,
  priceList,
  subtotal,
  toItems,
  validateDraft,
  type DraftAction,
  type OrderDraft,
  type PriceList,
} from '@/lib/domain/order-draft';
import { PAYMENT_LABEL, PAYMENT_METHODS } from '@/lib/domain/payment';
import { formatVnd } from '@/lib/format';

export function NewOrderView({ customerId }: { customerId: string }) {
  const router = useRouter();
  const loadCustomer = useCallback(
    () => api.customers.get(customerId),
    [customerId],
  );
  const loadProducts = useCallback(() => api.system.products(), []);
  const customer = useAsync(loadCustomer);
  const products = useAsync(loadProducts);

  const [draft, dispatch] = useReducer(draftReducer, undefined, emptyDraft);
  const [payment, setPayment] = useState<PaymentMethod>('COD');
  // `null` = chưa sửa => dùng địa chỉ mặc định của khách (khỏi copy state trong effect).
  const [address, setAddress] = useState<string | null>(null);
  const [note, setNote] = useState('');
  const submit = useAction();

  const prices = useMemo(() => priceList(products.data ?? []), [products.data]);
  const defaultAddress = customer.data
    ? [customer.data.address, customer.data.city].filter(Boolean).join(', ')
    : '';
  const shippingAddress = address ?? defaultAddress;
  const problem = validateDraft(draft);

  async function create() {
    const detail = await submit.run(() =>
      api.orders.create({
        customer_id: customerId,
        payment_method: payment,
        shipping_address: shippingAddress || undefined,
        note: note || undefined,
        items: toItems(draft),
      }),
    );
    if (detail) router.push(`/orders/${detail.order.order_id}`);
  }

  return (
    <>
      <PageHeader
        breadcrumb={
          <>
            <Link className="text-brand-600" href="/customers">
              Khách hàng
            </Link>{' '}
            /{' '}
            <Link className="text-brand-600" href={`/customers/${customerId}`}>
              {customer.data?.full_name ?? '…'}
            </Link>{' '}
            /
          </>
        }
        title="Tạo đơn hàng"
      />
      <CqlHint>{CQL.orderCreate}</CqlHint>
      <Feedback error={customer.error ?? products.error} />

      <Panel title="Sản phẩm">
        <OrderLinesEditor
          draft={draft}
          dispatch={dispatch}
          products={products.data ?? []}
          prices={prices}
        />
        <p className="mt-2 text-slate-500">
          Đơn giá và tổng tiền được backend tính lại từ danh mục — không tin giá
          từ trình duyệt.
        </p>
      </Panel>

      <Panel>
        <div className="grid gap-3 md:grid-cols-2">
          <Field label="Thanh toán">
            <Select
              value={payment}
              onChange={(e) => setPayment(e.target.value as PaymentMethod)}
            >
              {PAYMENT_METHODS.map((p) => (
                <option key={p} value={p}>
                  {PAYMENT_LABEL[p]}
                </option>
              ))}
            </Select>
          </Field>
          <Field label="Địa chỉ giao hàng">
            <Input
              value={shippingAddress}
              onChange={(e) => setAddress(e.target.value)}
            />
          </Field>
          <Field label="Ghi chú" className="md:col-span-2">
            <Textarea
              rows={2}
              value={note}
              onChange={(e) => setNote(e.target.value)}
            />
          </Field>
        </div>
        {problem && <p className="mt-3 text-amber-700">{problem}</p>}
        <Feedback error={submit.error} />
        <Button
          className="mt-2"
          disabled={submit.busy || problem !== null}
          onClick={create}
        >
          {submit.busy ? 'Đang tạo…' : 'Tạo đơn hàng'}
        </Button>
      </Panel>
    </>
  );
}

function OrderLinesEditor({
  draft,
  dispatch,
  products,
  prices,
}: {
  draft: OrderDraft;
  dispatch: React.Dispatch<DraftAction>;
  products: Product[];
  prices: PriceList;
}) {
  return (
    <Table>
      <thead>
        <tr>
          <Th>Sản phẩm</Th>
          <Th numeric>Đơn giá</Th>
          <Th numeric className="w-28">
            Số lượng
          </Th>
          <Th numeric>Thành tiền</Th>
          <Th>
            <span className="sr-only">Thao tác</span>
          </Th>
        </tr>
      </thead>
      <tbody>
        {draft.lines.map((line, index) => (
          <tr key={line.key}>
            <Td>
              <Select
                aria-label={`Sản phẩm dòng ${index + 1}`}
                value={line.productId}
                onChange={(e) =>
                  dispatch({
                    type: 'setProduct',
                    key: line.key,
                    productId: e.target.value,
                  })
                }
              >
                <option value="">— chọn sản phẩm —</option>
                {products.map((p) => (
                  <option key={p.product_id} value={p.product_id}>
                    {p.product_id} · {p.product_name}
                  </option>
                ))}
              </Select>
            </Td>
            <Td numeric>{formatVnd(prices.get(line.productId) ?? 0)}</Td>
            <Td numeric>
              <Input
                aria-label={`Số lượng dòng ${index + 1}`}
                type="number"
                min={1}
                max={MAX_QUANTITY}
                value={line.quantity}
                className="w-20 text-right"
                onChange={(e) =>
                  dispatch({
                    type: 'setQuantity',
                    key: line.key,
                    quantity: Number(e.target.value),
                  })
                }
              />
            </Td>
            <Td numeric>{formatVnd(lineTotal(line, prices))}</Td>
            <Td>
              {draft.lines.length > 1 && (
                <Button
                  variant="ghost"
                  size="sm"
                  aria-label={`Xóa dòng ${index + 1}`}
                  onClick={() => dispatch({ type: 'remove', key: line.key })}
                >
                  ✕
                </Button>
              )}
            </Td>
          </tr>
        ))}
      </tbody>
      <tfoot>
        <tr>
          <Td>
            <Button
              variant="ghost"
              size="sm"
              disabled={draft.lines.length >= MAX_LINES}
              onClick={() => dispatch({ type: 'add' })}
            >
              + Thêm dòng
            </Button>
          </Td>
          <Td numeric colSpan={2} className="font-semibold">
            Tạm tính
          </Td>
          <Td numeric className="font-semibold">
            {formatVnd(subtotal(draft, prices))}
          </Td>
          <Td />
        </tr>
      </tfoot>
    </Table>
  );
}
