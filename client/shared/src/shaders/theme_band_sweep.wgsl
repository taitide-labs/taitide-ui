struct Uniforms {
    origin: vec2f,
    duration_s: f32,
    gather_s: f32,
    hue_seed: f32,
    dusk: f32,
    tight: f32,
    curve: f32,
    pal_a: vec4f,
    pal_b: vec4f,
    pal_c: vec4f,
    pal_d: vec4f,
}

const PI: f32 = 3.14159265359;
const GOLDEN_ANGLE: f32 = 2.39996323;

fn ease_smooth(t: f32) -> f32 {
    let x = clamp(t, 0.0, 1.0);
    return x * x * (3.0 - 2.0 * x);
}

fn ign_phase(p: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2f(0.06711056, 0.00583715)))) * 2.0 * PI;
}

fn pal(t: f32) -> vec3f {
    return uniforms.pal_a.rgb + uniforms.pal_b.rgb * cos(2.0 * PI * (uniforms.pal_c.rgb * t + uniforms.pal_d.rgb));
}

fn soft_from(pt: vec2f, r: f32, phase: f32) -> vec3f {
    let inv = vec2f(1.0) / max(nsh.size, vec2f(1.0));
    let base = clamp(pt * inv, vec2f(0.0), vec2f(1.0));
    if (r < 0.01) {
        return sample_from(base).rgb;
    }
    var acc = sample_from(base).rgb;
    for (var i: i32 = 1; i < 6; i = i + 1) {
        let fi = f32(i);
        let a = fi * GOLDEN_ANGLE + phase;
        let off = vec2f(cos(a), sin(a)) * sqrt(fi / 6.0) * r;
        acc = acc + sample_from(clamp((pt + off) * inv, vec2f(0.0), vec2f(1.0))).rgb;
    }
    return acc / 6.0;
}

fn shade(uv: vec2f) -> vec4f {
    let dur = max(uniforms.duration_s, 0.1);
    let t_s = nsh.progress * dur;
    let gather_s = max(uniforms.gather_s, 0.05);
    let run_s = max(dur - gather_s, 0.1);
    let px = uv * nsh.size;
    let span = min(nsh.size.x, nsh.size.y);
    let scale = clamp(span / 600.0, 0.25, 1.0);

    var gather = 0.0;
    var band_progress = 0.0;
    var band_fade = 0.0;
    if (t_s < gather_s) {
        let p = t_s / gather_s;
        gather = ease_smooth(p) * p;
        band_progress = 0.08 * gather;
        band_fade = gather;
    } else {
        let since = t_s - gather_s;
        let k = clamp(since / run_s, 0.0, 1.0);
        let rel = max(0.0, 1.0 - since / 0.22);
        gather = rel * rel;
        let travel_k = 1.0 - pow(max(1.0 - k, 0.0), 2.4);
        band_progress = 0.08 + 0.92 * travel_k;
        band_fade = pow(max(1.0 - k, 0.0), 1.2);
    }

    let origin_x = clamp(uniforms.origin.x / max(nsh.size.x, 1.0), 0.0, 1.0);
    let pos = -0.18 + band_progress * 1.50;
    let c = (uv.x - origin_x) / 0.5;
    let cc = clamp(c, -1.0, 1.0);
    let shape = nsh.size.y / max(nsh.size.x, 1.0);
    let bend = 2.0 * uniforms.curve * cc / 0.5 * (1.0 - smoothstep(1.0, 1.5, abs(c))) * shape;
    let d = (uv.y - pos + uniforms.curve * cc * cc) / sqrt(1.0 + bend * bend);

    let half_w = 1.0 / sqrt(max(uniforms.tight, 1.0));
    let soft_w = max(uniforms.pal_d.w, 0.05) * half_w;
    let reveal = select(0.0, 1.0 - smoothstep(-soft_w, soft_w, d), t_s >= gather_s);

    var base_rgb = vec3f(0.0);
    if (reveal >= 0.999) {
        base_rgb = sample_to(uv).rgb;
    } else {
        let d_vec = px - uniforms.origin;
        let dist = length(d_vec);
        let near = exp(-dist / max(0.45 * span, 1.0));
        let within = 1.0 - smoothstep(0.6 * span * 1.15, span * 1.15, dist);
        let move_px = d_vec * gather * 0.16 * near * within;
        let haze_r = gather * 16.0 * scale * near * near * smoothstep(48.0, 48.0 + 0.22 * span, dist) * within;
        let phase = ign_phase(px * nsh.scale);
        var from_col = soft_from(px + move_px, haze_r, phase);
        let dusk_amt = clamp(uniforms.dusk * gather * (1.0 - near), 0.0, 0.5);
        from_col = from_col * (1.0 - dusk_amt);
        if (reveal <= 0.001) {
            base_rgb = from_col;
        } else {
            let to_col = sample_to(uv).rgb;
            base_rgb = mix(from_col, to_col, reveal);
        }
    }

    let band = exp(-d * d * uniforms.tight);
    let behind = max(-d, 0.0);
    let trail = smoothstep(0.0, 0.08, behind) * (1.0 - smoothstep(0.12, 0.65, behind)) * 0.10;
    let halo = exp(-d * d * 2.5) * 0.05 * 4.0 * band_progress * (1.0 - band_progress);
    let intensity = clamp(max(band, trail) + halo * (1.0 - band), 0.0, 1.0);

    let entry = mix(0.2, 1.0, 4.0 * band_progress * (1.0 - band_progress)) * band_fade;
    if (intensity * entry <= 0.0005) {
        return vec4f(clamp(base_rgb, vec3f(0.0), vec3f(1.0)), 1.0);
    }

    let slope = -2.0 * d * uniforms.tight * band;
    let normal = normalize(vec3f(0.0, -slope * 0.18, 1.0));
    let ripple = sin(uv.x * 12.0 + (1.0 - uv.y) * 3.0 + t_s * 0.40) * 0.015;
    let pal_t = normal.y * 0.08 + (1.0 - uv.y) * 0.90 + uv.x * 0.16 + ripple + uniforms.hue_seed + t_s * 0.04;
    let col = (pal(pal_t) * 0.50 + pal(pal_t - 0.18) * 0.25 + pal(pal_t + 0.18) * 0.25) * uniforms.pal_b.w;

    let half_vec = normalize(normalize(vec3f(0.35, 0.55, 0.9)) + vec3f(0.0, 0.0, 1.0));
    let fresnel = pow(1.0 - clamp(normal.z, 0.0, 1.0), 3.0);
    let spec = pow(clamp(dot(normal, half_vec), 0.0, 1.0), 80.0);

    let body_a = clamp(intensity * uniforms.pal_a.w * entry, 0.0, 1.0);
    let high = band * uniforms.pal_a.w * entry * uniforms.pal_c.w;
    let emit = (col * fresnel * 0.55 + vec3f(spec) * 1.1) * high;
    let over_a = clamp(body_a + (fresnel * 0.4 + spec * 0.9) * high, 0.0, 1.0);
    let band_rgb = clamp(col * body_a + emit, vec3f(0.0), vec3f(1.0));

    let final_rgb = clamp(base_rgb * (1.0 - over_a) + band_rgb, vec3f(0.0), vec3f(1.0));
    return vec4f(final_rgb, 1.0);
}
