use std::{borrow::Cow, sync::LazyLock};
use zest_widgets::Color;

// The sampler interpolates linear-light texels. Multiply RGB before the
// interpolation so fully transparent neighbors contribute no color.
pub(super) fn premultiply(bytes: &[u8]) -> Cow<'_, [u8]> {
    if bytes.as_chunks::<4>().0.iter().all(|p| p[3] == 255) {
        return Cow::Borrowed(bytes);
    }
    let mut pixels = bytes.to_vec();
    for [r, g, b, a] in pixels.as_chunks_mut::<4>().0 {
        match *a {
            255 => {}
            0 => (*r, *g, *b) = (0, 0, 0),
            alpha => {
                let row = &TABLE[alpha as usize];
                *r = row[*r as usize];
                *g = row[*g as usize];
                *b = row[*b as usize];
            }
        }
    }
    Cow::Owned(pixels)
}

// Initialized only on the first filtered image with partial alpha.
static TABLE: LazyLock<Vec<[u8; 256]>> = LazyLock::new(|| {
    (0..=255u8)
        .map(|alpha| {
            std::array::from_fn(|i| {
                let [r, _, _, a] = Color([i as u8, 0, 0, alpha]).linear();
                let c = r * a;
                let encoded = if c <= 0.0031308 {
                    c * 12.92
                } else {
                    1.055 * c.powf(1. / 2.4) - 0.055
                };
                (encoded * 255.).round() as u8
            })
        })
        .collect()
});

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_preserves_opaque_storage_and_discards_hidden_colors() {
        assert!(matches!(premultiply(&[7, 40, 211, 255]), Cow::Borrowed(_)));
        assert_eq!(
            premultiply(&[255, 0, 0, 128, 0, 255, 255, 0]).as_ref(),
            [188, 0, 0, 128, 0, 0, 0, 0]
        );
        for channel in 0..=255u8 {
            let mut last = 0;
            for row in TABLE.iter() {
                let value = row[channel as usize];
                assert!((last..=channel).contains(&value));
                last = value;
            }
            assert_eq!(last, channel);
        }
    }
}
