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
