//! Repository khách hàng: bảng `customers_by_id` và `customers_by_email`.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use scylla::statement::prepared::PreparedStatement;
use scylla::DeserializeRow;
use uuid::Uuid;

use crate::domain::customer::Customer;
use crate::error::AppResult;
use crate::infra::cassandra::Database;
use crate::repositories::CustomerRepository;
use crate::util::paging::{self, Page};

const COLUMNS: &str = "customer_id, full_name, email, phone, address, city, created_at, updated_at";

#[derive(DeserializeRow)]
struct CustomerRow {
    customer_id: Uuid,
    full_name: String,
    email: String,
    phone: Option<String>,
    address: Option<String>,
    city: Option<String>,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

impl From<CustomerRow> for Customer {
    fn from(r: CustomerRow) -> Self {
        Customer {
            customer_id: r.customer_id,
            full_name: r.full_name,
            email: r.email,
            phone: r.phone,
            address: r.address,
            city: r.city,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

pub struct CassandraCustomerRepository {
    db: Database,
    select_by_id: PreparedStatement,
    select_by_email: PreparedStatement,
    select_all: PreparedStatement,
    upsert: PreparedStatement,
    delete: PreparedStatement,
    // Mọi thao tác ghi lên customers_by_email đều là LWT để không trộn ghi thường với Paxos.
    reserve_email: PreparedStatement,
    rename_email_owner: PreparedStatement,
    release_email: PreparedStatement,
}

impl CassandraCustomerRepository {
    pub async fn new(db: Database) -> AppResult<Self> {
        Ok(Self {
            select_by_id: db.prepare(&format!("SELECT {COLUMNS} FROM customers_by_id WHERE customer_id = ?")).await?,
            select_by_email: db.prepare("SELECT customer_id FROM customers_by_email WHERE email = ?").await?,
            // Duyệt toàn bảng theo thứ tự token — chỉ dùng cho danh sách có phân trang / export
            select_all: db.prepare(&format!("SELECT {COLUMNS} FROM customers_by_id")).await?,
            upsert: db
                .prepare(&format!("INSERT INTO customers_by_id ({COLUMNS}) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"))
                .await?,
            delete: db.prepare("DELETE FROM customers_by_id WHERE customer_id = ?").await?,
            reserve_email: db
                .prepare_lwt("INSERT INTO customers_by_email (email, customer_id, full_name) VALUES (?, ?, ?) IF NOT EXISTS")
                .await?,
            rename_email_owner: db
                .prepare_lwt("UPDATE customers_by_email SET full_name = ? WHERE email = ? IF customer_id = ?")
                .await?,
            release_email: db.prepare_lwt("DELETE FROM customers_by_email WHERE email = ? IF customer_id = ?").await?,
            db,
        })
    }
}

#[async_trait]
impl CustomerRepository for CassandraCustomerRepository {
    async fn find_by_id(&self, id: Uuid) -> AppResult<Option<Customer>> {
        let row = self
            .db
            .session()
            .execute_unpaged(&self.select_by_id, (id,))
            .await?
            .into_rows_result()?
            .maybe_first_row::<CustomerRow>()?;
        Ok(row.map(Customer::from))
    }

    async fn find_id_by_email(&self, email: &str) -> AppResult<Option<Uuid>> {
        let row = self
            .db
            .session()
            .execute_unpaged(&self.select_by_email, (email,))
            .await?
            .into_rows_result()?
            .maybe_first_row::<(Uuid,)>()?;
        Ok(row.map(|(id,)| id))
    }

    async fn list_page(
        &self,
        page_size: i32,
        page_token: Option<&str>,
    ) -> AppResult<Page<Customer>> {
        let mut stmt = self.select_all.clone();
        stmt.set_page_size(page_size);
        let (result, paging_resp) = self
            .db
            .session()
            .execute_single_page(&stmt, (), paging::decode_token(page_token)?)
            .await?;
        let items = result
            .into_rows_result()?
            .rows::<CustomerRow>()?
            .map(|r| r.map(Customer::from))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Page {
            items,
            next_page_token: paging::next_token(paging_resp),
        })
    }

    async fn list_all(&self) -> AppResult<Vec<Customer>> {
        let pager = self
            .db
            .session()
            .execute_iter(self.select_all.clone(), ())
            .await?;
        let rows: Vec<CustomerRow> = pager.rows_stream::<CustomerRow>()?.try_collect().await?;
        Ok(rows.into_iter().map(Customer::from).collect())
    }

    async fn reserve_email(
        &self,
        email: &str,
        customer_id: Uuid,
        full_name: &str,
    ) -> AppResult<bool> {
        let outcome = self
            .db
            .execute_lwt(&self.reserve_email, (email, customer_id, full_name))
            .await?;
        Ok(outcome.applied)
    }

    async fn rename_email_owner(
        &self,
        email: &str,
        customer_id: Uuid,
        full_name: &str,
    ) -> AppResult<bool> {
        let outcome = self
            .db
            .execute_lwt(&self.rename_email_owner, (full_name, email, customer_id))
            .await?;
        Ok(outcome.applied)
    }

    async fn release_email(&self, email: &str, customer_id: Uuid) -> AppResult<bool> {
        let outcome = self
            .db
            .execute_lwt(&self.release_email, (email, customer_id))
            .await?;
        Ok(outcome.applied)
    }

    async fn save(&self, c: &Customer) -> AppResult<()> {
        let values = (
            c.customer_id,
            &c.full_name,
            &c.email,
            &c.phone,
            &c.address,
            &c.city,
            c.created_at,
            c.updated_at,
        );
        self.db
            .session()
            .execute_unpaged(&self.upsert, values)
            .await?;
        Ok(())
    }

    async fn delete(&self, id: Uuid) -> AppResult<()> {
        self.db
            .session()
            .execute_unpaged(&self.delete, (id,))
            .await?;
        Ok(())
    }
}
