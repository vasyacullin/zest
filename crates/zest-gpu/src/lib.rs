//! Safe wgpu rendering with two reusable instance buffers.
//! DX12/Vulkan on Windows, Vulkan on Linux, Metal on Apple targets. Adjacent
//! compatible materials batch without changing painter order. Supports clips and nearest
//! RGBA8 images with bounded upload-ring staging. WESL modules are linked at build
//! time. Auto selects an available native API during initialization.

use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use std::{fmt, marker::PhantomData, rc::Rc, sync::Arc};
use zest_core::geometry::ScaleFactor;
pub use zest_paint::Quad;
use zest_paint::{DisplayList, ImageId, Primitive};

#[cfg(feature = "widgets")]
mod atlas;
mod backend;
#[cfg(feature = "shaders")]
mod material;
pub use backend::{PreparedBundle, profiler::GpuTimings};
#[cfg(feature = "shaders")]
pub use material::Material;
#[cfg(feature = "widgets")]
mod frame;
#[cfg(feature = "widgets")]
pub use atlas::TextAtlasStats;
#[cfg(feature = "widgets")]
pub use frame::{FrameRenderer, PresentationInterval, PresentedFrame};
pub use wgpu;
mod selection;
pub use selection::{Backend, BackendFailure};

/// Identity of one renderer and its image registry. Distinct even for two
/// renderers attached to the same device. Does not keep GPU objects alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RendererId(zest_core::resource::ResourceId<()>);

/// The renderer retains this owner until its surface and GPU work are released.
pub trait SurfaceWindow: HasDisplayHandle + HasWindowHandle + Send + Sync {}
impl<T: HasDisplayHandle + HasWindowHandle + Send + Sync> SurfaceWindow for T {}

/// Renderer failure with a display message identifying the operation and cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderError(pub(crate) String);
impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for RenderError {}

pub(crate) fn error(stage: &str, cause: impl fmt::Display) -> RenderError {
    RenderError(format!("{stage}: {cause}"))
}

/// Packed, top-to-bottom sRGB RGBA8 pixels from an offscreen render.
#[derive(Clone, Debug)]
pub struct Capture {
    /// Physical width in pixels.
    pub width: u32,
    /// Physical height in pixels.
    pub height: u32,
    /// Four bytes per pixel in RGBA order, with no padding between rows.
    pub rgba8: Vec<u8>,
}

/// CPU counters for the last successful presentation or offscreen capture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    /// Instance count, including textured images and individual path triangles.
    pub quads: usize,
    /// Draw calls across the output, isolated layers and blur prefixes.
    pub draw_calls: u32,
    /// Number of visible isolated groups rendered to intermediate textures.
    pub layer_count: usize,
    /// Number of isolated groups using an existing offscreen texture slot.
    pub layer_reuses: usize,
    /// Resolved layer pixels in bytes, excluding blur and MSAA attachments.
    pub layer_bytes: u64,
    /// Instance bytes for this render/capture; excludes separate image uploads.
    pub uploaded_bytes: u64,
    /// Clip indices and masks in the optional fragment storage buffer.
    pub clip_bytes: u64,
    /// Stop counts and premultiplied colors in the same storage buffer.
    pub gradient_bytes: u64,
    /// Capacity in bytes of the selected slot, retained until growth or drop.
    pub vertex_capacity: u64,
}

impl FrameStats {
    /// GPU upload stride of a single primitive in this renderer version.
    pub const INSTANCE_BYTES: u64 = batch::INSTANCE_BYTES as u64;
}

/// Current image registry counts, including automatically managed images.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageStats {
    /// Registered images available for new draws.
    pub live: usize,
    /// Removed images retained until the renderer observes their last use completing.
    pub retired: usize,
}

/// Initialization options. Defaults select the platform backend, a 4 MiB
/// staging ring and one sample per pixel.
///
/// ```
/// use zest_gpu::{Backend, RendererOptions};
///
/// let options = RendererOptions {
///     backend: "auto".parse()?,
///     sample_count: 4,
///     ..RendererOptions::default()
/// };
/// assert_eq!(options.backend, Backend::Auto);
/// assert!(options.upload_ring_capacity.is_power_of_two());
/// # Ok::<(), zest_gpu::RenderError>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct RendererOptions {
    /// Auto tries DX12 then Vulkan on Windows, Vulkan on Linux, Metal on Apple.
    /// Explicit choices never fall back to a different API.
    pub backend: Backend,
    /// Bounded texture staging ring; power of two, at least 256 bytes and within
    /// adapter limits. Larger individual uploads use dedicated staging.
    pub upload_ring_capacity: u64,
    /// Samples per pixel. 1 (default) or 4 for multisampled triangle edges.
    /// Window and capture targets are resolved internally.
    pub sample_count: u32,
}
impl Default for RendererOptions {
    fn default() -> Self {
        Self {
            backend: Backend::Auto,
            upload_ring_capacity: 4 * 1024 * 1024,
            sample_count: 1,
        }
    }
}

/// Cumulative CPU counters for texture staging. Pending bytes are submitted
/// ranges not yet reclaimed by the CPU; hardware may already have completed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UploadStats {
    /// Configured size of the shared staging ring in bytes.
    pub capacity: u64,
    /// Number of times the renderer allocated a shared ring buffer.
    pub buffer_allocations: u64,
    /// Texture uploads submitted through the ring.
    pub ring_uploads: u64,
    /// Automatic UI and embedded uploads using wgpu queue writes.
    pub queue_uploads: u64,
    /// Padded bytes for staging copies and packed bytes for queue writes.
    pub staged_bytes: u64,
    /// Bytes currently reserved in the ring, including alignment gaps.
    pub pending_bytes: u64,
    /// Largest observed number of pending ring bytes.
    pub peak_pending_bytes: u64,
    /// Ring reservations that wrapped to the beginning of the buffer.
    pub wraps: u64,
    /// Synchronous waits for space in a full ring.
    pub waits: u64,
    /// Separate staging buffers allocated for uploads larger than the ring.
    pub dedicated_allocations: u64,
    /// wgpu handles memory coherency internally, so this is always None.
    pub coherent: Option<bool>,
}

/// Outcome of a render attempt on a window surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderStatus {
    /// Submitted the image for presentation. GPU work may still be in flight.
    Presented,
    /// A zero-size surface is not configured and performs no GPU submission.
    Suspended,
    /// Acquisition timed out or the window is occluded. Retry on a later event.
    Skipped,
    /// Surface is outdated; call resize with the current physical window size.
    NeedsResize,
}

/// Owns the surface, device and all renderer resources. Calls are synchronous on
/// one thread; queued GPU work may use two frame slots concurrently. Terminal
/// device errors require recreating the renderer.
///
/// ```compile_fail
/// fn require_send<T: Send>() {}
/// require_send::<zest_gpu::Renderer>(); // native surface stays on its thread
/// ```
pub struct Renderer {
    inner: backend::NativeRenderer,
    // Keep surface operations on the window thread.
    thread: PhantomData<Rc<()>>,
}

impl Renderer {
    /// Returns whether timestamp queries are enabled on this device.
    pub fn profile_gpu(&mut self, enable: bool) -> bool {
        let device = self.device().clone();
        self.inner.profiler.enable(&device, enable)
    }
    /// Latest completed timestamp sample. Returns `None` until a profiled frame
    /// has finished and its readback callback has run.
    pub fn gpu_timings(&self) -> Option<GpuTimings> {
        self.inner.profiler.latest()
    }
    /// Key caches of pipelines and registered images by this ID. It survives
    /// a surface resize, and changes on recreation, including device recovery.
    pub fn id(&self) -> RendererId {
        self.inner.id
    }

    /// Integrate with an existing native wgpu device. Pass its matching queue.
    /// Zest clones both handles and leaves the host's error callbacks in place.
    /// Bundle creation and image uploads never submit commands on this path.
    ///
    /// The color target may be RGBA8/BGRA8 (linear or sRGB) or RGBA16Float.
    /// Built-in screenshot readback requires an sRGB target. There is no
    /// surface, so the application owns presentation, resizing and polling.
    pub fn from_device(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Result<Self, RenderError> {
        Self::from_device_with_samples(device, queue, format, 1)
    }

    /// Like [Self::from_device], with a sample count matching the host pass.
    /// When executing a multisampled bundle the host supplies the resolve target.
    pub fn from_device_with_samples(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        sample_count: u32,
    ) -> Result<Self, RenderError> {
        Ok(Self {
            inner: backend::NativeRenderer::from_device(
                device.clone(),
                queue.clone(),
                format,
                RendererOptions::default().upload_ring_capacity,
                sample_count,
                Default::default(),
            )?,
            thread: PhantomData,
        })
    }

    /// Borrow the device used by this renderer's pipelines and textures.
    pub fn device(&self) -> &wgpu::Device {
        self.inner.device()
    }
    /// The last loss reported by a Zest-owned device. A lost device is
    /// terminal for this renderer. Create a new one before drawing again.
    /// Always returns `None` for [Self::from_device], where the application
    /// owns wgpu's callbacks and is responsible for detecting device loss.
    pub fn device_lost_reason(&self) -> Option<wgpu::DeviceLostReason> {
        self.inner.device_lost_reason()
    }
    /// Borrow the queue paired with [Self::device].
    pub fn queue(&self) -> &wgpu::Queue {
        self.inner.queue()
    }
    /// Color attachment format required for a compatible host render pass.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.inner.format()
    }
    /// Sample count required by the color attachment of a host pass.
    pub fn sample_count(&self) -> u32 {
        self.inner.sample_count()
    }

    /// Record a reusable UI layer for a host-owned wgpu render pass. Use the
    /// same device, one color attachment of [Self::format] and [Self::sample_count],
    /// and no depth/stencil attachment. Width and height are physical pixels.
    /// Use a viewport of this size at (0, 0) so pixel coordinates match the
    /// layer's rounded clips, gradients and backdrop effects.
    /// The bundle keeps its own immutable instances and references to textures.
    /// Resolving isolated groups and blur prefixes submits work to the queue
    /// at recording time. Re-record after changing an input texture inside
    /// one of those groups. Direct image draws still sample on each replay.
    /// Use [Self::prepare_bundle_list] for live textures in every pass.
    /// Execute it with `pass.execute_bundles([&bundle])` after drawing the scene.
    pub fn bundle_list(
        &self,
        list: &DisplayList,
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<wgpu::RenderBundle, RenderError> {
        self.inner
            .snapshot(self.prepare_bundle_list(list, scale, width, height)?)
    }

    /// Record a reusable bundle including all layer and blur passes without
    /// submitting them. Call [PreparedBundle::encode] on the host's command
    /// encoder each frame before beginning the target render pass. Target
    /// requirements are the same as for [Self::bundle_list].
    pub fn prepare_bundle_list(
        &self,
        list: &DisplayList,
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<PreparedBundle, RenderError> {
        self.inner
            .prepare_bundle(list.primitives(), list, scale, width, height)
    }

    /// Bind an existing same-device RGBA8, BGRA8 or RGBA16Float texture as a
    /// straight-alpha UI image. It must be a single-sample, single-layer 2D
    /// texture with TEXTURE_BINDING usage. Do not destroy it while in use.
    pub fn register_texture(&mut self, texture: &wgpu::Texture) -> Result<ImageId, RenderError> {
        self.inner.register_texture(texture)
    }

    /// Like [Self::register_texture] with explicit minification and
    /// magnification filtering. Set the paint image's premultiplied flag
    /// for sources with linear RGB already multiplied by alpha.
    pub fn register_filtered(
        &mut self,
        texture: &wgpu::Texture,
        filter: wgpu::FilterMode,
    ) -> Result<ImageId, RenderError> {
        self.inner.register_filtered(texture, filter)
    }

    /// Width and height are physical pixels. Zero dimensions start suspended.
    pub fn new<W: SurfaceWindow + 'static>(
        window: Arc<W>,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        Self::with_options(window, width, height, RendererOptions::default())
    }

    /// Creates a renderer with an explicit bounded texture staging budget.
    pub fn with_options<W: SurfaceWindow + 'static>(
        window: Arc<W>,
        width: u32,
        height: u32,
        options: RendererOptions,
    ) -> Result<Self, RenderError> {
        Ok(Self {
            inner: backend::NativeRenderer::new(Some(window), width, height, options)?,
            thread: PhantomData,
        })
    }

    /// Create an offscreen device. Capture and texture operations work without
    /// a window or event loop. Presentation and resize require a surface.
    pub fn headless(options: RendererOptions) -> Result<Self, RenderError> {
        Ok(Self {
            inner: backend::NativeRenderer::new(None, 0, 0, options)?,
            thread: PhantomData,
        })
    }

    /// Backend and adapter name reported by the graphics device.
    pub fn adapter_name(&self) -> &str {
        self.inner.adapter_name()
    }
    /// The selected API, never Auto. It remains fixed for this renderer's life.
    pub fn backend(&self) -> Backend {
        self.inner.backend()
    }
    /// Earlier failed initialization attempts when Auto succeeded on a fallback.
    pub fn backend_failures(&self) -> &[BackendFailure] {
        self.inner.failures()
    }
    /// Counters for the last successful render or capture, initially all zero.
    pub fn last_frame_stats(&self) -> FrameStats {
        self.inner.last_frame_stats()
    }

    /// Waits for queued rendering/presentation before replacing the swapchain.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        self.inner.resize(width, height)
    }

    /// Draw one logical rectangle on the window surface at the given device scale.
    /// Use [Self::render_list] to batch multiple primitives into one frame.
    pub fn render(&mut self, quad: Quad, scale: ScaleFactor) -> Result<RenderStatus, RenderError> {
        self.inner.render(
            std::iter::once(Primitive::Quad(quad)),
            &DisplayList::default(),
            scale,
        )
    }

    /// One instanced draw until the sampled texture changes. Solids and
    /// analytic shapes can share any binding. Empty lists only clear.
    pub fn render_list(
        &mut self,
        list: &DisplayList,
        scale: ScaleFactor,
    ) -> Result<RenderStatus, RenderError> {
        self.inner.render(list.primitives(), list, scale)
    }

    /// Includes pending presentation and drains retired images after completion.
    pub fn wait_idle(&mut self) -> Result<(), RenderError> {
        self.inner.wait_idle()
    }

    /// Release reusable CPU batch storage, transient GPU draw buffers, the
    /// MSAA target and idle staging storage without waiting for the GPU or
    /// polling a host-owned device.
    /// Uploaded and registered images, pipelines and surfaces remain valid.
    pub fn trim_memory(&mut self) -> Result<(), RenderError> {
        self.inner.trim_memory()
    }

    /// Synchronous offscreen rendering/readback for tests and screenshots. This
    /// waits for GPU work and allocates a target; ordinary rendering never reads
    /// pixels back. Dimensions are physical pixels and must be nonzero.
    pub fn capture(
        &mut self,
        quad: Quad,
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<Capture, RenderError> {
        self.inner.capture(
            std::iter::once(Primitive::Quad(quad)),
            &DisplayList::default(),
            scale,
            width,
            height,
        )
    }

    /// Offscreen counterpart to `render_list`, with synchronous RGBA8 readback.
    pub fn capture_list(
        &mut self,
        list: &DisplayList,
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<Capture, RenderError> {
        self.inner
            .capture(list.primitives(), list, scale, width, height)
    }

    /// Uploads top-to-bottom, straight-alpha sRGB RGBA8 pixels. Sampling is
    /// nearest/clamp-to-edge. GPU upload completes in queue order before draws.
    pub fn upload_rgba8(
        &mut self,
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> Result<ImageId, RenderError> {
        self.inner.upload_rgba8(width, height, rgba8)
    }
    /// Invalidates the handle immediately; native resources wait for last use.
    /// Returns false for stale/foreign handles. Retirement is collected by later
    /// GPU work, `wait_idle`, or shutdown, and never blocks removal itself.
    pub fn remove_image(&mut self, id: ImageId) -> Result<bool, RenderError> {
        self.inner.remove_image(id)
    }
    /// Read the current live and retired image counts without waiting for the GPU.
    pub fn image_stats(&self) -> ImageStats {
        self.inner.image_stats()
    }
    /// Read staging usage and cumulative texture upload counters without polling.
    pub fn upload_stats(&self) -> UploadStats {
        self.inner.upload_stats()
    }
}

mod batch;
mod upload_ring;
