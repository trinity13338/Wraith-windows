// Liquid Glass. One instance is one rounded rectangle, drawn as a full-viewport triangle; egui-wgpu
// sets the viewport to the callback rect. All coordinates are physical pixels.
//
// A clear slab with a convex squircle rim lies on the picture. A ray that comes straight down is bent
// by the rim according to Snell's law and meets the picture further inward; Fresnel's equations take
// light away where the surface turns steep, so the shift fades to nothing at the very outline and the
// glass joins its surroundings without a seam. The derivation is PHYSICS.md of
// sohumsuthar/liquid-glass (MIT).
//
// Each colour has its own refractive index, so the rim works as a prism: the picture is read once for
// each of seven colours, with the weights of Kyant0/AndroidLiquidGlass (Apache-2.0).

struct Uniforms {
    rect_min: vec2<f32>,
    rect_max: vec2<f32>,
    screen: vec2<f32>,
    touch_at: vec2<f32>,
    tint: vec4<f32>,       // straight alpha
    radius: f32,
    blur: f32,
    bezel: f32,
    shift: f32,
    prism: f32,
    light: f32,
    rim: f32,
    press: f32,
    zoom: f32,
    opacity: f32,
    line: f32,             // one point
    max_lod: f32,
    shadow: f32,
    shadow_radius: f32,
    shadow_offset: f32,
    srgb_out: f32,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var picture_sampler: sampler;

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

fn sd_round_box(p: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - (half - vec2<f32>(r));
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// Sideways shift of a ray through the rim at x (0 outline, 1 end of the bezel), 1 at its largest.
fn snell(x: f32) -> f32 {
    let n = 1.5168;
    let q = 1.0 - x;
    let inner = max(1.0 - q * q * q * q, 0.0001);
    let height = pow(inner, 0.25);
    let tilt = atan(q * q * q / pow(inner, 0.75));
    let inside = asin(sin(tilt) / n);
    let ci = cos(tilt);
    let ct = cos(inside);
    let rs = (ci - n * ct) / (ci + n * ct);
    let rp = (n * ci - ct) / (n * ci + ct);
    let passed = 1.0 - 0.5 * (rs * rs + rp * rp);
    return (1.0 + height) * tan(tilt - inside) * passed / 0.863;
}

fn tap(p: vec2<f32>, lod: f32) -> vec3<f32> {
    return textureSampleLevel(picture, picture_sampler, p / u.screen, lod).rgb;
}

fn sample_picture(p: vec2<f32>) -> vec3<f32> {
    if (u.blur < 0.5) {
        return tap(p, 0.0);
    }
    // Centre tap and an 8-tap ring on top of the already smooth pyramid level.
    let lod = clamp(log2(max(u.blur * 0.5, 1.0)), 0.0, u.max_lod);
    let s = u.blur * 0.5;
    var sum = tap(p, lod) * 2.0;
    for (var i = 0; i < 8; i++) {
        let a = f32(i) * 0.7853982 + 0.3927;
        sum += tap(p + s * vec2<f32>(cos(a), sin(a)), lod);
    }
    return sum / 10.0;
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

@fragment
fn fs_main(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let half = (u.rect_max - u.rect_min) * 0.5;
    let center = (u.rect_min + u.rect_max) * 0.5;
    let p = frag.xy - center;
    let sd = sd_round_box(p, half, u.radius);
    let cover = clamp(0.5 - sd, 0.0, 1.0) * u.opacity;

    let below = sd_round_box(p - vec2<f32>(0.0, u.shadow_offset), half, u.radius);
    let near = 1.0 - smoothstep(-u.shadow_radius * 0.25, u.shadow_radius, below);
    let shadow = u.shadow * near * near * (1.0 - clamp(0.5 - sd, 0.0, 1.0)) * u.opacity;
    if (cover <= 0.0) {
        if (shadow <= 0.0) {
            discard;
        }
        return vec4<f32>(0.0, 0.0, 0.0, shadow);
    }

    // Outward normal. In a corner all normals point at one centre, so its radius is at least the
    // bezel: the normal stays continuous over the whole rim, also in tight or square corners.
    let soft = min(max(u.radius, u.bezel), min(half.x, half.y));
    let q = abs(p) - (half - vec2<f32>(soft));
    let side = select(vec2<f32>(-1.0), vec2<f32>(1.0), p >= vec2<f32>(0.0));
    let corner = max(q, vec2<f32>(0.0));
    let corner_length = length(corner);
    var normal = select(vec2<f32>(0.0, side.y), vec2<f32>(side.x, 0.0), q.x > q.y);
    if (corner_length > 0.001) {
        normal = side * corner / corner_length;
    }

    let inside = max(-sd, 0.0);
    let x = clamp(inside / max(u.bezel, 1.0), 0.0, 1.0);
    let turn = 2.0 * abs(normal.x * normal.y); // 0 on a straight side, 1 in the middle of a corner
    // Below half of the corner radius the picture never collapses into the centre.
    let bend = min(u.shift, soft * 0.5) * snell(x);
    let base = center + p / u.zoom;
    let at = base - normal * bend;

    var c: vec3<f32>;
    if (bend < 0.2 || u.prism < 0.001) {
        c = sample_picture(at);
    } else {
        let apart = normal * bend * u.prism * (0.45 + 0.55 * turn);
        let red = sample_picture(at + apart);
        let orange = sample_picture(at + apart * 0.667);
        let yellow = sample_picture(at + apart * 0.333);
        let green = sample_picture(at);
        let cyan = sample_picture(at - apart * 0.333);
        let blue = sample_picture(at - apart * 0.667);
        let violet = sample_picture(at - apart);
        c = vec3<f32>(
            (red.r + orange.r + yellow.r) / 3.5 + violet.r / 7.0,
            orange.g / 7.0 + (yellow.g + green.g + cyan.g) / 3.5,
            (cyan.b + blue.b + violet.b) / 3.0,
        );
    }

    // Clear glass: the picture passes a little darker and richer in colour, over a faint body.
    // Things that move on a dark ground stay brighter, most of all where the rim gathers their light.
    let luma = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let moving = u.prism > 0.001 && u.light < 0.9;
    let through = select(u.light, mix(0.5 + 0.5 * u.light, 1.7, (1.0 - x) * (1.0 - x)), moving);
    c = max(mix(vec3<f32>(luma), c, 1.2), vec3<f32>(0.0)) * through;
    c = mix(c, u.tint.rgb, u.tint.a);

    // Light from the upper left: a line on the outline, a fainter answer opposite to it, and a soft
    // glow in the bezel.
    let facing = dot(normal, normalize(vec2<f32>(-0.55, -0.83)));
    let lit = 0.07 + 0.58 * pow(max(facing, 0.0), 2.0) + 0.30 * pow(max(-facing, 0.0), 2.6);
    let edge = 1.0 - smoothstep(u.line * 0.4, u.line * 1.4, inside);
    let strength = u.rim * (1.0 + 0.45 * u.press);
    let t = 1.0 - x;
    c += vec3<f32>(lit * edge * strength);
    c += vec3<f32>(0.07 * t * t * t * (0.35 + max(facing, 0.0)) * strength);

    let size = min(half.x, half.y) * 2.0;
    let reach = clamp(size * 1.1, u.line * 48.0, u.line * 150.0);
    let glow = 1.0 - smoothstep(0.0, reach, distance(frag.xy, u.touch_at));
    c += vec3<f32>(u.press * (0.05 + 0.15 * glow));

    c = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    if (u.srgb_out > 0.5) {
        c = srgb_to_linear(c);
    }
    return vec4<f32>(c * cover, cover + shadow);
}
