import {
  draftReducer,
  emptyDraft,
  MAX_LINES,
  priceList,
  subtotal,
  toItems,
  validateDraft,
  type OrderDraft,
} from './order-draft';

const prices = priceList([
  { product_id: 'A', product_name: 'A', unit_price: 1000 },
  { product_id: 'B', product_name: 'B', unit_price: 250 },
]);

function draftOf(...lines: Array<[string, number]>): OrderDraft {
  return lines.reduce<OrderDraft>((d, [productId, quantity], i) => {
    const withLine = i === 0 ? d : draftReducer(d, { type: 'add' });
    const key = withLine.lines[i].key;
    const p = draftReducer(withLine, { type: 'setProduct', key, productId });
    return draftReducer(p, { type: 'setQuantity', key, quantity });
  }, emptyDraft());
}

describe('order draft', () => {
  it('thêm/xóa dòng, giữ ít nhất 1 dòng và tối đa MAX_LINES', () => {
    let d = emptyDraft();
    d = draftReducer(d, { type: 'remove', key: d.lines[0].key });
    expect(d.lines).toHaveLength(1);
    for (let i = 0; i < MAX_LINES + 5; i++)
      d = draftReducer(d, { type: 'add' });
    expect(d.lines).toHaveLength(MAX_LINES);
    expect(new Set(d.lines.map((l) => l.key)).size).toBe(MAX_LINES);
  });

  it('tính tạm tính theo bảng giá', () => {
    expect(subtotal(draftOf(['A', 2], ['B', 3]), prices)).toBe(2750);
    expect(subtotal(emptyDraft(), prices)).toBe(0);
  });

  it('kiểm tra bản nháp giống backend', () => {
    expect(validateDraft(emptyDraft())).toMatch(/Chọn sản phẩm/);
    expect(validateDraft(draftOf(['A', 1], ['A', 2]))).toMatch(/một dòng/);
    expect(validateDraft(draftOf(['A', 0]))).toMatch(/từ 1 đến 99/);
    expect(validateDraft(draftOf(['A', 100]))).toMatch(/từ 1 đến 99/);
    expect(validateDraft(draftOf(['A', 1], ['B', 99]))).toBeNull();
  });

  it('chuyển thành items gửi API', () => {
    expect(toItems(draftOf(['A', 2]))).toEqual([
      { product_id: 'A', quantity: 2 },
    ]);
  });
});
