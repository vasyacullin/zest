// Local coordinates of a warped ring. The cross section winds around its
// centerline. Frequencies are integral at the seam.
fn field(p: vec3<f32>, settings: vec3<f32>) -> f32 {
    let theta = atan2(p.y, p.x);
    let center = vec2(0.706 + 0.072 * cos(3.0 * theta), 0.20 * sin(3.0 * theta));
    let tube = vec2(length(p.xy), p.z) - center;
    let phase = atan2(tube.y, tube.x);
    let bands = settings.x * theta + 3.0 * phase + settings.y * sin(theta * 3.0);
    let wave = 0.5 + 0.5 * cos(bands);
    var relief = 0.045 * wave * wave;
    if settings.z < 0.5 {
        relief = 0.047 * cos(3.0 * phase + 4.0 * theta + settings.y * sin(theta));
    } else if settings.z > 2.5 {
        relief = 0.035 * cos(phase * 6.0 + theta * 2.0) * cos(bands);
    } else if settings.z > 1.5 {
        relief = 0.042 * abs(sin(bands * 0.5)) + 0.018 * cos(5.0 * phase);
    }
    return length(tube) - 0.292 - relief;
}

fn surface_normal(p: vec3<f32>, settings: vec3<f32>) -> vec3<f32> {
    let e = vec2(0.0014, 0.0);
    return normalize(vec3(
        field(p + e.xyy, settings) - field(p - e.xyy, settings),
        field(p + e.yxy, settings) - field(p - e.yxy, settings),
        field(p + e.yyx, settings) - field(p - e.yyx, settings)
    ));
}

fn rotate(q: vec2<f32>, radians: f32) -> vec2<f32> {
    let c = cos(radians);
    let s = sin(radians);
    return vec2(q.x * c - q.y * s, q.x * s + q.y * c);
}

fn local(p: vec3<f32>, angles: vec2<f32>) -> vec3<f32> {
    let q = vec3(rotate(p.xz, angles.x), p.y).xzy;
    return vec3(q.x, rotate(q.yz, angles.y));
}

fn world(p: vec3<f32>, angles: vec2<f32>) -> vec3<f32> {
    let q = vec3(p.x, rotate(p.yz, -angles.y));
    return vec3(rotate(q.xz, -angles.x), q.y).xzy;
}
