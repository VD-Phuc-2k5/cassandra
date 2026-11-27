//! Repository người dùng: bảng `users_by_username` (mọi thao tác ghi đều là LWT).

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use scylla::statement::prepared::PreparedStatement;
use scylla::DeserializeRow;
use uuid::Uuid;

use super::parse_db;
use crate::domain::user::User;
use crate::error::{AppError, AppResult};
use crate::infra::cassandra::Database;
use crate::repositories::UserRepository;

const COLUMNS: &str =
    "username, user_id, full_name, role, password_hash, active, created_at, updated_at";

#[derive(DeserializeRow)]
struct UserRow {
    username: String,
    user_id: Uuid,
    full_name: Option<String>,
    role: String,
    password_hash: String,
    active: bool,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

impl TryFrom<UserRow> for User {
    type Error = AppError;

    fn try_from(r: UserRow) -> AppResult<Self> {
        Ok(User {
            username: r.username,
            user_id: r.user_id,
            full_name: r.full_name,
            role: parse_db(&r.role)?,
            password_hash: r.password_hash,
            active: r.active,
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
    }
}

pub struct CassandraUserRepository {
    db: Database,
    select_one: PreparedStatement,
    select_all: PreparedStatement,
    insert: PreparedStatement,
    update: PreparedStatement,
    delete: PreparedStatement,
}

impl CassandraUserRepository {
    pub async fn new(db: Database) -> AppResult<Self> {
        Ok(Self {
            select_one: db.prepare(&format!("SELECT {COLUMNS} FROM users_by_username WHERE username = ?")).await?,
            select_all: db.prepare(&format!("SELECT {COLUMNS} FROM users_by_username")).await?,
            insert: db
                .prepare_lwt(&format!(
                    "INSERT INTO users_by_username ({COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?) IF NOT EXISTS"
                ))
                .await?,
            update: db
                .prepare_lwt(
                    "UPDATE users_by_username SET full_name = ?, role = ?, password_hash = ?, active = ?, updated_at = ? \
                     WHERE username = ? IF EXISTS",
                )
                .await?,
            delete: db.prepare_lwt("DELETE FROM users_by_username WHERE username = ? IF EXISTS").await?,
            db,
        })
    }
}

#[async_trait]
impl UserRepository for CassandraUserRepository {
    async fn find(&self, username: &str) -> AppResult<Option<User>> {
        let row = self
            .db
            .session()
            .execute_unpaged(&self.select_one, (username,))
            .await?
            .into_rows_result()?
            .maybe_first_row::<UserRow>()?;
        row.map(User::try_from).transpose()
    }

    /// Bảng người dùng rất nhỏ (vài chục dòng) nên chấp nhận đọc toàn bảng.
    async fn list(&self) -> AppResult<Vec<User>> {
        let pager = self
            .db
            .session()
            .execute_iter(self.select_all.clone(), ())
            .await?;
        let rows: Vec<UserRow> = pager.rows_stream::<UserRow>()?.try_collect().await?;
        rows.into_iter().map(User::try_from).collect()
    }

    async fn insert_if_absent(&self, u: &User) -> AppResult<bool> {
        let values = (
            &u.username,
            u.user_id,
            &u.full_name,
            u.role.as_str(),
            &u.password_hash,
            u.active,
            u.created_at,
            u.updated_at,
        );
        Ok(self.db.execute_lwt(&self.insert, values).await?.applied)
    }

    async fn update_if_exists(&self, u: &User) -> AppResult<bool> {
        let values = (
            &u.full_name,
            u.role.as_str(),
            &u.password_hash,
            u.active,
            u.updated_at,
            &u.username,
        );
        Ok(self.db.execute_lwt(&self.update, values).await?.applied)
    }

    async fn delete_if_exists(&self, username: &str) -> AppResult<bool> {
        Ok(self
            .db
            .execute_lwt(&self.delete, (username,))
            .await?
            .applied)
    }
}
