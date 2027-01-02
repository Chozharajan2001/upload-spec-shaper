use std::path::{Path, PathBuf};

use gpui::{
    div, img, px, rgb, size, App, AppContext, Bounds, Context, Entity, ExternalPaths,
    InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled,
    StyledImage, Subscription, Task, Window, WindowBounds, WindowOptions,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    searchable_list::SearchableVec,
    select::{Select, SelectEvent, SelectState},
    ActiveTheme, Disableable, IndexPath, Root, Theme, ThemeMode,
};
use gpui_platform::application;
use upload_spec_shaper::{
    error::Error,
    output, parse, pipeline,
    spec::{DimConstraint, DpiConstraint, OutputFormat, Spec},
    verify::{self, VerificationReport},
};

// ---------------------------------------------------------------------------
// Types shared by the GPUI shell. The shell owns no transformation logic:
// every shape job goes through parse / pipeline / verify / output (spec 2.6).
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Paste,
    Manual,
}

#[derive(Debug, Clone)]
struct InputInfo {
    path: PathBuf,
    format_name: String,
    bytes: u64,
    width: u32,
    height: u32,
}

#[derive(Debug, Clone)]
struct SuccessInfo {
    before: InputInfo,
    output_path: PathBuf,
    output_bytes: u64,
    output_dims: (u32, u32),
    report: VerificationReport,
}

#[derive(Debug, Clone)]
struct FailedInfo {
    error: Error,
    file_summary: String,
    rules_summary: String,
}

enum Phase {
    Editing,
    Processing,
    Success(Box<SuccessInfo>),
    Failed(Box<FailedInfo>),
}

struct JobDone {
    before: InputInfo,
    output_path: PathBuf,
    output_bytes: u64,
    output_dims: (u32, u32),
    report: VerificationReport,
}

// ---------------------------------------------------------------------------
// Manual settings (spec 2.6, manual mode): plain values -> same Spec.
// Kept as pure functions so they are unit-testable without a window.
// ---------------------------------------------------------------------------

struct ManualValues {
    format_label: String,
    size_value: String,
    size_unit: String,
    width_value: String,
    width_mode: String,
    height_value: String,
    height_mode: String,
    aspect_value: String,
    dpi_value: String,
    dpi_mode: String,
}

fn parse_u32_field(raw: &str, label: &str, errors: &mut Vec<String>) -> Option<u32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.parse::<u32>() {
        Ok(v) if v > 0 => Some(v),
        _ => {
            errors.push(format!("{label}: enter a whole number greater than 0"));
            None
        }
    }
}

fn dim_from(
    value: &str,
    mode: &str,
    label: &str,
    errors: &mut Vec<String>,
) -> Option<DimConstraint> {
    if value.trim().is_empty() {
        return None;
    }
    if mode == "Any" {
        errors.push(format!(
            "{label}: mode is Any, so clear the number or pick Exact / Max / Min"
        ));
        return None;
    }
    let v = parse_u32_field(value, label, errors)?;
    if v > pipeline::MAX_DIMENSION {
        errors.push(format!(
            "{label}: must be {} px or less (never clamped)",
            pipeline::MAX_DIMENSION
        ));
        return None;
    }
    Some(match mode {
        "Exact" => DimConstraint::Exact(v),
        "At most" => DimConstraint::AtMost(v),
        "At least" => DimConstraint::AtLeast(v),
        _ => DimConstraint::Exact(v),
    })
}

/// Build the one shared Spec from manual controls. Values over the supported
/// caps are errors, never clamped (spec 2.6 manual mode rules).
fn build_manual_spec(m: &ManualValues) -> Result<Spec, Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    let mut spec = Spec::new();

    spec.format = match m.format_label.as_str() {
        "JPEG" => Some(OutputFormat::Jpeg),
        "PNG" => Some(OutputFormat::Png),
        "WebP" => Some(OutputFormat::Webp),
        "BMP" => Some(OutputFormat::Bmp),
        "GIF" => Some(OutputFormat::Gif),
        _ => None,
    };

    let size_text = m.size_value.trim();
    if !size_text.is_empty() {
        let unit: u64 = if m.size_unit == "MB" {
            1_048_576
        } else {
            1_024
        };
        match size_text.parse::<f64>() {
            Ok(v) if v.is_finite() && v > 0.0 => {
                let bytes = (v * unit as f64).round();
                if bytes < 1.0 {
                    errors.push("Max file size: enter a number greater than 0".into());
                } else if bytes > pipeline::MAX_INPUT_BYTES as f64 {
                    errors.push("Max file size: must be 64 MiB or less (never clamped)".into());
                } else {
                    spec.max_bytes = Some(bytes as u64);
                }
            }
            _ => errors.push("Max file size: enter a number greater than 0".into()),
        }
    }

    spec.width = dim_from(&m.width_value, &m.width_mode, "Width", &mut errors);
    spec.height = dim_from(&m.height_value, &m.height_mode, "Height", &mut errors);
    if let (Some(w), Some(h)) = (spec.width, spec.height) {
        if w.value() as u64 * h.value() as u64 > pipeline::MAX_PIXELS {
            errors.push("Width and height together exceed 60 megapixels".into());
        }
    }

    let aspect_text = m.aspect_value.trim();
    if !aspect_text.is_empty() {
        let parsed = if let Some((a, b)) = aspect_text.split_once(':') {
            match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
                (Ok(w), Ok(h)) if w > 0.0 && h > 0.0 => Some(w / h),
                _ => None,
            }
        } else {
            match aspect_text.parse::<f64>() {
                Ok(v) if v > 0.0 => Some(v),
                _ => None,
            }
        };
        match parsed {
            Some(ratio) if ratio.is_finite() && ratio > 0.0 => spec.aspect_ratio = Some(ratio),
            _ => errors.push("Aspect ratio: use w:h like 4:3, numbers greater than 0".into()),
        }
    }

    let dpi_text = m.dpi_value.trim();
    if !dpi_text.is_empty() {
        match parse_u32_field(dpi_text, "DPI", &mut errors) {
            Some(v) if v <= 65_535 => {
                spec.dpi = Some(if m.dpi_mode == "Exact" {
                    DpiConstraint::Exact(v)
                } else {
                    DpiConstraint::AtLeast(v)
                });
            }
            Some(_) => errors.push("DPI: must be 65535 or less (never clamped)".into()),
            None => {}
        }
    }

    if errors.is_empty() {
        if let Err(e) = spec.validate() {
            errors.push(e.to_string());
        }
    }
    if errors.is_empty() {
        Ok(spec)
    } else {
        Err(errors)
    }
}

fn format_name_of(format: image::ImageFormat) -> String {
    match format {
        image::ImageFormat::Jpeg => "JPEG".into(),
        image::ImageFormat::Png => "PNG".into(),
        image::ImageFormat::WebP => "WebP".into(),
        image::ImageFormat::Gif => "GIF".into(),
        image::ImageFormat::Bmp => "BMP".into(),
        image::ImageFormat::Tiff => "TIFF".into(),
        image::ImageFormat::Pnm => "PNM".into(),
        other => format!("{other:?}"),
    }
}

/// Probe a file on disk (size cap checked before reading it whole).
fn load_input(path: &Path) -> Result<InputInfo, Error> {
    let meta = std::fs::metadata(path).map_err(|e| {
        Error::from(upload_spec_shaper::error::PipelineError::InvalidInput(
            format!("could not read input file: {e}"),
        ))
    })?;
    if meta.len() > pipeline::MAX_INPUT_BYTES {
        return Err(upload_spec_shaper::error::PipelineError::InputTooLarge.into());
    }
    let bytes = std::fs::read(path).map_err(|e| {
        Error::from(upload_spec_shaper::error::PipelineError::InvalidInput(
            format!("could not read input file: {e}"),
        ))
    })?;
    let info = pipeline::probe(&bytes)?;
    Ok(InputInfo {
        path: path.to_path_buf(),
        format_name: format_name_of(info.format),
        bytes: bytes.len() as u64,
        width: info.width,
        height: info.height,
    })
}

/// The full local job, run on a background thread: transform, verify, write.
fn run_job(before: InputInfo, spec: Spec) -> Result<JobDone, Error> {
    let bytes = std::fs::read(&before.path).map_err(|e| {
        Error::from(upload_spec_shaper::error::PipelineError::InvalidInput(
            format!("could not read input file: {e}"),
        ))
    })?;
    let candidate = pipeline::transform(&bytes, &spec)?;
    let report = verify::verify(&candidate.bytes, &spec, candidate.format)?;
    let output_path = output::plan_default(&before.path, candidate.format)?;
    output::write_atomic(&output_path, &candidate.bytes)?;
    let output_dims = image::ImageReader::new(std::io::Cursor::new(&candidate.bytes))
        .with_guessed_format()
        .ok()
        .and_then(|r| r.into_dimensions().ok())
        .unwrap_or((0, 0));
    Ok(JobDone {
        output_bytes: candidate.bytes.len() as u64,
        before,
        output_path,
        output_dims,
        report,
    })
}

fn file_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

type StrSelect = SelectState<SearchableVec<&'static str>>;

fn fmt_num(v: f64) -> String {
    if v.fract() == 0.0 {
        format!("{}", v as u64)
    } else {
        let s = format!("{v:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn set_input(e: &Entity<InputState>, v: &str, window: &mut Window, cx: &mut Context<AppView>) {
    let text = v.to_string();
    e.update(cx, |s, cx| s.set_value(text, window, cx));
}

fn set_select(
    e: &Entity<StrSelect>,
    v: &'static str,
    window: &mut Window,
    cx: &mut Context<AppView>,
) {
    e.update(cx, |s, cx| s.set_selected_value(&v, window, cx));
}

struct AppView {
    mode: Mode,
    phase: Phase,
    input_file: Option<InputInfo>,
    req_text: Entity<TextareaState>,
    parsed: Option<Spec>,
    parse_error: Option<Error>,
    format_sel: Entity<StrSelect>,
    size_unit_sel: Entity<StrSelect>,
    width_mode_sel: Entity<StrSelect>,
    height_mode_sel: Entity<StrSelect>,
    dpi_mode_sel: Entity<StrSelect>,
    size_value: Entity<InputState>,
    width_value: Entity<InputState>,
    height_value: Entity<InputState>,
    aspect_value: Entity<InputState>,
    dpi_value: Entity<InputState>,
    format_label: String,
    size_unit: String,
    width_mode: String,
    height_mode: String,
    dpi_mode: String,
    drag_over: bool,
    task: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl AppView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let req_text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(3)
                .placeholder("Paste the rules here, e.g. \"JPEG under 100KB, 200x230 pixels\"")
        });
        let format_sel = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["Keep original", "JPEG", "PNG", "WebP", "BMP", "GIF"]),
                Some(IndexPath::default()),
                window,
                cx,
            )
        });
        let size_unit_sel = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["KB", "MB"]),
                Some(IndexPath::default()),
                window,
                cx,
            )
        });
        let dim_modes = || SearchableVec::new(vec!["Any", "Exact", "At most", "At least"]);
        let width_mode_sel = cx
            .new(|cx| SelectState::new(dim_modes(), Some(IndexPath::default().row(1)), window, cx));
        let height_mode_sel = cx
            .new(|cx| SelectState::new(dim_modes(), Some(IndexPath::default().row(1)), window, cx));
        let dpi_mode_sel = cx.new(|cx| {
            SelectState::new(
                SearchableVec::new(vec!["At least", "Exact"]),
                Some(IndexPath::default()),
                window,
                cx,
            )
        });
        let size_value = cx.new(|cx| InputState::new(window, cx).placeholder("100"));
        let width_value = cx.new(|cx| InputState::new(window, cx).placeholder("200"));
        let height_value = cx.new(|cx| InputState::new(window, cx).placeholder("230"));
        let aspect_value = cx.new(|cx| InputState::new(window, cx).placeholder("4:3"));
        let dpi_value = cx.new(|cx| InputState::new(window, cx).placeholder("300"));

        let mut subs: Vec<Subscription> = Vec::new();
        subs.push(cx.subscribe(&req_text, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.reparse(cx);
            }
        }));
        subs.push(cx.subscribe(
            &format_sel,
            |this, _, event: &SelectEvent<SearchableVec<&'static str>>, cx| {
                if let SelectEvent::Confirm(Some(v)) = event {
                    this.format_label = v.to_string();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &size_unit_sel,
            |this, _, event: &SelectEvent<SearchableVec<&'static str>>, cx| {
                if let SelectEvent::Confirm(Some(v)) = event {
                    this.size_unit = v.to_string();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &width_mode_sel,
            |this, _, event: &SelectEvent<SearchableVec<&'static str>>, cx| {
                if let SelectEvent::Confirm(Some(v)) = event {
                    this.width_mode = v.to_string();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &height_mode_sel,
            |this, _, event: &SelectEvent<SearchableVec<&'static str>>, cx| {
                if let SelectEvent::Confirm(Some(v)) = event {
                    this.height_mode = v.to_string();
                    cx.notify();
                }
            },
        ));
        subs.push(cx.subscribe(
            &dpi_mode_sel,
            |this, _, event: &SelectEvent<SearchableVec<&'static str>>, cx| {
                if let SelectEvent::Confirm(Some(v)) = event {
                    this.dpi_mode = v.to_string();
                    cx.notify();
                }
            },
        ));
        // Manual number fields affect spec validity; refresh on every change.
        for input in [
            &size_value,
            &width_value,
            &height_value,
            &aspect_value,
            &dpi_value,
        ] {
            subs.push(cx.subscribe(input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }));
        }

        Self {
            mode: Mode::Paste,
            phase: Phase::Editing,
            input_file: None,
            req_text,
            parsed: None,
            parse_error: None,
            format_sel,
            size_unit_sel,
            width_mode_sel,
            height_mode_sel,
            dpi_mode_sel,
            size_value,
            width_value,
            height_value,
            aspect_value,
            dpi_value,
            format_label: "Keep original".into(),
            size_unit: "KB".into(),
            width_mode: "Exact".into(),
            height_mode: "Exact".into(),
            dpi_mode: "At least".into(),
            drag_over: false,
            task: None,
            _subs: subs,
        }
    }

    fn reparse(&mut self, cx: &mut Context<Self>) {
        let text = self.req_text.read(cx).value().to_string();
        if text.trim().is_empty() {
            self.parsed = None;
            self.parse_error = None;
            cx.notify();
            return;
        }
        match parse::parse(&text) {
            Ok(spec) => {
                self.parsed = Some(spec);
                self.parse_error = None;
            }
            Err(e) => {
                self.parsed = None;
                self.parse_error = Some(e);
            }
        }
        cx.notify();
    }

    fn current_manual_values(&self, cx: &App) -> ManualValues {
        ManualValues {
            format_label: self.format_label.clone(),
            size_value: self.size_value.read(cx).value().to_string(),
            size_unit: self.size_unit.clone(),
            width_value: self.width_value.read(cx).value().to_string(),
            width_mode: self.width_mode.clone(),
            height_value: self.height_value.read(cx).value().to_string(),
            height_mode: self.height_mode.clone(),
            aspect_value: self.aspect_value.read(cx).value().to_string(),
            dpi_value: self.dpi_value.read(cx).value().to_string(),
            dpi_mode: self.dpi_mode.clone(),
        }
    }

    fn current_spec(&self, cx: &App) -> Result<Spec, String> {
        match self.mode {
            Mode::Paste => match &self.parsed {
                Some(s) => Ok(s.clone()),
                None => Err(self
                    .parse_error
                    .as_ref()
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "Paste the portal rules first".into())),
            },
            Mode::Manual => build_manual_spec(&self.current_manual_values(cx))
                .map_err(|errors| errors.join("; ")),
        }
    }

    fn file_summary(&self) -> String {
        match &self.input_file {
            Some(f) => format!(
                "{} · {} · {} · {}x{}",
                file_label(&f.path),
                f.format_name,
                verify::human_bytes(f.bytes),
                f.width,
                f.height
            ),
            None => "No file chosen".into(),
        }
    }

    fn rules_summary(&self, cx: &App) -> String {
        match self.current_spec(cx) {
            Ok(spec) => {
                let rows: Vec<String> = verify::spec_rows(&spec)
                    .into_iter()
                    .map(|(label, value)| format!("{label}: {value}"))
                    .collect();
                if rows.is_empty() {
                    "No rules yet".into()
                } else {
                    rows.join(" · ")
                }
            }
            Err(e) => e,
        }
    }

    fn apply_loaded(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match load_input(&path) {
            Ok(info) => {
                self.input_file = Some(info);
                self.phase = Phase::Editing;
                self.drag_over = false;
                if self.mode == Mode::Paste {
                    self.reparse(cx);
                } else {
                    cx.notify();
                }
            }
            Err(e) => {
                let failed = FailedInfo {
                    error: e,
                    file_summary: self.file_summary(),
                    rules_summary: self.rules_summary(cx),
                };
                self.phase = Phase::Failed(Box::new(failed));
                self.drag_over = false;
                cx.notify();
            }
        }
    }

    fn pick_file(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Choose a photo".into()),
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                if let Some(first) = paths.into_iter().next() {
                    let _ = this.update(cx, |this, cx| this.apply_loaded(first, cx));
                }
            }
        }));
    }

    fn start_shape(&mut self, cx: &mut Context<Self>) {
        if !matches!(self.phase, Phase::Editing) {
            return;
        }
        let Some(before) = self.input_file.clone() else {
            return;
        };
        let spec = match self.current_spec(cx) {
            Ok(s) => s,
            Err(_) => return,
        };
        let file_summary = self.file_summary();
        let rules_summary = self.rules_summary(cx);
        self.phase = Phase::Processing;
        cx.notify();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { run_job(before, spec) })
                .await;
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(done) => {
                        this.phase = Phase::Success(Box::new(SuccessInfo {
                            before: done.before,
                            output_path: done.output_path,
                            output_bytes: done.output_bytes,
                            output_dims: done.output_dims,
                            report: done.report,
                        }));
                    }
                    Err(e) => {
                        this.phase = Phase::Failed(Box::new(FailedInfo {
                            error: e,
                            file_summary: file_summary.clone(),
                            rules_summary: rules_summary.clone(),
                        }));
                    }
                }
                cx.notify();
            });
        }));
    }

    fn prefill_manual(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.mode = Mode::Manual;
        let text = self.req_text.read(cx).value().to_string();
        let (spec, _) = parse::parse_partial(&text);

        let format_label: &'static str = match spec.format {
            Some(OutputFormat::Jpeg) => "JPEG",
            Some(OutputFormat::Png) => "PNG",
            Some(OutputFormat::Webp) => "WebP",
            Some(OutputFormat::Bmp) => "BMP",
            Some(OutputFormat::Gif) => "GIF",
            None => "Keep original",
        };
        self.format_label = format_label.into();
        set_select(&self.format_sel, format_label, window, cx);

        match spec.max_bytes {
            Some(n) => {
                let (unit, value) = if n >= 1_048_576 && n % 1024 == 0 {
                    ("MB", fmt_num(n as f64 / 1_048_576.0))
                } else {
                    ("KB", fmt_num(n as f64 / 1024.0))
                };
                self.size_unit = unit.into();
                set_select(&self.size_unit_sel, unit, window, cx);
                set_input(&self.size_value, &value, window, cx);
            }
            None => set_input(&self.size_value, "", window, cx),
        }

        let dim_prefill = |value: Option<DimConstraint>| -> (String, &'static str) {
            match value {
                Some(DimConstraint::Exact(v)) => (v.to_string(), "Exact"),
                Some(DimConstraint::AtMost(v)) => (v.to_string(), "At most"),
                Some(DimConstraint::AtLeast(v)) => (v.to_string(), "At least"),
                None => (String::new(), "Exact"),
            }
        };
        let (v, m) = dim_prefill(spec.width);
        self.width_mode = m.into();
        set_select(&self.width_mode_sel, m, window, cx);
        set_input(&self.width_value, &v, window, cx);
        let (v, m) = dim_prefill(spec.height);
        self.height_mode = m.into();
        set_select(&self.height_mode_sel, m, window, cx);
        set_input(&self.height_value, &v, window, cx);

        match spec.aspect_ratio {
            Some(a) => set_input(&self.aspect_value, &fmt_num(a), window, cx),
            None => set_input(&self.aspect_value, "", window, cx),
        }

        match spec.dpi {
            Some(DpiConstraint::AtLeast(v)) => {
                self.dpi_mode = "At least".into();
                set_select(&self.dpi_mode_sel, "At least", window, cx);
                set_input(&self.dpi_value, &v.to_string(), window, cx);
            }
            Some(DpiConstraint::Exact(v)) => {
                self.dpi_mode = "Exact".into();
                set_select(&self.dpi_mode_sel, "Exact", window, cx);
                set_input(&self.dpi_value, &v.to_string(), window, cx);
            }
            None => set_input(&self.dpi_value, "", window, cx),
        }
        cx.notify();
    }

    fn reset(&mut self) {
        self.phase = Phase::Editing;
        self.input_file = None;
        self.parsed = None;
        self.parse_error = None;
        self.drag_over = false;
    }
}
use gpui::{AnyElement, DragMoveEvent, QuitMode, TaskExt};
use gpui_component::Sizable;

const GREEN: u32 = 0x16a34a;
const RED: u32 = 0xdc2626;
const BP_STACK: f32 = 780.0;
const BP_PHONE: f32 = 480.0;

impl AppView {
    fn back_to_editing(&mut self, cx: &mut Context<Self>) {
        self.phase = Phase::Editing;
        cx.notify();
    }

    fn clear_input(&mut self, cx: &mut Context<Self>) {
        self.input_file = None;
        self.phase = Phase::Editing;
        self.drag_over = false;
        cx.notify();
    }

    fn success_path(&self) -> Option<PathBuf> {
        match &self.phase {
            Phase::Success(info) => Some(info.output_path.clone()),
            _ => None,
        }
    }

    fn section_label(&self, cx: &App, text: &str) -> AnyElement {
        div()
            .text_xs()
            .font_weight(gpui::FontWeight::SEMIBOLD)
            .text_color(cx.theme().colors.muted_foreground)
            .child(text.to_uppercase())
            .into_any_element()
    }

    fn dropzone(&self, cx: &mut Context<Self>, phone: bool) -> AnyElement {
        let border_c = cx.theme().colors.border;
        let accent = cx.theme().colors.accent;
        let muted = cx.theme().colors.muted_foreground;
        let mut dz = div()
            .w_full()
            .rounded(px(8.))
            .border_1()
            .border_dashed()
            .border_color(border_c)
            .p(px(18.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _w, cx| {
                if let Some(p) = paths.paths().first().cloned() {
                    this.apply_loaded(p, cx);
                }
            }))
            .on_drag_move(
                cx.listener(|this, _ev: &DragMoveEvent<ExternalPaths>, _w, cx| {
                    if !this.drag_over {
                        this.drag_over = true;
                        cx.notify();
                    }
                }),
            )
            .on_mouse_exit(cx.listener(|this, _ev, _w, cx| {
                if this.drag_over {
                    this.drag_over = false;
                    cx.notify();
                }
            }))
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|this, _ev: &gpui::MouseDownEvent, _w, cx| {
                    if matches!(this.phase, Phase::Editing) && this.input_file.is_none() {
                        this.pick_file(cx);
                    }
                }),
            );
        if self.drag_over {
            dz = dz.bg(accent);
        }
        match &self.input_file {
            Some(info) => {
                let img_el = img(info.path.clone())
                    .h(px(if phone { 150. } else { 180. }))
                    .object_fit(gpui::ObjectFit::Contain);
                let img_el = if phone {
                    img_el.w_full()
                } else {
                    img_el.w(px(252.))
                };
                dz = dz.p(px(8.)).child(img_el).child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(file_label(&info.path)),
                );
            }
            None => {
                dz = dz
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Drop a photo here"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(muted)
                            .child("or click to choose \u{00B7} JPG \u{00B7} PNG \u{00B7} WebP \u{00B7} GIF \u{00B7} BMP \u{00B7} TIFF"),
                    );
            }
        }
        dz.into_any_element()
    }

    fn sidebar(&self, cx: &mut Context<Self>, phone: bool) -> AnyElement {
        let muted = cx.theme().colors.muted_foreground;
        let border_c = cx.theme().colors.border;
        let ent = cx.entity();
        let mut side = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(self.section_label(cx, "Your file"))
            .child(self.dropzone(cx, phone));
        if let Some(info) = &self.input_file {
            let fact_row = |label: &'static str, value: String| {
                div()
                    .flex()
                    .justify_between()
                    .gap(px(10.))
                    .py(px(6.))
                    .border_b_1()
                    .border_color(border_c)
                    .text_xs()
                    .child(div().text_color(muted).child(label))
                    .child(div().font_weight(gpui::FontWeight::MEDIUM).child(value))
            };
            side = side
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(fact_row("Format", info.format_name.clone()))
                        .child(fact_row("File size", verify::human_bytes(info.bytes)))
                        .child(fact_row(
                            "Dimensions",
                            format!("{} \u{00D7} {}", info.width, info.height),
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(muted)
                        .rounded(px(8.))
                        .border_1()
                        .border_color(border_c)
                        .p(px(10.))
                        .child("EXIF metadata is stripped from the output. Original is never modified."),
                );
        } else {
            side = side.child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .rounded(px(8.))
                    .border_1()
                    .border_color(border_c)
                    .p(px(10.))
                    .child("Files are processed locally and never leave this device. You upload the verified copy yourself."),
            );
        }
        let ent_choose = ent.clone();
        let mut row = div().flex().gap(px(8.)).items_center().child(
            Button::new("choose-file")
                .small()
                .label(if self.input_file.is_some() {
                    "Replace"
                } else {
                    "Choose file"
                })
                .on_click(move |_, _, cx| {
                    ent_choose.update(cx, |this, cx| this.pick_file(cx));
                }),
        );
        if self.input_file.is_some() {
            let ent_remove = ent.clone();
            row = row.child(
                Button::new("remove-file")
                    .small()
                    .ghost()
                    .label("Remove")
                    .on_click(move |_, _, cx| {
                        ent_remove.update(cx, |this, cx| this.clear_input(cx));
                    }),
            );
        }
        side.child(row).into_any_element()
    }

    fn mode_tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let border_c = cx.theme().colors.border;
        let accent = cx.theme().colors.accent;
        let muted = cx.theme().colors.muted_foreground;
        let fg = cx.theme().colors.foreground;
        let transparent = cx.theme().transparent;
        let tab = |active: bool, label: &'static str| {
            div()
                .px(px(12.))
                .py(px(8.))
                .cursor_pointer()
                .border_b_2()
                .border_color(if active { accent } else { transparent })
                .text_sm()
                .font_weight(if active {
                    gpui::FontWeight::SEMIBOLD
                } else {
                    gpui::FontWeight::NORMAL
                })
                .text_color(if active { fg } else { muted })
                .child(label)
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, _ev: &gpui::MouseDownEvent, _w, cx| {
                        let target = if label.starts_with("Paste") {
                            Mode::Paste
                        } else {
                            Mode::Manual
                        };
                        this.mode = target;
                        cx.notify();
                    }),
                )
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .border_b_1()
            .border_color(border_c)
            .mb(px(16.))
            .child(tab(self.mode == Mode::Paste, "Paste rules"))
            .child(tab(self.mode == Mode::Manual, "Manual settings"))
            .into_any_element()
    }

    fn paste_body(&self, cx: &mut Context<Self>) -> AnyElement {
        let border_c = cx.theme().colors.border;
        let muted = cx.theme().colors.muted_foreground;
        let ent = cx.entity();
        let mut body = div().flex().flex_col().gap(px(12.)).w_full();
        body = body.child(Textarea::new(&self.req_text).h(px(92.)));

        let mut preview = div()
            .w_full()
            .rounded(px(8.))
            .border_1()
            .border_color(border_c)
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(2.));
        match (&self.parsed, &self.parse_error) {
            (Some(spec), _) => {
                let transform = match (&self.input_file, spec.width, spec.height) {
                    (
                        Some(info),
                        Some(DimConstraint::Exact(tw)),
                        Some(DimConstraint::Exact(th)),
                    ) => Some(format!(
                        "{} \u{00D7} {} \u{2192} {} \u{00D7} {}",
                        info.width, info.height, tw, th
                    )),
                    _ => None,
                };
                let mut head = div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .mb(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(div().text_color(rgb(GREEN)).text_sm().child("\u{2713}"))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child("Understood rules"),
                            ),
                    );
                if let Some(tline) = transform {
                    head = head.child(div().text_xs().text_color(muted).child(tline));
                }
                preview = preview.child(head);
                for (label, value) in verify::spec_rows(spec) {
                    preview = preview.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .py(px(5.))
                            .border_b_1()
                            .border_color(border_c)
                            .text_sm()
                            .child(div().text_color(rgb(GREEN)).child("\u{2713}"))
                            .child(div().w(px(96.)).text_color(muted).child(label.to_string()))
                            .child(div().font_weight(gpui::FontWeight::MEDIUM).child(value)),
                    );
                }
                preview = preview.child(div().text_xs().text_color(muted).pt(px(10.)).child(
                    "Not right? Edit the text to re-parse, or switch to Manual settings above.",
                ));
            }
            (None, Some(e)) => {
                let ent2 = ent.clone();
                preview = preview.border_color(rgb(RED)).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().text_color(rgb(RED)).child("\u{2717}"))
                        .child(div().text_sm().child(e.to_string())),
                );
                preview = preview.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .pt(px(6.))
                        .child(div().text_sm().text_color(muted).child("Not quite right?"))
                        .child(
                            Button::new("try-manual")
                                .small()
                                .ghost()
                                .label("Try manual settings")
                                .on_click(move |_, window, cx| {
                                    ent2.update(cx, |this, cx| this.prefill_manual(window, cx));
                                }),
                        ),
                );
            }
            (None, None) => {
                preview = preview.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(div().text_color(muted).child("\u{24D8}"))
                        .child(div().flex_1().min_w_0().text_sm().text_color(muted).child(
                            "Nothing to parse yet \u{2014} paste the portal\u{2019}s rules above.",
                        )),
                );
            }
        }
        body.child(preview).into_any_element()
    }

    fn manual_body(&self, cx: &mut Context<Self>, narrow: bool) -> AnyElement {
        let muted = cx.theme().colors.muted_foreground;
        let border_c = cx.theme().colors.border;
        let values = self.current_manual_values(cx);
        let build = build_manual_spec(&values);
        let blank = values.size_value.trim().is_empty()
            && values.width_value.trim().is_empty()
            && values.height_value.trim().is_empty()
            && values.aspect_value.trim().is_empty()
            && values.dpi_value.trim().is_empty()
            && values.format_label == "Keep original";

        let label = |text: &'static str| {
            div()
                .w(px(124.))
                .text_sm()
                .text_color(muted)
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(text)
        };
        let hint = |text: &'static str| div().text_xs().text_color(muted).child(text);
        let row = |label_text: &'static str, controls: AnyElement| -> AnyElement {
            if narrow {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .mb(px(12.))
                    .child(label(label_text))
                    .child(controls)
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .mb(px(11.))
                    .child(label(label_text))
                    .child(controls)
                    .into_any_element()
            }
        };

        let mut body = div().flex().flex_col().w_full();
        body = body
            .child(row(
                "Format",
                div()
                    .child(Select::new(&self.format_sel).w(px(170.)))
                    .into_any_element(),
            ))
            .child(row(
                "Max file size",
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Input::new(&self.size_value).w(px(120.)))
                    .child(Select::new(&self.size_unit_sel).w(px(96.)))
                    .child(hint("\u{2264} 64 MiB"))
                    .into_any_element(),
            ))
            .child(row(
                "Width",
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Input::new(&self.width_value).w(px(120.)))
                    .child(Select::new(&self.width_mode_sel).w(px(150.)))
                    .child(hint("\u{2264} 30,000 px"))
                    .into_any_element(),
            ))
            .child(row(
                "Height",
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Input::new(&self.height_value).w(px(120.)))
                    .child(Select::new(&self.height_mode_sel).w(px(150.)))
                    .child(hint("\u{2264} 30,000 px"))
                    .into_any_element(),
            ))
            .child(row(
                "Aspect ratio",
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Input::new(&self.aspect_value).w(px(150.)))
                    .child(hint("optional"))
                    .into_any_element(),
            ))
            .child(row(
                "DPI",
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(Input::new(&self.dpi_value).w(px(120.)))
                    .child(Select::new(&self.dpi_mode_sel).w(px(150.)))
                    .child(hint("\u{2264} 65,535"))
                    .into_any_element(),
            ))
            .child(
                div()
                    .text_xs()
                    .text_color(muted)
                    .border_t_1()
                    .border_color(border_c)
                    .pt(px(11.))
                    .child(
                        "Supported maxima \u{2014} 64 MiB \u{00B7} 30,000 px per side \u{00B7} 60 megapixels together. Values above these are rejected inline, never clamped. Manual settings build the same verified spec as pasted rules.",
                    ),
            );

        let errors: Vec<String> = match &build {
            Err(es) if !blank => es.clone(),
            _ => Vec::new(),
        };
        if !errors.is_empty() {
            let mut box_div = div().flex().flex_col().gap(px(2.)).w_full();
            for e in &errors {
                box_div = box_div.child(
                    div()
                        .text_sm()
                        .text_color(rgb(RED))
                        .child(format!("\u{2717} {e}")),
                );
            }
            body = body.child(div().mt(px(12.)).child(box_div));
        }
        body.into_any_element()
    }

    fn editor_screen(&self, cx: &mut Context<Self>, vw: f32) -> AnyElement {
        let border_c = cx.theme().colors.border;
        let narrow = vw <= BP_STACK;
        let phone = vw <= BP_PHONE;
        let sidebar = self.sidebar(cx, phone);
        let mut main = div().flex().flex_col().p(px(16.)).w_full();
        main = main
            .child(self.section_label(cx, "Portal requirements"))
            .child(div().h(px(8.)))
            .child(self.mode_tabs(cx));
        main = match self.mode {
            Mode::Paste => main.child(self.paste_body(cx)),
            Mode::Manual => main.child(self.manual_body(cx, narrow)),
        };
        if narrow {
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(
                    div()
                        .w_full()
                        .border_b_1()
                        .border_color(border_c)
                        .child(sidebar),
                )
                .child(main)
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_row()
                .w_full()
                .child(
                    div()
                        .w(px(296.))
                        .flex_none()
                        .border_r_1()
                        .border_color(border_c)
                        .child(sidebar),
                )
                .child(div().flex_1().child(main))
                .into_any_element()
        }
    }

    fn bottom_bar(&self, cx: &mut Context<Self>, vw: f32) -> AnyElement {
        let muted = cx.theme().colors.muted_foreground;
        let border_c = cx.theme().colors.border;
        let bg = cx.theme().colors.background;
        let ent = cx.entity();
        let phone = vw <= BP_PHONE;
        let spec_result = self.current_spec(cx);
        let shape_enabled = self.input_file.is_some() && spec_result.is_ok();
        let facts = match &self.input_file {
            Some(f) => format!(
                "{} \u{00B7} {} \u{00D7} {} \u{00B7} {}",
                f.format_name,
                f.width,
                f.height,
                verify::human_bytes(f.bytes)
            ),
            None => "No file selected".to_string(),
        };
        let shape_btn = Button::new("shape")
            .primary()
            .small()
            .label("Shape file \u{2192}")
            .disabled(!shape_enabled)
            .on_click(move |_, _, cx| {
                ent.update(cx, |this, cx| this.start_shape(cx));
            });
        let mut bar = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .w_full()
            .px(px(16.))
            .py(px(8.))
            .border_t_1()
            .border_color(border_c)
            .bg(bg);
        if !phone {
            bar = bar.child(div().text_xs().text_color(muted).child(facts));
            bar = bar.child(div().flex_1());
            if let (Some(_), Err(e)) = (&self.input_file, &spec_result) {
                bar = bar.child(div().text_xs().text_color(rgb(RED)).child(e.clone()));
            }
            bar = bar.child(div().text_xs().text_color(rgb(GREEN)).child("Local only"));
            bar = bar.child(shape_btn);
        } else {
            bar = bar
                .child(div().text_xs().text_color(rgb(GREEN)).child("Local only"))
                .child(div().flex_1().child(shape_btn.w_full()));
        }
        bar.into_any_element()
    }

    fn processing_screen(&self, cx: &mut Context<Self>) -> AnyElement {
        let muted = cx.theme().colors.muted_foreground;
        let accent = cx.theme().colors.accent;
        let border_c = cx.theme().colors.border;
        let rules = self.rules_summary(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(14.))
            .p(px(24.))
            .child(
                div()
                    .text_base()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child("Shaping file\u{2026}"),
            )
            .child(div().text_xs().text_color(muted).child(rules))
            .child(
                div()
                    .w(px(260.))
                    .h(px(4.))
                    .rounded(px(2.))
                    .border_1()
                    .border_color(border_c)
                    .child(div().w(px(90.)).h_full().rounded(px(2.)).bg(accent)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(14.))
                    .text_xs()
                    .child(div().text_color(rgb(GREEN)).child("Read file \u{2713}"))
                    .child(
                        div()
                            .text_color(rgb(GREEN))
                            .child("Understand rules \u{2713}"),
                    )
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Resize & compress"),
                    )
                    .child(div().text_color(muted).child("Verify")),
            )
            .child(
                div().text_xs().text_color(muted).child(
                    "All on this device \u{2014} nothing is uploaded. Usually a few seconds.",
                ),
            )
            .child(
                Button::new("shaping")
                    .primary()
                    .small()
                    .label("Shaping\u{2026}")
                    .disabled(true),
            )
            .into_any_element()
    }

    fn success_screen(&self, info: &SuccessInfo, cx: &mut Context<Self>, vw: f32) -> AnyElement {
        let muted = cx.theme().colors.muted_foreground;
        let border_c = cx.theme().colors.border;
        let ent = cx.entity();
        let ent_folder = ent.clone();
        let ent_again = ent.clone();
        let req_entity = self.req_text.clone();
        let narrow = vw <= 620.0;

        let mut checks = div()
            .flex()
            .flex_col()
            .w_full()
            .rounded(px(8.))
            .border_1()
            .border_color(border_c)
            .px(px(14.));
        for check in &info.report.checks {
            let (mark, color) = if check.passed {
                ("\u{2713}", rgb(GREEN))
            } else {
                ("\u{2717}", rgb(RED))
            };
            checks = checks.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .py(px(9.))
                    .border_b_1()
                    .border_color(border_c)
                    .text_sm()
                    .child(div().text_color(color).child(mark.to_string()))
                    .child(
                        div()
                            .w(px(104.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(check.field.to_string()),
                    )
                    .child(div().text_color(muted).child(format!(
                        "{} \u{2014} required {}",
                        check.actual, check.required
                    ))),
            );
        }

        let card = |path: PathBuf, name: &'static str, cap: String| {
            div()
                .flex()
                .flex_col()
                .rounded(px(8.))
                .border_1()
                .border_color(border_c)
                .overflow_hidden()
                .child(
                    img(path)
                        .w(px(260.))
                        .h(px(132.))
                        .object_fit(gpui::ObjectFit::Contain),
                )
                .child(
                    div()
                        .p(px(10.))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child(name),
                        )
                        .child(div().text_xs().text_color(muted).child(cap)),
                )
                .into_any_element()
        };
        let before_cap = format!(
            "{} \u{00B7} {} \u{00B7} {} \u{00D7} {}",
            info.before.format_name,
            verify::human_bytes(info.before.bytes),
            info.before.width,
            info.before.height
        );
        let after_cap = format!(
            "{} \u{00B7} {} \u{00D7} {}",
            verify::human_bytes(info.output_bytes),
            info.output_dims.0,
            info.output_dims.1
        );
        let compare = if narrow {
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .w_full()
                .child(card(info.before.path.clone(), "Original", before_cap))
                .child(card(info.output_path.clone(), "Shaped copy", after_cap))
        } else {
            div()
                .flex()
                .gap(px(14.))
                .child(card(info.before.path.clone(), "Original", before_cap))
                .child(card(info.output_path.clone(), "Shaped copy", after_cap))
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .p(px(24.))
            .w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .text_base()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(rgb(GREEN))
                    .child("\u{2713} Ready to upload"),
            )
            .child(div().text_sm().text_color(muted).child(
                "Every rule verified against the output bytes. The original file was not modified.",
            ))
            .child(compare)
            .child(div().w_full().child(checks))
            .child(
                div()
                    .w_full()
                    .text_xs()
                    .text_color(muted)
                    .border_1()
                    .border_color(border_c)
                    .rounded(px(6.))
                    .p(px(8.))
                    .child(format!("Saved to: {}", info.output_path.display())),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        Button::new("open-folder")
                            .primary()
                            .small()
                            .label("Open folder")
                            .on_click(move |_, _, cx| {
                                ent_folder.update(cx, |this, cx| {
                                    if let Some(p) = this.success_path() {
                                        cx.reveal_path(&p);
                                    }
                                });
                            }),
                    )
                    .child(
                        Button::new("shape-another")
                            .ghost()
                            .small()
                            .label("Shape another")
                            .on_click(move |_, window, cx| {
                                ent_again.update(cx, |this, cx| {
                                    this.reset();
                                    cx.notify();
                                });
                                req_entity
                                    .update(cx, |s, cx| s.set_value(String::new(), window, cx));
                            }),
                    ),
            )
            .into_any_element()
    }

    fn failed_screen(&self, info: &FailedInfo, cx: &mut Context<Self>) -> AnyElement {
        let muted = cx.theme().colors.muted_foreground;
        let border_c = cx.theme().colors.border;
        let ent = cx.entity();
        let ent_back = ent.clone();
        let ent_pick = ent.clone();
        let ent_manual = ent.clone();

        let mut actions = div().flex().gap(px(8.)).items_center().child(
            Button::new("back-to-rules")
                .primary()
                .small()
                .label("Back to rules")
                .on_click(move |_, _, cx| {
                    ent_back.update(cx, |this, cx| this.back_to_editing(cx));
                }),
        );
        if self.mode == Mode::Paste {
            actions = actions.child(
                Button::new("failed-manual")
                    .small()
                    .label("Try manual settings")
                    .on_click(move |_, window, cx| {
                        ent_manual.update(cx, |this, cx| {
                            this.prefill_manual(window, cx);
                            this.phase = Phase::Editing;
                            cx.notify();
                        });
                    }),
            );
        }
        actions = actions.child(
            Button::new("choose-another")
                .ghost()
                .small()
                .label("Choose another file")
                .on_click(move |_, _, cx| {
                    ent_pick.update(cx, |this, cx| {
                        this.phase = Phase::Editing;
                        this.pick_file(cx);
                    });
                }),
        );

        let summary_row = |label: &'static str, value: String| {
            div()
                .flex()
                .justify_between()
                .gap(px(12.))
                .py(px(7.))
                .border_b_1()
                .border_color(border_c)
                .text_sm()
                .child(div().text_color(muted).child(label))
                .child(div().font_weight(gpui::FontWeight::MEDIUM).child(value))
        };

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .p(px(24.))
            .w_full()
            .child(
                div()
                    .w_full()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(RED))
                    .p(px(16.))
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .text_base()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(RED))
                            .child("\u{2717} Couldn\u{2019}t shape this file"),
                    )
                    .child(
                        div()
                            .text_sm()
                            .child(format!("{}: {}", info.error.kind_name(), info.error)),
                    )
                    .child(
                        div().text_xs().text_color(muted).child(
                            "Nothing was changed or uploaded. No output file was written. Your file and rules are still here \u{2014} fix the problem and shape again.",
                        ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .rounded(px(8.))
                    .border_1()
                    .border_color(border_c)
                    .px(px(14.))
                    .flex()
                    .flex_col()
                    .child(summary_row("File", info.file_summary.clone()))
                    .child(summary_row("Rules", info.rules_summary.clone()))
                    .child(summary_row("Problem", info.error.kind_name().to_string())),
            )
            .child(actions)
            .into_any_element()
    }
}

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bg = cx.theme().colors.background;
        let fg = cx.theme().colors.foreground;
        let vw: f32 = window.viewport_size().width.into();
        if matches!(self.phase, Phase::Editing) {
            return div()
                .size_full()
                .bg(bg)
                .text_color(fg)
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("screen-scroll")
                        .overflow_y_scroll()
                        .flex_1()
                        .child(self.editor_screen(cx, vw)),
                )
                .child(self.bottom_bar(cx, vw))
                .into_any_element();
        }
        let content: AnyElement = match &self.phase {
            Phase::Editing => self.editor_screen(cx, vw),
            Phase::Processing => self.processing_screen(cx),
            Phase::Success(info) => {
                let info = (**info).clone();
                self.success_screen(&info, cx, vw)
            }
            Phase::Failed(info) => {
                let info = (**info).clone();
                self.failed_screen(&info, cx)
            }
        };
        div()
            .id("screen-scroll")
            .overflow_y_scroll()
            .size_full()
            .bg(bg)
            .text_color(fg)
            .child(content)
            .into_any_element()
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            let bounds = Bounds::centered(None, size(px(980.0), px(720.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Upload Spec Shaper".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    let mode = ThemeMode::from(window.appearance());
                    Theme::change(mode, Some(window), cx);
                    let view = cx.new(|cx| AppView::new(window, cx));
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> ManualValues {
        ManualValues {
            format_label: "Keep original".into(),
            size_value: String::new(),
            size_unit: "KB".into(),
            width_value: String::new(),
            width_mode: "Exact".into(),
            height_value: String::new(),
            height_mode: "Exact".into(),
            aspect_value: String::new(),
            dpi_value: String::new(),
            dpi_mode: "At least".into(),
        }
    }

    #[test]
    fn manual_size_kb_and_mb() {
        let mut m = blank();
        m.size_value = "100".into();
        assert_eq!(build_manual_spec(&m).unwrap().max_bytes, Some(102_400));
        m.size_value = "2".into();
        m.size_unit = "MB".into();
        assert_eq!(build_manual_spec(&m).unwrap().max_bytes, Some(2_097_152));
    }

    #[test]
    fn manual_over_cap_is_rejected_not_clamped() {
        let mut m = blank();
        m.size_value = "65".into();
        m.size_unit = "MB".into();
        let errs = build_manual_spec(&m).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("64 MiB")), "{errs:?}");
        let mut m = blank();
        m.dpi_value = "70000".into();
        let errs = build_manual_spec(&m).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("65535")), "{errs:?}");
    }

    #[test]
    fn manual_dims_aspect_dpi() {
        let mut m = blank();
        m.format_label = "JPEG".into();
        m.width_value = "200".into();
        m.height_value = "230".into();
        m.aspect_value = "4:3".into();
        m.dpi_value = "300".into();
        m.dpi_mode = "Exact".into();
        let s = build_manual_spec(&m).unwrap();
        assert_eq!(s.format, Some(OutputFormat::Jpeg));
        assert_eq!(s.width, Some(DimConstraint::Exact(200)));
        assert_eq!(s.height, Some(DimConstraint::Exact(230)));
        assert!((s.aspect_ratio.unwrap() - 4.0 / 3.0).abs() < 1e-9);
        assert_eq!(s.dpi, Some(DpiConstraint::Exact(300)));
    }

    #[test]
    fn manual_canvas_cap_rejected() {
        let mut m = blank();
        m.width_value = "10000".into();
        m.height_value = "7000".into();
        let errs = build_manual_spec(&m).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("60 megapixels")), "{errs:?}");
    }

    #[test]
    fn manual_any_mode_with_value_is_error() {
        let mut m = blank();
        m.width_value = "200".into();
        m.width_mode = "Any".into();
        let errs = build_manual_spec(&m).unwrap_err();
        assert!(errs.iter().any(|e| e.contains("Any")), "{errs:?}");
    }

    #[test]
    fn manual_blank_is_empty_spec() {
        let errs = build_manual_spec(&blank()).unwrap_err();
        assert_eq!(errs, vec!["no constraints found".to_string()]);
    }
}
