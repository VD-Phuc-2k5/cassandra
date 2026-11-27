import Link from 'next/link';

export default function NotFound() {
  return (
    <div className="grid min-h-screen place-items-center">
      <div className="text-center">
        <h1>Không tìm thấy trang</h1>
        <Link className="text-brand-600 hover:underline" href="/">
          Về trang tổng quan
        </Link>
      </div>
    </div>
  );
}
