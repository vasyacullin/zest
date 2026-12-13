import package::surface::{field, local, world, surface_normal};

struct Material {
    // linear base color and roughness
    color: vec4<f32>,
    // bands, twist, finish, exposure
    relief: vec4<f32>,
    // width, height, orbit yaw and pitch
    view: vec4<f32>,
}
@group(0) @binding(0) var<uniform> material: Material;

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let triangle = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4(triangle[i], 0.0, 1.0);
}

fn backdrop(uv: vec2<f32>) -> vec3<f32> {
    let distance = dot(uv, uv);
    let light = exp(-0.85 * distance);
    let shade = exp(-dot(uv * vec2(1.7, 13.0) + vec2(0.0, 13.6), uv * vec2(1.7, 13.0) + vec2(0.0, 13.6)));
    let grid = abs(fract(uv * 5.0 + 0.5) - 0.5);
    let line = 1.0 - smoothstep(0.0, 0.036, min(grid.x, grid.y));
    let base = vec3(0.007, 0.011, 0.02) + light * vec3(0.055, 0.081, 0.114);
    return (base + 0.005 * line) * (1.0 - 0.72 * shade);
}

fn studio(n: vec3<f32>, eye: vec3<f32>, pos: vec3<f32>) -> vec3<f32> {
    let rough = material.color.w;
    let pigment = material.color.rgb;
    let reflected = reflect(-eye, n);
    let fresnel = pow(1.0 - clamp(dot(n, eye), 0.0, 1.0), 3.0);
    let key = normalize(vec3(-0.5, 0.82, 0.55));
    let rim = normalize(vec3(0.9, 0.46, -0.12));
    let fill = normalize(vec3(-0.75, -0.65, 0.23));
    let power = mix(180.0, 8.0, rough);
    let lobe = pow(max(dot(reflected, key), 0.0), power);
    let edge = pow(max(dot(reflected, rim), 0.0), power * 0.45);
    let bounce = pow(max(dot(reflected, fill), 0.0), power * 0.58);
    let skylight = smoothstep(-0.28 - rough, -0.20 + rough, reflected.y);
    let diffuse = 0.16 + max(0.0, dot(n, key)) * 0.64 + max(0.0, dot(n, rim)) * 0.27;
    var color = pigment * diffuse * (0.27 + 1.35 * skylight);
    color += (1.0 - 0.68 * rough) * (vec3(3.2, 3.1, 2.8) * lobe
        + vec3(0.72, 1.54, 2.4) * edge + vec3(1.24, 0.62, 0.4) * bounce);
    color += fresnel * (0.08 + 0.62 * skylight) * mix(pigment, vec3(0.80, 0.91, 1.0), 0.5);
    let cavity = smoothstep(0.0, 0.095, field(pos + local(n, material.view.zw) * 0.1, material.relief.xyz));
    color *= 0.5 + 0.5 * cavity;
    return 1.0 - exp(-color * material.relief.w);
}

fn trace(pixel: vec2<f32>) -> vec3<f32> {
    let size = material.view.xy;
    let uv = (pixel - 0.5 * size) * vec2(2.45, -2.45) / min(size.x, size.y);
    let angles = material.view.zw;
    let eye = vec3(0.0, 0.0, 3.8);
    let ray = normalize(vec3(uv, -3.8));
    let origin = local(eye, angles);
    let dir = local(ray, angles);
    let background = backdrop(uv);
    if dot(uv, uv) > 1.65 { return background; }
    var t = 2.55;
    var color = background;
    for (var i = 0; i < 96; i++) {
        let pos = origin + t * dir;
        let d = field(pos, material.relief.xyz);
        if d < 0.0012 {
            let n = world(surface_normal(pos, material.relief.xyz), angles);
            color = studio(n, -ray, pos);
            break;
        }
        if t > 5.1 { break; }
        t += d * 0.48;
    }
    return color;
}

@fragment
fn fs_main(@builtin(position) pixel: vec4<f32>) -> @location(0) vec4<f32> {
    // Rotated four-sample grid. Average in linear light before sRGB conversion.
    let a = vec2(0.375, 0.125);
    let b = vec2(-0.125, 0.375);
    let horizontal = trace(pixel.xy + a) + trace(pixel.xy - a);
    let vertical = trace(pixel.xy + b) + trace(pixel.xy - b);
    return vec4((horizontal + vertical) * 0.25, 1.0);
}
