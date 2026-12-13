use super::*;

fn upload_layout(
    width: u32,
    height: u32,
    pixels: &[u8],
    max_dimension: u32,
    max_buffer: u64,
    alignment: u64,
) -> Result<(u32, u64), RenderError> {
    if width == 0
        || height == 0
        || width > max_dimension
        || height > max_dimension
        || (u64::from(width) * u64::from(height)).checked_mul(4) != Some(pixels.len() as u64)
    {
        return Err(error(
            "image upload",
            "nonzero dimensions within adapter limits and exactly width*height*4 bytes are required",
        ));
    }
    let pitch = (u64::from(width) * 4).div_ceil(alignment) * alignment;
    let size = pitch * u64::from(height);
    if size > max_buffer {
        return Err(error("image upload", "padded pixels exceed buffer limit"));
    }
    Ok((
        u32::try_from(pitch).map_err(|e| error("image row pitch", e))?,
        size,
    ))
}

fn texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Zest image"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: RGBA,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

pub(super) fn bind(
    device: &wgpu::Device,
    texture: &wgpu::Texture,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    let view = texture.create_view(&Default::default());
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Zest image"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

pub(super) fn white(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    let texture = texture(device, 1, 1);
    queue.write_texture(
        texture.as_image_copy(),
        &[255; 4],
        wgpu::TexelCopyBufferLayout::default(),
        texture.size(),
    );
    bind(device, &texture, layout, sampler)
}

impl NativeRenderer {
    pub(crate) fn register_texture(
        &mut self,
        texture: &wgpu::Texture,
    ) -> Result<ImageId, RenderError> {
        self.register_filtered(texture, wgpu::FilterMode::Nearest)
    }

    pub(crate) fn register_filtered(
        &mut self,
        texture: &wgpu::Texture,
        filter: wgpu::FilterMode,
    ) -> Result<ImageId, RenderError> {
        self.check()?;
        if texture.dimension() != wgpu::TextureDimension::D2
            || texture.depth_or_array_layers() != 1
            || texture.sample_count() != 1
            || !texture
                .usage()
                .contains(wgpu::TextureUsages::TEXTURE_BINDING)
            || !pipeline::supports_format(texture.format())
        {
            return Err(error(
                "image",
                "expected a single-sample 2D RGBA8, BGRA8 or RGBA16Float texture with TEXTURE_BINDING usage",
            ));
        }
        let sampler = match filter {
            wgpu::FilterMode::Nearest => &self.sampler,
            wgpu::FilterMode::Linear => self.linear_sampler.get_or_init(|| {
                self.device.create_sampler(&wgpu::SamplerDescriptor {
                    mag_filter: filter,
                    min_filter: filter,
                    ..Default::default()
                })
            }),
        };
        let group = bind(&self.device, texture, &self.image_layout, sampler);
        self.check()?;
        Ok(self.images.insert(group))
    }

    // Queue writes are consumed on the host's next submission. The same
    // path batches automatic UI images instead of one submit per paragraph.
    pub(crate) fn queue_rgba8(
        &mut self,
        width: u32,
        height: u32,
        rgba8: &[u8],
        filter: wgpu::FilterMode,
    ) -> Result<ImageId, RenderError> {
        self.check()?;
        let limits = self.device.limits();
        upload_layout(
            width,
            height,
            rgba8,
            limits.max_texture_dimension_2d,
            limits.max_buffer_size,
            1,
        )?;
        let texture = texture(&self.device, width, height);
        self.write_pixels(&texture, [0, 0], [width, height], rgba8);
        self.register_filtered(&texture, filter)
    }

    #[cfg(feature = "widgets")]
    pub(crate) fn atlas_page(
        &mut self,
        edge: u32,
    ) -> Result<(wgpu::Texture, ImageId), RenderError> {
        self.validate_extent(edge, edge)?;
        let page = texture(&self.device, edge, edge);
        let handle = self.register_texture(&page)?;
        Ok((page, handle))
    }

    pub(crate) fn write_pixels(
        &mut self,
        texture: &wgpu::Texture,
        [x, y]: [u32; 2],
        [width, height]: [u32; 2],
        rgba8: &[u8],
    ) {
        debug_assert_eq!(rgba8.len() as u64, u64::from(width) * u64::from(height) * 4);
        let mut dest = texture.as_image_copy();
        dest.origin = wgpu::Origin3d { x, y, z: 0 };
        self.queue.write_texture(
            dest,
            rgba8,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * 4),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.uploads.queued(rgba8.len() as u64);
    }

    pub(crate) fn image_stats(&self) -> ImageStats {
        ImageStats {
            live: self.images.len(),
            retired: self.retired.len(),
        }
    }

    pub(crate) fn upload_rgba8(
        &mut self,
        width: u32,
        height: u32,
        rgba8: &[u8],
    ) -> Result<ImageId, RenderError> {
        if self.hosted {
            return self.queue_rgba8(width, height, rgba8, wgpu::FilterMode::Nearest);
        }
        self.check()?;
        let limits = self.device.limits();
        let (pitch, size) = upload_layout(
            width,
            height,
            rgba8,
            limits.max_texture_dimension_2d,
            limits.max_buffer_size,
            wgpu::COPY_BYTES_PER_ROW_ALIGNMENT.into(),
        )?;
        let texture = texture(&self.device, width, height);
        self.check()?;
        self.upload(&texture, rgba8, pitch, size)?;
        self.register_texture(&texture)
    }

    pub(crate) fn remove_image(&mut self, id: ImageId) -> Result<bool, RenderError> {
        self.check()?;
        let Some(image) = self.images.remove(&id) else {
            return Ok(false);
        };
        // Bundles own their bind groups. No Zest submission needs tracking
        // on a device whose queue is controlled by the embedding application.
        if !self.hosted && self.serial > self.completed.load(Ordering::Acquire) {
            self.retired.push((self.serial, image));
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upload_layout_checks_dimensions_bytes_and_padded_limits() {
        assert_eq!(
            upload_layout(3, 2, &[0; 24], 1024, 1024, 256).unwrap(),
            (256, 512)
        );
        assert!(upload_layout(3, 2, &[0; 23], 1024, 1024, 256).is_err());
        assert!(upload_layout(3, 2, &[0; 24], 1024, 256, 256).is_err());
        assert!(upload_layout(0, 0, &[], 1024, 1024, 256).is_err());
        assert!(upload_layout(3, 2, &[0; 24], 2, 1024, 256).is_err());
    }
}
