/// The values needed to open a shift.
#[derive(Clone, Debug)]
pub struct OpenShift {
    /// The stable shift key.
    pub key: String,
    /// The outlet that owns the shift.
    pub outlet_id: i64,
    /// The register the shift runs on.
    pub register_id: i64,
    /// The staff contact who runs the shift.
    pub staff_contact_id: i64,
    /// The cash present when the shift opens.
    pub opening_float: i64,
}

impl OpenShift {
    /// A shift with the given float.
    pub fn new(
        key: impl Into<String>,
        outlet_id: i64,
        register_id: i64,
        staff_contact_id: i64,
        opening_float: i64,
    ) -> Self {
        Self {
            key: key.into(),
            outlet_id,
            register_id,
            staff_contact_id,
            opening_float,
        }
    }
}
