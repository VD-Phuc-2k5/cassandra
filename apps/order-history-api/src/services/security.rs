//! Bảo mật tối thiểu: băm mật khẩu Argon2id và token ký HMAC-SHA256 (không trạng thái).

use argon2::password_hash::{PasswordHash, PasswordHasher as _, PasswordVerifier, SaltString};
use argon2::Argon2;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;

use crate::domain::user::Role;
use crate::error::{AppError, AppResult};

type HmacSha256 = Hmac<Sha256>;

/// Băm và kiểm tra mật khẩu.
#[derive(Clone, Default)]
pub struct PasswordHasher;

impl PasswordHasher {
    pub fn hash(&self, password: &str) -> AppResult<String> {
        let salt = SaltString::generate(&mut rand_core::OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AppError::internal(format!("hash password: {e}")))
    }

    pub fn verify(&self, password: &str, hash: &str) -> bool {
        PasswordHash::new(hash)
            .map(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
            .unwrap_or(false)
    }

    /// Argon2 cố ý tốn CPU => chạy trên thread pool riêng, không chặn runtime async.
    pub async fn hash_blocking(&self, password: String) -> AppResult<String> {
        let hasher = self.clone();
        tokio::task::spawn_blocking(move || hasher.hash(&password))
            .await
            .map_err(|e| AppError::internal(e.to_string()))?
    }

    pub async fn verify_blocking(&self, password: String, hash: String) -> AppResult<bool> {
        let hasher = self.clone();
        tokio::task::spawn_blocking(move || hasher.verify(&password, &hash))
            .await
            .map_err(|e| AppError::internal(e.to_string()))
    }
}

/// Nội dung token.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Claims {
    /// username
    pub sub: String,
    pub role: Role,
    /// Hết hạn (Unix time, giây)
    pub exp: i64,
}

/// Phát hành và kiểm tra token dạng `base64url(payload).base64url(hmac)`.
#[derive(Clone)]
pub struct TokenService {
    secret: String,
    ttl: Duration,
}

impl TokenService {
    pub fn new(secret: impl Into<String>, ttl_hours: i64) -> Self {
        Self {
            secret: secret.into(),
            ttl: Duration::hours(ttl_hours),
        }
    }

    pub fn issue(&self, username: &str, role: Role) -> String {
        let claims = Claims {
            sub: username.to_string(),
            role,
            exp: (Utc::now() + self.ttl).timestamp(),
        };
        self.sign(&claims)
    }

    fn mac(&self) -> HmacSha256 {
        HmacSha256::new_from_slice(self.secret.as_bytes()).expect("HMAC nhận khóa mọi độ dài")
    }

    pub fn sign(&self, claims: &Claims) -> String {
        let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims).expect("claims serialize"));
        let mut mac = self.mac();
        mac.update(payload.as_bytes());
        let signature = URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes());
        format!("{payload}.{signature}")
    }

    pub fn verify(&self, token: &str, now_unix: i64) -> AppResult<Claims> {
        let invalid = || AppError::unauthorized("Token không hợp lệ");
        let (payload, signature) = token.split_once('.').ok_or_else(invalid)?;
        let signature = URL_SAFE_NO_PAD.decode(signature).map_err(|_| invalid())?;
        let mut mac = self.mac();
        mac.update(payload.as_bytes());
        mac.verify_slice(&signature).map_err(|_| invalid())?; // so sánh hằng thời gian
        let json = URL_SAFE_NO_PAD.decode(payload).map_err(|_| invalid())?;
        let claims: Claims = serde_json::from_slice(&json).map_err(|_| invalid())?;
        if claims.exp < now_unix {
            return Err(AppError::unauthorized("Phiên đăng nhập đã hết hạn"));
        }
        Ok(claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_and_verify() {
        let hasher = PasswordHasher;
        let h = hasher.hash("secret123").unwrap();
        assert!(h.starts_with("$argon2id$"));
        assert!(hasher.verify("secret123", &h));
        assert!(!hasher.verify("wrong", &h));
        assert!(!hasher.verify("secret123", "not-a-hash"));
    }

    #[test]
    fn token_roundtrip_and_tamper_detection() {
        let svc = TokenService::new("k1", 12);
        let claims = Claims {
            sub: "admin".into(),
            role: Role::Admin,
            exp: 2_000_000_000,
        };
        let token = svc.sign(&claims);
        assert_eq!(svc.verify(&token, 1_900_000_000).unwrap(), claims);
        assert!(TokenService::new("k2", 12)
            .verify(&token, 1_900_000_000)
            .is_err()); // sai khóa
        assert!(svc.verify(&token, 2_000_000_001).is_err()); // hết hạn
                                                             // đổi payload (giả mạo sub) mà giữ chữ ký cũ => bị phát hiện
        let forged = Claims {
            sub: "staff01".into(),
            ..claims
        };
        let forged_payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&forged).unwrap());
        let signature = token.split_once('.').unwrap().1;
        assert!(svc
            .verify(&format!("{forged_payload}.{signature}"), 0)
            .is_err());
        assert!(svc.verify("garbage", 0).is_err());
    }

    #[test]
    fn issued_token_is_valid_now() {
        let svc = TokenService::new("k", 1);
        let claims = svc
            .verify(&svc.issue("staff01", Role::Staff), Utc::now().timestamp())
            .unwrap();
        assert_eq!(claims.sub, "staff01");
        assert_eq!(claims.role, Role::Staff);
    }
}
