use crate::error::ValidationError;

/// Output format candidates (spec §2.2; final enablement in §2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Jpeg,
    Png,
    Webp,
    Bmp,
    Gif,
}

impl OutputFormat {
    pub fn canonical_name(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Bmp => "bmp",
            Self::Gif => "gif",
        }
    }
}

/// One-sided dimension constraint (§2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DimConstraint {
    Exact(u32),
    AtMost(u32),
    AtLeast(u32),
}

impl DimConstraint {
    pub fn value(self) -> u32 {
        match self {
            Self::Exact(v) | Self::AtMost(v) | Self::AtLeast(v) => v,
        }
    }
    pub fn mode_name(self) -> &'static str {
        match self {
            Self::Exact(_) => "exact",
            Self::AtMost(_) => "at_most",
            Self::AtLeast(_) => "at_least",
        }
    }
}

/// DPI constraint (§2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DpiConstraint {
    AtLeast(u32),
    Exact(u32),
}

impl DpiConstraint {
    pub fn value(self) -> u32 {
        match self {
            Self::AtLeast(v) | Self::Exact(v) => v,
        }
    }
}

/// Structured portal requirements — the contract between parser, pipeline, verification.
#[derive(Debug, Clone, PartialEq)]
pub struct Spec {
    pub schema_version: u8,
    pub format: Option<OutputFormat>,
    pub max_bytes: Option<u64>,
    pub width: Option<DimConstraint>,
    pub height: Option<DimConstraint>,
    pub aspect_ratio: Option<f64>,
    pub dpi: Option<DpiConstraint>,
}

impl Spec {
    pub const SCHEMA_VERSION: u8 = 1;

    pub fn new() -> Self {
        Self {
            schema_version: Self::SCHEMA_VERSION,
            format: None,
            max_bytes: None,
            width: None,
            height: None,
            aspect_ratio: None,
            dpi: None,
        }
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.schema_version != Self::SCHEMA_VERSION {
            return Err(ValidationError::UnsupportedSchemaVersion(
                self.schema_version,
            ));
        }
        if self.format.is_none()
            && self.max_bytes.is_none()
            && self.width.is_none()
            && self.height.is_none()
            && self.aspect_ratio.is_none()
            && self.dpi.is_none()
        {
            return Err(ValidationError::EmptySpec);
        }
        if self.max_bytes == Some(0) {
            return Err(ValidationError::ZeroMaxBytes);
        }
        if let Some(d) = self.width {
            if d.value() == 0 {
                return Err(ValidationError::ZeroDimension("width"));
            }
        }
        if let Some(d) = self.height {
            if d.value() == 0 {
                return Err(ValidationError::ZeroDimension("height"));
            }
        }
        if let Some(d) = self.dpi {
            if d.value() == 0 {
                return Err(ValidationError::ZeroDpi);
            }
        }
        if let Some(a) = self.aspect_ratio {
            if !a.is_finite() {
                return Err(ValidationError::NonFiniteAspect);
            }
            if a <= 0.0 {
                return Err(ValidationError::NonPositiveAspect);
            }
        }
        Ok(())
    }
}

impl Default for Spec {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_spec_rejected() {
        assert_eq!(Spec::new().validate(), Err(ValidationError::EmptySpec));
    }

    #[test]
    fn valid_minimal_spec_passes() {
        let mut s = Spec::new();
        s.max_bytes = Some(102400);
        assert_eq!(s.validate(), Ok(()));
    }

    #[test]
    fn zero_values_rejected() {
        let mut s = Spec::new();
        s.max_bytes = Some(0);
        assert_eq!(s.validate(), Err(ValidationError::ZeroMaxBytes));
        let mut s = Spec::new();
        s.width = Some(DimConstraint::Exact(0));
        assert_eq!(s.validate(), Err(ValidationError::ZeroDimension("width")));
        let mut s = Spec::new();
        s.dpi = Some(DpiConstraint::AtLeast(0));
        assert_eq!(s.validate(), Err(ValidationError::ZeroDpi));
    }

    #[test]
    fn aspect_must_be_finite_positive() {
        let mut s = Spec::new();
        s.aspect_ratio = Some(f64::INFINITY);
        assert_eq!(s.validate(), Err(ValidationError::NonFiniteAspect));
        let mut s = Spec::new();
        s.aspect_ratio = Some(0.0);
        assert_eq!(s.validate(), Err(ValidationError::NonPositiveAspect));
        let mut s = Spec::new();
        s.aspect_ratio = Some(-1.5);
        assert_eq!(s.validate(), Err(ValidationError::NonPositiveAspect));
    }

    #[test]
    fn schema_version_checked() {
        let mut s = Spec::new();
        s.schema_version = 99;
        s.max_bytes = Some(1);
        assert_eq!(
            s.validate(),
            Err(ValidationError::UnsupportedSchemaVersion(99))
        );
    }
}
