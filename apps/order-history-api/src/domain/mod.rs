//! Tầng Domain: khái niệm nghiệp vụ thuần, không biết gì về HTTP hay Cassandra.

/// Sinh một enum "mã chuỗi" (lưu trong DB dạng text, trao đổi JSON dạng chuỗi in hoa)
/// kèm: danh sách `ALL`, `as_str()`, `Display`, `FromStr` và schema OpenAPI.
/// Dùng chung cho OrderStatus, PaymentMethod, Role => không lặp lại cùng một đoạn code 3 lần (DRY).
macro_rules! string_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident ($label:literal) {
            $( $(#[$vmeta:meta])* $variant:ident => $text:literal ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
        $vis enum $name {
            $( $(#[$vmeta])* #[serde(rename = $text)] $variant ),+
        }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn as_str(&self) -> &'static str {
                match self {
                    $( $name::$variant => $text ),+
                }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl std::str::FromStr for $name {
            type Err = $crate::error::AppError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let wanted = s.trim();
                Self::ALL
                    .iter()
                    .copied()
                    .find(|v| v.as_str().eq_ignore_ascii_case(wanted))
                    .ok_or_else(|| {
                        let allowed: Vec<&str> = Self::ALL.iter().map(|v| v.as_str()).collect();
                        $crate::error::AppError::validation(format!(
                            "{} không hợp lệ: '{}'. Giá trị hợp lệ: {}",
                            $label, s, allowed.join(", ")
                        ))
                    })
            }
        }
    };
}

pub mod catalog;
pub mod cluster;
pub mod customer;
pub mod order;
pub mod order_status;
pub mod user;
pub mod validation;
