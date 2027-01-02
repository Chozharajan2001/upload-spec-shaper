use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, OutputError, PipelineError, VerificationError};
use crate::output;
use crate::pipeline;
use crate::spec::{DimConstraint, DpiConstraint, OutputFormat, Spec};
use crate::verify::{human_bytes, VerificationReport};

const USAGE: &str =
    "Usage: specshape <INPUT> (--to \"<requirements>\" | --spec <FILE.json>) [--output <PATH>] [--dry-run]\n";

#[derive(Debug)]
pub struct CliOutcome {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

fn usage_err(reason: &str) -> CliOutcome {
    CliOutcome {
        code: 1,
        stdout: String::new(),
        stderr: format!("error: Usage: {reason}\n\n{USAGE}"),
    }
}

fn fail(e: Error) -> CliOutcome {
    CliOutcome {
        code: exit_code(&e),
        stdout: String::new(),
        stderr: format!("error: {}: {}\n", e.kind_name(), e),
    }
}

fn exit_code(e: &Error) -> i32 {
    match e {
        Error::Parse(_) => 3,
        Error::Validation(_) => 1,
        Error::Pipeline(p) => match p {
            PipelineError::InputTooLarge
            | PipelineError::UnsupportedInputFormat(_)
            | PipelineError::InvalidInput(_) => 2,
            PipelineError::ImpossibleConstraint => 3,
            PipelineError::EncodeFailed => 4,
        },
        Error::Verification(_) => 4,
        Error::Output(o) => match o {
            OutputError::OutputExists(_)
            | OutputError::OutputUnwritable(_)
            | OutputError::OutputIsInput => 2,
            OutputError::WriteFailed(_) => 4,
        },
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConstraint {
    mode: String,
    value: u32,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpec {
    schema_version: u8,
    format: Option<String>,
    max_bytes: Option<u64>,
    width: Option<RawConstraint>,
    height: Option<RawConstraint>,
    aspect_ratio: Option<f64>,
    dpi: Option<RawConstraint>,
}

fn raw_dim(c: &RawConstraint) -> Result<DimConstraint, String> {
    match c.mode.as_str() {
        "exact" => Ok(DimConstraint::Exact(c.value)),
        "at_most" => Ok(DimConstraint::AtMost(c.value)),
        "at_least" => Ok(DimConstraint::AtLeast(c.value)),
        other => Err(format!("unknown dimension mode \"{other}\"")),
    }
}

fn raw_to_spec(raw: RawSpec) -> Result<Spec, String> {
    let mut s = Spec::new();
    s.schema_version = raw.schema_version;
    if let Some(f) = raw.format {
        s.format = Some(match f.as_str() {
            "jpeg" | "jpg" => OutputFormat::Jpeg,
            "png" => OutputFormat::Png,
            "webp" => OutputFormat::Webp,
            "bmp" => OutputFormat::Bmp,
            "gif" => OutputFormat::Gif,
            other => return Err(format!("unknown format \"{other}\"")),
        });
    }
    s.max_bytes = raw.max_bytes;
    if let Some(w) = &raw.width {
        s.width = Some(raw_dim(w)?);
    }
    if let Some(h) = &raw.height {
        s.height = Some(raw_dim(h)?);
    }
    s.aspect_ratio = raw.aspect_ratio;
    if let Some(d) = &raw.dpi {
        s.dpi = Some(match d.mode.as_str() {
            "exact" => DpiConstraint::Exact(d.value),
            "at_least" => DpiConstraint::AtLeast(d.value),
            other => return Err(format!("unknown dpi mode \"{other}\"")),
        });
    }
    Ok(s)
}

fn field_label(field: &str) -> &'static str {
    match field {
        "format" => "Format",
        "max_bytes" => "File size",
        "dimensions" => "Dimensions",
        "aspect_ratio" => "Aspect ratio",
        "dpi" => "DPI",
        _ => "Check",
    }
}

fn display_actual(check: &crate::verify::FieldCheck) -> String {
    if check.field == "format" {
        match check.actual.as_str() {
            "jpeg" => "JPEG".to_string(),
            "png" => "PNG".to_string(),
            "webp" => "WebP".to_string(),
            "bmp" => "BMP".to_string(),
            "gif" => "GIF".to_string(),
            other => other.to_string(),
        }
    } else {
        check.actual.clone()
    }
}

fn render_checks(report: &VerificationReport) -> String {
    let mut out = String::new();
    for c in &report.checks {
        let symbol = if c.passed { "✓" } else { "✗" };
        out.push_str(&format!(
            "  {symbol} {:<14}{:<22}required: {}\n",
            field_label(c.field),
            display_actual(c),
            c.required
        ));
    }
    out
}

fn probe_format_name(format: image::ImageFormat) -> String {
    match format {
        image::ImageFormat::Jpeg => "JPEG".to_string(),
        image::ImageFormat::Png => "PNG".to_string(),
        image::ImageFormat::WebP => "WebP".to_string(),
        image::ImageFormat::Gif => "GIF".to_string(),
        image::ImageFormat::Bmp => "BMP".to_string(),
        image::ImageFormat::Tiff => "TIFF".to_string(),
        image::ImageFormat::Pnm => "PNM".to_string(),
        other => format!("{other:?}"),
    }
}

fn render_preview(
    input_path: &Path,
    info: &pipeline::ProbeInfo,
    nbytes: usize,
    spec: &Spec,
) -> String {
    let mut out = format!(
        "{} \u{00B7} {} \u{00B7} {} \u{00B7} {}\u{00D7}{}\n",
        input_path.display(),
        probe_format_name(info.format),
        human_bytes(nbytes as u64),
        info.width,
        info.height
    );
    out.push_str("\u{2713} Understood rules\n");
    for (label, value) in crate::verify::spec_rows(spec) {
        out.push_str(&format!("  {label:<12} {value}\n"));
    }
    out
}

struct ParsedArgs {
    input: PathBuf,
    source: Source,
    output: Option<PathBuf>,
    dry_run: bool,
}

enum Source {
    To(String),
    SpecFile(PathBuf),
}

fn parse_args(args: &[String]) -> Result<ParsedArgs, CliOutcome> {
    let mut input: Option<PathBuf> = None;
    let mut to: Option<String> = None;
    let mut spec_file: Option<PathBuf> = None;
    let mut output: Option<PathBuf> = None;
    let mut dry_run = false;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let (flag, inline_val): (&str, Option<String>) = if let Some(eq) = arg.find('=') {
            if arg.starts_with("--") {
                (&arg[..eq], Some(arg[eq + 1..].to_string()))
            } else {
                (arg.as_str(), None)
            }
        } else {
            (arg.as_str(), None)
        };
        let mut take_value = |name: &str| -> Result<String, CliOutcome> {
            if let Some(v) = &inline_val {
                return Ok(v.clone());
            }
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| usage_err(&format!("{name} requires a value")))
        };
        match flag {
            "--help" | "-h" => {
                return Err(CliOutcome {
                    code: 0,
                    stdout: format!(
                    "{USAGE}\nShape a file to a portal's requirements, locally and verifiably.\n"
                ),
                    stderr: String::new(),
                })
            }
            "--to" => {
                let v = take_value("--to")?;
                if to.is_some() {
                    return Err(usage_err("--to given more than once"));
                }
                to = Some(v);
            }
            "--spec" => {
                let v = take_value("--spec")?;
                if spec_file.is_some() {
                    return Err(usage_err("--spec given more than once"));
                }
                spec_file = Some(PathBuf::from(v));
            }
            "--dry-run" => {
                if inline_val.is_some() {
                    return Err(usage_err("--dry-run takes no value"));
                }
                if dry_run {
                    return Err(usage_err("--dry-run given more than once"));
                }
                dry_run = true;
            }
            "--output" => {
                let v = take_value("--output")?;
                if output.is_some() {
                    return Err(usage_err("--output given more than once"));
                }
                output = Some(PathBuf::from(v));
            }
            _ if flag.starts_with('-') => {
                return Err(usage_err(&format!("unknown argument {flag}")));
            }
            _ => {
                if input.is_some() {
                    return Err(usage_err("exactly one INPUT is required"));
                }
                input = Some(PathBuf::from(arg.clone()));
            }
        }
        i += 1;
    }
    let input = match input {
        Some(p) => p,
        None => return Err(usage_err("missing INPUT")),
    };
    let source = match (to, spec_file) {
        (Some(t), None) => Source::To(t),
        (None, Some(p)) => Source::SpecFile(p),
        (Some(_), Some(_)) => {
            return Err(usage_err("give exactly one of --to or --spec"));
        }
        (None, None) => {
            return Err(usage_err("give exactly one of --to or --spec"));
        }
    };
    if dry_run && output.is_some() {
        return Err(usage_err("--output cannot be used with --dry-run"));
    }
    Ok(ParsedArgs {
        input,
        source,
        output,
        dry_run,
    })
}

/// Full CLI logic, testable without a process (spec §2.6).
pub fn run_args(args: Vec<String>) -> CliOutcome {
    let parsed = match parse_args(&args) {
        Ok(p) => p,
        Err(outcome) => return outcome,
    };

    let spec: Spec = match &parsed.source {
        Source::To(text) => match crate::parse::parse(text) {
            Ok(s) => s,
            Err(e) => return fail(e),
        },
        Source::SpecFile(path) => {
            let content = match std::fs::read_to_string(path) {
                Ok(c) => c,
                Err(e) => {
                    return CliOutcome {
                        code: 1,
                        stdout: String::new(),
                        stderr: format!(
                            "error: SpecFile: could not read spec file {}: {e}\n",
                            path.display()
                        ),
                    }
                }
            };
            let raw: RawSpec = match serde_json::from_str(&content) {
                Ok(r) => r,
                Err(e) => {
                    return CliOutcome {
                        code: 1,
                        stdout: String::new(),
                        stderr: format!("error: SpecFile: invalid spec file: {e}\n"),
                    }
                }
            };
            match raw_to_spec(raw) {
                Ok(s) => match s.validate() {
                    Ok(()) => s,
                    Err(e) => return fail(e.into()),
                },
                Err(msg) => {
                    return CliOutcome {
                        code: 1,
                        stdout: String::new(),
                        stderr: format!("error: SpecFile: {msg}\n"),
                    }
                }
            }
        }
    };

    let input_path: &Path = &parsed.input;
    let input_bytes = match std::fs::read(input_path) {
        Ok(b) => b,
        Err(e) => {
            return fail(
                PipelineError::InvalidInput(format!(
                    "could not read input {}: {e}",
                    input_path.display()
                ))
                .into(),
            )
        }
    };

    let info = match pipeline::probe(&input_bytes) {
        Ok(i) => i,
        Err(e) => return fail(e),
    };
    let preview = render_preview(input_path, &info, input_bytes.len(), &spec);
    if parsed.dry_run {
        return CliOutcome {
            code: 0,
            stdout: format!("{preview}Dry run \u{2014} no file written.\n"),
            stderr: String::new(),
        };
    }
    let fail_after_preview = |e: Error| CliOutcome {
        code: exit_code(&e),
        stdout: preview.clone(),
        stderr: format!("error: {}: {}\n", e.kind_name(), e),
    };

    // Explicit-output preflight before expensive work (spec §2.6/§2.7).
    let explicit_final: Option<PathBuf> = match &parsed.output {
        Some(p) => match output::plan_explicit(input_path, p) {
            Ok(f) => Some(f),
            Err(e) => return fail_after_preview(e),
        },
        None => None,
    };

    let candidate = match pipeline::transform(&input_bytes, &spec) {
        Ok(c) => c,
        Err(e) => return fail_after_preview(e),
    };
    let report = match crate::verify::verify(&candidate.bytes, &spec, candidate.format) {
        Ok(r) => r,
        Err(e) => {
            if let Error::Verification(VerificationError::Mismatch(report)) = &e {
                return CliOutcome {
                    code: 4,
                    stdout: preview.clone(),
                    stderr: format!(
                        "error: {}: {}
{}",
                        e.kind_name(),
                        e,
                        render_checks(report)
                    ),
                };
            }
            return fail_after_preview(e);
        }
    };

    let final_path = match explicit_final {
        Some(p) => p,
        None => match output::plan_default(input_path, candidate.format) {
            Ok(p) => p,
            Err(e) => return fail_after_preview(e),
        },
    };
    if let Err(e) = output::write_atomic(&final_path, &candidate.bytes) {
        return fail_after_preview(e);
    }

    CliOutcome {
        code: 0,
        stdout: format!(
            "{}{} ({})\n{}",
            preview,
            final_path.display(),
            human_bytes(candidate.bytes.len() as u64),
            render_checks(&report)
        ),
        stderr: String::new(),
    }
}

/// Process entry: collect argv, run, print outcome, return exit code (spec §2.6).
pub fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = run_args(args);
    if !outcome.stdout.is_empty() {
        print!("{}", outcome.stdout);
    }
    if !outcome.stderr.is_empty() {
        eprint!("{}", outcome.stderr);
    }
    outcome.code
}
