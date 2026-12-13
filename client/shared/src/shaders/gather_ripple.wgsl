struct Uniforms {
    origin: vec2f,
    duration_s: f32,
    span: f32,
    gather_in_s: f32,
    release_s: f32,
    run_s: f32,
    haze_px: f32,
    crest_px: f32,
    trough_px: f32,
    wake_px: f32,
    split_px: f32,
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

fn sample_page(pt: vec2f, use_to: bool) -> vec3f {
    let inv = vec2f(1.0) / max(nsh.size, vec2f(1.0));
    let uv = clamp(pt * inv, vec2f(0.0), vec2f(1.0));
    return select(sample_from(uv).rgb, sample_to(uv).rgb, use_to);
}

fn soft_page(pt: vec2f, r: f32, use_to: bool, phase: f32) -> vec3f {
    if (r < 0.4) {
        return sample_page(pt, use_to);
    }
    var acc = sample_page(pt, use_to);
    for (var i: i32 = 1; i < 6; i = i + 1) {
        let fi = f32(i);
        let a = fi * GOLDEN_ANGLE + phase;
        let off = vec2f(cos(a), sin(a)) * sqrt(fi / 6.0) * r;
        acc = acc + sample_page(pt + off, use_to);
    }
    return acc / 6.0;
}

fn shade(uv: vec2f) -> vec4f {
    let dur = max(uniforms.duration_s, 0.1);
    let t_s = nsh.progress * dur;
    let in_s = max(uniforms.gather_in_s, 0.05);
    let rel_s = max(uniforms.release_s, 0.05);
    let run_s = max(uniforms.run_s, 0.1);
    let span = max(uniforms.span, 120.0);
    let reach = span * 1.15;
    let scale = clamp(span / 600.0, 0.25, 1.0);
    let width = 0.5 * reach / sqrt(28.0);

    var gather = 0.0;
    var front = 0.0;
    var ring = 0.0;
    let use_to = t_s >= in_s;
    if (t_s < in_s) {
        let pull = t_s / in_s;
        gather = ease_smooth(pull) * pull;
    } else {
        let since = t_s - in_s;
        let k = clamp(since / run_s, 0.0, 1.0);
        let r_rel = max(0.0, 1.0 - since / rel_s);
        gather = r_rel * r_rel;
        front = (0.08 + 0.92 * (1.0 - pow(max(1.0 - k, 0.0), 2.4))) * reach;
        ring = pow(max(1.0 - k, 0.0), 1.2) * ease_smooth(since / 0.14) * ease_smooth(since / 0.12);
    }

    let px = uv * nsh.size;
    let d_vec = px - uniforms.origin;
    let dist = length(d_vec);
    let dir = select(vec2f(0.0), d_vec / dist, dist > 0.001);
    let within = 1.0 - smoothstep(0.6 * reach, reach, dist);

    let near = exp(-dist / (0.45 * span));
    var move_px = d_vec * gather * 0.16 * near;
    var blur = gather * uniforms.haze_px * scale * near * near * smoothstep(48.0, 48.0 + 0.22 * span, dist);

    let u = (dist - front) / max(width, 1.0);
    let crest = exp(-u * u);
    let tr_u = (u + 2.6) / 1.4;
    let trough = exp(-tr_u * tr_u);
    move_px = move_px - dir * (crest * uniforms.crest_px - trough * uniforms.trough_px) * ring * scale;
    let wk_u = (u * 0.5 + 0.2) / 0.9;
    blur = blur + uniforms.wake_px * scale * ring * exp(-wk_u * wk_u);

    move_px = move_px * within;
    blur = blur * within;

    let shown = smoothstep(0.2, 1.2, length(move_px) + blur);
    if (shown <= 0.0) {
        return vec4f(sample_page(px, use_to), 1.0);
    }

    let sp = px + move_px;
    let phase = ign_phase(px * nsh.scale);
    var col = soft_page(sp, blur, use_to, phase);
    let split = crest * ring * uniforms.split_px * scale * within;
    if (split > 0.3) {
        col = vec3f(
            sample_page(sp + dir * split, use_to).r,
            col.g,
            sample_page(sp - dir * split, use_to).b,
        );
    }

    let base = sample_page(px, use_to);
    return vec4f(mix(base, col, shown), 1.0);
}
