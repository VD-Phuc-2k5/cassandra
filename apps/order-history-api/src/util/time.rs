//! Thời gian, ngày nghiệp vụ (giờ Việt Nam) và timeuuid.

use std::sync::OnceLock;

use chrono::{DateTime, Duration, FixedOffset, NaiveDate, SubsecRound, TimeZone, Utc};
use uuid::Uuid;

/// Múi giờ nghiệp vụ: Việt Nam (UTC+7, không có giờ mùa hè).
pub fn vn_tz() -> FixedOffset {
    FixedOffset::east_opt(7 * 3600).expect("offset hợp lệ")
}

/// Thời điểm hiện tại, làm tròn xuống mili-giây — đúng độ chính xác của kiểu `timestamp`
/// trong Cassandra. Quan trọng vì `order_date` là clustering key: giá trị dùng để
/// cập nhật/xóa sau này phải trùng tuyệt đối với giá trị đã lưu.
pub fn now_ms() -> DateTime<Utc> {
    Utc::now().trunc_subsecs(3)
}

/// Ngày nghiệp vụ (theo giờ VN) của một thời điểm UTC -> giá trị cột `order_day`.
pub fn order_day(ts: DateTime<Utc>) -> NaiveDate {
    ts.with_timezone(&vn_tz()).date_naive()
}

/// 00:00 giờ VN của một ngày, đổi sang UTC.
pub fn day_start_utc(day: NaiveDate) -> DateTime<Utc> {
    let midnight = day.and_hms_opt(0, 0, 0).expect("giờ hợp lệ");
    vn_tz()
        .from_local_datetime(&midnight)
        .single()
        .expect("offset cố định không bị nhập nhằng")
        .with_timezone(&Utc)
}

/// Các ngày trong khoảng [from, to] (bao gồm hai đầu).
pub fn days_inclusive(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    std::iter::successors(Some(from), |d| Some(*d + Duration::days(1)))
        .take_while(|d| *d <= to)
        .collect()
}

/// Node id ngẫu nhiên (sinh 1 lần / tiến trình) cho UUID version 1.
fn node_id() -> &'static [u8; 6] {
    static NODE: OnceLock<[u8; 6]> = OnceLock::new();
    NODE.get_or_init(|| {
        let b = Uuid::new_v4().into_bytes();
        // bit multicast = 1: đánh dấu node id ngẫu nhiên, không phải địa chỉ MAC (RFC 4122 §4.5)
        [b[0] | 0x01, b[1], b[2], b[3], b[4], b[5]]
    })
}

/// Sinh timeuuid (UUID v1) cho thời điểm hiện tại.
pub fn new_timeuuid() -> Uuid {
    Uuid::now_v1(node_id())
}

/// Trích thời điểm từ timeuuid (tương đương hàm `toTimestamp()` của CQL).
pub fn timeuuid_to_datetime(id: Uuid) -> Option<DateTime<Utc>> {
    let (secs, nanos) = id.get_timestamp()?.to_unix();
    Utc.timestamp_opt(secs as i64, nanos).single()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_day_uses_vietnam_timezone() {
        // 18:30 UTC ngày 10/11 = 01:30 sáng 11/11 giờ VN
        let ts = Utc.with_ymd_and_hms(2026, 11, 10, 18, 30, 0).unwrap();
        assert_eq!(
            order_day(ts),
            NaiveDate::from_ymd_opt(2026, 11, 11).unwrap()
        );
        let ts2 = Utc.with_ymd_and_hms(2026, 11, 10, 16, 59, 59).unwrap();
        assert_eq!(
            order_day(ts2),
            NaiveDate::from_ymd_opt(2026, 11, 10).unwrap()
        );
    }

    #[test]
    fn day_start_is_midnight_vietnam() {
        let d = NaiveDate::from_ymd_opt(2026, 11, 11).unwrap();
        assert_eq!(
            day_start_utc(d),
            Utc.with_ymd_and_hms(2026, 11, 10, 17, 0, 0).unwrap()
        );
    }

    #[test]
    fn days_range_inclusive() {
        let a = NaiveDate::from_ymd_opt(2026, 10, 30).unwrap();
        let b = NaiveDate::from_ymd_opt(2026, 11, 2).unwrap();
        assert_eq!(days_inclusive(a, b).len(), 4);
        assert!(days_inclusive(b, a).is_empty());
    }

    #[test]
    fn timeuuid_is_v1_unique_and_carries_time() {
        let before = Utc::now() - Duration::seconds(1);
        let id = new_timeuuid();
        assert_eq!(id.get_version_num(), 1);
        let t = timeuuid_to_datetime(id).unwrap();
        assert!(t >= before && t <= Utc::now() + Duration::seconds(1));
        let ids: std::collections::HashSet<_> = (0..1000).map(|_| new_timeuuid()).collect();
        assert_eq!(ids.len(), 1000);
    }

    #[test]
    fn now_ms_has_millisecond_precision() {
        assert_eq!(now_ms().timestamp_subsec_nanos() % 1_000_000, 0);
    }
}
