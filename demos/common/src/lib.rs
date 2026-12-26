//! Shared native and offscreen options for the high-level examples.
mod icon;
use std::{
    io::{BufWriter, Write},
    path::PathBuf,
    time::Duration,
};
use zest::{
    desktop::FrameRenderer,
    gpu::{Renderer, RendererOptions},
    prelude::*,
};

/// Result of parsing arguments, opening a window or rendering a demo.
pub type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
/// Synopsis of the switches shared by native demos.
pub const USAGE: &str = "[--width W] [--height H] [--backend auto|dx12|metal|vulkan]\n  [--capture file.png] [--scale N] [--samples 1|4] [--smoke] [--window-smoke]";

/// Shared display settings and smoke test state for a single demo.
pub struct Options {
    size: Size<Logical>,
    scale: ScaleFactor,
    renderer: RendererOptions,
    capture: Option<PathBuf>,
    /// Run an offscreen render for verification.
    pub smoke: bool,
    /// Close the native window shortly after the first call to [Self::tick].
    pub window_smoke: bool,
    start: Option<Duration>,
}

impl Options {
    /// Choose an initial logical size with the default GPU settings and unit scale.
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            size: Size::new(width, height),
            scale: ScaleFactor::default(),
            renderer: RendererOptions::default(),
            capture: None,
            smoke: false,
            window_smoke: false,
            start: None,
        }
    }

    /// Request a renderer sample count. The renderer checks support at creation.
    pub fn with_samples(mut self, samples: u32) -> Self {
        self.renderer.sample_count = samples;
        self
    }

    /// Apply a single flag, consuming a value only when required.
    /// Unknown flags, malformed values and invalid dimensions return an error.
    pub fn parse(
        &mut self,
        flag: &str,
        value: impl FnOnce() -> std::result::Result<String, String>,
    ) -> Result {
        match flag {
            "--width" => self.size.width = value()?.parse()?,
            "--height" => self.size.height = value()?.parse()?,
            "--backend" => self.renderer.backend = value()?.parse()?,
            "--samples" => self.renderer.sample_count = value()?.parse()?,
            "--capture" => self.capture = Some(value()?.into()),
            "--scale" => self.scale = ScaleFactor::new(value()?.parse()?)?,
            "--smoke" => self.smoke = true,
            "--window-smoke" => self.window_smoke = true,
            _ => return Err(format!("unknown option {flag}").into()),
        }
        if [self.size.width, self.size.height]
            .iter()
            .any(|n| !n.is_finite() || *n <= 0.)
        {
            return Err("window dimensions must be positive and finite".into());
        }
        Ok(())
    }

    /// Whether the demo should render offscreen for a smoke test or a PNG capture.
    pub fn offscreen(&self) -> bool {
        self.smoke || self.capture.is_some()
    }

    /// Build the first frame input at time zero and initialize the offscreen renderer.
    pub fn headless(&self) -> Result<(FrameInput, FrameRenderer)> {
        Ok((
            FrameInput {
                viewport: self.size,
                scale: self.scale,
                time: Duration::ZERO,
            },
            FrameRenderer::new(Renderer::headless(self.renderer)?),
        ))
    }

    /// Render a frame, report draw and atlas statistics and optionally save an RGBA PNG.
    pub fn capture(&self, renderer: &mut FrameRenderer, ctx: &Context, frame: &Frame) -> Result {
        let image = renderer.capture(frame)?;
        println!(
            "{} • {}×{} • {} nodes • {} primitives • {} textures • UI draws {} • text atlas pages {}",
            renderer.renderer().adapter_name(),
            image.width,
            image.height,
            ctx.scene().stats().nodes,
            frame.stats.primitives,
            frame.stats.textures,
            renderer.renderer().last_frame_stats().draw_calls,
            renderer.text_atlas_stats().pages
        );
        if let Some(path) = &self.capture {
            let mut file = BufWriter::new(std::fs::File::create(path)?);
            let mut encoder = png::Encoder::new(&mut file, image.width, image.height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header()?;
            writer.write_image_data(&image.rgba8)?;
            writer.finish()?;
            file.flush()?;
        }
        Ok(())
    }

    /// Prepare a native window with the shared icon, size constraints and renderer settings.
    pub fn window(&self, title: &str, min_width: f64, min_height: f64) -> WindowOptions {
        let mut window = WindowOptions::new(title);
        window.icon = icon::window_icon();
        window.size = self.size;
        window.min_size = Some(Size::new(min_width, min_height));
        window.renderer = self.renderer;
        window
    }

    /// Call once per frame to schedule and close a smoke test window after 650 ms.
    pub fn tick(&mut self, ui: &mut Ui<'_>) {
        if self.window_smoke {
            let elapsed = ui
                .time()
                .saturating_sub(*self.start.get_or_insert(ui.time()));
            let remaining = Duration::from_millis(650).saturating_sub(elapsed);
            if remaining.is_zero() {
                ui.close();
            } else {
                ui.request_repaint_after(remaining);
            }
        }
    }
}
