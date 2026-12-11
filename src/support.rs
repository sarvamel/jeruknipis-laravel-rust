use dukupalembang_laravel::Currency;

use crate::error::{JerukError, JerukResult};
use crate::models::{CashMovement, CashMovementKind, Shift};

const MAX_KEY_BYTES: usize = 150;
const MAX_NAME_BYTES: usize = 255;
const MAX_TIMEZONE_BYTES: usize = 64;
const MAX_REFERENCE_BYTES: usize = 255;

/// The values needed to create an outlet.
#[derive(Clone, Debug)]
pub struct NewOutlet {
    /// The stable outlet key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The IANA timezone name.
    pub timezone: String,
    /// The three-letter currency code.
    pub currency: String,
    /// The default tax rate in basis points.
    pub tax_rate_bps: i64,
    /// The default service charge in basis points.
    pub service_charge_bps: i64,
    /// Whether the outlet starts active.
    pub active: bool,
}

impl NewOutlet {
    /// An active outlet with no tax or service charge.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        timezone: impl Into<String>,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            timezone: timezone.into(),
            currency: currency.into(),
            tax_rate_bps: 0,
            service_charge_bps: 0,
            active: true,
        }
    }

    /// Set the default tax rate in basis points.
    pub fn tax_rate_bps(mut self, rate: i64) -> Self {
        self.tax_rate_bps = rate;
        self
    }

    /// Set the default service charge in basis points.
    pub fn service_charge_bps(mut self, rate: i64) -> Self {
        self.service_charge_bps = rate;
        self
    }

    /// Set whether the outlet starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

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

/// The values needed to record a cash movement.
#[derive(Clone, Debug)]
pub struct NewCashMovement {
    /// Why cash entered or left.
    pub kind: CashMovementKind,
    /// The signed amount in minor units.
    pub amount: i64,
    /// An external reference.
    pub reference: Option<String>,
}

impl NewCashMovement {
    /// A movement of `amount` minor units.
    pub fn new(kind: CashMovementKind, amount: i64) -> Self {
        Self {
            kind,
            amount,
            reference: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}

/// The closed shift and its cash reconciliation.
#[derive(Clone, Debug)]
pub struct ShiftSummary {
    /// The closed shift.
    pub shift: Shift,
    /// The cash expected from the float and movements.
    pub expected_cash: i64,
    /// The cash counted at closing.
    pub counted_cash: i64,
    /// The counted cash minus the expected cash.
    pub difference: i64,
    /// The movements that produced the expected cash.
    pub movements: Vec<CashMovement>,
}

pub(crate) fn normalize_key(value: &str) -> JerukResult<String> {
    let key = value.trim();

    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_whitespace) {
        return Err(JerukError::InvalidKey { key: value.to_owned() });
    }

    Ok(key.to_owned())
}

pub(crate) fn normalize_name(value: &str) -> JerukResult<String> {
    let name = value.trim();

    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(JerukError::InvalidName { name: value.to_owned() });
    }

    Ok(name.to_owned())
}

pub(crate) fn normalize_timezone(value: &str) -> JerukResult<String> {
    let timezone = value.trim();

    if timezone.is_empty() || timezone.len() > MAX_TIMEZONE_BYTES || timezone.chars().any(char::is_whitespace) {
        return Err(JerukError::InvalidTimezone {
            timezone: value.to_owned(),
        });
    }

    Ok(timezone.to_owned())
}

pub(crate) fn normalize_currency(value: &str) -> JerukResult<String> {
    let currency = Currency::new(value.trim(), 0).map_err(|error| JerukError::InvalidCurrency {
        currency: value.to_owned(),
        reason: error.to_string(),
    })?;

    Ok(currency.code().to_owned())
}

pub(crate) fn rate(value: i64) -> JerukResult<i64> {
    if !(0..=10_000).contains(&value) {
        return Err(JerukError::InvalidRate { rate: value });
    }

    Ok(value)
}

pub(crate) fn amount(value: i64) -> JerukResult<i64> {
    if value == 0 {
        return Err(JerukError::InvalidAmount(value));
    }

    Ok(value)
}

pub(crate) fn cash(value: i64) -> JerukResult<i64> {
    if value < 0 {
        return Err(JerukError::InvalidAmount(value));
    }

    Ok(value)
}

pub(crate) fn normalize_reference(value: Option<&str>) -> JerukResult<Option<String>> {
    let Some(value) = value else {
        return Ok(None);
    };
    let reference = value.trim();

    if reference.is_empty() {
        return Ok(None);
    }

    if reference.len() > MAX_REFERENCE_BYTES {
        return Err(JerukError::InvalidKey {
            key: reference.to_owned(),
        });
    }

    Ok(Some(reference.to_owned()))
}
