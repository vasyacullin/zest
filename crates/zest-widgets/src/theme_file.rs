//! Versioned JSON themes. File observation is opt-in and independent of winit.
use crate::{Color, Font, Palette, RepaintSignal, Theme};
use serde::{Deserialize, Serialize};
use std::{
    fmt,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc},
    time::Duration,
};

const VERSION: u32 = 1;
const MAX_BYTES: usize = 64 * 1024;

/// Failure to load or validate a JSON theme.
#[derive(Debug)]
pub enum ThemeError {
    /// The file could not be read.
    Io(io::Error),
    /// The bytes did not describe a JSON theme.
    Json(serde_json::Error),
    /// The file uses an unsupported version.
    Version(u32),
    /// A token or the input size did not meet the theme constraints.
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
        Self::read_source(path.as_ref()).map(|(theme, _)| theme)
    }

    pub(crate) fn read_source(path: &Path) -> Result<(Self, Vec<u8>), ThemeError> {
        let bytes = read(path).map_err(ThemeError::Io)?;
        Ok((parse(&bytes)?, bytes))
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

struct Observed {
    last: Option<Result<Vec<u8>, String>>,
    theme: Theme,
}

// File operations take the observation lock before publishing a result.
// Polling only takes the pending lock, so a frame never waits for disk I/O.
struct WatchState {
    observed: Mutex<Observed>,
    pending: Mutex<Option<Update>>,
}

impl WatchState {
    fn observed(&self) -> MutexGuard<'_, Observed> {
        self.observed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn pending(&self) -> MutexGuard<'_, Option<Update>> {
        self.pending.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn check(&self, path: &Path) -> bool {
        let mut observed = self.observed();
        let bytes = read(path).map_err(|e| e.to_string());
        if observed.last.as_ref() == Some(&bytes) {
            return false;
        }
        let result = bytes
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|b| parse(b).map_err(|e| e.to_string()));
        let error = match result {
            Ok(next) => {
                observed.theme = next;
                None
            }
            Err(e) => Some(e),
        };
        observed.last = Some(bytes);
        *self.pending() = Some(Update {
            theme: observed.theme,
            error,
        });
        true
    }
}

/// One watched file. The worker reads on startup and every 350 ms. Only
/// content or error changes wake the UI. Dropping the watcher stops polling.
/// Read [Self::theme] after [Self::poll] at a frame boundary.
pub struct ThemeWatcher {
    current: Update,
    state: Arc<WatchState>,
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
        let state = Arc::new(WatchState {
            observed: Mutex::new(Observed {
                last: None,
                theme: fallback,
            }),
            pending: Mutex::new(None),
        });
        let output = state.clone();
        std::thread::Builder::new()
            .name("zest-theme".into())
            .spawn(move || {
                loop {
                    if output.check(&path) && !signal.request() {
                        break;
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
            state,
            _stop: stop,
        })
    }

    /// Commit an explicit save or reload while the watcher has no open reader.
    /// On failure keep the previous observation and any undelivered update.
    pub(crate) fn sync_file(
        &mut self,
        operation: impl FnOnce() -> io::Result<(Theme, Vec<u8>)>,
    ) -> io::Result<Theme> {
        let mut observed = self.state.observed();
        let (theme, bytes) = operation()?;
        // Compare the next read against the bytes actually saved. An external
        // edit back to the previous file before the next poll is still a change.
        observed.last = Some(Ok(bytes));
        observed.theme = theme;
        *self.state.pending() = None;
        self.current = Update { theme, error: None };
        Ok(theme)
    }

    /// Publish the latest update. Returns true once per new result, including errors.
    pub fn poll(&mut self) -> bool {
        if let Some(next) = self.state.pending().take() {
            self.current = next;
            true
        } else {
            false
        }
    }
    /// Last successfully published theme, retained across failed reads.
    pub fn theme(&self) -> Theme {
        self.current.theme
    }
    /// Error from the latest published read, cleared upon recovery.
    pub fn error(&self) -> Option<&str> {
        self.current.error.as_deref()
    }
}
