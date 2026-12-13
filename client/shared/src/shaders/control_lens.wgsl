struct Uniforms {
    cx: f32,
    cy: f32,
    hx: f32,
    hy: f32,
    stretch_x: f32,
    stretch_y: f32,
    shift_x: f32,
    press: f32,

    light_x: f32,
    light_y: f32,
    light_r: f32,
    light_amount: f32,

    light_dir_x: f32,
    light_dir_y: f32,
    light_mix: f32,
    lens_on: f32,

    geom: vec4f,
    optics: vec4f,
    blur_frost: vec4f,
    shading: vec4f,
    shadow_geom: vec4f,

    surface_rgb: vec4f,
    frost_center_rgb: vec4f,
    frost_edge_rgb: vec4f,
}

const PI: f32 = 3.14159265359;

fn ign(pixel: vec2f) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2f(0.06711056, 0.00583715))));
}

fn dim_f(k: f32) -> f32 {
    return pow(clamp(k, 0.0, 1.0), 0.45454545);
}

fn dim_v3(k: vec3f) -> vec3f {
    return pow(clamp(k, vec3f(0.0), vec3f(1.0)), vec3f(0.45454545));
}

fn rbox(p: vec2f, b: vec2f, r: f32) -> f32 {
    let q = abs(p) - b + vec2f(r);
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

fn bevel_h(p: vec2f, b: vec2f, r: f32, bevel: f32) -> f32 {
    let d = rbox(p, b, r);
    let t = pow(clamp(-d / max(bevel, 1e-3), 0.0, 1.0), 0.71428571);
    let u = 1.0 - t;
    return sqrt(max(1.0 - u * u, 0.0));
}

fn read_backdrop(uv_pt: vec2f) -> vec3f {
    let c = sample_backdrop(uv_pt);
    return c.rgb * c.a + (1.0 - c.a) * uniforms.surface_rgb.rgb;
}

fn sample_soft(pt_du: vec2f, unit: f32, blur_pt: f32, phase: f32) -> vec3f {
    let base_uv = clamp((pt_du * unit) / max(nsh.size, vec2f(1.0)), vec2f(0.0005), vec2f(0.9995));
    if (blur_pt < 0.35) {
        return read_backdrop(base_uv);
    }
    let inv_size = vec2f(1.0) / max(nsh.size, vec2f(1.0));
    let r = blur_pt * inv_size;
    let c0 = cos(phase);
    let s0 = sin(phase);
    let d0 = vec2f(c0, s0) * r;
    let d1 = vec2f(-s0, c0) * r;
    var acc = read_backdrop(base_uv) * 0.25;
    acc = acc + read_backdrop(clamp(base_uv + d0, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    acc = acc + read_backdrop(clamp(base_uv - d0, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    acc = acc + read_backdrop(clamp(base_uv + d1, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    acc = acc + read_backdrop(clamp(base_uv - d1, vec2f(0.0005), vec2f(0.9995))) * 0.1875;
    return acc;
}

fn shade(uv: vec2f) -> vec4f {
    if (uniforms.lens_on <= 0.001) {
        return vec4f(0.0);
    }

    let unit = max(uniforms.geom.x, 1e-4);
    let device_du = 1.0 / max(unit * nsh.scale, 1e-3);
    let px = uv * nsh.size;
    let p = px / unit;

    let pc = clamp(uniforms.press, 0.0, 1.0);
    let frost = uniforms.blur_frost.z * (1.0 - pc);
    let clear = 1.0 - frost;

    let half_du = max(vec2f(uniforms.hx, uniforms.hy), vec2f(0.5));
    let stretch = max(vec2f(uniforms.stretch_x, uniforms.stretch_y), vec2f(0.25));
    let center = vec2f(uniforms.cx, uniforms.cy);
    let local = (p - center) / stretch;

    let radius = max(0.0, min(mix(uniforms.geom.y * 0.5, uniforms.geom.z, pc), min(half_du.x, half_du.y) - 0.5));
    let bevel = max(mix(uniforms.geom.y * 0.42, uniforms.geom.w, pc), 2.0);
    let dist = rbox(local, half_du, radius);

    let aa = device_du;
    let mask = (1.0 - smoothstep(-aa, aa, dist)) * uniforms.lens_on;

    let sh_op = uniforms.shading.w * mix(0.55, 1.0, pc) * clear;
    let sh_soft = uniforms.shadow_geom.x * mix(0.6, 1.0, pc);
    let sh_off = uniforms.shadow_geom.y * mix(0.5, 1.0, pc);
    let sh_near = 1.0 - smoothstep(-6.0, sh_soft, rbox(local - vec2f(0.0, sh_off), half_du, radius));
    let sh_far = 1.0 - smoothstep(-10.0, sh_soft * 1.5, rbox(local - vec2f(0.0, sh_off * 1.6), half_du, radius));
    let v_fade = smoothstep(-0.1, 0.9, local.y / half_du.y) * 0.92 + 0.08;
    let edge_fade = smoothstep(0.0, 14.0, min(min(px.x, px.y), min(nsh.size.x - px.x, nsh.size.y - px.y)));
    let sh = clamp((sh_near + sh_far) * sh_op * v_fade * smoothstep(-4.0, 14.0, dist), 0.0, 0.85) * edge_fade * uniforms.lens_on;
    let out_a_shadow = 1.0 - dim_f(1.0 - sh);

    if (mask <= 0.0) {
        return vec4f(0.0, 0.0, 0.0, out_a_shadow);
    }

    let phase = ign(px * nsh.scale) * 2.0 * PI;
    let h = bevel_h(local, half_du, radius, bevel);
    let hx_val = bevel_h(local + vec2f(1.25, 0.0), half_du, radius, bevel);
    let hy_val = bevel_h(local + vec2f(0.0, 1.25), half_du, radius, bevel);
    let normal = normalize(vec3f(-vec2f(hx_val - h, hy_val - h) / 1.25 * 42.0, 1.0));
    let depth = clamp(1.0 - h, 0.0, 1.0);
    let edge = smoothstep(bevel * 0.35, 0.0, -dist);

    let sdf_slope = vec2f(
        rbox(local + vec2f(1.25, 0.0), half_du, radius) - dist,
        rbox(local + vec2f(0.0, 1.25), half_du, radius) - dist,
    );
    let dir = select(vec2f(0.0), normalize(sdf_slope), dot(sdf_slope, sdf_slope) > 1e-10);

    let refract = mix(uniforms.optics.y, uniforms.optics.x, pc) * mix(0.06, 1.0, clear);
    let mag = uniforms.optics.z * pc;
    let disp = uniforms.optics.w * clear * 0.35;
    let blur_c = mix(uniforms.blur_frost.x, 3.2, frost);
    let blur_e = mix(uniforms.blur_frost.y, 3.2, frost);
    let blur_pt = mix(blur_c, blur_e, pow(max(edge, 0.0), 1.3));

    let refr = -dir * refract * pow(max(edge, 0.0), 1.6);
    let origin = center + vec2f(uniforms.shift_x, 0.0);
    let magnified = local / (mag * h + 1.0) * stretch;
    let at_g = origin + magnified + refr;
    let at_r = origin + magnified + refr * (1.0 + disp);
    let at_b = origin + magnified + refr * (1.0 - disp);

    var glass = vec3f(
        sample_soft(at_r, unit, blur_pt, phase).r,
        sample_soft(at_g, unit, blur_pt, phase).g,
        sample_soft(at_b, unit, blur_pt, phase).b,
    );

    let nx = local.x / half_du.x;
    let top_refl = uniforms.shading.x * clear;
    let top_amt = smoothstep(0.75, -0.05, local.y / half_du.y) * (1.0 - nx * 0.12) * top_refl * 0.6 + 0.02 * clear;
    glass = glass * dim_v3(vec3f(1.0) - vec3f(1.0, 1.0, 0.72) * top_amt);

    let frost_col = mix(uniforms.frost_center_rgb.rgb, uniforms.frost_edge_rgb.rgb, pow(depth, 1.6));
    glass = mix(glass, frost_col, frost);

    let up = clamp(-dir.y, 0.0, 1.0);
    let left = clamp(-dir.x, 0.0, 1.0);
    let right = clamp(dir.x, 0.0, 1.0);
    let down = clamp(dir.y, 0.0, 1.0);
    let inner = uniforms.shading.y * clear;
    glass = glass * dim_f(1.0 - smoothstep(bevel * -0.19, bevel * -0.024, dist) * (up + left * 0.6 + right * 0.3 + down * 0.15) * inner * 2.2);
    glass = glass * dim_f(1.0 - smoothstep(bevel * -0.73, bevel * -0.13, dist) * left * inner * 2.0);
    let ring_x = (dist + bevel * 0.45) / max(bevel * 0.26, 1e-3);
    glass = glass * dim_f(1.0 - exp(-ring_x * ring_x) * (right * 0.9 + up * 0.5 + left * 0.4 + down * 0.3) * inner * 1.5);

    let light_cos = dot(dir, vec2f(uniforms.light_dir_x, uniforms.light_dir_y));
    let facing = clamp(light_cos, 0.0, 1.0);
    let away = clamp(-light_cos, 0.0, 1.0);
    let lean = uniforms.light_mix * 0.4;
    var rim_col = mix(
        vec3f(1.0),
        mix(vec3f(0.82, 0.9, 1.08), vec3f(1.2, 0.95, 0.78), smoothstep(0.1, -0.5, nx)),
        down * 0.6,
    );
    rim_col = mix(rim_col, vec3f(0.12, 0.6, 1.2), mix(left, away, lean) * 0.85);
    let rim_w = max(device_du * 1.1, 1.0);
    let rim_strength = uniforms.blur_frost.w * mix(0.04, 1.0, clear);
    let studio_dir = right * right * exp(-(local.y / 30.0) * (local.y / 30.0)) * 0.9 + down * down * 0.2 + left * left * 0.55;
    let aimed_dir = facing * facing * 0.9 + away * away * 0.55;
    let rim_band = smoothstep(rim_w * 1.6, 0.0, abs(dist + rim_w * 1.8)) * mix(studio_dir, aimed_dir, lean) * rim_strength;
    let fresnel = pow(clamp(1.0 - normal.z, 0.0, 1.0), 6.0) * mix(right, facing, lean) * 0.02 * clear;
    glass = glass + rim_col * (rim_band + fresnel);

    let caustic = uniforms.shading.z * clear;
    glass = glass + vec3f(1.0, 0.92, 0.86) * smoothstep(0.72, 0.98, depth) * down * caustic;

    if (uniforms.light_amount > 0.0) {
        let l_dist = length((p - center) - vec2f(uniforms.light_x, uniforms.light_y));
        let white = uniforms.light_amount * max(1.0 - l_dist / max(uniforms.light_r, 1e-3), 0.0);
        glass = mix(glass, vec3f(1.0), min(white, 1.0));
    }

    let glass_clamped = clamp(glass, vec3f(0.0), vec3f(1.0));
    let pm_rgb = glass_clamped * mask;
    let out_a = mix(out_a_shadow, 1.0, mask);
    let final_rgb = select(vec3f(0.0), pm_rgb / out_a, out_a > 1e-4);
    return vec4f(final_rgb, out_a);
}
