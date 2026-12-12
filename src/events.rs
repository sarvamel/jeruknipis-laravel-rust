//! Shift events dispatched after the write commits.

use laravel::event::Event;

/// A shift was closed and its cash reconciled.
#[derive(Clone, Debug, Event)]
pub struct ShiftClosed {
    /// The closed shift.
    pub shift_id: i64,
    /// The outlet that owns the shift.
    pub outlet_id: i64,
}
