// Signed distances in physical pixels. A zero-length segment is a circle.
fn capsule(point: vec2<f32>, end: vec2<f32>, radius: f32) -> f32 {
    let t = clamp(dot(point, end) / max(0.000001, dot(end, end)), 0.0, 1.0);
    let distance = length(point - end * t) - radius;
    return clamp(0.5 - distance, 0.0, 1.0);
}

// Disjoint fill and inside-stroke weights for premultiplied colors.
fn rounded_box(point: vec2<f32>, half_size: vec2<f32>, radius: f32, stroke: f32) -> vec2<f32> {
    let q = abs(point) - half_size + radius;
    let distance = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - radius;
    let outer = clamp(0.5 - distance, 0.0, 1.0);
    let inner = clamp(0.5 - distance - stroke, 0.0, 1.0);
    return vec2(inner, outer - inner);
}
