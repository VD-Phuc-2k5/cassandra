import { Table, Td, Th } from '@/components/ui';
import type { OrderItem } from '@/lib/api';
import { formatVnd } from '@/lib/format';

export function OrderItemsTable({ items }: { items: OrderItem[] }) {
  return (
    <Table>
      <thead>
        <tr>
          <Th>#</Th>
          <Th>Mã SP</Th>
          <Th>Tên sản phẩm</Th>
          <Th numeric>Đơn giá</Th>
          <Th numeric>SL</Th>
          <Th numeric>Thành tiền</Th>
        </tr>
      </thead>
      <tbody>
        {items.map((it) => (
          <tr key={it.line_no}>
            <Td>{it.line_no}</Td>
            <Td mono>{it.product_id}</Td>
            <Td>{it.product_name}</Td>
            <Td numeric>{formatVnd(it.unit_price)}</Td>
            <Td numeric>{it.quantity}</Td>
            <Td numeric>{formatVnd(it.line_total)}</Td>
          </tr>
        ))}
      </tbody>
    </Table>
  );
}
