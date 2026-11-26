# Tham chiếu dữ liệu mẫu (sinh tự động, seed = 2026)

Dùng để đối chiếu kết quả truy vấn thực tế sau khi nạp `03_insert_sample_data.cql`.

## Số bản ghi kỳ vọng

| Bảng                               | Số dòng |
| ---------------------------------- | ------- |
| customers_by_id                    | 40      |
| customers_by_email                 | 40      |
| orders_by_id                       | 320     |
| orders_by_customer                 | 320     |
| orders_by_status_day               | 320     |
| order_items_by_order               | 724     |
| order_history_by_order             | 1503    |
| customers_import.csv (file import) | 15      |

## Phân bố trạng thái hiện tại

| Trạng thái | Số đơn |
| ---------- | ------ |
| PENDING    | 7      |
| CONFIRMED  | 3      |
| PROCESSING | 8      |
| SHIPPING   | 8      |
| DELIVERED  | 250    |
| CANCELLED  | 26     |
| RETURNED   | 18     |

Tổng giá trị toàn bộ đơn: 3.037.535.000 VND

## ID mẫu cho kiểm thử

- Khách hàng nhiều đơn nhất: `f71bd135-ec06-43b1-b3f2-9c6a4242c225` — Lý Gia Mai (mai.lyg@example.vn) — **25 đơn**; trong đó 8 đơn từ 01/11/2026.
- Đơn có lịch sử dài nhất: `bae936f8-26d1-41f1-a141-cdc27dda23a6` — 6 sự kiện, trạng thái RETURNED, 4 dòng sản phẩm, tổng 8.314.000 VND
- Đơn PENDING mới nhất (dùng để demo cập nhật trạng thái): `fc78169e-473c-4470-b525-8928a5356016` (KH Đỗ Quốc Khánh)
- Ngày sale 2026-11-11 — số đơn theo trạng thái: CANCELLED=4, DELIVERED=30
