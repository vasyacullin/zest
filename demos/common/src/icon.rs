use zest::desktop::WindowIcon;

// The gallery's citrus mark, rasterized before the first GPU surface exists.
// Sample in a 40-unit design space and average coverage into straight RGBA.
pub(super) fn window_icon() -> Option<WindowIcon> {
    const SIZE: u32 = 64;
    const SAMPLES: u32 = 4;
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut channels = [0; 3];
            let mut hits = 0;
            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let at = |i| (i as f32 + 0.5) * 40. / (SIZE * SAMPLES) as f32;
                    if let Some(color) = sample(at(x * SAMPLES + sx), at(y * SAMPLES + sy)) {
                        channels[0] += color >> 16;
                        channels[1] += color >> 8 & 255;
                        channels[2] += color & 255;
                        hits += 1;
                    }
                }
            }
            rgba.extend(channels.map(|n| (n / hits.max(1)) as u8));
            rgba.push((hits * 255 / (SAMPLES * SAMPLES)) as u8);
        }
    }
    WindowIcon::from_rgba(rgba, SIZE, SIZE).ok()
}

fn sample(x: f32, y: f32) -> Option<u32> {
    let dx = x - 19.;
    let dy = y - 22.;
    let r = dx * dx + dy * dy;
    let cut = dx
        .abs()
        .min((0.5 * dx.abs() - 0.866_025_4 * dy.abs()).abs());
    let leaf_x = x - 29.;
    let leaf_y = y - 5.;
    let u = leaf_x * 0.94 - leaf_y * 0.34;
    let v = leaf_y * 0.94 + leaf_x * 0.34;
    if u * u / 32. + v * v / 5. <= 1. {
        Some(0x80dfbd)
    } else if r <= 2.8 * 2.8 {
        Some(0xffd44e)
    } else if r <= 13. * 13. {
        Some(if cut < 1. { 0x162444 } else { 0xffed85 })
    } else if r <= 16. * 16. {
        Some(0xffd44e)
    } else if r <= 18. * 18. || u * u / 56. + v * v / 16. <= 1. {
        Some(0x162444)
    } else {
        None
    }
}
