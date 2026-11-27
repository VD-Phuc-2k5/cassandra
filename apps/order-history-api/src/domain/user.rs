//! Người dùng ứng dụng (quản lý ở mức tối thiểu: 2 vai trò).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

string_enum! {
    /// Vai trò người dùng.
    pub enum Role ("Vai trò") {
        Admin => "ADMIN",
        Staff => "STAFF",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct User {
    pub username: String,
    pub user_id: Uuid,
    pub full_name: Option<String>,
    pub role: Role,
    /// Không bao giờ trả về client
    #[serde(skip_serializing)]
    #[schema(ignore)]
    pub password_hash: String,
    pub active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateUserInput {
    #[schema(example = "staff01")]
    pub username: String,
    pub full_name: String,
    pub role: Role,
    pub password: String,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
pub struct UpdateUserInput {
    pub full_name: Option<String>,
    pub role: Option<Role>,
    pub active: Option<bool>,
    pub password: Option<String>,
}
