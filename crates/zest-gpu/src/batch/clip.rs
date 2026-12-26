//! A table starts with one clip head per instance, followed by mask links.
//! Multi-stop gradients append their stops after the links during batching.
use crate::{RenderError, error};
use std::collections::HashMap;
use zest_core::geometry::ScaleFactor;
use zest_paint::RoundedClipSpan;

#[derive(Default)]
pub(super) struct ClipLinks(HashMap<[u32; 10], u32>);

impl ClipLinks {
    pub(super) fn encode(
        &mut self,
        bytes: &mut Vec<u8>,
        count: usize,
        spans: &[RoundedClipSpan],
        scale: ScaleFactor,
        max_bytes: u64,
    ) -> Result<(), RenderError> {
        let max_words = (max_bytes / 4).min(u64::from(u32::MAX)) as usize;
        let too_large = || error("rounded clips", "mask table exceeds storage buffer limit");
        bytes.clear();
        self.0.clear();
        if count > max_words {
            return Err(too_large());
        }
        let prefix = count.checked_mul(4).ok_or_else(too_large)?;
        bytes
            .try_reserve(prefix)
            .map_err(|e| error("mask allocation", e))?;
        bytes.resize(prefix, 0);
        // The painter closes nested ranges inside-out. Reversing them lets each
        // new link inherit its enclosing head without a per-instance stack.
        for span in spans.iter().rev() {
            if span.range.is_empty() || span.range.end > count {
                return Err(error("rounded clips", "invalid instance range"));
            }
            let b = span.clip.bounds;
            let half_w = b.size.width * 0.5;
            let half_h = b.size.height * 0.5;
            let transform = span.clip.transform;
            let center = transform.map(zest_core::geometry::Point::new(
                b.origin.x + half_w,
                b.origin.y + half_h,
            ));
            let [a, b, c, d, _, _] = transform
                .inverse()
                .ok_or_else(|| error("rounded clips", "invalid mask transform"))?
                .coefficients();
            let fields = [
                center.x * scale.get(),
                center.y * scale.get(),
                half_w * scale.get(),
                half_h * scale.get(),
                span.clip.effective_radius() * scale.get(),
                a,
                b,
                c,
                d,
            ]
            .map(|n| n as f32);
            if !fields.iter().all(|n| n.is_finite()) {
                return Err(error("rounded clips", "mask geometry exceeds f32 range"));
            }
            let parent = u32::from_ne_bytes(bytes.as_chunks::<4>().0[span.range.start]);
            // Inverting an axis-aligned transform can introduce negative zeros.
            // Equivalent masks must produce the same binary deduplication key.
            let [x, y, w, h, r, a, b, c, d] =
                fields.map(|value| if value == 0. { 0 } else { value.to_bits() });
            let key = [parent, x, y, w, h, r, a, b, c, d];
            let head = if let Some(&head) = self.0.get(&key) {
                head
            } else {
                if max_words - bytes.len() / 4 < key.len() {
                    return Err(too_large());
                }
                let head = (bytes.len() / 4) as u32;
                bytes
                    .try_reserve(key.len() * 4)
                    .map_err(|e| error("mask allocation", e))?;
                bytes.extend_from_slice(key.map(u32::to_ne_bytes).as_flattened());
                self.0.insert(key, head);
                head
            };
            bytes.as_chunks_mut::<4>().0[span.range.clone()].fill(head.to_ne_bytes());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zest_core::geometry::Rect;
    use zest_paint::RoundedClip;

    #[test]
    fn rejects_ranges_outside_the_instance_prefix_even_after_links_were_appended() {
        let clip = RoundedClip::new(Rect::from_xywh(0., 0., 32., 16.), 4.);
        let mut bytes = Vec::new();
        let mut links = ClipLinks::default();
        for range in [0..0, 2..2, 2..3, 0..3, usize::MAX - 1..usize::MAX] {
            let spans = [
                RoundedClipSpan { clip, range },
                RoundedClipSpan { clip, range: 0..2 },
            ];
            assert!(
                links
                    .encode(&mut bytes, 2, &spans, ScaleFactor::default(), 4096)
                    .is_err()
            );
        }
        assert!(
            links
                .encode(
                    &mut bytes,
                    usize::MAX,
                    &[],
                    ScaleFactor::default(),
                    u64::MAX
                )
                .is_err()
        );
        links
            .encode(&mut bytes, 2, &[], ScaleFactor::default(), 8)
            .unwrap();
        assert_eq!(bytes, [0; 8]);
    }

    #[test]
    fn repeated_siblings_share_links_but_keep_different_parents() {
        let shape = |radius| RoundedClip::new(Rect::from_xywh(2., 4., 40., 20.), radius);
        let a = shape(100.);
        let b = shape(2.);
        let spans = [
            RoundedClipSpan {
                clip: b,
                range: 1..2,
            },
            RoundedClipSpan {
                clip: b,
                range: 2..4,
            },
            RoundedClipSpan {
                clip: a,
                range: 0..4,
            },
            RoundedClipSpan {
                clip: b,
                range: 5..6,
            },
        ];
        let scale = ScaleFactor::new(1.5).unwrap();
        let size = 4 * (6 + 3 * 10);
        let mut packed = Vec::new();
        let mut links = ClipLinks::default();
        links.encode(&mut packed, 6, &spans, scale, size).unwrap();
        assert_eq!(packed.len() as u64, size);
        let words: Vec<_> = packed
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| u32::from_ne_bytes(*b))
            .collect();
        assert_eq!(&words[..6], &[16, 26, 26, 26, 0, 6]);
        assert_eq!(words[26], 16);
        assert_eq!(words[16], 0);
        assert_eq!(words[6], 0);
        assert_eq!(
            &words[17..26],
            &[33., 21., 30., 15., 15., 1., 0., 0., 1.].map(f32::to_bits)
        );
        for limit in [0, 23, size - 1] {
            assert!(links.encode(&mut packed, 6, &spans, scale, limit).is_err());
        }
        assert!(
            links
                .encode(
                    &mut packed,
                    6,
                    &spans,
                    ScaleFactor::new(f64::MAX).unwrap(),
                    size
                )
                .is_err()
        );
    }
}
