//! Shared prepasses for window frames, offscreen captures and render bundles.
//! A layer keeps only its covered pixel rectangle. Earlier draws in the same
//! pass can be replayed into a backdrop without sampling the output surface.
use super::*;
use std::collections::{HashMap, HashSet};

const TARGET_BUDGET: u64 = 512 * 1024 * 1024;

fn check_budget(plan: &batch::Plan, pixel_bytes: u64, samples: u32) -> Result<(), RenderError> {
    let mut attachments = HashSet::new();
    let mut total = 0u64;
    for target in &plan.targets {
        let size @ [w, h] = plan.passes[target.pass].size;
        let pixels = u64::from(w) * u64::from(h);
        let bytes = pixels.saturating_mul(pixel_bytes);
        // Round up small surfaces to account for texture alignment. One
        // multisample attachment is shared by all passes of the same size.
        let charge = |n: u64| n.saturating_add(65535) & !65535;
        total = total.saturating_add(charge(bytes));
        if samples > 1 && attachments.insert(size) {
            total = total.saturating_add(charge(bytes.saturating_mul(u64::from(samples))));
        }
        if total > TARGET_BUDGET {
            return Err(error("layers", "layer and backdrop memory budget exceeded"));
        }
    }
    Ok(())
}

/// A reusable UI bundle with its own offscreen render passes.
///
/// Use [Self::encode] before the host's render pass on each frame. All passes
/// then observe the host textures in queue order, including images beneath a
/// blur or inside a filtered layer. The host owns submission. A prepared
/// bundle retains its own GPU resources independently of the renderer.
pub struct PreparedBundle {
    output: wgpu::RenderBundle,
    prepasses: Vec<(Surface, wgpu::RenderBundle)>,
}

impl PreparedBundle {
    /// Number of offscreen passes. A flat UI returns zero.
    pub fn prepass_count(&self) -> usize {
        self.prepasses.len()
    }

    /// Record the prepasses in dependency order and return the final bundle
    /// for `pass.execute_bundles([bundle])`. Encode the host pass afterwards
    /// on the same device, using the original viewport and sample count.
    /// Finish drawing that output before encoding another update to this
    /// bundle's intermediate textures.
    #[must_use]
    pub fn encode(&self, encoder: &mut wgpu::CommandEncoder) -> &wgpu::RenderBundle {
        for (surface, bundle) in &self.prepasses {
            surface.begin(encoder, None).execute_bundles([bundle]);
        }
        &self.output
    }
}

pub(super) struct Surface {
    view: wgpu::TextureView,
    msaa: Option<wgpu::TextureView>,
    group: wgpu::BindGroup,
    clear: wgpu::Color,
    backdrop: bool,
}

impl Surface {
    fn size(&self) -> [u32; 2] {
        let size = self.view.texture().size();
        [size.width, size.height]
    }

    fn begin<'e>(
        &self,
        encoder: &'e mut wgpu::CommandEncoder,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            timestamp_writes,
            label: Some(if self.backdrop {
                "Zest backdrop prefix"
            } else {
                "Zest layer contents"
            }),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: self.msaa.as_ref().unwrap_or(&self.view),
                depth_slice: None,
                resolve_target: self.msaa.as_ref().map(|_| &self.view),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(self.clear),
                    store: if self.msaa.is_some() {
                        wgpu::StoreOp::Discard
                    } else {
                        wgpu::StoreOp::Store
                    },
                },
            })],
            ..Default::default()
        })
    }
}

impl NativeRenderer {
    pub(super) fn target_pixel_bytes(&self) -> u64 {
        if self.format == wgpu::TextureFormat::Rgba16Float {
            8
        } else {
            4
        }
    }

    pub(super) fn prepare_targets(
        &self,
        plan: &batch::Plan,
        table: bool,
    ) -> Result<(), RenderError> {
        if plan.targets.is_empty() {
            return Ok(());
        }
        check_budget(plan, self.target_pixel_bytes(), self.samples)?;
        if plan.targets.iter().any(|target| !target.backdrop) {
            self.cropped[usize::from(table)].get_or_init(|| {
                pipeline::create(
                    &self.device,
                    self.format,
                    self.samples,
                    &self.image_layout,
                    table.then(|| &self.clipped.get().unwrap().layout),
                    true,
                )
            });
            self.check()?;
        }
        Ok(())
    }

    // Matching frame slots retain textures, views and bind groups. Reuse is
    // ordered by the queue. Bundles pass an empty vector and own their slots.
    pub(super) fn update_surfaces(
        &self,
        plan: &batch::Plan,
        mut slots: Vec<Surface>,
        root_clear: wgpu::Color,
    ) -> (Vec<Surface>, usize) {
        slots.truncate(plan.targets.len());
        let mut reused = 0;
        let mut attachments = None;
        for (i, target) in plan.targets.iter().enumerate() {
            let commands = &plan.passes[target.pass];
            let clear = if commands.marker.is_some() {
                wgpu::Color::TRANSPARENT
            } else {
                root_clear
            };
            if let Some(slot) = slots.get_mut(i)
                && slot.size() == commands.size
            {
                slot.clear = clear;
                slot.backdrop = target.backdrop;
                reused += usize::from(!target.backdrop);
                continue;
            }
            let [width, height] = commands.size;
            let texture = |samples, usage| {
                self.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("Zest intermediate color"),
                    size: wgpu::Extent3d {
                        width,
                        height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage,
                    view_formats: &[],
                })
            };
            let color = texture(
                1,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            let msaa = (self.samples > 1).then(|| {
                let map = attachments.get_or_insert_with(|| {
                    slots
                        .iter()
                        .filter_map(|s| Some((s.size(), s.msaa.clone()?)))
                        .collect::<HashMap<_, _>>()
                });
                map.entry(commands.size)
                    .or_insert_with(|| {
                        texture(self.samples, wgpu::TextureUsages::RENDER_ATTACHMENT)
                            .create_view(&Default::default())
                    })
                    .clone()
            });
            // Only blur samples with a sampler. A layer uses an exact texel load.
            let sampler = self.linear_sampler.get_or_init(|| {
                self.device.create_sampler(&wgpu::SamplerDescriptor {
                    mag_filter: wgpu::FilterMode::Linear,
                    min_filter: wgpu::FilterMode::Linear,
                    ..Default::default()
                })
            });
            let surface = Surface {
                view: color.create_view(&Default::default()),
                msaa,
                group: images::bind(&self.device, &color, &self.image_layout, sampler),
                clear,
                backdrop: target.backdrop,
            };
            if let Some(slot) = slots.get_mut(i) {
                *slot = surface;
            } else {
                slots.push(surface);
            }
        }
        (slots, reused)
    }

    pub(super) fn prepasses(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        buffer: &wgpu::Buffer,
        plan: &batch::Plan,
        masks: Option<&wgpu::BindGroup>,
        timing: Option<&profiler::Sample>,
    ) {
        for (i, target) in plan.targets.iter().enumerate() {
            let start = timing
                .filter(|_| i == 0)
                .map(|sample| sample.writes(true, false));
            let mut pass = self.surfaces[i].begin(encoder, start);
            self.record(
                &mut pass,
                buffer,
                &plan.passes[target.pass],
                target.end,
                masks,
                &self.surfaces[..i],
            );
        }
    }

    pub(super) fn record_bundle(
        &self,
        plan: &batch::Plan,
        buffer: Option<&wgpu::Buffer>,
        masks: Option<&wgpu::BindGroup>,
    ) -> Result<PreparedBundle, RenderError> {
        let (surfaces, _) = self.update_surfaces(plan, Vec::new(), wgpu::Color::TRANSPARENT);
        let record = |commands: &batch::Pass, end, inputs: &[Surface]| {
            let mut encoder =
                self.device
                    .create_render_bundle_encoder(&wgpu::RenderBundleEncoderDescriptor {
                        label: Some("Zest UI bundle"),
                        color_formats: &[Some(self.format)],
                        depth_stencil: None,
                        sample_count: self.samples,
                        multiview: None,
                    });
            if let Some(buffer) = buffer {
                self.record(&mut encoder, buffer, commands, end, masks, inputs);
            }
            encoder.finish(&wgpu::RenderBundleDescriptor {
                label: Some("Zest UI"),
            })
        };
        let mut bundles = Vec::with_capacity(surfaces.len());
        for (i, target) in plan.targets.iter().enumerate() {
            bundles.push(record(
                &plan.passes[target.pass],
                target.end,
                &surfaces[..i],
            ));
        }
        let root = &plan.passes[0];
        let output = record(root, root.draws.len(), &surfaces);
        self.check()?;
        Ok(PreparedBundle {
            output,
            prepasses: surfaces.into_iter().zip(bundles).collect(),
        })
    }

    pub(crate) fn snapshot(
        &self,
        prepared: PreparedBundle,
    ) -> Result<wgpu::RenderBundle, RenderError> {
        if !prepared.prepasses.is_empty() {
            let mut encoder = self.device.create_command_encoder(&Default::default());
            let _ = prepared.encode(&mut encoder);
            self.queue.submit([encoder.finish()]);
            self.check()?;
        }
        Ok(prepared.output)
    }

    pub(super) fn record<'a>(
        &'a self,
        pass: &mut impl wgpu::util::RenderEncoder<'a>,
        buffer: &'a wgpu::Buffer,
        commands: &batch::Pass,
        end: usize,
        masks: Option<&'a wgpu::BindGroup>,
        targets: &'a [Surface],
    ) {
        if let Some(marker) = commands.marker {
            pass.set_pipeline(self.cropped[usize::from(masks.is_some())].get().unwrap());
            let start = u64::from(marker) * INSTANCE_BYTES as u64 + 48;
            pass.set_vertex_buffer(1, Some(buffer.slice(start..start + 32)));
        } else if masks.is_some() {
            pass.set_pipeline(&self.clipped.get().unwrap().pipeline);
        } else {
            pass.set_pipeline(&self.pipeline);
        }
        if let Some(group) = masks {
            pass.set_bind_group(1, Some(group), &[]);
        }
        pass.set_vertex_buffer(0, Some(buffer.slice(..)));
        for draw in &commands.draws[..end] {
            let group = match draw.source {
                batch::Source::Target(i) => &targets[i].group,
                batch::Source::Texture(Some(id)) => self.images.get(&id).unwrap(),
                batch::Source::Texture(None) => &self.white,
            };
            pass.set_bind_group(0, Some(group), &[]);
            pass.draw(0..6, draw.first..draw.first + draw.count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_budget_counts_blur_prefixes_and_reuses_msaa_by_extent() {
        let bounds = zest_core::geometry::Rect::from_xywh(0., 0., 4096., 4096.);
        let list = DisplayList::build(|p| {
            p.with_opacity(0.5, |p| {
                p.quad(zest_paint::Quad {
                    bounds,
                    color: [1.; 4],
                })?;
                p.backdrop_blur(bounds, 0., 8.)?;
                p.backdrop_blur(bounds, 0., 4.)
            })
        })
        .unwrap();
        let batch = batch::prepare(
            list.primitives(),
            ScaleFactor::default(),
            4096,
            4096,
            4096,
            batch::PaintTable::default(),
        )
        .unwrap();
        assert_eq!(batch.plan.targets.len(), 3);
        // Three resolves plus the shared 4x attachment fit only at 4 bytes/px.
        assert!(check_budget(&batch.plan, 4, 4).is_ok());
        assert!(check_budget(&batch.plan, 8, 1).is_ok());
        assert!(check_budget(&batch.plan, 8, 4).is_err());
    }
}
