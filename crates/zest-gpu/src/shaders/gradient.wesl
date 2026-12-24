import package::clip::table;

// Pairs of sRGB bytes are packed as exact 16-bit integers in float attributes.
fn stop(packed: vec2<f32>) -> vec4<f32> {
    let hi = floor(packed * (1.0 / 256.0));
    let lo = packed - hi * 256.0;
    let c = vec4(hi.x, lo.x, hi.y, lo.y) * (1.0 / 255.0);
    return vec4(c.rgb * c.a, c.a);
}

// Alpha-weighted interpolation in sRGB, then normal linear-light composition.
fn srgb_gradient(top: vec4<f32>, bottom: vec4<f32>, t: vec2<f32>) -> vec4<f32> {
    let first = mix(stop(top.xy), stop(top.zw), t.x);
    let last = mix(stop(bottom.xy), stop(bottom.zw), t.x);
    let color = mix(first, last, t.y);
    let rgb = color.rgb / max(color.a, 0.0000001);
    let linear = select(
        pow((rgb + 0.055) / 1.055, vec3(2.4)),
        rgb / 12.92,
        rgb <= vec3(0.04045)
    );
    return vec4(linear * color.a, color.a);
}

// Map the physical pixel center into the fill's local axes. All triangles
// share this map, even at an MSAA edge or after a nonuniform transform.
fn coordinate(delta: vec2<f32>, u: vec2<f32>, v: vec2<f32>, kind: u32) -> f32 {
    let x = dot(delta, u);
    if kind == 0u {
        return x;
    }
    let y = dot(delta, v);
    if kind == 1u {
        return length(vec2(x, y));
    }
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    return fract(atan2(y, x) * (1.0 / 6.283185307179586));
}

fn spread(t: f32, mode: u32) -> f32 {
    if mode == 1u {
        return fract(t);
    }
    if mode == 2u {
        // Preserve exact stop positions in the first reflected period.
        let phase = fract(abs(t) * 0.5) * 2.0;
        return min(phase, 2.0 - phase);
    }
    return clamp(t, 0.0, 1.0);
}

// A ramp begins with a count, followed by (offset, premultiplied RGBA).
fn ramp_color(i: u32) -> vec4<f32> {
    return bitcast<vec4<f32>>(vec4(table[i+1u], table[i+2u], table[i+3u], table[i+4u]));
}

fn gradient_fill(position: vec2<f32>, params: vec4<f32>, geometry: vec4<f32>) -> vec4<f32> {
    let flags = u32(params.x);
    let head = ((flags & 0xffffu) << 16u) | u32(params.y);
    let count = table[head];
    let base = head + 1u;
    let kind = (flags >> 16u) & 3u;
    let value = coordinate(position - geometry.xy, geometry.zw, params.zw, kind);
    let t = spread(value, flags >> 18u);
    // Upper bound selects the last color at a hard edge and ensures that
    // the two stops used for interpolation have different offsets.
    var lo = 0u;
    var hi = count;
    while lo < hi {
        let mid = lo + (hi - lo) / 2u;
        if bitcast<f32>(table[base + mid * 5u]) <= t {
            lo = mid + 1u;
        } else {
            hi = mid;
        }
    }
    if lo == 0u {
        return ramp_color(base);
    }
    let left = base + (lo - 1u) * 5u;
    if lo == count {
        return ramp_color(left);
    }
    let right = left + 5u;
    let a = bitcast<f32>(table[left]);
    let b = bitcast<f32>(table[right]);
    return mix(ramp_color(left), ramp_color(right), (t - a) / (b - a));
}
