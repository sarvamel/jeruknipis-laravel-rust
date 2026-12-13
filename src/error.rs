/// A `Result` whose error is [`JerukError`].
pub type JerukResult<T> = Result<T, JerukError>;

/// Why an outlet operation did not succeed.
#[derive(Clone, Debug, thiserror::Error)]
pub enum JerukError {
    /// A key was empty, longer than 150 bytes, or contained whitespace.
    #[error("invalid key `{key}`")]
    InvalidKey {
        /// The rejected key.
        key: String,
    },
    /// A name was empty or longer than 255 bytes.
    #[error("invalid name `{name}`")]
    InvalidName {
        /// The rejected name.
        name: String,
    },
    /// A timezone was empty, too long, or contained whitespace.
    #[error("invalid timezone `{timezone}`")]
    InvalidTimezone {
        /// The rejected timezone.
        timezone: String,
    },
    /// A rate in basis points was outside `0..=10000`.
    #[error("invalid rate {rate} basis points")]
    InvalidRate {
        /// The rejected rate.
        rate: i64,
    },
    /// A cash amount was outside its allowed range.
    #[error("invalid cash amount {0}")]
    InvalidAmount(i64),
    /// The key already belongs to another row.
    #[error("key `{key}` already exists")]
    DuplicateKey {
        /// The duplicate key.
        key: String,
    },
    /// No outlet has this ID.
    #[error("outlet {0} does not exist")]
    OutletNotFound(i64),
    /// No register has this ID.
    #[error("register {0} does not exist")]
    RegisterNotFound(i64),
    /// The outlet is inactive.
    #[error("outlet {0} is inactive")]
    OutletInactive(i64),
    /// The register is inactive.
    #[error("register {0} is inactive")]
    RegisterInactive(i64),
    /// The register belongs to another outlet.
    #[error("register {register} belongs to outlet {actual}, not outlet {expected}")]
    RegisterOutletMismatch {
        /// The register ID.
        register: i64,
        /// The outlet the caller named.
        expected: i64,
        /// The outlet that owns the register.
        actual: i64,
    },
    /// No shift has this ID.
    #[error("shift {0} does not exist")]
    ShiftNotFound(i64),
    /// The register already has an open shift.
    #[error("register {0} already has an open shift")]
    ShiftAlreadyOpen(i64),
    /// The shift is closed.
    #[error("shift {0} is closed")]
    ShiftClosed(i64),
    /// No staff contact has this ID.
    #[error("staff contact {0} does not exist")]
    StaffNotFound(i64),
    /// The contact is not staff.
    #[error("contact {0} is not staff")]
    NotStaff(i64),
    /// The currency code was not three ASCII uppercase letters.
    #[error("invalid currency `{currency}`: {reason}")]
    InvalidCurrency {
        /// The rejected code.
        currency: String,
        /// Why the currency package rejected it.
        reason: String,
    },
    /// The framework failed.
    #[error("the outlet store failed: {0}")]
    Database(laravel::Error),
}

impl From<laravel::Error> for JerukError {
    fn from(error: laravel::Error) -> Self {
        Self::Database(error)
    }
}

pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> JerukResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<JerukError>() {
            return error.clone();
        }
        JerukError::Database(error)
    })
}
