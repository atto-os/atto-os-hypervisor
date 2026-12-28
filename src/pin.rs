//! QEMU pin records: every VM records the exact hypervisor build it runs on.

/// Why a QEMU pin record was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinError {
    /// Version string empty or whitespace-only.
    EmptyVersion,
    /// Commit/revision string empty or whitespace-only.
    EmptyCommit,
    /// A field contains interior whitespace (not a clean identifier).
    InteriorWhitespace,
}

impl core::fmt::Display for PinError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let msg = match self {
            PinError::EmptyVersion => "qemu pin version is empty",
            PinError::EmptyCommit => "qemu pin commit is empty",
            PinError::InteriorWhitespace => "qemu pin field contains interior whitespace",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for PinError {}

/// An immutable record of the QEMU build a VM was created under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QemuPin {
    /// Upstream QEMU version, e.g. `"9.1.2"`.
    pub version: String,
    /// Pinned revision identifier (commit sha or tag), e.g. `"v9.1.2-atto-os-1"`.
    pub commit: String,
}

impl QemuPin {
    pub fn new(version: impl Into<String>, commit: impl Into<String>) -> Self {
        Self { version: version.into(), commit: commit.into() }
    }

    /// Construct and validate in one step.
    pub fn try_new(
        version: impl Into<String>,
        commit: impl Into<String>,
    ) -> Result<Self, PinError> {
        let pin = Self::new(version, commit);
        pin.validate()?;
        Ok(pin)
    }

    /// Validate the record: both fields non-empty, no interior whitespace.
    pub fn validate(&self) -> Result<(), PinError> {
        validate_field(&self.version, PinError::EmptyVersion)?;
        validate_field(&self.commit, PinError::EmptyCommit)?;
        Ok(())
    }
}

fn validate_field(value: &str, empty: PinError) -> Result<(), PinError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(empty);
    }
    if trimmed.contains(char::is_whitespace) {
        return Err(PinError::InteriorWhitespace);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_pin_passes() {
        let p = QemuPin::new("9.1.2", "v9.1.2-atto-os-1");
        assert_eq!(p.validate(), Ok(()));
    }

    #[test]
    fn empty_fields_fail() {
        assert_eq!(QemuPin::new("", "abc").validate(), Err(PinError::EmptyVersion));
        assert_eq!(QemuPin::new("  ", "abc").validate(), Err(PinError::EmptyVersion));
        assert_eq!(QemuPin::new("9.1.2", "").validate(), Err(PinError::EmptyCommit));
    }

    #[test]
    fn interior_whitespace_fails() {
        assert_eq!(
            QemuPin::new("9.1. 2", "abc").validate(),
            Err(PinError::InteriorWhitespace)
        );
        assert_eq!(
            QemuPin::new("9.1.2", "my commit").validate(),
            Err(PinError::InteriorWhitespace)
        );
    }

    #[test]
    fn pins_are_value_comparable() {
        let a = QemuPin::new("9.1.2", "rev-1");
        let b = QemuPin::new("9.1.2", "rev-1");
        let c = QemuPin::new("9.1.2", "rev-2");
        assert_eq!(a, b);
        assert_ne!(a, c);
    }
}