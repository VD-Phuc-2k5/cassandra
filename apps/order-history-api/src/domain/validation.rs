//! Các quy tắc kiểm tra dữ liệu đầu vào dùng chung.

use crate::error::{AppError, AppResult};

pub fn required_text(value: &str, field: &str, max_len: usize) -> AppResult<String> {
    let v = value.trim();
    if v.is_empty() {
        return Err(AppError::validation(format!("{field} không được để trống")));
    }
    if v.chars().count() > max_len {
        return Err(AppError::validation(format!(
            "{field} tối đa {max_len} ký tự"
        )));
    }
    Ok(v.to_string())
}

pub fn optional_text(
    value: Option<&str>,
    field: &str,
    max_len: usize,
) -> AppResult<Option<String>> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        None => Ok(None),
        Some(v) if v.chars().count() > max_len => Err(AppError::validation(format!(
            "{field} tối đa {max_len} ký tự"
        ))),
        Some(v) => Ok(Some(v.to_string())),
    }
}

/// Email: chuẩn hóa chữ thường, kiểm tra dạng `local@domain.tld` đơn giản.
pub fn email(value: &str) -> AppResult<String> {
    let v = value.trim().to_lowercase();
    let invalid = || AppError::validation("Email không hợp lệ");
    let (local, domain) = v.split_once('@').ok_or_else(invalid)?;
    let allowed = |s: &str| {
        s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c))
    };
    let domain_ok = domain.len() >= 3
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..");
    if local.is_empty() || !domain_ok || !allowed(local) || !allowed(domain) || v.len() > 254 {
        return Err(invalid());
    }
    Ok(v)
}

/// Số điện thoại Việt Nam: 10 chữ số, bắt đầu bằng 0 (cho phép khoảng trắng, dấu chấm, gạch).
pub fn phone(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let digits: String = raw
        .chars()
        .filter(|c| !matches!(c, ' ' | '.' | '-'))
        .collect();
    let valid =
        digits.len() == 10 && digits.starts_with('0') && digits.chars().all(|c| c.is_ascii_digit());
    if !valid {
        return Err(AppError::validation(
            "Số điện thoại phải gồm 10 chữ số và bắt đầu bằng 0",
        ));
    }
    Ok(Some(digits))
}

pub fn username(value: &str) -> AppResult<String> {
    let v = value.trim().to_lowercase();
    let ok =
        (3..=32).contains(&v.len()) && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !ok {
        return Err(AppError::validation(
            "Tên đăng nhập 3–32 ký tự, chỉ gồm chữ thường không dấu, số, dấu gạch dưới",
        ));
    }
    Ok(v)
}

pub fn password(value: &str) -> AppResult<()> {
    if value.chars().count() < 6 || value.len() > 128 {
        return Err(AppError::validation("Mật khẩu tối thiểu 6 ký tự"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_rules() {
        assert_eq!(
            email("  An.Nguyen@Example.VN ").unwrap(),
            "an.nguyen@example.vn"
        );
        for bad in [
            "", "abc", "a@b", "@x.vn", "a@.vn", "a@x..vn", "a b@x.vn", "a@x.vn.",
        ] {
            assert!(email(bad).is_err(), "{bad} phải bị từ chối");
        }
    }

    #[test]
    fn phone_rules() {
        assert_eq!(
            phone(Some("090 123.45-67")).unwrap().as_deref(),
            Some("0901234567")
        );
        assert_eq!(phone(None).unwrap(), None);
        assert_eq!(phone(Some("  ")).unwrap(), None);
        assert!(phone(Some("123456789")).is_err());
        assert!(phone(Some("1901234567")).is_err());
    }

    #[test]
    fn text_rules() {
        assert_eq!(required_text("  Lan ", "Tên", 10).unwrap(), "Lan");
        assert!(required_text("   ", "Tên", 10).is_err());
        assert!(required_text("Nguyễn Văn Anh Tuấn", "Tên", 5).is_err());
        assert_eq!(optional_text(Some(" "), "x", 3).unwrap(), None);
        assert!(optional_text(Some("abcd"), "x", 3).is_err());
    }

    #[test]
    fn username_and_password() {
        assert_eq!(username("Staff_01").unwrap(), "staff_01");
        assert!(username("ab").is_err());
        assert!(username("nhân_viên").is_err());
        assert!(password("12345").is_err());
        assert!(password("123456").is_ok());
    }
}
