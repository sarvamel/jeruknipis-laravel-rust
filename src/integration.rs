//! The consumer integration surface for outlets, registers, and shifts.

use laravel::db::schema::Blueprint;

/// The table that stores outlets.
pub const OUTLET_TABLE: &str = "jeruknipis_outlets";
/// The reference column a consumer adds for an outlet.
pub const OUTLET_COLUMN: &str = "outlet_id";
/// The table that stores registers.
pub const REGISTER_TABLE: &str = "jeruknipis_registers";
/// The reference column a consumer adds for a register.
pub const REGISTER_COLUMN: &str = "register_id";
/// The table that stores shifts.
pub const SHIFT_TABLE: &str = "jeruknipis_shifts";
/// The reference column a consumer adds for a shift.
pub const SHIFT_COLUMN: &str = "shift_id";

/// A typed outlet identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OutletId(i64);

impl OutletId {
    /// Wraps a stored outlet ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<OutletId> for i64 {
    fn from(id: OutletId) -> Self {
        id.get()
    }
}

impl From<i64> for OutletId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A typed register identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RegisterId(i64);

impl RegisterId {
    /// Wraps a stored register ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<RegisterId> for i64 {
    fn from(id: RegisterId) -> Self {
        id.get()
    }
}

impl From<i64> for RegisterId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A typed shift identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ShiftId(i64);

impl ShiftId {
    /// Wraps a stored shift ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<ShiftId> for i64 {
    fn from(id: ShiftId) -> Self {
        id.get()
    }
}

impl From<i64> for ShiftId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to an outlet.
pub trait HasOutlet {
    /// The outlet the model refers to, when one is set.
    fn outlet_id(&self) -> Option<OutletId>;
}

/// A consumer model that refers to a register.
pub trait HasRegister {
    /// The register the model refers to, when one is set.
    fn register_id(&self) -> Option<RegisterId>;
}

/// A consumer model that refers to a shift.
pub trait HasShift {
    /// The shift the model refers to, when one is set.
    fn shift_id(&self) -> Option<ShiftId>;
}

/// Adds the indexed nullable outlet column to a consumer table.
pub fn outlet_column(table: &mut Blueprint) {
    table.big_integer(OUTLET_COLUMN).nullable();
    table.index([OUTLET_COLUMN]);
}

/// Adds the indexed nullable register column to a consumer table.
pub fn register_column(table: &mut Blueprint) {
    table.big_integer(REGISTER_COLUMN).nullable();
    table.index([REGISTER_COLUMN]);
}

/// Adds the indexed nullable shift column to a consumer table.
pub fn shift_column(table: &mut Blueprint) {
    table.big_integer(SHIFT_COLUMN).nullable();
    table.index([SHIFT_COLUMN]);
}
