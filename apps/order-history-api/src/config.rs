//! Cấu hình đọc từ biến môi trường (nguyên tắc 12-factor app).

use scylla::statement::Consistency;

/// Toàn bộ cấu hình của ứng dụng, được đọc một lần lúc khởi động.
#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub cassandra_nodes: Vec<String>,
    pub keyspace: String,
    pub consistency: Consistency,
    pub auth_secret: String,
    pub admin_password: String,
    pub token_ttl_hours: i64,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let consistency_raw = env_or("CASSANDRA_CONSISTENCY", "LOCAL_QUORUM");
        let consistency = parse_consistency(&consistency_raw).ok_or_else(|| {
            anyhow::anyhow!("CASSANDRA_CONSISTENCY không hợp lệ: {consistency_raw}")
        })?;

        Ok(Self {
            bind_addr: env_or("BIND_ADDR", "0.0.0.0:8080"),
            cassandra_nodes: split_list(&env_or("CASSANDRA_NODES", "127.0.0.1:9042")),
            keyspace: env_or("CASSANDRA_KEYSPACE", "order_history"),
            consistency,
            auth_secret: env_or("AUTH_SECRET", "dev-secret-change-me"),
            admin_password: env_or("ADMIN_PASSWORD", "admin123"),
            token_ttl_hours: env_or("TOKEN_TTL_HOURS", "12").parse().unwrap_or(12),
        })
    }
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn split_list(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

/// Đổi chuỗi (ví dụ "local_quorum") thành mức nhất quán của driver.
pub fn parse_consistency(s: &str) -> Option<Consistency> {
    let level = match s.to_ascii_uppercase().as_str() {
        "ONE" => Consistency::One,
        "TWO" => Consistency::Two,
        "THREE" => Consistency::Three,
        "QUORUM" => Consistency::Quorum,
        "LOCAL_QUORUM" => Consistency::LocalQuorum,
        "EACH_QUORUM" => Consistency::EachQuorum,
        "LOCAL_ONE" => Consistency::LocalOne,
        "ALL" => Consistency::All,
        _ => return None,
    };
    Some(level)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_consistency_levels_case_insensitive() {
        assert_eq!(
            parse_consistency("local_quorum"),
            Some(Consistency::LocalQuorum)
        );
        assert_eq!(parse_consistency("ONE"), Some(Consistency::One));
        assert_eq!(parse_consistency("SERIAL"), None);
    }

    #[test]
    fn splits_node_list() {
        assert_eq!(
            split_list(" a:1 , b:2,, "),
            vec!["a:1".to_string(), "b:2".to_string()]
        );
    }
}
