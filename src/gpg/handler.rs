use gpgme::{Subkey, UserIdSignature};
use jiff::fmt::strtime;
use jiff::Timestamp;
use std::time::SystemTime;

/// Returns the flags of the given subkey.
///
/// * `S`: sign
/// * `C`: certify
/// * `E`: encrypt
/// * `A`: authenticate
pub fn get_subkey_flags(subkey: Subkey) -> String {
	format!(
		"{}{}{}{}",
		if subkey.can_sign() { "s" } else { "-" },
		if subkey.can_certify() { "c" } else { "-" },
		if subkey.can_encrypt() { "e" } else { "-" },
		if subkey.can_authenticate() { "a" } else { "-" },
	)
}

/// Formats the given time in UTC.
///
/// Returns `[?]` if the time cannot be represented.
fn format_time(date: SystemTime, format: &str) -> String {
	Timestamp::try_from(date)
		.and_then(|timestamp| strtime::format(format, timestamp))
		.unwrap_or_else(|_| String::from("[?]"))
}

/// Returns time information about the given subkey.
///
/// * creation time
/// * expiration time
/// * is the key expired/revoked/disabled/invalid/qualified?
pub fn get_subkey_time(subkey: Subkey, format: &str) -> String {
	format!(
		"({}){}{}{}{}{}{}",
		if let Some(date) = subkey.creation_time() {
			format_time(date, format)
		} else {
			String::from("[?]")
		},
		if let Some(date) = subkey.expiration_time() {
			format!(" ─> ({})", format_time(date, format))
		} else {
			String::new()
		},
		if subkey.is_expired() { " [exp]" } else { "" },
		if subkey.is_revoked() { " [rev]" } else { "" },
		if subkey.is_disabled() { " [d]" } else { "" },
		if subkey.is_invalid() { " [i]" } else { "" },
		if subkey.is_qualified() { " [q]" } else { "" }
	)
}

/// Returns time information about the given signature.
///
/// * creation time
/// * expiration time
/// * is the signature expired/revoked/invalid/non-exportable?
pub fn get_signature_time(signature: UserIdSignature, format: &str) -> String {
	format!(
		"({}){}{}{}{}{}",
		if let Some(date) = signature.creation_time() {
			format_time(date, format)
		} else {
			String::from("[?]")
		},
		if let Some(date) = signature.expiration_time() {
			format!(" ─> ({})", format_time(date, format))
		} else {
			String::new()
		},
		if signature.is_expired() { " [exp]" } else { "" },
		if signature.is_revocation() {
			" [rev]"
		} else {
			""
		},
		if signature.is_invalid() { " [i]" } else { "" },
		if !signature.is_exportable() {
			" [!x]"
		} else {
			""
		},
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pretty_assertions::assert_eq;
	use std::time::Duration;

	#[test]
	fn test_format_time() {
		for (secs, date, year) in [
			(0, "1970-01-01", "1970"),
			// leap day
			(1_709_164_800, "2024-02-29", "2024"),
			// last and first second of a year in UTC
			(1_735_689_599, "2024-12-31", "2024"),
			(1_735_689_600, "2025-01-01", "2025"),
			// latest time that fits in an OpenPGP timestamp
			(u32::MAX.into(), "2106-02-07", "2106"),
		] {
			let time = SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
			assert_eq!(date, format_time(time, "%F"));
			assert_eq!(year, format_time(time, "%Y"));
		}
	}

	#[test]
	fn test_format_time_out_of_range() {
		let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1 << 60);
		assert_eq!("[?]", format_time(time, "%F"));
	}
}
