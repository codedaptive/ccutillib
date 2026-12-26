use crate::Setting;

impl Setting {
    pub(crate) fn bit(self) -> i64 {
        1 << self as i64
    }
}
