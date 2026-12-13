struct Uniforms {
    cx: f32,
    cy: f32,
    hx: f32,
    hy: f32,
    stretch_x: f32,
    stretch_y: f32,
    body_x: f32,
    unit: f32,

    drop_x: f32,
    drop_r: f32,
    drop_k: f32,
    drop_count: f32,

    blob_x: f32,
    blob_y: f32,
    blob_hx: f32,
    blob_hy: f32,
    blob_r: f32,
    blob_k: f32,
    blob_neck_x: f32,
    blob_neck_w: f32,

    glow_x: f32,
    glow_y: f32,
    glow_r: f32,
    glow_amount: f32,

    light_x: f32,
    light_y: f32,
    light_r: f32,
    light_amount: f32,

    light_dir_x: f32,
    light_dir_y: f32,
    light_mix: f32,
    frost: f32,

    corners: vec4f,
    optics0: vec4f,
    optics1: vec4f,
    optics2: vec4f,
    lighting0: vec4f,
    lighting1: vec4f,
    shadow0: vec4f,
    mirror0: vec4f,
    mirror1: vec4f,
    halo0: vec4f,
    room0: vec4f,

    surface_rgb: vec4f,
    tint_rgb: vec4f,
    border_rgb: vec4f,
    outline_rgba: vec4f,
    outline_width: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,

    drops: array<vec4f, 4>,
}

const PI: f32 = 3.14159265359;
const GOLDEN_ANGLE: f32 = 2.39996323;

fn ign(pixel: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2f(0.06711056, 0.00583715))));
}

fn dim_f(k: f32) -> f32 {
    return pow(clamp(k, 0.0, 1.0), 0.45454545);
}

fn dim_v3(k: vec3f) -> vec3f {
    return pow(clamp(k, vec3f(0.0), vec3f(1.0)), vec3f(0.45454545));
}

fn round_rect(p: vec2f, b: vec2f, r: f32) -> f32 {
    let q = abs(p) - b + vec2f(r);
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn body_rect(p: vec2f, half_du: vec2f, c: vec4f) -> f32 {
    let r = select(
        select(c.z, c.y, p.y < 0.0),
        select(c.w, c.x, p.y < 0.0),
        p.x < 0.0,
    );
    return round_rect(p, half_du, r);
}

fn smin(a: f32, b: f32, k: f32) -> f32 {
    let kk = max(k, 1e-3);
    let h = clamp(0.5 + 0.5 * (a - b) / kk, 0.0, 1.0);
    return mix(a, b, h) - kk * h * (1.0 - h);
}

fn body_shape(p: vec2f, half_du: vec2f) -> f32 {
    var body = body_rect(p - vec2f(uniforms.body_x, 0.0), half_du, uniforms.corners);
    if (uniforms.drop_r > 0.0) {
        let d = length(p - vec2f(uniforms.drop_x, 0.0)) - uniforms.drop_r;
        body = smin(d, body, uniforms.drop_k);
    }
    let count = i32(uniforms.drop_count + 0.5);
    for (var i: i32 = 0; i < 4; i = i + 1) {
        if (i >= count) {
            break;
        }
        let dr = uniforms.drops[i];
        body = smin(length(p - dr.xy) - dr.z, body, dr.w);
    }
    return body;
}

fn blob_soft(p: vec2f) -> f32 {
    var k = uniforms.blob_k;
    if (uniforms.blob_neck_w > 0.0) {
        let n = (p.x - uniforms.blob_neck_x) / uniforms.blob_neck_w;
        k = k * exp(0.2 - sqrt(n * n + 0.04));
    }
    return max(k, 1e-3);
}

fn shape_sdf(p: vec2f, half_du: vec2f) -> f32 {
    let s = body_shape(p, half_du);
    if (uniforms.blob_k <= 0.0) {
        return s;
    }
    let bd = round_rect(
        p - vec2f(uniforms.blob_x, uniforms.blob_y),
        vec2f(uniforms.blob_hx, uniforms.blob_hy),
        uniforms.blob_r,
    );
    return smin(bd, s, blob_soft(p));
}

fn bevel_height(p: vec2f, half_du: vec2f, bevel: f32) -> f32 {
    let t = pow(clamp(-shape_sdf(p, half_du) / max(bevel, 1e-3), 0.0, 1.0), 0.71428571);
    let u = 1.0 - t;
    return sqrt(max(1.0 - u * u, 0.0));
}

fn to_uv(design_pt: vec2f, unit: f32) -> vec2f {
    let pt = design_pt * unit;
    return clamp(pt / max(nsh.size, vec2f(1.0)), vec2f(0.0005), vec2f(0.9995));
}

fn read_backdrop(uv_pt: vec2f) -> vec3f {
    let c = sample_backdrop(uv_pt);
    return c.rgb * c.a + (1.0 - c.a) * uniforms.surface_rgb.rgb;
}

fn read_soft(design_pt: vec2f, blur_pt: f32, unit: f32, phase: f32) -> vec3f {
    let base_uv = to_uv(design_pt, unit);
    if (blur_pt < 0.35) {
        return read_backdrop(base_uv);
    }
    let inv_size = vec2f(1.0) / max(nsh.size, vec2f(1.0));
    var sum = read_backdrop(base_uv) * 0.25;
    let r = blur_pt * inv_size;
    let c0 = cos(phase);
    let s0 = sin(phase);
    let d0 = vec2f(c0, s0) * r;
    let d1 = vec2f(-s0, c0) * r;
    sum = sum + read_backdrop(clamp(base_uv + d0, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    sum = sum + read_backdrop(clamp(base_uv - d0, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    sum = sum + read_backdrop(clamp(base_uv + d1, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    sum = sum + read_backdrop(clamp(base_uv - d1, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    return sum;
}

fn frosted_blur(design_pt: vec2f, sigma_du: f32, unit: f32, phase: f32) -> vec3f {
    var sum = vec3f(0.0);
    var total = 0.0;
    let inv_two_sig2 = -0.5 / max(sigma_du * sigma_du, 1e-4);
    for (var i: i32 = 0; i < 16; i = i + 1) {
        let fi = f32(i) + 0.5;
        let r = sqrt(fi / 16.0) * 2.25 * sigma_du;
        let a = fi * GOLDEN_ANGLE + phase;
        let w = exp(r * r * inv_two_sig2);
        sum = sum + read_backdrop(to_uv(design_pt + r * vec2f(cos(a), sin(a)), unit)) * w;
        total = total + w;
    }
    return sum / max(total, 1e-4);
}

fn bent_rgb(design_pt: vec2f, bend: vec2f, split: f32, blur_pt: f32, unit: f32, phase: f32) -> vec3f {
    if (abs(split) < 1e-4 || dot(bend, bend) < 1e-4) {
        return read_soft(design_pt + bend, blur_pt, unit, phase);
    }
    let cr = read_soft(design_pt + bend * (1.0 + split), blur_pt, unit, phase).r;
    let cg = read_soft(design_pt + bend, blur_pt, unit, phase).g;
    let cb = read_soft(design_pt + bend * (1.0 - split), blur_pt, unit, phase).b;
    return vec3f(cr, cg, cb);
}

fn shade(uv: vec2f) -> vec4f {
    let px = uv * nsh.size;
    let unit = max(uniforms.unit, 1e-4);
    let device_du = 1.0 / max(unit * nsh.scale, 1e-3);
    let center_du = vec2f(uniforms.cx, uniforms.cy) / unit;
    let half_du = vec2f(uniforms.hx, uniforms.hy) / unit;
    let stretch = max(vec2f(uniforms.stretch_x, uniforms.stretch_y), vec2f(0.25));
    let local = (px / unit - center_du) / stretch;
    let dist = shape_sdf(local, half_du);

    let aa = device_du;
    let mask = 1.0 - smoothstep(-aa, aa, dist);

    let ny = local.y / max(half_du.y, 1.0);
    let nx = (local.x - uniforms.body_x) / max(half_du.x, 1.0);
    let v_fade = smoothstep(-0.1, 0.9, ny) * 0.92 + 0.08;
    let outside = mix(smoothstep(-4.0, 14.0, dist), 1.0, uniforms.shadow0.w);
    let sh_near = 1.0 - smoothstep(-6.0, uniforms.shadow0.y, shape_sdf(local - vec2f(0.0, uniforms.shadow0.z), half_du));
    let sh_far = 1.0 - smoothstep(-10.0, uniforms.shadow0.y * 1.5, shape_sdf(local - vec2f(0.0, uniforms.shadow0.z * 1.6), half_du));
    let edge_margin = min(
        min(px.x - uniforms.room0.x, px.y - uniforms.room0.y),
        min(nsh.size.x - px.x - uniforms.room0.x, nsh.size.y - px.y),
    );
    let sh = clamp((sh_near + sh_far) * uniforms.shadow0.x * v_fade * outside, 0.0, 0.85) * smoothstep(0.0, 14.0, edge_margin);
    var out_pm = vec4f(0.0, 0.0, 0.0, 1.0 - dim_f(1.0 - sh));

    var glow_at = 0.0;
    if (uniforms.glow_amount > 0.0) {
        let gd = (local - vec2f(uniforms.glow_x, uniforms.glow_y)) / max(uniforms.glow_r, 1.0);
        glow_at = uniforms.glow_amount * exp(-dot(gd, gd));
        if (uniforms.halo0.x > 0.5) {
            let edge_d = select(
                body_rect(local - vec2f(uniforms.body_x, 0.0), half_du, uniforms.corners),
                round_rect(
                    local - vec2f(uniforms.blob_x, uniforms.blob_y),
                    vec2f(uniforms.blob_hx, uniforms.blob_hy),
                    uniforms.blob_r,
                ),
                uniforms.halo0.x > 1.5,
            );
            let halo = glow_at * uniforms.halo0.y * exp(-max(edge_d, 0.0) / 28.0) * smoothstep(0.0, 14.0, edge_margin);
            let surf = uniforms.surface_rgb.rgb;
            let page_l = max(dot(surf, vec3f(0.2126, 0.7152, 0.0722)), 1e-4);
            let page_max = max(max(surf.r, surf.g), surf.b);
            let cover = clamp(
                (pow(page_l, 1.0 / (1.0 + halo)) / page_l - 1.0) * page_max / max(1.0 - page_max, 1e-3),
                0.0,
                1.0,
            );
            out_pm = vec4f(surf / max(page_max, 1e-3) * cover, cover + out_pm.a * (1.0 - cover));
        }
    }

    if (mask <= 0.0) {
        let out_rgb = select(vec3f(0.0), out_pm.rgb / out_pm.a, out_pm.a > 1e-4);
        return vec4f(out_rgb, out_pm.a);
    }

    let phase = ign(px * nsh.scale) * 2.0 * PI;
    let lit = select(
        1.0,
        1.0 - smoothstep(-2.0, 8.0, body_rect(local - vec2f(uniforms.body_x, 0.0), half_du, uniforms.corners)),
        uniforms.blob_k > 0.0,
    );

    let bevel = max(uniforms.optics0.x, 1.0);
    let eps = 1.25;
    let h = bevel_height(local, half_du, bevel);
    let grad = vec2f(
        bevel_height(local + vec2f(eps, 0.0), half_du, bevel) - h,
        bevel_height(local + vec2f(0.0, eps), half_du, bevel) - h,
    ) / eps;
    let normal = normalize(vec3f(-grad * 42.0, 1.0));
    let depth = clamp(1.0 - h, 0.0, 1.0);
    let edge = 1.0 - smoothstep(0.0, bevel * uniforms.optics2.y, -dist);
    let sdf_slope = vec2f(
        shape_sdf(local + vec2f(eps, 0.0), half_du) - dist,
        shape_sdf(local + vec2f(0.0, eps), half_du) - dist,
    );
    let dir = select(vec2f(0.0), normalize(sdf_slope), dot(sdf_slope, sdf_slope) > 1e-10);

    let textured = uniforms.optics2.w > 0.5;
    var glass = vec3f(0.0);
    if (textured) {
        let magnified = local / (uniforms.optics0.z * h + 1.0);
        let bend = -dir * uniforms.optics0.y * pow(max(edge, 0.0), uniforms.optics2.x);
        let split = uniforms.optics0.w * 0.35;
        let blur_pt = mix(uniforms.optics1.x, uniforms.optics1.y, pow(max(edge, 0.0), 1.3));
        let sample_origin = center_du + magnified * stretch;
        if (uniforms.optics1.z > 0.0) {
            let frost_col = frosted_blur(sample_origin + bend, uniforms.optics1.z, unit, phase);
            if (uniforms.optics1.w < 0.999) {
                let sharp = bent_rgb(sample_origin, bend, split, blur_pt, unit, phase);
                glass = mix(sharp, frost_col, uniforms.optics1.w);
            } else {
                glass = frost_col;
            }
        } else {
            glass = bent_rgb(sample_origin, bend, split, blur_pt, unit, phase);
        }
        let sat = uniforms.optics2.z;
        if (abs(sat - 1.0) > 1e-3) {
            let luma = dot(glass, vec3f(0.2126, 0.7152, 0.0722));
            glass = max(mix(vec3f(luma), glass, sat), vec3f(0.0));
        }
    } else {
        glass = mix(uniforms.surface_rgb.rgb, uniforms.tint_rgb.rgb, 1.0 - edge * uniforms.lighting1.w);
    }

    let top_amt = ((1.0 - smoothstep(-0.05, 0.75, ny)) * (1.0 - nx * 0.12) * uniforms.lighting1.x * 0.6 + uniforms.lighting1.y) * lit;
    glass = glass * dim_v3(vec3f(1.0) - vec3f(1.0, 1.0, 0.72) * top_amt);

    if (textured && uniforms.frost > 0.0) {
        glass = mix(glass, uniforms.tint_rgb.rgb, uniforms.frost);
    }

    let up = clamp(-dir.y, 0.0, 1.0);
    let right = clamp(dir.x, 0.0, 1.0);
    let left = clamp(-dir.x, 0.0, 1.0);
    let down = clamp(dir.y, 0.0, 1.0);
    let inner = uniforms.lighting0.w * lit;
    let inner_band = smoothstep(bevel * -0.19, bevel * -0.024, dist);
    glass = glass * dim_f(1.0 - inner_band * (up + left * 0.6 + right * 0.3 + down * 0.15) * inner * 2.2);
    let deep_band = smoothstep(bevel * -0.73, bevel * -0.13, dist);
    glass = glass * dim_f(1.0 - deep_band * left * inner * 2.0);
    let hx_ring = (dist + bevel * 0.45) / max(bevel * 0.26, 1e-3);
    glass = glass * dim_f(1.0 - exp(-hx_ring * hx_ring) * (right * 0.9 + up * 0.5 + left * 0.4 + down * 0.3) * inner * 1.5);

    let fresnel = pow(clamp(1.0 - normal.z, 0.0, 1.0), 6.0);
    let rim_w = max(device_du * 1.1, 1.0) * uniforms.lighting0.y;
    let rim_line = 1.0 - smoothstep(0.0, rim_w * 1.6, abs(dist + rim_w * 1.8));
    let fall = exp(-(local.y / 30.0) * (local.y / 30.0));
    let studio = right * right * fall * 0.9 + down * down * 0.2 + left * left * 0.55;
    let light_cos = dot(dir, vec2f(uniforms.light_dir_x, uniforms.light_dir_y));
    let facing = clamp(light_cos, 0.0, 1.0);
    let away = clamp(-light_cos, 0.0, 1.0);
    let aimed = facing * facing * 0.9 + away * away * 0.55;
    let lean = uniforms.light_mix * 0.4;
    let rim_dir = mix(studio, aimed, lean);
    let front = mix(right, facing, lean);
    let back = mix(left, away, lean);

    var bounce = vec3f(1.0);
    let mirrors = textured && (uniforms.mirror0.x + uniforms.mirror0.y) > 0.0 && uniforms.frost < 0.95;
    if (mirrors) {
        let into = clamp(-dist / max(uniforms.mirror0.z, 1.0), 0.0, 1.0);
        if (into < 1.0) {
            let look = uniforms.mirror1.x * (1.0 - into);
            let rim_at = center_du + (local - dir * dist) * stretch;
            let seen_n = read_backdrop(to_uv(rim_at + dir * (look * 0.45), unit));
            let seen_f = read_backdrop(to_uv(rim_at + dir * (look * 0.85), unit));
            let seen = seen_n * 0.45 + seen_f * 0.55;
            let seen_max = max(max(seen.r, seen.g), seen.b);
            bounce = mix(vec3f(1.0), seen / max(seen_max, 1e-3), smoothstep(0.08, 0.5, seen_max) * uniforms.mirror1.w);
            let differs = (seen - uniforms.surface_rgb.rgb) * uniforms.mirror1.y;
            let abs_diff = max(max(abs(differs.r), abs(differs.g)), abs(differs.b));
            let much = min(abs_diff, 1.0);
            let hue = differs / max(abs_diff, 1e-4);
            let band_m = (1.0 - into) * uniforms.mirror0.y * smoothstep(0.0, rim_w * 1.8, -dist);
            let m_amt = min(lit * max(rim_line * uniforms.mirror0.x, band_m), 1.0) * much * (1.0 - uniforms.frost);
            glass = glass * (1.0 - max(-hue, vec3f(0.0)) * m_amt * uniforms.mirror0.w);
            glass = glass + max(clamp(uniforms.surface_rgb.rgb + hue, vec3f(0.0), vec3f(1.0)) - glass, vec3f(0.0)) * m_amt;
        }
    }

    var rim_col = mix(vec3f(1.0), bounce, down * 0.6);
    rim_col = mix(rim_col, bounce * uniforms.mirror1.z, back * 0.85);
    let rim_on = step(0.001, uniforms.lighting0.x);
    glass = glass + rim_col * (rim_line * rim_dir * uniforms.lighting0.x + fresnel * front * uniforms.lighting0.z * rim_on) * lit;

    if (glow_at > 0.0) {
        let glass_l = max(dot(glass, vec3f(0.2126, 0.7152, 0.0722)), 1e-4);
        let glow_here = glow_at * mix(uniforms.halo0.z, 1.0, lit);
        glass = glass * (pow(glass_l, 1.0 / (1.0 + glow_here)) / glass_l);
    }

    if (uniforms.light_amount > 0.0) {
        let l_dist = length(local - vec2f(uniforms.light_x, uniforms.light_y));
        let white = uniforms.light_amount * max(1.0 - l_dist / max(uniforms.light_r, 1e-3), 0.0);
        glass = mix(glass, vec3f(1.0), min(white, 1.0));
    }

    glass = glass + vec3f(1.0, 0.92, 0.86) * smoothstep(0.72, 0.98, depth) * down * uniforms.lighting1.z * lit;

    let line_alpha = step(1e-4, uniforms.room0.z) * uniforms.room0.w;
    if (line_alpha > 0.0) {
        glass = mix(glass, uniforms.border_rgb.rgb, smoothstep(-uniforms.room0.z - aa, -uniforms.room0.z + aa, dist) * line_alpha);
    }
    if (uniforms.outline_width > 0.0 && uniforms.outline_rgba.a > 0.0) {
        glass = mix(glass, uniforms.outline_rgba.rgb, smoothstep(-uniforms.outline_width - aa, -uniforms.outline_width + aa, dist) * uniforms.outline_rgba.a);
    }
    if (uniforms.halo0.w > 0.0) {
        let to_light = abs(dir.x + dir.y);
        let along = max(-dist, 0.0) / (1.22 / unit * sqrt(max(1.0, to_light)));
        if (along < 1.0) {
            glass = mix(glass, vec3f(1.0), uniforms.halo0.w * pow(min(1.0, to_light), 1.5) * (1.0 - pow(max(along, 0.0), 1.5)));
        }
    }

    let glass_clamped = clamp(glass, vec3f(0.0), vec3f(1.0));
    let pm_rgb = mix(out_pm.rgb, glass_clamped, mask);
    let out_a = mix(out_pm.a, 1.0, mask);
    let final_rgb = select(vec3f(0.0), pm_rgb / out_a, out_a > 1e-4);
    return vec4f(final_rgb, out_a);
}
