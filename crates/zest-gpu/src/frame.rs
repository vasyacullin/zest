use crate::{
    atlas::{Binding, PAGE_BYTES, TextAtlas},
    *,
};
use std::collections::{HashMap, hash_map::Entry};
use std::time::Duration;
use zest_widgets::Frame;

mod cadence;
pub use cadence::PresentationInterval;

/// Counters captured exactly when the native host records a presentation.
/// Upload counts and atlas usage refer to Zest's UI, not embedded renderers.
#[derive(Clone, Copy, Debug)]
pub struct PresentedFrame {
    /// Host timestamp supplied to [FrameRenderer::record_presentation].
    pub at: Duration,
    /// Draw, layer and upload counters for the presented frame.
    pub stats: FrameStats,
    /// Live text atlas usage at presentation time.
    pub text_atlas: TextAtlasStats,
}

/// Upload visible UI textures on demand, retain them across frames, and retire
/// absent textures through the renderer. No winit dependency. Create a fresh
/// bridge when replacing a device. A retained CPU frame can be presented again.
pub struct FrameRenderer {
    gpu: Renderer,
    textures: HashMap<ImageId, Binding>,
    atlas: TextAtlas,
    cadence: cadence::Cadence,
    presented: Option<PresentedFrame>,
}
impl FrameRenderer {
    /// Frames successfully presented by the host per second. The time basis
    /// must match [Self::record_presentation]; native windows use `Ui::time()`.
    /// Returns None until three recent presentations or when idle. This
    /// measures submissions to the window, not display scanout or GPU time.
    pub fn presentation_fps(&self, time: Duration) -> Option<f64> {
        self.cadence.fps(time)
    }

    /// Recent completed native presentation intervals in chronological order.
    /// Uses the same clock as [Self::presentation_fps] and yields no data when idle.
    pub fn presentation_intervals(
        &self,
        time: Duration,
    ) -> impl Iterator<Item = PresentationInterval> + '_ {
        self.cadence.intervals(time)
    }

    /// Last successful native UI frame. Headless capture never updates it.
    pub fn last_presented_frame(&self) -> Option<PresentedFrame> {
        self.presented
    }

    /// A host calls this only after receiving [RenderStatus::Presented].
    /// Offscreen capture and retained-frame construction are not sampled.
    pub fn record_presentation(&mut self, time: Duration) {
        self.cadence.present(time);
        self.presented = Some(PresentedFrame {
            at: time,
            stats: self.gpu.last_frame_stats(),
            text_atlas: self.atlas.stats(),
        });
    }

    /// Stop measuring the previous surface or editor mode.
    pub fn reset_presentation_fps(&mut self) {
        self.cadence.clear();
    }

    /// Request GPU timestamp sampling and report whether it is now active.
    /// Read completed samples with [Renderer::gpu_timings].
    pub fn profile_gpu(&mut self, enable: bool) -> bool {
        self.gpu.profile_gpu(enable)
    }
    /// Take ownership of a renderer and reserve a 4 MiB budget for text atlas pages.
    pub fn new(gpu: Renderer) -> Self {
        Self::with_text_atlas_budget(gpu, 4 * PAGE_BYTES)
    }
    /// Limit automatic text packing in bytes, rounded down to 1 MiB pages.
    /// Zero disables packing. Overflow and large tiles use individual textures.
    pub fn with_text_atlas_budget(gpu: Renderer, bytes: u64) -> Self {
        Self {
            gpu,
            atlas: TextAtlas::new(bytes),
            cadence: cadence::Cadence::default(),
            presented: None,
            textures: HashMap::new(),
        }
    }
    /// Reconstruct live atlas slots from the frame most recently rendered.
    /// Retired slots are transparent. No GPU readback or stale texture handles.
    pub fn atlas_pages(&self, frame: &Frame) -> Vec<zest_widgets::ImageData> {
        use crate::atlas::SIDE;
        self.atlas
            .ids()
            .map(|id| {
                let mut bytes = vec![0; PAGE_BYTES as usize];
                for (key, binding) in &self.textures {
                    if let Binding::Slot {
                        page,
                        origin: [x, y],
                        size: [w, h],
                    } = *binding
                        && page == id
                        && let Some(texture) = frame.texture(*key)
                    {
                        let stride = w as usize * 4;
                        for row in 0..h as usize {
                            let at = ((y as usize + row) * SIDE as usize + x as usize) * 4;
                            bytes[at..at + stride].copy_from_slice(
                                &texture.rgba8()[row * stride..(row + 1) * stride],
                            );
                        }
                    }
                }
                zest_widgets::ImageData::from_rgba8(SIDE, SIDE, bytes).unwrap()
            })
            .collect()
    }
    /// Read the current page budget and occupancy without GPU readback.
    pub fn text_atlas_stats(&self) -> TextAtlasStats {
        self.atlas.stats()
    }
    /// Borrow the underlying renderer for device access and diagnostics.
    pub fn renderer(&self) -> &Renderer {
        &self.gpu
    }
    /// Register a live image from the same GPU device. See [Renderer::register_texture].
    pub fn register_texture(&mut self, texture: &wgpu::Texture) -> Result<ImageId, RenderError> {
        self.gpu.register_texture(texture)
    }
    /// Register a host texture with its own minification and magnification
    /// filter. Use a premultiplied source for smooth translucent edges.
    pub fn register_filtered(
        &mut self,
        texture: &wgpu::Texture,
        filter: wgpu::FilterMode,
    ) -> Result<ImageId, RenderError> {
        self.gpu.register_filtered(texture, filter)
    }

    /// Upload an application-owned canvas image. Unlike automatic text images,
    /// this handle remains live until [Self::remove_image] or device shutdown.
    pub fn upload_rgba8(
        &mut self,
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> Result<ImageId, RenderError> {
        self.gpu.upload_rgba8(width, height, rgba8)
    }
    /// Remove an application image. Stale or foreign handles return `Ok(false)`.
    pub fn remove_image(&mut self, id: ImageId) -> Result<bool, RenderError> {
        self.gpu.remove_image(id)
    }
    /// Resize a window surface in physical pixels. A zero dimension suspends presentation.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        self.gpu.resize(width, height)
    }
    /// Wait for submitted work and reclaim completed uploads and retired images.
    pub fn wait_idle(&mut self) -> Result<(), RenderError> {
        self.gpu.wait_idle()
    }

    /// Release automatic frame textures, atlas pages and temporary draw
    /// buffers without waiting for submitted work. The next frame uploads
    /// its textures on demand. Application-owned images and previously
    /// recorded render bundles remain usable.
    pub fn trim_memory(&mut self) -> Result<(), RenderError> {
        for binding in std::mem::take(&mut self.textures).into_values() {
            self.atlas.remove(&mut self.gpu, binding)?;
        }
        self.atlas.collect(&mut self.gpu)?;
        self.gpu.trim_memory()
    }

    fn sync(&mut self, frame: &Frame) -> Result<(), RenderError> {
        let mut evicted = false;
        for (_, binding) in self
            .textures
            .extract_if(|id, _| frame.texture(*id).is_none())
        {
            self.atlas.remove(&mut self.gpu, binding)?;
            evicted = true;
        }
        if evicted {
            self.atlas.compact(&mut self.gpu, &mut self.textures)?;
        }
        for image in frame.display_list.images() {
            if let Entry::Vacant(slot) = self.textures.entry(image.id)
                && let Some(bitmap) = frame.texture(image.id)
            {
                slot.insert(self.atlas.insert(&mut self.gpu, bitmap)?);
            }
        }
        self.atlas.collect(&mut self.gpu)
    }

    /// Synchronize automatic textures and present the widget frame on the surface.
    /// Hosts tracking cadence call [Self::record_presentation] after
    /// [RenderStatus::Presented].
    pub fn render(&mut self, frame: &Frame) -> Result<RenderStatus, RenderError> {
        {
            let _sync = zest_core::frame_trace::span(zest_core::frame_trace::Phase::TextureSync);
            self.sync(frame)?;
        }
        let commands = mapped(frame, &self.textures);
        self.gpu
            .inner
            .render(commands, &frame.display_list, frame.scale)
    }

    /// Build a reusable host layer. A transparent theme background leaves
    /// the host scene visible. Offscreen effects resolve now, as in
    /// [Renderer::bundle_list]. For live layer inputs use [Self::prepare_bundle].
    pub fn bundle(&mut self, frame: &Frame) -> Result<wgpu::RenderBundle, RenderError> {
        let prepared = self.prepare_bundle(frame)?;
        self.gpu.inner.snapshot(prepared)
    }

    /// Record the UI and all dependencies for submission by the host.
    /// See [PreparedBundle::encode] for the required pass order.
    pub fn prepare_bundle(&mut self, frame: &Frame) -> Result<PreparedBundle, RenderError> {
        let size = frame.layout.viewport().to_physical(frame.scale);
        self.sync(frame)?;
        let commands = mapped(frame, &self.textures);
        self.gpu.inner.prepare_bundle(
            commands,
            &frame.display_list,
            frame.scale,
            size.width.round() as u32,
            size.height.round() as u32,
        )
    }
    /// Render at the frame's physical size. Only this explicit screenshot path
    /// reads pixels back and waits for completion.
    pub fn capture(&mut self, frame: &Frame) -> Result<Capture, RenderError> {
        let size = frame.layout.viewport().to_physical(frame.scale);
        self.sync(frame)?;
        let commands = mapped(frame, &self.textures);
        self.gpu.inner.capture(
            commands,
            &frame.display_list,
            frame.scale,
            size.width.round() as u32,
            size.height.round() as u32,
        )
    }
}

// Stream directly into the instance buffer builder. A frame can be consumed
// by multiple devices without modifying its shared paint commands.
fn mapped<'a>(
    frame: &'a Frame,
    textures: &'a HashMap<ImageId, Binding>,
) -> impl ExactSizeIterator<Item = Primitive> + 'a {
    frame.display_list.primitives().map(|mut primitive| {
        if let Primitive::Image(image) = &mut primitive
            && let Some(binding) = textures.get(&image.id)
        {
            binding.resolve(image);
        }
        primitive
    })
}
