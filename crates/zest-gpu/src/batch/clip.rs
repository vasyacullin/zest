//! A table starts with one clip head per instance, followed by mask links.
//! Multi-stop gradients append their stops after the links during batching.
use crate::{RenderError, error};
use std::collections::{HashMap, hash_map::Entry};
use zest_core::geometry::ScaleFactor;
use zest_paint::{RoundedClip, RoundedClipSpan};

const LINK_WORDS: usize = 10;

#[derive(Default)]
pub(super) struct ClipLinks(HashMap<[u32; LINK_WORDS], u32>);

fn table_too_large() -> RenderError {
    error("rounded clips", "mask table exceeds storage buffer limit")
}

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
        bytes.clear();
        self.0.clear();
        if count > max_words {
            return Err(table_too_large());
        }
        let prefix = count.checked_mul(4).ok_or_else(table_too_large)?;
        bytes
            .try_reserve(prefix)
            .map_err(|e| error("mask allocation", e))?;
        bytes.resize(prefix, 0);
        // Repeated stacks can skip both matrix inversion and hashing. Keep two
        // children per slot for alternating siblings. Entries borrow this call's
        // spans, so links cannot outlive the table or cross a DPI change.
        const SLOTS: usize = 16;
        let mut recent = [[None; 2]; SLOTS + 1];
        // The painter closes nested ranges inside-out. Reversing them lets each
        // new link inherit its enclosing head without a per-instance stack.
        for span in spans.iter().rev() {
            if span.range.is_empty() || span.range.end > count {
                return Err(error("rounded clips", "invalid instance range"));
            }
            let parent = u32::from_ne_bytes(bytes.as_chunks::<4>().0[span.range.start]);
            // Slot zero holds root clips. Other heads are word offsets into
            // the links after the prefix. Always verify the full parent on a hit.
            let index = if parent == 0 {
                0
            } else {
                1 + (parent as usize - count) / LINK_WORDS % SLOTS
            };
            let slot = &mut recent[index];
            let cached = slot
                .iter()
                .flatten()
                .find_map(|&(p, clip, head)| (p == parent && clip == &span.clip).then_some(head));
            let head = if let Some(head) = cached {
                head
            } else {
                let head = self.link(bytes, parent, &span.clip, scale, max_words)?;
                *slot = [Some((parent, &span.clip, head)), slot[0]];
                head
            };
            bytes.as_chunks_mut::<4>().0[span.range.clone()].fill(head.to_ne_bytes());
        }
        Ok(())
    }

    fn link(
        &mut self,
        bytes: &mut Vec<u8>,
        parent: u32,
        clip: &RoundedClip,
        scale: ScaleFactor,
        max_words: usize,
    ) -> Result<u32, RenderError> {
        let b = clip.bounds;
        let half_w = b.size.width * 0.5;
        let half_h = b.size.height * 0.5;
        let transform = clip.transform;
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
            clip.effective_radius() * scale.get(),
            a,
            b,
            c,
            d,
        ]
        .map(|n| n as f32);
        if !fields.iter().all(|n| n.is_finite()) {
            return Err(error("rounded clips", "mask geometry exceeds f32 range"));
        }
        // Inverting an axis-aligned transform can introduce negative zeros.
        // Equivalent masks must produce the same binary deduplication key.
        let [x, y, w, h, r, a, b, c, d] =
            fields.map(|value| if value == 0. { 0 } else { value.to_bits() });
        let key = [parent, x, y, w, h, r, a, b, c, d];
        match self.0.entry(key) {
            Entry::Occupied(link) => Ok(*link.get()),
            Entry::Vacant(slot) => {
                if max_words - bytes.len() / 4 < key.len() {
                    return Err(table_too_large());
                }
                let head = (bytes.len() / 4) as u32;
                bytes
                    .try_reserve(key.len() * 4)
                    .map_err(|e| error("mask allocation", e))?;
                bytes.extend_from_slice(key.map(u32::to_ne_bytes).as_flattened());
                slot.insert(head);
                Ok(head)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zest_core::geometry::Rect;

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
    fn repeated_stacks_keep_their_parents_after_eviction_and_dpi_changes() {
        let mut spans = Vec::new();
        let groups = 40;
        let count = groups * 2 * 4;
        for i in 0..groups * 2 {
            let start = i * 4;
            for j in 0..4 {
                let radius = if j % 2 == 0 { 2. } else { 5. };
                spans.push(RoundedClipSpan {
                    clip: RoundedClip::new(Rect::from_xywh(0., 0., 32., 16.), radius),
                    range: start + j..start + j + 1,
                });
            }
            let x = (i % groups) as f64;
            spans.push(RoundedClipSpan {
                clip: RoundedClip::new(Rect::from_xywh(x, 0., 80., 64.), 4.),
                range: start..start + 4,
            });
        }

        // Each distinct outer clip has two child links, even though all groups
        // alternate between the same two inner shapes.
        let size = (count + groups * 3 * LINK_WORDS) * 4;
        let mut bytes = Vec::new();
        let mut links = ClipLinks::default();
        for dpi in [1., 1.25, 2.] {
            let scale = ScaleFactor::new(dpi).unwrap();
            links
                .encode(&mut bytes, count, &spans, scale, size as u64)
                .unwrap();
            assert_eq!(bytes.len(), size);
            let word = |i: usize| u32::from_ne_bytes(bytes.as_chunks::<4>().0[i]);
            for i in 0..count {
                let child = word(i) as usize;
                let parent = word(child) as usize;
                let radius = if i % 2 == 0 { 2. } else { 5. };
                let x = (i / 4 % groups) as f64 + 40.;
                assert_eq!(word(parent), 0);
                assert_eq!(f32::from_bits(word(parent + 1)), (x * dpi) as f32);
                assert_eq!(f32::from_bits(word(child + 5)), (radius * dpi) as f32);
                assert_eq!(word(i), word(i % (count / 2)));
            }
            assert!(
                links
                    .encode(&mut bytes, count, &spans, scale, size as u64 - 1)
                    .is_err()
            );
        }
    }

    #[test]
    fn distinct_inputs_still_share_the_same_normalized_link() {
        let spans: [_; 4] = std::array::from_fn(|i| RoundedClipSpan {
            clip: RoundedClip::new(Rect::from_xywh(0., 0., 32., 16.), [8., 12., 10., 8.][i]),
            range: i..i + 1,
        });
        let mut bytes = Vec::new();
        let limit = 4 * (spans.len() + LINK_WORDS);
        ClipLinks::default()
            .encode(
                &mut bytes,
                spans.len(),
                &spans,
                ScaleFactor::default(),
                limit as u64,
            )
            .unwrap();
        assert_eq!(bytes.len(), limit);
        assert_eq!(&bytes.as_chunks::<4>().0[..4], &[4u32.to_ne_bytes(); 4]);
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
