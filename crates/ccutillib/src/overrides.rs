use crate::Setting;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Overrides {
    bits: i64,
}

impl Overrides {
    pub fn with(self, setting: Setting) -> Overrides {
        Overrides {
            bits: self.bits | setting.bit(),
        }
    }

    pub fn is_on(self, setting: Setting) -> bool {
        self.bits & setting.bit() != 0
    }
}
