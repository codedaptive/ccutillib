use crate::{Overrides, Setting};

impl Overrides {
    pub fn is_on(self, setting: Setting) -> bool {
        self.bits & setting.bit() != 0
    }
}
