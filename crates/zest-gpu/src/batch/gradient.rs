use crate::{RenderError, error};
use std::collections::HashMap;
use zest_core::geometry::{Affine, Logical, Point, Rect};
use zest_paint::{Gradient, GradientKind, GradientSpread, GradientStop};

/// All geometry stays in the usual 88-byte instance. Only the variable-length
/// color ramp goes into the storage buffer shared with the clip chains.
pub(super) struct PaintTable<'a> {
    gradients: &'a [Gradient],
    bytes: &'a mut Vec<u8>,
    limit: u64,
    // The borrowed snapshot keeps every stop allocation alive throughout
    // this batch. Only identity matters, even when geometry differs.
    addresses: &'a mut HashMap<usize, u32>,
    last: Option<Projection>,
}

// A mesh can use the same entry for thousands of consecutive triangles.
// Resolve the projection and the address once, even for a single-entry list.
struct Projection {
    index: usize,
    address: u32,
    bounds: Rect<Logical>,
    dpi: f64,
    transform: Affine<Logical, Logical>,
    params: [f32; 4],
    geometry: [f32; 4],
}

impl<'a> PaintTable<'a> {
    pub(super) fn new(
        gradients: &'a [Gradient],
        bytes: &'a mut Vec<u8>,
        addresses: &'a mut HashMap<usize, u32>,
        limit: u64,
    ) -> Self {
        // Stop identity is valid only while this display list is borrowed.
        // Retain the allocation but never resolve an address from an older frame.
        addresses.clear();
        Self {
            gradients,
            bytes,
            limit,
            addresses,
            last: None,
        }
    }

    pub(super) fn encode(
        &mut self,
        index: usize,
        bounds: Rect<Logical>,
        dpi: f64,
        transform: Affine<Logical, Logical>,
    ) -> Result<([f32; 4], [f32; 4]), RenderError> {
        if let Some(last) = &self.last
            && last.index == index
            && last.bounds == bounds
            && last.dpi == dpi
            && last.transform == transform
        {
            return Ok((last.params, last.geometry));
        }
        let gradient = self
            .gradients
            .get(index)
            .ok_or_else(|| error("gradient", "missing display list entry"))?;
        let axes = project(gradient.kind, bounds, dpi, transform)?;
        let spread = match gradient.spread {
            GradientSpread::Pad => 0u32,
            GradientSpread::Repeat => 1,
            GradientSpread::Reflect => 2,
        };
        let stops = gradient.stops();
        let key = stops.as_ptr().addr();
        let address = if let Some(last) = &self.last
            && last.index == index
        {
            last.address
        } else if let Some(&address) = self.addresses.get(&key) {
            address
        } else {
            let address = self.append(stops)?;
            if self.gradients.len() > 1 {
                self.addresses.insert(key, address);
            }
            address
        };
        // Split the word address into 16-bit halves. The upper half also
        // carries two bits each for kind and spread. Both are exact f32
        // integers, leaving six floats for the screen-to-gradient map.
        let flags = (address >> 16) | (axes.kind << 16) | (spread << 18);
        let params = [
            flags as f32,
            (address & 0xffff) as f32,
            axes.v[0],
            axes.v[1],
        ];
        let geometry = [axes.origin[0], axes.origin[1], axes.u[0], axes.u[1]];
        self.last = Some(Projection {
            index,
            address,
            bounds,
            dpi,
            transform,
            params,
            geometry,
        });
        Ok((params, geometry))
    }

    fn append(&mut self, stops: &[GradientStop]) -> Result<u32, RenderError> {
        let too_large = || error("gradient", "stop table exceeds storage buffer limit");
        let len = stops
            .len()
            .checked_mul(20)
            .and_then(|n| n.checked_add(4))
            .ok_or_else(too_large)?;
        let total = self.bytes.len().checked_add(len).ok_or_else(too_large)?;
        if total as u64 > self.limit || total / 4 > u32::MAX as usize {
            return Err(too_large());
        }
        self.bytes
            .try_reserve(len)
            .map_err(|e| error("gradient allocation", e))?;
        let address = (self.bytes.len() / 4) as u32;
        self.bytes
            .extend_from_slice(&(stops.len() as u32).to_ne_bytes());
        for stop in stops {
            let [r, g, b, a] = stop.color;
            for value in [stop.offset, r * a, g * a, b * a, a] {
                self.bytes.extend_from_slice(&value.to_ne_bytes());
            }
        }
        Ok(address)
    }
}

struct Axes {
    kind: u32,
    origin: [f32; 2],
    u: [f32; 2],
    v: [f32; 2],
}

// Evaluate at the actual fragment center. Even a small hardware interpolation
// error in a varying can select the wrong color on a hard edge. Compose the
// inverse painter transform with the ramp's axes once in double precision.
fn project(
    kind: GradientKind,
    bounds: Rect<Logical>,
    dpi: f64,
    transform: Affine<Logical, Logical>,
) -> Result<Axes, RenderError> {
    let w = bounds.size.width;
    let h = bounds.size.height;
    let point = |[x, y]: [f32; 2]| {
        Point::new(
            bounds.origin.x + f64::from(x) * w,
            bounds.origin.y + f64::from(y) * h,
        )
    };
    let (kind, origin, u, v) = match kind {
        GradientKind::Linear { start, end } => {
            let dx = (f64::from(end[0]) - f64::from(start[0])) * w;
            let dy = (f64::from(end[1]) - f64::from(start[1])) * h;
            let len2 = dx * dx + dy * dy;
            (0, point(start), [dx / len2, dy / len2], [0.; 2])
        }
        GradientKind::Angled { radians } => {
            let (dy, dx) = f64::from(radians).sin_cos();
            let span = dx.abs() * w + dy.abs() * h;
            let center = point([0.5; 2]);
            let start = Point::new(center.x - 0.5 * dx * span, center.y - 0.5 * dy * span);
            (0, start, [dx / span, dy / span], [0.; 2])
        }
        GradientKind::Radial { center, radii } => (
            1,
            point(center),
            [1. / (w * f64::from(radii[0])), 0.],
            [0., 1. / (h * f64::from(radii[1]))],
        ),
        GradientKind::Conic { center, radians } => {
            let (sin, cos) = f64::from(radians).sin_cos();
            (2, point(center), [cos, sin], [-sin, cos])
        }
    };
    let [a, b, c, d, _, _] = transform
        .inverse()
        .ok_or_else(|| error("gradient", "invalid gradient transform"))?
        .coefficients();
    let row = |[x, y]: [f64; 2]| {
        [
            ((a * x + b * y) / dpi) as f32,
            ((c * x + d * y) / dpi) as f32,
        ]
    };
    let origin = transform.map(origin);
    let origin = [(origin.x * dpi) as f32, (origin.y * dpi) as f32];
    let (u, v) = (row(u), row(v));
    if !origin.into_iter().chain(u).chain(v).all(f32::is_finite)
        || u == [0.; 2]
        || (kind != 0 && v == [0.; 2])
    {
        return Err(error("gradient", "geometry exceeds the finite GPU range"));
    }
    Ok(Axes { kind, origin, u, v })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projecting_one_fill_in_two_boxes_shares_one_stop_record() {
        let gradients = [Gradient::angled(0., [(0., [1.; 4]), (1., [0.; 4])])];
        let mut bytes = vec![0; 8];
        let mut addresses = HashMap::new();
        let mut table = PaintTable::new(&gradients, &mut bytes, &mut addresses, 8 + 44);
        let bounds = Rect::from_xywh(0., 0., 16., 16.);
        let (first, _) = table.encode(0, bounds, 1., Affine::IDENTITY).unwrap();
        let (second, _) = table.encode(0, bounds, 2., Affine::IDENTITY).unwrap();
        assert_eq!(first[1], 2.);
        assert_eq!(first[1], second[1]);
        assert_eq!(bytes.len(), 52);
        assert_eq!(addresses.capacity(), 0);
    }

    #[test]
    fn shared_stops_fit_once_and_addresses_preserve_high_bits() {
        let fill = Gradient::angled(0., [(0., [1., 0.5, 0., 0.5]), (1., [1.; 4])]);
        let mut radial = fill.clone().spread(GradientSpread::Reflect);
        radial.kind = GradientKind::Radial {
            center: [0.25, 0.75],
            radii: [0.5; 2],
        };
        let mut changed = fill.clone();
        changed.stops_mut()[0].color = [0.; 4];
        let gradients = [fill, radial, changed];
        let prefix = (65536 + 7) * 4;
        let limit = prefix + 4 + 2 * 20;
        let mut bytes = vec![0; prefix];
        let mut addresses = HashMap::new();
        let mut table = PaintTable::new(&gradients, &mut bytes, &mut addresses, limit as u64);
        let b = Rect::from_xywh(12., 8., 64., 32.);
        let (params, _) = table.encode(0, b, 1., Affine::IDENTITY).unwrap();
        assert_eq!(params, [1., 7., 0., 0.]);
        let (params, geometry) = table.encode(1, b, 2., Affine::IDENTITY).unwrap();
        assert_eq!(params, [0x90001 as f32, 7., 0., 1. / 32.]);
        assert_eq!(geometry, [56., 64., 1. / 64., 0.]);
        assert!(table.encode(2, b, 1., Affine::IDENTITY).is_err());
        assert!(table.encode(3, b, 1., Affine::IDENTITY).is_err());
        assert_eq!(table.bytes.len(), limit);
        let words = table.bytes[prefix..].as_chunks::<4>().0;
        assert_eq!(u32::from_ne_bytes(words[0]), 2);
        let first: Vec<_> = words[1..6]
            .iter()
            .copied()
            .map(f32::from_ne_bytes)
            .collect();
        assert_eq!(first, [0., 0.5, 0.25, 0., 0.5]);
    }

    #[test]
    fn unrepresentable_projection_fails_before_allocating_stops() {
        let fill = Gradient::linear(
            [0., 0.],
            [f32::from_bits(1), 0.],
            [(0., [1.; 4]), (1., [0.; 4])],
        );
        let gradients = [fill];
        let mut bytes = Vec::new();
        let mut addresses = HashMap::new();
        let mut table = PaintTable::new(&gradients, &mut bytes, &mut addresses, 4096);
        assert!(
            table
                .encode(0, Rect::from_xywh(0., 0., 1., 1.), 1., Affine::IDENTITY)
                .is_err()
        );
        assert!(table.bytes.is_empty());
    }
}
