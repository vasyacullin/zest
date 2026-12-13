//! Versioned JSON themes. File observation is opt-in and independent of winit.
use crate::{Color, Font, Palette, RepaintSignal, Theme};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

const VERSION: u32 = 1;
const MAX_BYTES: usize = 64 * 1024;

#[derive(Debug)]
pub enum ThemeError {
    Io(io::Error),
    Json(serde_json::Error),
    Version(u32),
    Invalid(&'static str),
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "could not read theme: {e}"),
            Self::Json(e) => write!(f, "invalid theme JSON: {e}"),
            Self::Version(v) => write!(f, "unsupported theme version {v}, expected {VERSION}"),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}
impl std::error::Error for ThemeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            Self::Json(e) => Some(e),
            _ => None,
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Base {
    #[default]
    Light,
    Dark,
    Contrast,
}

// Restrict the file representation to CSS-style hex in sRGB. Alpha comes last.
#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
struct Hex(Color);

impl TryFrom<String> for Hex {
    type Error = &'static str;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Color::from_hex(&s)
            .map(Hex)
            .ok_or("expected #RRGGBB or #RRGGBBAA")
    }
}

impl From<Hex> for String {
    fn from(Hex(color): Hex) -> Self {
        color.to_hex()
    }
}

// A single list keeps the names, inherited values and export in sync. Adding
// a token to Palette requires an explicit decision about the file format.
macro_rules! palette_fields {
    ($($name:ident),+ $(,)?) => {
        #[derive(Default, Deserialize, Serialize)]
        #[serde(deny_unknown_fields)]
        struct Colors { $( $name: Option<Hex>, )+ }

        impl Colors {
            fn resolve(self, base: Palette) -> Palette {
                Palette { $( $name: self.$name.map_or(base.$name, |c| c.0), )+ }
            }
        }
        impl From<Palette> for Colors {
            fn from(colors: Palette) -> Self {
                Self { $( $name: Some(Hex(colors.$name)), )+ }
            }
        }
    };
}

palette_fields!(
    background, surface, raised, text, muted, border, control, accent, on_accent, selection, focus,
    danger,
);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FileTheme {
    #[serde(default)]
    components: crate::Components,
    version: u32,
    #[serde(default, skip_serializing)]
    base: Base,
    #[serde(default)]
    colors: Colors,
    body: Option<Font>,
    heading: Option<Font>,
    caption: Option<Font>,
    gap: Option<f32>,
    control_height: Option<f32>,
    radius: Option<f32>,
    transition_ms: Option<f64>,
}

fn validate(theme: &Theme) -> Result<(), ThemeError> {
    let c = theme.components;
    if c.editor_height
        .is_some_and(|height| !(1.0..=512.0).contains(&height))
    {
        return Err(ThemeError::Invalid(
            "editor_height must be between 1 and 512",
        ));
    }
    if [c.button_radius, c.button_padding]
        .into_iter()
        .flatten()
        .any(|n| !(0.0..=512.0).contains(&n))
    {
        return Err(ThemeError::Invalid("invalid component metric"));
    }
    for (font, message) in [
        (theme.body, "invalid body font"),
        (theme.heading, "invalid heading font"),
        (theme.caption, "invalid caption font"),
    ] {
        if !(1.0..=128.0).contains(&font.size) || !(1..=1000).contains(&font.weight) {
            return Err(ThemeError::Invalid(message));
        }
    }
    if !(0.0..=512.0).contains(&theme.gap) {
        return Err(ThemeError::Invalid("gap must be between 0 and 512"));
    }
    if !(1.0..=512.0).contains(&theme.control_height) {
        return Err(ThemeError::Invalid(
            "control_height must be between 1 and 512",
        ));
    }
    if !(0.0..=512.0).contains(&theme.radius) {
        return Err(ThemeError::Invalid("radius must be between 0 and 512"));
    }
    if theme.transition > Duration::from_secs(60) {
        return Err(ThemeError::Invalid(
            "transition_ms must be between 0 and 60000",
        ));
    }
    Ok(())
}

fn parse(bytes: &[u8]) -> Result<Theme, ThemeError> {
    if bytes.len() > MAX_BYTES {
        return Err(ThemeError::Invalid("theme exceeds 64 KiB"));
    }
    let file: FileTheme =
        serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
            .map_err(ThemeError::Json)?;
    if file.version != VERSION {
        return Err(ThemeError::Version(file.version));
    }
    let base = match file.base {
        Base::Light => Theme::light(),
        Base::Dark => Theme::dark(),
        Base::Contrast => Theme::high_contrast(),
    };
    let transition = match file.transition_ms {
        Some(ms) => Duration::try_from_secs_f64(ms / 1000.0)
            .map_err(|_| ThemeError::Invalid("invalid transition_ms"))?,
        None => base.transition,
    };
    let theme = Theme {
        components: file.components,
        colors: file.colors.resolve(base.colors),
        body: file.body.unwrap_or(base.body),
        heading: file.heading.unwrap_or(base.heading),
        caption: file.caption.unwrap_or(base.caption),
        gap: file.gap.unwrap_or(base.gap),
        control_height: file.control_height.unwrap_or(base.control_height),
        radius: file.radius.unwrap_or(base.radius),
        transition,
    };
    validate(&theme)?;
    Ok(theme)
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    if !path.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a regular theme file",
        ));
    }
    let mut data = Vec::new();
    std::fs::File::open(path)?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut data)?;
    Ok(data)
}

impl Theme {
    /// Parse a version 1 theme. Unspecified tokens inherit from the named
    /// base (`light`, `dark`, or `contrast`). The default is `light`.
    pub fn from_json(json: &str) -> Result<Self, ThemeError> {
        parse(json.as_bytes())
    }

    /// Read a UTF-8 theme of up to 64 KiB once. Use [ThemeWatcher] for live edits.
    pub fn read_json(path: impl AsRef<Path>) -> Result<Self, ThemeError> {
        parse(&read(path.as_ref()).map_err(ThemeError::Io)?)
    }

    /// Export all values so future changes to a base theme cannot affect this file.
    pub fn to_json(&self) -> Result<String, ThemeError> {
        validate(self)?;
        serde_json::to_string_pretty(&FileTheme {
            version: VERSION,
            components: self.components,
            base: Base::default(),
            colors: self.colors.into(),
            body: Some(self.body),
            heading: Some(self.heading),
            caption: Some(self.caption),
            gap: Some(self.gap),
            radius: Some(self.radius),
            control_height: Some(self.control_height),
            transition_ms: Some(self.transition.as_secs_f64() * 1000.0),
        })
        .map_err(ThemeError::Json)
    }
}

struct Update {
    theme: Theme,
    error: Option<String>,
}

#[derive(Default)]
struct PendingUpdate {
    revision: u64,
    update: Option<Update>,
}

/// One watched file. The worker reads on startup and every 350 ms. Only
/// content or error changes wake the UI. Dropping the watcher stops polling.
/// Read [Self::theme] after [Self::poll] at a frame boundary.
pub struct ThemeWatcher {
    current: Update,
    pending: Arc<Mutex<PendingUpdate>>,
    _stop: mpsc::Sender<()>,
}

impl ThemeWatcher {
    /// Observe a local file in the background. The fallback remains active
    /// until the first valid read. A later error retains the last valid theme.
    pub fn watch(
        path: impl Into<PathBuf>,
        fallback: Theme,
        signal: RepaintSignal,
    ) -> io::Result<Self> {
        let path = path.into();
        let (stop, rx) = mpsc::channel();
        let pending = Arc::new(Mutex::new(PendingUpdate::default()));
        let output = pending.clone();
        std::thread::Builder::new()
            .name("zest-theme".into())
            .spawn(move || {
                let mut last = None;
                let mut theme = fallback;
                loop {
                    let revision = output.lock().unwrap().revision;
                    let bytes = read(&path).map_err(|e| e.to_string());
                    if last.as_ref() != Some(&bytes) {
                        let result = bytes
                            .as_ref()
                            .map_err(Clone::clone)
                            .and_then(|b| parse(b).map_err(|e| e.to_string()));
                        let error = match result {
                            Ok(next) => {
                                theme = next;
                                None
                            }
                            Err(e) => Some(e),
                        };
                        let mut pending = output.lock().unwrap();
                        // An explicit save or reload may have raced this read.
                        if pending.revision != revision {
                            last = None;
                            continue;
                        }
                        last = Some(bytes);
                        pending.update = Some(Update { theme, error });
                        drop(pending);
                        if !signal.request() {
                            break;
                        }
                    }
                    if !matches!(
                        rx.recv_timeout(Duration::from_millis(350)),
                        Err(mpsc::RecvTimeoutError::Timeout)
                    ) {
                        break;
                    }
                }
            })?;
        Ok(Self {
            current: Update {
                theme: fallback,
                error: None,
            },
            pending,
            _stop: stop,
        })
    }

    pub(crate) fn invalidate_pending(&self) {
        let mut pending = self.pending.lock().unwrap();
        pending.update = None;
        pending.revision = pending.revision.wrapping_add(1);
    }

    /// Publish the latest update. Returns true once per new result, including errors.
    pub fn poll(&mut self) -> bool {
        if let Some(next) = self.pending.lock().unwrap().update.take() {
            self.current = next;
            true
        } else {
            false
        }
    }
    pub fn theme(&self) -> Theme {
        self.current.theme
    }
    pub fn error(&self) -> Option<&str> {
        self.current.error.as_deref()
    }
}
