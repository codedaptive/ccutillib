#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Read,
    AdditiveWrite,
    Change,
    Destructive,
}
