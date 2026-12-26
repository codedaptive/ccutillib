use crate::{Overrides, Setting};

impl Overrides {
    pub fn with(self, setting: Setting) -> Overrides {
        Overrides {
            bits: self.bits | setting.bit(),
        }
    }
}
