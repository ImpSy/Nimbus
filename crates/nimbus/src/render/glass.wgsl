// Frosted glass: a dual-filter (Kawase) blur of the video, and rounded panels
// that sample it.

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VsOut {
    // Full-screen triangle.
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    var out: VsOut;
    out.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

struct Panel {
    rect: vec4<f32>,      // min.xy, max.xy (physical pixels)
    tint: vec4<f32>,      // rgb + how much of it covers the blur
    screen: vec2<f32>,    // surface size (physical pixels)
    radius: f32,
    scale: f32,           // pixels per point
    opacity: f32,
    shadow: f32,          // drop shadow strength
    _pad: vec2<f32>,
};

@group(0) @binding(0) var samp: sampler;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var<uniform> p: Panel;

fn tap(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(src, samp, uv, 0.0).rgb;
}

@fragment
fn fs_down(in: VsOut) -> @location(0) vec4<f32> {
    let o = 1.0 / vec2<f32>(textureDimensions(src));
    var c = tap(in.uv) * 4.0;
    c += tap(in.uv + vec2<f32>(-o.x, -o.y));
    c += tap(in.uv + vec2<f32>(o.x, -o.y));
    c += tap(in.uv + vec2<f32>(-o.x, o.y));
    c += tap(in.uv + vec2<f32>(o.x, o.y));
    return vec4<f32>(c / 8.0, 1.0);
}

@fragment
fn fs_up(in: VsOut) -> @location(0) vec4<f32> {
    let o = 0.5 / vec2<f32>(textureDimensions(src));
    var c = tap(in.uv + vec2<f32>(-o.x * 2.0, 0.0));
    c += tap(in.uv + vec2<f32>(o.x * 2.0, 0.0));
    c += tap(in.uv + vec2<f32>(0.0, -o.y * 2.0));
    c += tap(in.uv + vec2<f32>(0.0, o.y * 2.0));
    c += tap(in.uv + vec2<f32>(-o.x, -o.y)) * 2.0;
    c += tap(in.uv + vec2<f32>(o.x, -o.y)) * 2.0;
    c += tap(in.uv + vec2<f32>(-o.x, o.y)) * 2.0;
    c += tap(in.uv + vec2<f32>(o.x, o.y)) * 2.0;
    return vec4<f32>(c / 12.0, 1.0);
}

/// Signed distance to a rounded box (negative inside).
fn rounded_box(q: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
    let d = abs(q) - half_size + r;
    return length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0) - r;
}

@fragment
fn fs_panel(in: VsOut) -> @location(0) vec4<f32> {
    let half_size = (p.rect.zw - p.rect.xy) * 0.5;
    let q = in.pos.xy - (p.rect.xy + p.rect.zw) * 0.5;
    let d = rounded_box(q, half_size, p.radius);
    let inside = clamp(0.5 - d, 0.0, 1.0);

    // Soft shadow, slightly below the panel.
    let ds = rounded_box(q - vec2<f32>(0.0, 14.0 * p.scale), half_size, p.radius);
    let s = 1.0 - smoothstep(0.0, 56.0 * p.scale, ds);
    let shadow = p.shadow * s * s;

    var c = tap(in.pos.xy / p.screen);
    let grey = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    c = max(mix(vec3<f32>(grey), c, 1.15), vec3<f32>(0.0));
    c = mix(c, p.tint.rgb, p.tint.a);

    // One-point rim, brighter at the top edge.
    let rim = clamp(d + 1.0 * p.scale, 0.0, 1.0) * inside;
    let top = 1.0 - clamp((q.y + half_size.y) / (2.0 * half_size.y), 0.0, 1.0);
    c += vec3<f32>(rim * mix(0.07, 0.2, top));

    // The blur is upscaled a lot: a little noise hides 8-bit banding.
    let n = fract(52.9829189 * fract(dot(in.pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    c += vec3<f32>((n - 0.5) / 255.0);

    let a = inside + shadow * (1.0 - inside);
    return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)) * inside, a) * p.opacity;
}
