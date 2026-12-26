//! Theme colors are authored in sRGB and converted to linear RGBA for paint.
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "theme-files",
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "String", into = "String")
)]
pub struct Color(pub [u8; 4]);

impl From<Color> for [f32; 4] {
    fn from(color: Color) -> Self {
        color.linear()
    }
}

#[cfg(feature = "theme-files")]
impl TryFrom<String> for Color {
    type Error = &'static str;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::from_hex(&s).ok_or("invalid hex color")
    }
}
#[cfg(feature = "theme-files")]
impl From<Color> for String {
    fn from(c: Color) -> Self {
        c.to_hex()
    }
}

impl Color {
    pub const TRANSPARENT: Self = Self([0; 4]);
    pub const WHITE: Self = Self::rgb(0xffffff);
    pub const BLACK: Self = Self::rgb(0x000000);

    /// Packed 0xRRGGBB.
    pub const fn rgb(hex: u32) -> Self {
        Self([(hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255])
    }

    /// Parse #RRGGBB or #RRGGBBAA in sRGB. The optional alpha byte is last.
    pub fn from_hex(text: &str) -> Option<Self> {
        let hex = text.strip_prefix('#')?;
        if !matches!(hex.len(), 6 | 8) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(hex, 16).ok()?;
        Some(if hex.len() == 6 {
            Self::rgb(value)
        } else {
            Self(value.to_be_bytes())
        })
    }

    /// Lowercase sRGB hex, omitting the alpha byte for opaque colors.
    pub fn to_hex(self) -> String {
        let [r, g, b, a] = self.0;
        if a == 255 {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    }

    #[must_use]
    pub const fn alpha(mut self, alpha: u8) -> Self {
        self.0[3] = alpha;
        self
    }

    /// Interpolate a UI transition in display space, including opacity.
    pub fn mix(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self(std::array::from_fn(|i| {
            (f32::from(self.0[i]) * (1.0 - t) + f32::from(other.0[i]) * t).round() as u8
        }))
    }

    pub(crate) fn contrasting_text(self) -> Self {
        let [r, g, b, _] = self.linear();
        if 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.179 {
            Self::BLACK
        } else {
            Self::WHITE
        }
    }

    /// Convert straight linear RGBA into sRGB bytes, including straight alpha.
    /// Reject nonfinite channels and values outside the unit interval.
    pub fn from_linear([r, g, b, a]: [f32; 4]) -> Option<Self> {
        if ![r, g, b, a].into_iter().all(|v| (0.0..=1.0).contains(&v)) {
            return None;
        }
        let [r, g, b] = [r, g, b].map(|v| {
            let encoded = if v <= 0.0031308 {
                12.92 * v
            } else {
                1.055 * v.powf(1. / 2.4) - 0.055
            };
            (encoded * 255.).round() as u8
        });
        Some(Self([r, g, b, (a * 255.).round() as u8]))
    }

    pub fn linear(self) -> [f32; 4] {
        static TABLE: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new();
        let table = TABLE.get_or_init(|| {
            std::array::from_fn(|i| {
                let x = i as f32 / 255.0;
                if x <= 0.04045 {
                    x / 12.92
                } else {
                    ((x + 0.055) / 1.055).powf(2.4)
                }
            })
        });
        let [r, g, b, a] = self.0;
        [
            table[r as usize],
            table[g as usize],
            table[b as usize],
            f32::from(a) / 255.0,
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "theme-files",
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Font {
    pub size: f32,
    pub weight: u16,
}
impl Font {
    pub const fn new(size: f32, weight: u16) -> Self {
        Self { size, weight }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub background: Color,
    pub surface: Color,
    pub raised: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub control: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub selection: Color,
    pub focus: Color,
    pub danger: Color,
}

/// Geometry and painting of standard Zest controls, independent of the color palette.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(
    feature = "theme-files",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "lowercase")
)]
pub enum ControlStyle {
    #[default]
    Classic,
    MacOS,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    feature = "theme-files",
    derive(serde::Serialize, serde::Deserialize),
    serde(default, deny_unknown_fields)
)]
pub struct Components {
    #[cfg_attr(
        feature = "theme-files",
        serde(skip_serializing_if = "ControlStyle::is_classic")
    )]
    pub control_style: ControlStyle,
    pub button_background: Option<Color>,
    pub button_text: Option<Color>,
    pub button_radius: Option<f32>,
    pub button_padding: Option<f32>,
    pub label_text: Option<Color>,
    pub heading_text: Option<Color>,
    pub editor_height: Option<f32>,
}
#[cfg(feature = "theme-files")]
impl ControlStyle {
    fn is_classic(&self) -> bool {
        *self == Self::Classic
    }
}
impl Components {
    pub const INHERIT: Self = Self {
        control_style: ControlStyle::Classic,
        button_background: None,
        button_text: None,
        button_padding: None,
        button_radius: None,
        label_text: None,
        heading_text: None,
        editor_height: None,
    };
}
impl Default for Components {
    fn default() -> Self {
        Self::INHERIT
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub components: Components,
    pub colors: Palette,
    pub body: Font,
    pub heading: Font,
    pub caption: Font,
    pub gap: f32,
    pub control_height: f32,
    pub radius: f32,
    /// Zero disables widget transitions.
    pub transition: Duration,
}
impl Default for Theme {
    fn default() -> Self {
        Self::light()
    }
}
impl Theme {
    /// Portable preview of the macOS controls. A native macOS window additionally
    /// resolves AppKit colors, accessibility preferences and system typography.
    pub fn macos(dark: bool) -> Self {
        let mut theme = if dark { Self::dark() } else { Self::light() };
        theme.components.control_style = ControlStyle::MacOS;
        theme.body = Font::new(13., 400);
        theme.heading = Font::new(20., 650);
        theme.caption = Font::new(11.5, 400);
        theme.radius = 6.;
        theme.control_height = 28.;
        theme.gap = 7.;
        let c = &mut theme.colors;
        c.background = Color::rgb(if dark { 0x282828 } else { 0xf5f5f7 });
        c.surface = Color::rgb(if dark { 0x323232 } else { 0xffffff });
        c.text = Color::rgb(if dark { 0xf4f4f6 } else { 0x1d1d1f });
        c.raised = if dark {
            c.surface.mix(c.text, 0.1)
        } else {
            c.background.mix(c.text, 0.06)
        };
        c.muted = c.text.mix(c.surface, 0.36);
        c.border = c.surface.mix(c.text, 0.16);
        c.control = c.surface.mix(c.text, 0.46);
        c.danger = Color::rgb(if dark { 0xff453a } else { 0xd70015 });
        theme.with_accent(Color::rgb(if dark { 0x0a84ff } else { 0x0069da }))
    }

    /// Update related colors and choose a contrasting foreground for the new accent.
    #[must_use]
    pub fn with_accent(mut self, accent: Color) -> Self {
        let c = &mut self.colors;
        c.accent = accent;
        c.selection = c.surface.mix(accent, 0.18);
        c.focus = accent;
        c.on_accent = accent.contrasting_text();
        self
    }

    pub(crate) fn is_macos(self) -> bool {
        self.components.control_style == ControlStyle::MacOS
    }

    /// Whether the theme's main surface gives white text more contrast than black.
    pub fn is_dark(&self) -> bool {
        self.colors.surface.contrasting_text() == Color::WHITE
    }

    pub const fn light() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(0xf3f5fa),
                surface: Color::WHITE,
                raised: Color::rgb(0xe9edf6),
                text: Color::rgb(0x182643),
                muted: Color::rgb(0x54647f),
                border: Color::rgb(0xd5dce9),
                control: Color::rgb(0x7787a3),
                accent: Color::rgb(0x3459d5),
                on_accent: Color::WHITE,
                selection: Color::rgb(0xe5ecff),
                focus: Color::rgb(0x1244cc),
                danger: Color::rgb(0xb22243),
            },
            components: Components::INHERIT,
            body: Font::new(15.0, 450),
            heading: Font::new(26.0, 720),
            caption: Font::new(13.0, 450),
            gap: 10.0,
            control_height: 38.0,
            radius: 8.0,
            transition: Duration::from_millis(120),
        }
    }

    pub const fn dark() -> Self {
        Self {
            colors: Palette {
                background: Color::rgb(0x141a2b),
                surface: Color::rgb(0x202940),
                raised: Color::rgb(0x2b3754),
                text: Color::rgb(0xf4f6fd),
                muted: Color::rgb(0xb0bed8),
                border: Color::rgb(0x394761),
                control: Color::rgb(0x8695b4),
                accent: Color::rgb(0xa6beff),
                on_accent: Color::rgb(0x122559),
                selection: Color::rgb(0x304577),
                focus: Color::rgb(0xc8dcff),
                danger: Color::rgb(0xff9baf),
            },
            ..Self::light()
        }
    }

    pub const fn high_contrast() -> Self {
        Self {
            colors: Palette {
                background: Color::BLACK,
                surface: Color::BLACK,
                raised: Color::rgb(0x202020),
                text: Color::WHITE,
                muted: Color::rgb(0xeeeeee),
                border: Color::WHITE,
                control: Color::WHITE,
                accent: Color::rgb(0xffe65b),
                on_accent: Color::BLACK,
                selection: Color::rgb(0x253459),
                focus: Color::rgb(0x5df2ff),
                danger: Color::rgb(0xffb0c4),
            },
            transition: Duration::ZERO,
            ..Self::light()
        }
    }
}
