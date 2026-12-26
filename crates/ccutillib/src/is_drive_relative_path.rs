pub(crate) fn is_drive_relative_path(path: &str) -> bool {
    path.strip_prefix(|first: char| first.is_ascii_alphabetic())
        .and_then(|rest| rest.strip_prefix(':'))
        .is_some_and(|rest| !rest.starts_with(['/', '\\']))
}
