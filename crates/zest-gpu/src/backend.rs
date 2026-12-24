//! wgpu owns resource transitions and native lifetimes. The public renderer
//! keeps a small logical submission serial for upload ranges and diagnostics.
use crate::{
    Backend, BackendFailure, Capture, FrameStats, ImageStats, RenderError, RenderStatus,
    RendererOptions, SurfaceWindow, UploadStats,
    batch::{self, Batch, INSTANCE_BYTES},
    error, selection,
};
use std::sync::{
    Arc, OnceLock,
    atomic::{AtomicU64, Ordering},
};
use zest_core::{geometry::ScaleFactor, resource::ResourceArena};
use zest_paint::{ImageId, ImageResource, Primitive, RoundedClipSpan};

mod images;
mod masks;
mod pipeline;
pub(crate) mod profiler;
mod upload;

pub(crate) const SHADER: &str = include_str!(concat!(env!("OUT_DIR"), "/quad.wgsl"));
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.015,
    g: 0.02,
    b: 0.03,
    a: 1.0,
};
const RGBA: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const BGRA: wgpu::TextureFormat = wgpu::TextureFormat::Bgra8UnormSrgb;

struct Presentation {
    instance: wgpu::Instance,
    window: Arc<dyn SurfaceWindow>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

// The first error is useful for diagnostics. Keep the device notification
// separate so callers never need to infer loss from a validation message.
#[derive(Default)]
pub(crate) struct DeviceState {
    error: OnceLock<RenderError>,
    lost: OnceLock<wgpu::DeviceLostReason>,
}

pub(crate) struct NativeRenderer {
    pub(crate) profiler: profiler::Profiler,
    pub(super) id: crate::RendererId,
    hosted: bool,
    presentation: Option<Presentation>,
    backend: Backend,
    failures: Vec<BackendFailure>,
    name: String,
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    samples: u32,
    multisampled: Option<wgpu::TextureView>,
    pipeline: wgpu::RenderPipeline,
    clipped: OnceLock<masks::Pipeline>,
    image_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    linear_sampler: OnceLock<wgpu::Sampler>,
    white: wgpu::BindGroup,
    images: ResourceArena<ImageResource, wgpu::BindGroup>,
    retired: Vec<(u64, wgpu::BindGroup)>,
    uploads: upload::UploadRing,
    instances: [Option<wgpu::Buffer>; 2],
    mask_slots: [Option<masks::Slot>; 2],
    slot: usize,
    stats: FrameStats,
    serial: u64,
    completed: Arc<AtomicU64>,
    state: Arc<DeviceState>,
}

impl NativeRenderer {
    pub(crate) fn new(
        window: Option<Arc<dyn SurfaceWindow>>,
        width: u32,
        height: u32,
        options: RendererOptions,
    ) -> Result<Self, RenderError> {
        let (mut gpu, failures) =
            selection::select(options.backend, selection::compiled_backends(), |backend| {
                Self::initialize(window.clone(), width, height, options, backend)
            })?;
        gpu.failures = failures;
        Ok(gpu)
    }

    fn initialize(
        window: Option<Arc<dyn SurfaceWindow>>,
        width: u32,
        height: u32,
        options: RendererOptions,
        backend: Backend,
    ) -> Result<Self, RenderError> {
        let backends = match backend {
            Backend::Vulkan => wgpu::Backends::VULKAN,
            Backend::Dx12 => wgpu::Backends::DX12,
            Backend::Metal => wgpu::Backends::METAL,
            Backend::WebGpu => wgpu::Backends::BROWSER_WEBGPU,
            Backend::Auto => unreachable!("resolved during selection"),
        };
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = window
            .as_ref()
            .map(|window| instance.create_surface(window.clone()))
            .transpose()
            .map_err(|e| error("surface", e))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| error("adapter", e))?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("Zest"),
            required_features: adapter.features()
                & (wgpu::Features::TIMESTAMP_QUERY
                    | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS),
            required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| error("device", e))?;
        let state = Arc::new(DeviceState::default());
        let validation = state.clone();
        device.on_uncaptured_error(Arc::new(move |e| {
            let _ = validation.error.set(error("wgpu", e));
        }));
        let lost = state.clone();
        device.set_device_lost_callback(move |reason, message| {
            let _ = lost.lost.set(reason);
            let _ = lost
                .error
                .set(error("device lost", format!("{reason:?}: {message}")));
        });
        let presentation = if let (Some(window), Some(surface)) = (window, surface) {
            let mut config = surface
                .get_default_config(&adapter, width, height)
                .ok_or_else(|| error("surface", "no supported configuration"))?;
            config.format = surface
                .get_capabilities(&adapter)
                .formats
                .into_iter()
                .find(|format| matches!(*format, RGBA | BGRA))
                .ok_or_else(|| error("surface", "RGBA8/BGRA8 sRGB output is required"))?;
            config.present_mode = wgpu::PresentMode::Fifo;
            Some(Presentation {
                instance,
                window,
                surface,
                config,
            })
        } else {
            None
        };
        let format = presentation.as_ref().map_or(RGBA, |p| p.config.format);
        let mut gpu = Self::from_device(
            device,
            queue,
            format,
            options.upload_ring_capacity,
            options.sample_count,
            state,
        )?;
        gpu.presentation = presentation;
        gpu.hosted = false;
        if gpu.presentation.is_some() {
            gpu.resize(width, height)?;
        }
        Ok(gpu)
    }

    pub(crate) fn from_device(
        device: wgpu::Device,
        queue: wgpu::Queue,
        format: wgpu::TextureFormat,
        capacity: u64,
        samples: u32,
        state: Arc<DeviceState>,
    ) -> Result<Self, RenderError> {
        let info = device.adapter_info();
        let backend = match info.backend {
            wgpu::Backend::Vulkan => Backend::Vulkan,
            wgpu::Backend::Dx12 => Backend::Dx12,
            wgpu::Backend::Metal => Backend::Metal,
            wgpu::Backend::BrowserWebGpu => Backend::WebGpu,
            other => return Err(error("device", format!("unsupported backend {other:?}"))),
        };
        if !pipeline::supports_format(format) {
            return Err(error(
                "target",
                format!("unsupported color format {format:?}"),
            ));
        }
        let flags = format.guaranteed_format_features(device.features()).flags;
        if !flags.sample_count_supported(samples)
            || (samples > 1
                && !flags.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE))
        {
            return Err(error(
                "samples",
                format!("unsupported sample count {samples} for {format:?}"),
            ));
        }
        let uploads = upload::UploadRing::new(capacity, &device)?;
        let image_layout = pipeline::image_layout(&device);
        let pipeline = pipeline::create(&device, format, samples, &image_layout, None);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let white = images::white(&device, &queue, &image_layout, &sampler);
        let gpu = Self {
            profiler: Default::default(),
            id: crate::RendererId(zest_core::resource::ResourceId::standalone()),
            hosted: true,
            presentation: None,
            backend,
            failures: Vec::new(),
            name: format!("{:?}: {}", info.backend, info.name),
            device,
            queue,
            format,
            samples,
            multisampled: None,
            pipeline,
            clipped: OnceLock::new(),
            image_layout,
            sampler,
            linear_sampler: OnceLock::new(),
            white,
            images: ResourceArena::default(),
            retired: Vec::new(),
            uploads,
            instances: [None, None],
            mask_slots: [None, None],
            slot: 0,
            stats: FrameStats::default(),
            serial: 0,
            completed: Arc::new(AtomicU64::new(0)),
            state,
        };
        gpu.check()?;
        Ok(gpu)
    }

    pub(crate) fn device(&self) -> &wgpu::Device {
        &self.device
    }
    pub(crate) fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
    pub(crate) fn format(&self) -> wgpu::TextureFormat {
        self.format
    }
    pub(crate) fn sample_count(&self) -> u32 {
        self.samples
    }

    pub(crate) fn backend(&self) -> Backend {
        self.backend
    }
    pub(crate) fn failures(&self) -> &[BackendFailure] {
        &self.failures
    }
    pub(crate) fn adapter_name(&self) -> &str {
        &self.name
    }
    pub(crate) fn last_frame_stats(&self) -> FrameStats {
        self.stats
    }
    pub(crate) fn upload_stats(&self) -> UploadStats {
        self.uploads.stats()
    }

    pub(crate) fn device_lost_reason(&self) -> Option<wgpu::DeviceLostReason> {
        self.state.lost.get().copied()
    }

    fn check(&self) -> Result<(), RenderError> {
        match self.state.error.get() {
            Some(e) => Err(e.clone()),
            None => Ok(()),
        }
    }

    fn poll(&mut self, mode: wgpu::PollType) -> Result<(), RenderError> {
        self.device.poll(mode).map_err(|e| error("poll", e))?;
        self.check()?;
        let completed = self.completed.load(Ordering::Acquire);
        self.uploads.reclaim(completed);
        self.retired.retain(|(serial, _)| *serial > completed);
        Ok(())
    }

    fn submit(&mut self, encoder: wgpu::CommandEncoder) -> Result<u64, RenderError> {
        self.check()?;
        self.serial = self
            .serial
            .checked_add(1)
            .ok_or_else(|| error("submit", "submission counter exhausted"))?;
        let serial = self.serial;
        let completed = self.completed.clone();
        self.queue.submit([encoder.finish()]);
        self.queue.on_submitted_work_done(move || {
            completed.fetch_max(serial, Ordering::Release);
        });
        self.check()?;
        Ok(serial)
    }

    pub(crate) fn wait_idle(&mut self) -> Result<(), RenderError> {
        self.poll(wgpu::PollType::wait_indefinitely())
    }

    pub(crate) fn trim_memory(&mut self) -> Result<(), RenderError> {
        if !self.hosted {
            self.poll(wgpu::PollType::Poll)?;
        }
        self.multisampled = None;
        self.instances = [None, None];
        self.mask_slots = [None, None];
        self.uploads.trim_memory();
        Ok(())
    }

    fn validate_extent(&self, width: u32, height: u32) -> Result<(), RenderError> {
        let max = self.device.limits().max_texture_dimension_2d;
        if width > max || height > max {
            return Err(error(
                "target size",
                format!("{width} x {height} exceeds device limit {max}"),
            ));
        }
        Ok(())
    }

    pub(crate) fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        self.validate_extent(width, height)?;
        self.check()?;
        let p = self
            .presentation
            .as_mut()
            .ok_or_else(|| error("resize", "no window surface"))?;
        p.config.width = width;
        p.config.height = height;
        if width > 0 && height > 0 {
            p.surface.configure(&self.device, &p.config);
        } else {
            self.multisampled = None;
        }
        self.check()
    }

    fn prepare(
        &self,
        primitives: impl ExactSizeIterator<Item = Primitive>,
        masks: &[RoundedClipSpan],
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<Batch, RenderError> {
        self.check()?;
        let mut batch = batch::prepare(
            primitives,
            scale,
            width,
            height,
            self.device.limits().max_buffer_size,
        )?;
        for draw in &batch.draws {
            if let Some(id) = draw.image
                && self.images.get(&id).is_none()
            {
                return Err(error("image", "stale or foreign image handle"));
            }
        }
        if !masks.is_empty() {
            let limits = self.device.limits();
            if limits.max_storage_buffers_per_shader_stage == 0 || limits.max_bind_groups < 2 {
                return Err(error(
                    "rounded clips",
                    "requires two bind groups and one fragment storage buffer",
                ));
            }
            batch.masks = masks::encode(
                batch.bytes.len() / INSTANCE_BYTES,
                masks,
                scale,
                masks::limit(&limits),
            )?;
            self.clipped.get_or_init(|| masks::Pipeline::new(self));
            self.check()?;
        }
        Ok(batch)
    }

    pub(crate) fn render(
        &mut self,
        primitives: impl ExactSizeIterator<Item = Primitive>,
        masks: &[RoundedClipSpan],
        scale: ScaleFactor,
    ) -> Result<RenderStatus, RenderError> {
        let p = self
            .presentation
            .as_ref()
            .ok_or_else(|| error("present", "no window surface"))?;
        let (width, height) = (p.config.width, p.config.height);
        if width == 0 || height == 0 {
            return Ok(RenderStatus::Suspended);
        }
        let batch = self.prepare(primitives, masks, scale, width, height)?;
        use wgpu::CurrentSurfaceTexture as Current;
        use zest_core::frame_trace::{self, Phase};
        let acquired = {
            let _acquire = frame_trace::span(Phase::Wsi);
            p.surface.get_current_texture()
        };
        let (frame, suboptimal) = match acquired {
            Current::Success(frame) => (frame, false),
            Current::Suboptimal(frame) => (frame, true),
            Current::Timeout | Current::Occluded => return Ok(RenderStatus::Skipped),
            Current::Outdated => return Ok(RenderStatus::NeedsResize),
            Current::Lost => {
                self.check()?;
                let p = self.presentation.as_mut().unwrap();
                p.surface = p
                    .instance
                    .create_surface(p.window.clone())
                    .map_err(|e| error("recreate surface", e))?;
                return Ok(RenderStatus::NeedsResize);
            }
            Current::Validation => {
                self.check()?;
                return Err(error("surface", "acquisition failed validation"));
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let (encoder, stats) = self.encode(&view, batch)?;
        {
            let _submit = frame_trace::span(Phase::Submit);
            self.submit(encoder)?;
        }
        {
            let _present = frame_trace::span(Phase::Present);
            self.queue.present(frame);
            self.poll(wgpu::PollType::Poll)?;
        }
        self.stats = stats;
        self.slot ^= 1;
        if suboptimal {
            self.resize(width, height)?;
        }
        Ok(RenderStatus::Presented)
    }

    fn encode(
        &mut self,
        view: &wgpu::TextureView,
        batch: Batch,
    ) -> Result<(wgpu::CommandEncoder, FrameStats), RenderError> {
        self.ensure_attachment(view.texture().size())?;
        let bytes = batch.bytes.len() as u64;
        let slot = &mut self.instances[self.slot];
        if bytes > slot.as_ref().map_or(0, wgpu::Buffer::size) {
            *slot = Some(
                self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Zest instances"),
                    size: bytes
                        .next_power_of_two()
                        .min(self.device.limits().max_buffer_size),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
            );
        }
        let capacity = slot.as_ref().map_or(0, wgpu::Buffer::size);
        let masks = if batch.masks.is_empty() {
            None
        } else {
            Some(self.clipped.get().unwrap().write(
                &self.device,
                &self.queue,
                &mut self.mask_slots[self.slot],
                &batch.masks,
            ))
        };
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let timing = self.profiler.begin(
            &self.device,
            &mut encoder,
            self.instances[self.slot].as_ref(),
            &batch.bytes,
        );
        let backdrops = if let Some(buffer) = self.instances[self.slot].as_ref() {
            if bytes > 0 && timing.as_ref().is_none_or(|s| !s.copy) {
                self.queue.write_buffer(buffer, 0, &batch.bytes);
            }
            self.backdrops(
                &mut encoder,
                buffer,
                &batch,
                masks.as_ref(),
                view.texture().size(),
            )?
        } else {
            Vec::new()
        };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Zest UI"),
                timestamp_writes: timing.as_ref().map(profiler::Sample::writes),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.multisampled.as_ref().unwrap_or(view),
                    depth_slice: None,
                    resolve_target: self.multisampled.as_ref().map(|_| view),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR),
                        store: if self.multisampled.is_some() {
                            wgpu::StoreOp::Discard
                        } else {
                            wgpu::StoreOp::Store
                        },
                    },
                })],
                ..Default::default()
            });
            if bytes > 0 {
                let buffer = self.instances[self.slot].as_ref().unwrap();
                self.record(&mut pass, buffer, &batch, masks.as_ref(), &backdrops);
            }
        }
        if let Some(sample) = timing {
            self.profiler.finish(
                sample,
                &mut encoder,
                &self.device,
                &self.queue,
                self.serial + 1,
            );
        }
        let stats = FrameStats {
            quads: batch.bytes.len() / INSTANCE_BYTES,
            draw_calls: batch.draws.len() as u32,
            uploaded_bytes: bytes,
            clip_bytes: batch.masks.len() as u64,
            vertex_capacity: capacity,
        };
        self.check()?;
        Ok((encoder, stats))
    }

    // Render each prefix into a sampleable texture so surfaces and host bundles
    // do not need COPY_SRC usage. Previously blurred layers remain in order.
    fn backdrops(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        buffer: &wgpu::Buffer,
        batch: &Batch,
        masks: Option<&wgpu::BindGroup>,
        size: wgpu::Extent3d,
    ) -> Result<Vec<wgpu::BindGroup>, RenderError> {
        let count = batch.draws.iter().filter(|d| d.backdrop).count();
        if count == 0 {
            return Ok(Vec::new());
        }
        let budget = u64::from(size.width) * u64::from(size.height) * 8;
        if budget.saturating_mul(count as u64) > 512 * 1024 * 1024 {
            return Err(error("blur", "backdrop memory budget exceeded"));
        }
        let sampler = self.linear_sampler.get_or_init(|| {
            self.device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            })
        });
        let mut layers = Vec::with_capacity(count);
        let texture = |samples, usage| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Zest backdrop"),
                size,
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format: self.format,
                usage,
                view_formats: &[],
            })
        };
        let msaa = (self.samples > 1).then(|| {
            texture(self.samples, wgpu::TextureUsages::RENDER_ATTACHMENT)
                .create_view(&Default::default())
        });
        for _ in 0..count {
            let target = texture(
                1,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let view = target.create_view(&Default::default());
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("Zest backdrop prefix"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: msaa.as_ref().unwrap_or(&view),
                        depth_slice: None,
                        resolve_target: msaa.as_ref().map(|_| &view),
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(CLEAR),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                self.record(&mut pass, buffer, batch, masks, &layers);
            }
            layers.push(images::bind(
                &self.device,
                &target,
                &self.image_layout,
                sampler,
            ));
        }
        Ok(layers)
    }

    fn record<'a>(
        &'a self,
        pass: &mut impl wgpu::util::RenderEncoder<'a>,
        buffer: &'a wgpu::Buffer,
        batch: &Batch,
        masks: Option<&'a wgpu::BindGroup>,
        backdrops: &'a [wgpu::BindGroup],
    ) {
        if let Some(group) = masks {
            pass.set_pipeline(&self.clipped.get().unwrap().pipeline);
            pass.set_bind_group(1, Some(group), &[]);
        } else {
            pass.set_pipeline(&self.pipeline);
        }
        pass.set_vertex_buffer(0, Some(buffer.slice(..batch.bytes.len() as u64)));
        let mut layers = backdrops.iter();
        for draw in &batch.draws {
            let group = if draw.backdrop {
                let Some(layer) = layers.next() else { break };
                layer
            } else {
                draw.image
                    .as_ref()
                    .map_or(&self.white, |id| self.images.get(id).unwrap())
            };
            pass.set_bind_group(0, Some(group), &[]);
            pass.draw(0..6, draw.first..draw.first + draw.count);
        }
    }

    pub(crate) fn bundle(
        &self,
        primitives: impl ExactSizeIterator<Item = Primitive>,
        masks: &[RoundedClipSpan],
        scale: ScaleFactor,
        width: u32,
        height: u32,
    ) -> Result<wgpu::RenderBundle, RenderError> {
        use wgpu::util::DeviceExt;
        self.validate_extent(width, height)?;
        let batch = self.prepare(primitives, masks, scale, width, height)?;
        // A bundle can be replayed in any order. Never point it at a mutable
        // frame slot that another render could overwrite before submission.
        let instances = (!batch.bytes.is_empty()).then(|| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Zest bundle instances"),
                    contents: &batch.bytes,
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let masks = (!batch.masks.is_empty()).then(|| {
            let buffer = self
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Zest bundle masks"),
                    contents: &batch.masks,
                    usage: wgpu::BufferUsages::STORAGE,
                });
            self.clipped.get().unwrap().bind(&self.device, &buffer)
        });
        let mut encoder =
            self.device
                .create_render_bundle_encoder(&wgpu::RenderBundleEncoderDescriptor {
                    label: Some("Zest UI bundle"),
                    color_formats: &[Some(self.format)],
                    depth_stencil: None,
                    sample_count: self.samples,
                    multiview: None,
                });
        let mut layers = Vec::new();
        if let Some(buffer) = instances.as_ref() {
            if batch.draws.iter().any(|d| d.backdrop) {
                let mut prep = self.device.create_command_encoder(&Default::default());
                layers = self.backdrops(
                    &mut prep,
                    buffer,
                    &batch,
                    masks.as_ref(),
                    wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                )?;
                self.queue.submit([prep.finish()]);
            }
            self.record(&mut encoder, buffer, &batch, masks.as_ref(), &layers);
        }
        let bundle = encoder.finish(&wgpu::RenderBundleDescriptor {
            label: Some("Zest UI"),
        });
        self.check()?;
        Ok(bundle)
    }
}
