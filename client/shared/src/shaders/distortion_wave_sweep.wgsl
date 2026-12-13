struct Uniforms {
    source_rect: vec4f,
    config0: vec4f,
    timing0: vec4f,
    lens0: vec4f,
    blur0: vec4f,
    band0: vec4f,
    rim0: vec4f,
    meta0: vec4f,
    palette: array<vec4f, 7>,
    ahead_lab: vec4f,
    behind_lab: vec4f,
}

const PI: f32 = 3.14159265359;
const GOLDEN_ANGLE: f32 = 2.39996323;
const COVER_ZONE: f32 = 60.0;

fn smooth_f(a: f32, b: f32, x: f32) -> f32 {
    let t = clamp((x - a) / max(b - a, 1e-5), 0.0, 1.0);
    return t * t * (3.0 - 2.0 * t);
}

fn bezier_sample(s: f32, a: f32, c: f32) -> f32 {
    let r = 1.0 - s;
    return 3.0 * r * r * s * a + 3.0 * r * s * s * c + s * s * s;
}

fn bezier_ease(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    if (x <= 0.0) {
        return 0.0;
    }
    if (x >= 1.0) {
        return 1.0;
    }
    var lo = 0.0;
    var hi = 1.0;
    for (var i: i32 = 0; i < 8; i = i + 1) {
        let mid = 0.5 * (lo + hi);
        if (bezier_sample(mid, x1, x2) < x) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return bezier_sample(0.5 * (lo + hi), y1, y2);
}

fn dither(p: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) - 0.5;
}

fn lump_hash(i: f32, a: f32, b: f32) -> f32 {
    let v = sin(i * a + b) * 43758.5453;
    return v - floor(v);
}

fn oklab_to_srgb(c: vec3f) -> vec3f {
    let l0 = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
    let m0 = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
    let s0 = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
    let l = l0 * l0 * l0;
    let m = m0 * m0 * m0;
    let s = s0 * s0 * s0;
    let lin = clamp(vec3f(
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ), vec3f(0.0), vec3f(1.0));
    let hi = 1.055 * pow(max(lin, vec3f(1e-6)), vec3f(1.0 / 2.4)) - vec3f(0.055);
    return select(12.92 * lin, hi, lin >= vec3f(0.0031308));
}

fn palette_at(u: f32) -> vec3f {
    let count = max(i32(uniforms.meta0.x + 0.5), 1);
    let x = fract(u) * f32(count);
    let i = min(i32(x), count - 1);
    let j = select(i + 1, 0, i + 1 >= count);
    let m0 = fract(x);
    let m = m0 * m0 * (3.0 - 2.0 * m0);
    return mix(uniforms.palette[i].xyz, uniforms.palette[j].xyz, m);
}

fn edge_sdf(p: vec2f, half_size: vec2f, radius: f32) -> f32 {
    let r = min(radius, min(half_size.x, half_size.y));
    let q = abs(p) - (half_size - vec2f(r));
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn sample_one(which_to: bool, pt: vec2f, inv: vec2f) -> vec3f {
    let uv = clamp(pt * inv, vec2f(0.0005), vec2f(0.9995));
    return select(sample_from(uv).rgb, sample_to(uv).rgb, which_to);
}

fn sample_side(which_to: bool, pt: vec2f, blur_r: f32, phase: f32, inv: vec2f) -> vec3f {
    if (blur_r < 0.5) {
        return sample_one(which_to, pt, inv);
    }
    let taps = select(3, 5, blur_r > 3.5);
    var acc = sample_one(which_to, pt, inv);
    for (var i: i32 = 1; i < 5; i = i + 1) {
        if (i >= taps) {
            break;
        }
        let fi = f32(i);
        let a = fi * GOLDEN_ANGLE + phase;
        let off = vec2f(cos(a), sin(a)) * sqrt(fi / f32(taps)) * blur_r;
        acc = acc + sample_one(which_to, pt + off, inv);
    }
    return acc / f32(taps);
}

fn lensed_sample(which_to: bool, pt: vec2f, split: vec2f, blur_r: f32, phase: f32, inv: vec2f) -> vec3f {
    let center = sample_side(which_to, pt, blur_r, phase, inv);
    if (dot(split, split) < 0.0625) {
        return center;
    }
    let r_ch = sample_one(which_to, pt - split, inv).r;
    let b_ch = sample_one(which_to, pt + split, inv).b;
    return vec3f(mix(center.r, r_ch, 0.72), center.g, mix(center.b, b_ch, 0.72));
}

fn shade(uv: vec2f) -> vec4f {
    let inv = vec2f(1.0) / max(nsh.size, vec2f(1.0));
    let p = uv * nsh.size;
    let is_ring = uniforms.config0.x > 1.5;
    let is_horiz = uniforms.config0.x > 0.5 && uniforms.config0.x < 1.5;
    let is_light = uniforms.config0.z;
    let same_screen = uniforms.config0.w > 0.5;

    let dur = max(uniforms.timing0.x, 0.1);
    let anticipation = uniforms.timing0.y;
    let travel = max(uniforms.timing0.z, 0.1);
    let rim_fade = max(uniforms.timing0.w, 0.1);

    let t = nsh.progress * dur;
    let since_launch = t - anticipation;
    let gathered = smooth_f(0.0, max(anticipation, 0.001), t);
    let x = clamp(since_launch / travel, 0.0, 1.0);
    let moved = bezier_ease(x, 0.22, 1.0, 0.36, 1.0);

    let src_mid = uniforms.source_rect.xy + uniforms.source_rect.zw * 0.5;
    let start_radius = min(uniforms.source_rect.z, uniforms.source_rect.w) * 0.5;
    let src_len = select(uniforms.source_rect.z, uniforms.source_rect.w, is_horiz);
    let start_spine = select(max(0.0, src_len * 0.5 - start_radius), 0.0, is_ring);
    let full_squash = select(1.4, 1.0, is_ring);
    let squash = 1.0 + (full_squash - 1.0) * smooth_f(0.0, 0.5, moved);
    let spine = start_spine * (1.0 - smooth_f(0.0, 0.45, moved));

    let d00 = length(vec2f((0.0 - src_mid.x) * full_squash, 0.0 - src_mid.y));
    let d10 = length(vec2f((nsh.size.x - src_mid.x) * full_squash, 0.0 - src_mid.y));
    let d01 = length(vec2f((0.0 - src_mid.x) * full_squash, nsh.size.y - src_mid.y));
    let d11 = length(vec2f((nsh.size.x - src_mid.x) * full_squash, nsh.size.y - src_mid.y));
    let reach = max(max(d00, d10), max(d01, d11));
    let crossed = reach + (uniforms.lens0.w + COVER_ZONE) * full_squash;

    let radius = select(
        start_radius + (crossed + 100.0 - start_radius) * moved,
        start_radius + uniforms.meta0.z * (1.0 - gathered),
        since_launch < 0.0,
    );
    let settling = 1.0 - smooth_f(0.2, 0.55, x);
    let energy = smooth_f(0.0, 0.05, x) * settling;
    let swell = uniforms.lens0.w * smooth_f(0.0, 0.3, moved);
    let gravity = uniforms.blur0.w * gathered * (1.0 - smooth_f(0.0, 0.22, since_launch));
    let gathered_glow = min(0.5 * max(uniforms.meta0.y, 0.0), 1.0);
    let glow = select(
        (gathered_glow + (1.0 - gathered_glow) * smooth_f(0.0, 0.07, x)) * settling,
        gathered_glow * gathered,
        since_launch < 0.0,
    );
    let rim_strength = uniforms.rim0.x * smooth_f(0.0, 0.1, x) * (1.0 - smooth_f(0.9, 1.0, nsh.progress));
    let clear_start = start_radius - uniforms.rim0.y;
    let clear_end = reach + (uniforms.rim0.y + uniforms.lens0.w) * full_squash;
    let clear_radius = clear_start + (clear_end - clear_start) * bezier_ease((since_launch + 0.35) / rim_fade, 0.42, 0.0, 0.58, 1.0);

    let raw = p - src_mid;
    let q = select(raw, vec2f(raw.y, -raw.x), is_horiz);
    let mx = q.x * squash;
    let v = vec2f(max(abs(mx) - spine, 0.0), q.y);
    let lv = max(length(v), 1e-3);
    let grad = vec2f(v.x * sign(q.x) * squash, v.y) / lv;
    let g = max(length(grad), 1e-3);
    let bend = select(
        0.62 * sin(mx * 0.0058 + t * 1.1) + 0.38 * sin(mx * 0.0058 * 2.1 - t * 1.5 + 1.7),
        0.62 * sin(2.0 * atan2(q.y, q.x) + t * 1.1) + 0.38 * sin(3.0 * atan2(q.y, q.x) - t * 1.5 + 1.7),
        is_ring,
    );
    let wn_local = grad / g;
    let wn = select(wn_local, vec2f(-wn_local.y, wn_local.x), is_horiz);
    let wd = (lv - radius) / g + swell * bend;

    let hold = select(0.0, start_radius, is_ring);
    let held = select(1.0, smoothstep(hold * 0.9, hold * 1.8, length(raw)), hold > 0.0);

    let lu = wd / max(uniforms.lens0.y * select(1.5, 0.85, wd > 0.0), 1.0);
    let lift = exp(-lu * lu);
    let r_len = max(length(raw), 1.0);
    let swollen = wn * energy * uniforms.lens0.x * lift * held;
    let inward = raw / r_len;
    let sample_pt = p - swollen + inward * gravity * exp(-r_len / 900.0) * held;
    let split = (swollen - inward * gravity * exp(-r_len / 240.0) * held) * uniforms.lens0.z;

    let bu = wd / max(select(uniforms.blur0.z, uniforms.blur0.y, wd > 0.0), 1.0);
    let blur_r = energy * uniforms.blur0.x * exp(-bu * bu) * held;
    let cover = select(1.0, smoothstep(-COVER_ZONE, COVER_ZONE, wd), since_launch > 0.0);

    let c_pos = p - nsh.size * 0.5;
    let inset = max(-edge_sdf(c_pos, nsh.size * 0.5, uniforms.rim0.z), 0.0);
    let turn = atan2(q.y, q.x);
    let along = q.x * 0.0068;
    let lobes = select(
        0.5 + 0.5 * sin(along * 1.3 + t * 1.4) * cos(along * 0.6 - t * 0.7 + 1.2),
        0.5 + 0.5 * sin(2.0 * turn + t * 1.4) * cos(turn - t * 0.7 + 1.2),
        is_ring,
    );

    var band_a = 0.0;
    if (glow > 0.0 && wd < uniforms.band0.x) {
        if (wd >= 0.0) {
            let k = 1.0 - wd / max(uniforms.band0.x, 1.0);
            band_a = k * k * k * (k * (k * 6.0 - 15.0) + 10.0);
        } else {
            let tail_len = max(uniforms.band0.y * mix(0.6, 1.3, lobes), 1.0);
            band_a = pow(max(1.0 - clamp(-wd / tail_len, 0.0, 1.0), 0.0), 2.3);
        }
        band_a = band_a * glow * uniforms.band0.z * mix(0.6, 1.0, exp(-inset / 140.0)) * held;
    }

    var rim_a = 0.0;
    var hair_a = 0.0;
    let around_a = atan2(c_pos.y / max(nsh.size.y, 1.0), c_pos.x / max(nsh.size.x, 1.0));
    let shimmer = 0.5 + 0.5 * sin(t * 3.4 - around_a * 2.0);
    if (rim_strength > 0.0 && inset < uniforms.band0.w * 4.5) {
        let lump_w = 0.7 + 0.45 * sin(around_a * 5.0 + t * 1.3) + 0.25 * cos(around_a * 7.0 - t * 0.9);
        let hk = inset / max(uniforms.band0.w * max(lump_w, 0.25), 1.0);
        let hug = exp(-hk * hk);
        let reached = 1.0 - smoothstep(-uniforms.band0.x * 0.7, uniforms.band0.x * 0.5, wd);
        let kept = smoothstep(-uniforms.rim0.y, uniforms.rim0.y, wd + (radius - clear_radius) / g);
        rim_a = hug * reached * kept * rim_strength * (0.7 + 0.3 * shimmer);
        if (uniforms.rim0.w > 0.0) {
            let line = 1.0 - smoothstep(0.75, 1.5, inset);
            hair_a = line * reached * kept * rim_strength * uniforms.rim0.w * (0.55 + 0.45 * shimmer);
        }
    }

    var speck = 0.0;
    if (uniforms.meta0.w > 0.0 && since_launch > 0.0 && wd < 0.0 && wd > -uniforms.band0.y) {
        let cell = floor(p / 18.0);
        let ch = lump_hash(dot(cell, vec2f(12.9898, 78.233)), 1.0, 0.0);
        let spot = (cell + 0.2 + 0.6 * vec2f(fract(ch * 17.0), fract(ch * 71.0))) * 18.0;
        let dot_cov = 1.0 - smoothstep(0.6, 1.8, distance(p, spot));
        let twinkle = 0.5 + 0.5 * sin(t * 8.0 + ch * 40.0);
        let wake_fade = 1.0 - smoothstep(0.05, 1.0, -wd / max(uniforms.band0.y, 1.0));
        speck = step(1.0 - uniforms.meta0.w * 0.35, ch) * dot_cov * twinkle * wake_fade * glow;
    }

    let band_energy = max(band_a, speck);
    let rim_energy = max(rim_a, hair_a);
    let pure_side = same_screen || cover <= 0.001 || cover >= 0.999;
    if (band_energy < 0.005 && rim_energy < 0.005 && blur_r < 0.5 && dot(split, split) < 0.0625 && pure_side) {
        let use_to = !same_screen && cover <= 0.001;
        return vec4f(sample_one(use_to, sample_pt, inv), 1.0);
    }

    let phase = (dither(p * nsh.scale) + 0.5) * 2.0 * PI;
    var col = vec3f(0.0);
    if (same_screen) {
        col = lensed_sample(false, sample_pt, split, blur_r, phase, inv);
    } else {
        if (cover < 0.999) {
            col = lensed_sample(true, sample_pt, split, blur_r, phase, inv);
        }
        if (cover > 0.001) {
            let from_c = lensed_sample(false, sample_pt, split, blur_r, phase, inv);
            col = mix(col, from_c, cover);
        }
    }

    let a_comb = 1.0 - (1.0 - band_a) * (1.0 - rim_a);
    let total = 1.0 - (1.0 - a_comb) * (1.0 - hair_a);
    let noise = dither(p * nsh.scale) * 2.0 / 255.0;

    if (total <= 0.0005 && speck <= 0.001) {
        return vec4f(clamp(col + vec3f(noise * 0.5), vec3f(0.0), vec3f(1.0)), 1.0);
    }

    let flow = 0.62 + select(along * 0.2, turn / (2.0 * PI), is_ring) + t * 0.13 + wd * 0.0015;
    var lab = palette_at(flow);
    let a_d = (wd - 30.0) / 50.0;
    let b_d = (wd + 84.0) / 72.0;
    let c_d = (wd + 8.0) / 26.0;
    lab = mix(lab, uniforms.ahead_lab.xyz, 0.5 * exp(-a_d * a_d));
    lab = mix(lab, uniforms.behind_lab.xyz, 0.5 * exp(-b_d * b_d));
    lab = vec3f(lab.x, lab.y * 1.22, lab.z * 1.22);
    lab = mix(lab, vec3f(0.99, 0.0, 0.0), 0.7 * (1.0 - is_light) * exp(-c_d * c_d));

    let rim_lab0 = palette_at(around_a / (2.0 * PI) + t * 0.27 + inset * 0.0012);
    let rim_lab = vec3f(rim_lab0.x, rim_lab0.y * 1.1, rim_lab0.z * 1.1);
    lab = mix(lab, rim_lab, rim_a / (rim_a + band_a + 1e-4));

    var rgb = oklab_to_srgb(lab);
    if (hair_a > 0.0) {
        let hair = mix(oklab_to_srgb(rim_lab), mix(vec3f(1.0), vec3f(0.05), is_light), 0.95 * (0.5 + 0.5 * shimmer));
        rgb = (rgb * a_comb * (1.0 - hair_a) + hair * hair_a) / max(total, 1e-4);
    }

    let over = clamp(total + noise, 0.0, 1.0);
    var out_rgb = col * (1.0 - over) + clamp(rgb + vec3f(noise), vec3f(0.0), vec3f(1.0)) * over;
    if (speck > 0.0) {
        let dot_col = mix(vec3f(1.0), vec3f(0.08), is_light);
        out_rgb = mix(out_rgb, dot_col, clamp(speck, 0.0, 1.0));
    }
    return vec4f(clamp(out_rgb, vec3f(0.0), vec3f(1.0)), 1.0);
}
