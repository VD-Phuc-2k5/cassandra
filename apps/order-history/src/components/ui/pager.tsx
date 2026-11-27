import { Button } from './button';

export function Pager({
  page,
  canPrev,
  canNext,
  onPrev,
  onNext,
}: {
  page: number;
  canPrev: boolean;
  canNext: boolean;
  onPrev: () => void;
  onNext: () => void;
}) {
  return (
    <div className="mt-3 flex items-center gap-2">
      <Button variant="ghost" size="sm" disabled={!canPrev} onClick={onPrev}>
        ← Trang trước
      </Button>
      <span className="text-slate-500">Trang {page}</span>
      <Button variant="ghost" size="sm" disabled={!canNext} onClick={onNext}>
        Trang sau →
      </Button>
    </div>
  );
}
