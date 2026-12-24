import package::coverage::{capsule, rounded_box};
import package::clip::clip_coverage;
import package::shadow::shadow_coverage;
import package::gradient::{gradient_fill, srgb_gradient};

// Instance tags in shape.w. Nonnegative values encode inside stroke widths.
const CAPSULE = -1.0f;
const IMAGE = -2.0f;
const TRIANGLE = -3.0f;
const HORIZONTAL = -4.0f;
const VERTICAL = -5.0f;
const SHADOW = -6.0f;
const SRGB_GRADIENT = -7.0f;
const BACKDROP = -8.0f;
const GRADIENT_FILL = -9.0f;
const GRADIENT_TRIANGLE = -10.0f;
const LAYER = -11.0f;

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) color: vec4<f32>,
    @location(1) @interpolate(perspective, centroid) uv: vec2<f32>,
    @location(2) @interpolate(flat) shape: vec4<f32>,
    @location(3) @interpolate(flat) extra: vec4<f32>,
    @location(4) @interpolate(flat) instance: u32,
    @location(5) @interpolate(flat) origin: vec2<f32>,
}

@group(0) @binding(0) var image_texture: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

struct Instance {
    @location(0) rect: vec4<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) shape: vec4<f32>,
    @location(4) extra: vec4<f32>,
    @location(5) skew: vec2<f32>,
}

fn vertex(index: u32, instance: u32, input: Instance) -> VertexOut {
    let rect = input.rect;
    let uv = input.uv;
    let shape = input.shape;
    let corners = array<vec2<f32>, 6>(
        vec2(0.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 0.0),
        vec2(1.0, 0.0), vec2(0.0, 1.0), vec2(1.0, 1.0)
    );
    let corner = corners[index];
    var result: VertexOut;
    result.position = vec4(mix(rect.xy, rect.zw, corner) + (corner.x - corner.y) * input.skew, 0.0, 1.0);
    if shape.w == TRIANGLE || shape.w == GRADIENT_TRIANGLE {
        // A path uses the first triangle, followed by a degenerate one.
        let points = array<vec2<f32>, 3>(rect.xy, rect.zw, uv.xy);
        result.position = vec4(points[min(index, 2u)], 0.0, 1.0);
    }
    result.color = input.color;
    result.uv = mix(uv.xy, uv.zw, corner);
    result.shape = shape;
    result.extra = input.extra;
    result.instance = instance;
    result.origin = vec2(0.0);
    return result;
}

@vertex
fn vs_main(
    @builtin(vertex_index) index: u32,
    @builtin(instance_index) instance: u32,
    input: Instance
) -> VertexOut {
    return vertex(index, instance, input);
}

// A second, constant vertex stream reads the enclosing composite's marker.
// Keep pixel coordinates in window space for masks, gradients and child layers.
@vertex
fn vs_layer(
    @builtin(vertex_index) index: u32,
    @builtin(instance_index) instance: u32,
    input: Instance,
    @location(6) size: vec4<f32>,
    @location(7) viewport: vec4<f32>
) -> VertexOut {
    var result = vertex(index, instance, input);
    let pixel = (result.position.xy * vec2(0.5, -0.5) + 0.5) * viewport.zw;
    let local = (pixel - viewport.xy) / size.xy;
    result.position = vec4(local * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    result.origin = viewport.xy;
    return result;
}

fn shade(input: VertexOut) -> vec4<f32> {
    // Shape coordinates are in physical pixels relative to the *unclipped*
    // primitive. One pixel of coverage smoothing is independent of window DPI.
    let shape = input.shape;
    if shape.w == LAYER {
        let coord = input.position.xy + input.origin - input.extra.xy;
        let texel = textureLoad(image_texture, vec2<i32>(coord), 0);
        let luma = dot(texel.rgb, vec3(0.2126, 0.7152, 0.0722));
        let rgb = mix(vec3(luma), texel.rgb, input.color.y) * input.color.z;
        // Work directly in premultiplied linear RGB. Transparent texels
        // remain transparent even with contrast below 1.
        let pivot = 0.5 * texel.a;
        let adjusted = (rgb - pivot) * input.color.w + pivot;
        return vec4(clamp(adjusted, vec3(0.0), vec3(texel.a)), texel.a) * input.color.x;
    }
    if shape.w == BACKDROP {
        let pixel = 1.0 / vec2<f32>(textureDimensions(image_texture));
        var blurred = vec4(0.0);
        var total = 0.0;
        for (var i = -4; i <= 4; i++) {
            for (var j = -4; j <= 4; j++) {
                let delta = vec2(f32(i), f32(j));
                let weight = exp(-dot(delta, delta) * 0.14);
                let uv = (input.position.xy + delta * input.extra.x * 0.25) * pixel;
                blurred += weight * textureSampleLevel(image_texture, image_sampler, uv, 0.0);
                total += weight;
            }
        }
        return (blurred / total) * rounded_box(input.uv, shape.xy, shape.z, 0.0).x;
    }
    if shape.w == IMAGE {
        let texel = textureSampleLevel(image_texture, image_sampler, input.uv, 0.0);
        return vec4(texel.rgb * select(texel.a, 1.0, shape.x > 0.5) * input.color.rgb, texel.a * input.color.a);
    }
    if shape.w == CAPSULE {
        return input.color * capsule(input.uv, shape.xy, shape.z);
    }
    if shape.w == SHADOW {
        return input.color * shadow_coverage(input.uv, shape.xy, shape.z, input.extra.x);
    }
    if shape.w == HORIZONTAL || shape.w == VERTICAL || shape.w == SRGB_GRADIENT {
        let t = clamp(0.5 + 0.5 * input.uv / max(vec2(0.000001), shape.xy), vec2(0.0), vec2(1.0));
        var coverage = 1.0;
        if shape.z > 0.0 {
            coverage = rounded_box(input.uv, shape.xy, shape.z, 0.0).x;
        }
        if shape.w == SRGB_GRADIENT {
            return srgb_gradient(input.color, input.extra, t) * coverage;
        }
        return mix(input.color, input.extra, select(t.x, t.y, shape.w == VERTICAL)) * coverage;
    }
    if shape.x > 0.0 {
        let weights = rounded_box(input.uv, shape.xy, shape.z, shape.w);
        return input.color * weights.x + input.extra * weights.y;
    }
    return input.color;
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    return shade(input);
}

@fragment
fn fs_clipped(input: VertexOut) -> @location(0) vec4<f32> {
    let pixel = input.position.xy + input.origin;
    let coverage = clip_coverage(pixel, input.instance);
    if input.shape.w == GRADIENT_FILL || input.shape.w == GRADIENT_TRIANGLE {
        var mask = coverage;
        if input.shape.z > 0.0 {
            mask *= rounded_box(input.uv, input.shape.xy, input.shape.z, 0.0).x;
        }
        return gradient_fill(pixel, input.color, input.extra) * mask;
    }
    return shade(input) * coverage;
}
