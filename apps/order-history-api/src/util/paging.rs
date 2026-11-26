//! Phân trang kiểu Cassandra: không có OFFSET, chỉ có "paging state" do server trả về.
//! Paging state được mã hóa base64url thành `page_token` để trả cho client.

use std::ops::ControlFlow;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use scylla::response::{PagingState, PagingStateResponse};
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::{AppError, AppResult};

/// Một trang kết quả.
#[derive(Debug, Serialize, ToSchema)]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Token lấy trang kế tiếp. `null` = đã hết dữ liệu.
    pub next_page_token: Option<String>,
}

impl<T> Page<T> {
    /// Đổi kiểu phần tử, giữ nguyên token (dùng khi map Row -> Domain).
    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Page<U> {
        Page {
            items: self.items.into_iter().map(f).collect(),
            next_page_token: self.next_page_token,
        }
    }
}

/// Kích thước trang hợp lệ: mặc định 20, trong khoảng 1..=100.
pub fn page_size(requested: Option<i32>) -> i32 {
    requested.unwrap_or(20).clamp(1, 100)
}

pub fn encode_token(state: &PagingState) -> Option<String> {
    state
        .as_bytes_slice()
        .map(|b| URL_SAFE_NO_PAD.encode(b.as_ref()))
}

/// Chuyển phản hồi phân trang của driver thành token cho client (None nếu hết trang).
pub fn next_token(resp: PagingStateResponse) -> Option<String> {
    match resp.into_paging_control_flow() {
        ControlFlow::Continue(state) => encode_token(&state),
        ControlFlow::Break(()) => None,
    }
}

/// Giải mã `page_token` của client. Không có token => bắt đầu từ trang đầu.
pub fn decode_token(token: Option<&str>) -> AppResult<PagingState> {
    match token.filter(|t| !t.is_empty()) {
        None => Ok(PagingState::start()),
        Some(t) => URL_SAFE_NO_PAD
            .decode(t)
            .map(PagingState::new_from_raw_bytes)
            .map_err(|_| AppError::validation("page_token không hợp lệ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_roundtrip() {
        let st = PagingState::new_from_raw_bytes(vec![1u8, 2, 3, 250]);
        let tok = encode_token(&st).unwrap();
        let back = decode_token(Some(&tok)).unwrap();
        assert_eq!(back.as_bytes_slice().unwrap().as_ref(), &[1u8, 2, 3, 250]);
        assert!(decode_token(None).unwrap().as_bytes_slice().is_none());
        assert!(decode_token(Some("@@@")).is_err());
    }

    #[test]
    fn page_size_is_clamped() {
        assert_eq!(page_size(None), 20);
        assert_eq!(page_size(Some(0)), 1);
        assert_eq!(page_size(Some(500)), 100);
    }

    #[test]
    fn page_map_keeps_token() {
        let p = Page {
            items: vec![1, 2],
            next_page_token: Some("t".into()),
        }
        .map(|x| x * 10);
        assert_eq!(p.items, vec![10, 20]);
        assert_eq!(p.next_page_token.as_deref(), Some("t"));
    }
}
