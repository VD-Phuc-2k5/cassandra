//! Nghiệp vụ khách hàng.
//!
//! Email phải DUY NHẤT nhưng Cassandra không có UNIQUE constraint. Giải pháp: bảng
//! `customers_by_email` + LWT `INSERT ... IF NOT EXISTS` để "giữ chỗ" email trước.
//! Vì LWT không gộp được vào batch nhiều bảng, nếu bước sau lỗi thì thực hiện thao tác
//! bù trừ (compensation — một dạng Saga rút gọn) để trả email lại.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::domain::customer::{Customer, CustomerDraft, CustomerInput};
use crate::domain::validation;
use crate::error::{AppError, AppResult};
use crate::repositories::{DynCustomerRepository, DynOrderRepository};
use crate::services::csv_io;
use crate::util::paging::{page_size, Page};
use crate::util::time::now_ms;

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportRowError {
    pub line: usize,
    pub email: String,
    pub reason: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ImportReport {
    pub total_rows: usize,
    pub imported: usize,
    pub errors: Vec<ImportRowError>,
}

pub struct CustomerService {
    customers: DynCustomerRepository,
    orders: DynOrderRepository,
}

impl CustomerService {
    pub fn new(customers: DynCustomerRepository, orders: DynOrderRepository) -> Self {
        Self { customers, orders }
    }

    pub async fn list(
        &self,
        size: Option<i32>,
        page_token: Option<&str>,
    ) -> AppResult<Page<Customer>> {
        self.customers.list_page(page_size(size), page_token).await
    }

    pub async fn list_all(&self) -> AppResult<Vec<Customer>> {
        self.customers.list_all().await
    }

    pub async fn get(&self, id: Uuid) -> AppResult<Customer> {
        self.customers
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found(format!("Không tìm thấy khách hàng {id}")))
    }

    pub async fn find_by_email(&self, email: &str) -> AppResult<Customer> {
        let email = validation::email(email)?;
        let id = self
            .customers
            .find_id_by_email(&email)
            .await?
            .ok_or_else(|| AppError::not_found(format!("Không có khách hàng với email {email}")))?;
        self.get(id).await
    }

    pub async fn create(&self, input: &CustomerInput) -> AppResult<Customer> {
        let draft = CustomerDraft::try_from(input)?;
        self.create_with_id(Uuid::new_v4(), draft).await
    }

    async fn create_with_id(&self, id: Uuid, draft: CustomerDraft) -> AppResult<Customer> {
        // Bước 1 (LWT): giữ chỗ email
        if !self
            .customers
            .reserve_email(&draft.email, id, &draft.full_name)
            .await?
        {
            return Err(AppError::conflict(format!(
                "Email {} đã được sử dụng",
                draft.email
            )));
        }
        let customer = Customer::new(id, draft, now_ms());
        // Bước 2: ghi bản ghi chính; lỗi => bù trừ bước 1
        if let Err(e) = self.customers.save(&customer).await {
            let _ = self.customers.release_email(&customer.email, id).await;
            return Err(e);
        }
        Ok(customer)
    }

    pub async fn update(&self, id: Uuid, input: &CustomerInput) -> AppResult<Customer> {
        let current = self.get(id).await?;
        let updated = current.with_changes(CustomerDraft::try_from(input)?, now_ms());
        let email_changed = updated.email != current.email;

        if email_changed
            && !self
                .customers
                .reserve_email(&updated.email, id, &updated.full_name)
                .await?
        {
            return Err(AppError::conflict(format!(
                "Email {} đã được sử dụng",
                updated.email
            )));
        }
        if let Err(e) = self.customers.save(&updated).await {
            if email_changed {
                let _ = self.customers.release_email(&updated.email, id).await;
            }
            return Err(e);
        }
        if email_changed {
            self.customers.release_email(&current.email, id).await?;
        } else if updated.full_name != current.full_name {
            self.customers
                .rename_email_owner(&updated.email, id, &updated.full_name)
                .await?;
        }
        // Tên KH trong các đơn cũ KHÔNG đổi: đó là ảnh chụp tại thời điểm đặt (như hóa đơn).
        Ok(updated)
    }

    pub async fn delete(&self, id: Uuid) -> AppResult<()> {
        let current = self.get(id).await?;
        if self.orders.customer_has_orders(id).await? {
            return Err(AppError::conflict(
                "Khách hàng đã có đơn hàng — không thể xóa để bảo toàn lịch sử giao dịch",
            ));
        }
        self.customers.delete(id).await?;
        self.customers.release_email(&current.email, id).await?;
        Ok(())
    }

    /// Import CSV QUA tầng nghiệp vụ: mỗi dòng được kiểm tra, ghi cả 2 bảng, chống trùng email.
    pub async fn import_csv(&self, content: &[u8]) -> AppResult<ImportReport> {
        let rows = csv_io::parse_customers(content)?;
        let mut report = ImportReport {
            total_rows: rows.len(),
            imported: 0,
            errors: Vec::new(),
        };
        for (line, parsed) in rows {
            let email = parsed
                .as_ref()
                .map(|(_, input)| input.email.clone())
                .unwrap_or_default();
            let outcome = match parsed {
                Ok((id, input)) => match CustomerDraft::try_from(&input) {
                    Ok(draft) => self
                        .create_with_id(id.unwrap_or_else(Uuid::new_v4), draft)
                        .await
                        .map(|_| ()),
                    Err(e) => Err(e),
                },
                Err(e) => Err(e),
            };
            match outcome {
                Ok(()) => report.imported += 1,
                Err(e) => report.errors.push(ImportRowError {
                    line,
                    email,
                    reason: e.to_string(),
                }),
            }
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::services::fakes::{InMemoryCustomerRepository, InMemoryOrderRepository};

    fn service() -> (
        CustomerService,
        Arc<InMemoryCustomerRepository>,
        Arc<InMemoryOrderRepository>,
    ) {
        let customers = Arc::new(InMemoryCustomerRepository::default());
        let orders = Arc::new(InMemoryOrderRepository::default());
        (
            CustomerService::new(customers.clone(), orders.clone()),
            customers,
            orders,
        )
    }

    fn input(name: &str, email: &str) -> CustomerInput {
        CustomerInput {
            full_name: name.into(),
            email: email.into(),
            phone: None,
            address: None,
            city: None,
        }
    }

    #[tokio::test]
    async fn email_must_be_unique() {
        let (svc, _, _) = service();
        svc.create(&input("Lan", "lan@example.vn")).await.unwrap();
        let err = svc
            .create(&input("Khác", "LAN@example.vn"))
            .await
            .unwrap_err();
        assert!(matches!(err, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn failed_save_releases_reserved_email() {
        let (svc, repo, _) = service();
        repo.fail_next_save();
        assert!(svc.create(&input("Lan", "lan@example.vn")).await.is_err());
        // bù trừ đã trả email => tạo lại được
        assert!(svc.create(&input("Lan", "lan@example.vn")).await.is_ok());
    }

    #[tokio::test]
    async fn changing_email_moves_reservation() {
        let (svc, repo, _) = service();
        let c = svc.create(&input("Lan", "old@example.vn")).await.unwrap();
        svc.update(c.customer_id, &input("Lan", "new@example.vn"))
            .await
            .unwrap();
        assert_eq!(repo.email_owner("old@example.vn"), None);
        assert_eq!(repo.email_owner("new@example.vn"), Some(c.customer_id));
        assert_eq!(
            svc.find_by_email("new@example.vn")
                .await
                .unwrap()
                .customer_id,
            c.customer_id
        );
    }

    #[tokio::test]
    async fn cannot_delete_customer_with_orders() {
        let (svc, _, orders) = service();
        let c = svc.create(&input("Lan", "lan@example.vn")).await.unwrap();
        orders.mark_customer_has_orders(c.customer_id);
        assert!(matches!(
            svc.delete(c.customer_id).await,
            Err(AppError::Conflict(_))
        ));
    }

    #[tokio::test]
    async fn import_reports_each_row() {
        let (svc, _, _) = service();
        let csv = "full_name,email\nAn,an@example.vn\nBình,not-an-email\nAn 2,an@example.vn\n";
        let report = svc.import_csv(csv.as_bytes()).await.unwrap();
        assert_eq!(report.total_rows, 3);
        assert_eq!(report.imported, 1);
        assert_eq!(
            report.errors.iter().map(|e| e.line).collect::<Vec<_>>(),
            vec![3, 4]
        );
    }
}
