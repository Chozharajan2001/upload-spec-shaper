use std::fmt;

/// §2.2 validation errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    UnsupportedSchemaVersion(u8),
    EmptySpec,
    ZeroMaxBytes,
    ZeroDimension(&'static str),
    ZeroDpi,
    NonFiniteAspect,
    NonPositiveAspect,
    UnitOverflow,
    DimensionOverflow,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchemaVersion(v) => write!(f, "unsupported schema version {v}"),
            Self::EmptySpec => write!(f, "no constraints found"),
            Self::ZeroMaxBytes => write!(f, "max size must be greater than zero"),
            Self::ZeroDimension(field) => write!(f, "{field} must be greater than zero"),
            Self::ZeroDpi => write!(f, "DPI must be greater than zero"),
            Self::NonFiniteAspect => write!(f, "aspect ratio is not finite"),
            Self::NonPositiveAspect => write!(f, "aspect ratio must be greater than zero"),
            Self::UnitOverflow => write!(f, "size value is too large"),
            Self::DimensionOverflow => write!(f, "dimension value is too large"),
        }
    }
}

/// §2.3 parse errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Conflicting {
        field: &'static str,
        values: Vec<String>,
    },
    UnparsedClause(String),
    UnsupportedRequirement(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflicting { field, values } => {
                write!(f, "conflicting {field} values: {}", values.join(", "))
            }
            Self::UnparsedClause(text) => write!(f, "could not understand: {text}"),
            Self::UnsupportedRequirement(text) => write!(f, "unsupported requirement: {text}"),
        }
    }
}

/// §2.4 pipeline errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PipelineError {
    InputTooLarge,
    UnsupportedInputFormat(String),
    InvalidInput(String),
    ImpossibleConstraint,
    EncodeFailed,
}

impl fmt::Display for PipelineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge => write!(f, "input exceeds supported size limits"),
            Self::UnsupportedInputFormat(fmt) => write!(f, "unsupported input format: {fmt}"),
            Self::InvalidInput(m) => write!(f, "invalid input: {m}"),
            Self::ImpossibleConstraint => {
                write!(f, "constraints cannot be satisfied simultaneously")
            }
            Self::EncodeFailed => write!(f, "encoding failed"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Parse(ParseError),
    Validation(ValidationError),
    Pipeline(PipelineError),
}

impl Error {
    /// Stable kind name used by CLI exit mapping (§2.6) and test fixtures.
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Parse(ParseError::Conflicting { .. }) => "Conflicting",
            Self::Parse(ParseError::UnparsedClause(_)) => "UnparsedClause",
            Self::Parse(ParseError::UnsupportedRequirement(_)) => "UnsupportedRequirement",
            Self::Validation(ValidationError::UnsupportedSchemaVersion(_)) => {
                "UnsupportedSchemaVersion"
            }
            Self::Validation(ValidationError::EmptySpec) => "EmptySpec",
            Self::Validation(ValidationError::ZeroMaxBytes) => "ZeroMaxBytes",
            Self::Validation(ValidationError::ZeroDimension(_)) => "ZeroDimension",
            Self::Validation(ValidationError::ZeroDpi) => "ZeroDpi",
            Self::Validation(ValidationError::NonFiniteAspect) => "NonFiniteAspect",
            Self::Validation(ValidationError::NonPositiveAspect) => "NonPositiveAspect",
            Self::Validation(ValidationError::UnitOverflow) => "UnitOverflow",
            Self::Validation(ValidationError::DimensionOverflow) => "DimensionOverflow",
            Self::Pipeline(PipelineError::InputTooLarge) => "InputTooLarge",
            Self::Pipeline(PipelineError::UnsupportedInputFormat(_)) => "UnsupportedInputFormat",
            Self::Pipeline(PipelineError::InvalidInput(_)) => "InvalidInput",
            Self::Pipeline(PipelineError::ImpossibleConstraint) => "ImpossibleConstraint",
            Self::Pipeline(PipelineError::EncodeFailed) => "EncodeFailed",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(e) => write!(f, "{e}"),
            Self::Validation(e) => write!(f, "{e}"),
            Self::Pipeline(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<ParseError> for Error {
    fn from(e: ParseError) -> Self {
        Self::Parse(e)
    }
}

impl From<PipelineError> for Error {
    fn from(e: PipelineError) -> Self {
        Self::Pipeline(e)
    }
}

impl From<ValidationError> for Error {
    fn from(e: ValidationError) -> Self {
        Self::Validation(e)
    }
}
