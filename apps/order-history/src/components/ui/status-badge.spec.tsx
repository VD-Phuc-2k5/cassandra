import { render, screen } from '@testing-library/react';
import { StatusBadge } from './status-badge';

describe('StatusBadge', () => {
  it('hiển thị nhãn tiếng Việt, mã gốc trong title', () => {
    render(<StatusBadge status="SHIPPING" />);
    expect(screen.getByText('Đang giao').getAttribute('title')).toBe(
      'SHIPPING',
    );
  });

  it('hiển thị gạch ngang khi không có trạng thái', () => {
    render(<StatusBadge status={null} />);
    expect(screen.getByText('—')).toBeTruthy();
  });
});
