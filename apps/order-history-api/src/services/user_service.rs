//! Nghiệp vụ người dùng (mức tối thiểu): đăng nhập, xác thực token, CRUD tài khoản.

use chrono::Utc;
use uuid::Uuid;

use crate::domain::user::{CreateUserInput, Role, UpdateUserInput, User};
use crate::domain::validation;
use crate::error::{AppError, AppResult};
use crate::repositories::DynUserRepository;
use crate::services::security::{PasswordHasher, TokenService};
use crate::util::time::now_ms;

pub const DEFAULT_ADMIN: &str = "admin";

pub struct UserService {
    users: DynUserRepository,
    passwords: PasswordHasher,
    tokens: TokenService,
}

impl UserService {
    pub fn new(users: DynUserRepository, passwords: PasswordHasher, tokens: TokenService) -> Self {
        Self {
            users,
            passwords,
            tokens,
        }
    }

    async fn get(&self, username: &str) -> AppResult<User> {
        self.users
            .find(username)
            .await?
            .ok_or_else(|| AppError::not_found(format!("Không có người dùng {username}")))
    }

    /// Tạo tài khoản admin mặc định nếu chưa có (chạy khi khởi động).
    pub async fn ensure_default_admin(&self, password: &str) -> AppResult<()> {
        if self.users.find(DEFAULT_ADMIN).await?.is_some() {
            return Ok(());
        }
        let now = now_ms();
        let admin = User {
            username: DEFAULT_ADMIN.into(),
            user_id: Uuid::new_v4(),
            full_name: Some("Quản trị viên".into()),
            role: Role::Admin,
            password_hash: self.passwords.hash_blocking(password.to_string()).await?,
            active: true,
            created_at: Some(now),
            updated_at: Some(now),
        };
        if self.users.insert_if_absent(&admin).await? {
            tracing::info!("created default admin account '{DEFAULT_ADMIN}'");
        }
        Ok(())
    }

    /// Đăng nhập: trả về (token, user).
    pub async fn login(&self, username: &str, password: &str) -> AppResult<(String, User)> {
        let bad_credentials = || AppError::unauthorized("Sai tên đăng nhập hoặc mật khẩu");
        let username = validation::username(username).map_err(|_| bad_credentials())?;
        let user = self
            .users
            .find(&username)
            .await?
            .ok_or_else(bad_credentials)?;
        if !self
            .passwords
            .verify_blocking(password.to_string(), user.password_hash.clone())
            .await?
        {
            return Err(bad_credentials());
        }
        if !user.active {
            return Err(AppError::forbidden("Tài khoản đã bị khóa"));
        }
        Ok((self.tokens.issue(&user.username, user.role), user))
    }

    /// Xác thực token của một request: chữ ký + hạn + tài khoản còn hoạt động
    /// (đọc 1 partition => khóa tài khoản có hiệu lực ngay, không cần chờ token hết hạn).
    pub async fn authenticate(&self, token: &str) -> AppResult<User> {
        let claims = self.tokens.verify(token, Utc::now().timestamp())?;
        self.users
            .find(&claims.sub)
            .await?
            .filter(|u| u.active)
            .ok_or_else(|| AppError::unauthorized("Tài khoản không tồn tại hoặc đã bị khóa"))
    }

    pub async fn list(&self) -> AppResult<Vec<User>> {
        let mut users = self.users.list().await?;
        users.sort_by(|a, b| a.username.cmp(&b.username));
        Ok(users)
    }

    pub async fn create(&self, input: &CreateUserInput) -> AppResult<User> {
        let username = validation::username(&input.username)?;
        validation::password(&input.password)?;
        let now = now_ms();
        let user = User {
            username,
            user_id: Uuid::new_v4(),
            full_name: Some(validation::required_text(&input.full_name, "Họ tên", 100)?),
            role: input.role,
            password_hash: self.passwords.hash_blocking(input.password.clone()).await?,
            active: true,
            created_at: Some(now),
            updated_at: Some(now),
        };
        if !self.users.insert_if_absent(&user).await? {
            return Err(AppError::conflict(format!(
                "Tên đăng nhập '{}' đã tồn tại",
                user.username
            )));
        }
        Ok(user)
    }

    pub async fn update(
        &self,
        username: &str,
        input: &UpdateUserInput,
        actor: &str,
    ) -> AppResult<User> {
        let mut user = self.get(username).await?;
        let is_self = username == actor;
        if let Some(name) = input.full_name.as_deref() {
            user.full_name = Some(validation::required_text(name, "Họ tên", 100)?);
        }
        if let Some(role) = input.role {
            if is_self && role != Role::Admin {
                return Err(AppError::conflict("Không thể tự hạ quyền của chính mình"));
            }
            user.role = role;
        }
        if let Some(active) = input.active {
            if is_self && !active {
                return Err(AppError::conflict(
                    "Không thể tự khóa tài khoản đang đăng nhập",
                ));
            }
            user.active = active;
        }
        if let Some(password) = input.password.as_deref().filter(|p| !p.is_empty()) {
            validation::password(password)?;
            user.password_hash = self.passwords.hash_blocking(password.to_string()).await?;
        }
        user.updated_at = Some(now_ms());
        if !self.users.update_if_exists(&user).await? {
            return Err(AppError::not_found(format!(
                "Người dùng {username} vừa bị xóa"
            )));
        }
        Ok(user)
    }

    pub async fn delete(&self, username: &str, actor: &str) -> AppResult<()> {
        if username == actor {
            return Err(AppError::conflict("Không thể xóa tài khoản đang đăng nhập"));
        }
        if !self.users.delete_if_exists(username).await? {
            return Err(AppError::not_found(format!(
                "Không có người dùng {username}"
            )));
        }
        Ok(())
    }
}
