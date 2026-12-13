// Compact, separable filter in box-local pixel coordinates. The primitive
// ends at exactly one filter radius outside the silhouette. No texture reads.
// Integral from -1 to x of the normalized kernel (15/16) * (1-t*t)^2.
fn integral(x: f32) -> f32 {
    let t = clamp(x, -1.0, 1.0);
    let t2 = t * t;
    return 0.5 + t * (0.9375 + t2 * (0.1875 * t2 - 0.625));
}

fn span(center: f32, extent: f32, blur: f32) -> f32 {
    return integral((center + extent) / blur) - integral((center - extent) / blur);
}

// Sweep the horizontal cross section of one rounded end. Intersect its
// vertical range with the filter first so that even a thin cap contributes.
// Six-point Gauss-Legendre integration. Straight strips use exact integrals.
fn cap(p: vec2<f32>, size: vec2<f32>, radius: f32, blur: f32) -> f32 {
    let y = p.y - (size.y - radius);
    let lo = max(-1.0, -y / blur);
    let hi = min(1.0, (radius - y) / blur);
    if hi <= lo { return 0.0; }
    let mid = (hi + lo) * 0.5;
    let half_range = (hi - lo) * 0.5;
    let samples = array<vec2<f32>, 6>(
        vec2(-0.93246951, 0.17132449), vec2(-0.66120939, 0.36076157),
        vec2(-0.23861919, 0.46791393), vec2(0.23861919, 0.46791393),
        vec2(0.66120939, 0.36076157), vec2(0.93246951, 0.17132449)
    );
    var sum = 0.0;
    for (var i = 0; i < 6; i++) {
        let t = mid + half_range * samples[i].x;
        let v = (y + blur * t) / radius;
        let width = size.x - radius + radius * sqrt(max(0.0, 1.0 - v * v));
        let k = 1.0 - t * t;
        sum += samples[i].y * k * k * span(p.x, width, blur);
    }
    return sum * half_range * 0.9375;
}

fn shadow_coverage(position: vec2<f32>, extent: vec2<f32>, radius: f32, support: f32) -> f32 {
    let blur = max(0.0001, support);
    var p = abs(position);
    var size = extent;
    if radius <= 0.0001 || any(p + blur <= size - radius) {
        return span(p.x, size.x, blur) * span(p.y, size.y, blur);
    }
    // Keep the integration axis along the shallower part of the arc.
    if p.y - size.y > p.x - size.x {
        p = p.yx;
        size = size.yx;
    }
    let body = span(p.x, size.x, blur) * span(p.y, size.y - radius, blur);
    let upper = cap(vec2(p.x, -p.y), size, radius, blur);
    let lower = cap(p, size, radius, blur);
    return clamp(body + upper + lower, 0.0, 1.0);
}
