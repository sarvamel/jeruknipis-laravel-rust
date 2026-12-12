/// The values needed to create a register.
#[derive(Clone, Debug)]
pub struct NewRegister {
    /// The key, unique within the outlet.
    pub key: String,
    /// The display name.
    pub name: String,
    /// Whether the register starts active.
    pub active: bool,
}

impl NewRegister {
    /// An active register with only the required key and name.
    pub fn new(key: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            active: true,
        }
    }

    /// Set whether the register starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
