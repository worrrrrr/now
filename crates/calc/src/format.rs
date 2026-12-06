use rust_decimal::Decimal;

/// Canonical, locale-free representation: no trailing zeros, no exponent notation, no negative zero.
pub fn canonical(value: Decimal) -> String {
    let normalized = value.normalize();
    if normalized.is_zero() {
        return "0".to_string();
    }
    normalized.to_string()
}
