import package::coverage::rounded_box;

// The first N words index chains for N instances. Each link stores a parent
// word offset (zero ends the chain), center, half size and radius in pixels,
// then the two columns of the inverse linear transform.
@group(1) @binding(0) var<storage, read> masks: array<u32>;

fn pair(i: u32) -> vec2<f32> {
    return bitcast<vec2<f32>>(vec2(masks[i], masks[i + 1u]));
}

fn clip_coverage(position: vec2<f32>, instance: u32) -> f32 {
    var head = masks[instance];
    var coverage = 1.0;
    loop {
        if head == 0u || coverage == 0.0 {
            break;
        }
        let delta = position - pair(head + 1u);
        let local = pair(head + 6u) * delta.x + pair(head + 8u) * delta.y;
        let half_size = pair(head + 3u);
        let radius = bitcast<f32>(masks[head + 5u]);
        // Intersect distances so coincident masks don't darken shared edges.
        coverage = min(coverage, rounded_box(local, half_size, radius, 0.0).x);
        head = masks[head];
    }
    return coverage;
}
