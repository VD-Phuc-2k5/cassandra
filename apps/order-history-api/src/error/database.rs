pub(crate) fn is_unavailable(msg: &str) -> bool {
    let lower = msg.to_lowercase();

    ["connection", "unavailable", "timeout"]
        .iter()
        .any(|keyword| lower.contains(keyword))
}
