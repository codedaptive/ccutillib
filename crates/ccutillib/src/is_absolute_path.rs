pub(crate) fn is_absolute_path(path: &str) -> bool {
    path.strip_prefix(|first: char| first.is_ascii_alphabetic())
        .and_then(|rest| rest.strip_prefix(':'))
        .unwrap_or(path)
        .starts_with(['/', '\\'])
}
