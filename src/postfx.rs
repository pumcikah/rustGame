use macroquad::prelude::*;

const POSTFX_VERT: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

/// NOCTURNE SR 5.0 (Super-Resolution 1.5x SSAA + Contrast-Adaptive Sharpening + Dual-Radius Bloom + ACES Filmic)
const POSTFX_FRAG: &str = r#"#version 100
precision highp float;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform float u_time;
uniform float u_impact;
uniform float u_clash;
uniform vec2 u_resolution;

float bayer4(vec2 px) {
    vec2 p = mod(floor(px), 4.0);
    float x = p.x;
    float y = p.y;
    float m = 0.0;
    if (y < 0.5) {
        m = (x < 0.5) ? 0.0 : (x < 1.5) ? 8.0 : (x < 2.5) ? 2.0 : 10.0;
    } else if (y < 1.5) {
        m = (x < 0.5) ? 12.0 : (x < 1.5) ? 4.0 : (x < 2.5) ? 14.0 : 6.0;
    } else if (y < 2.5) {
        m = (x < 0.5) ? 3.0 : (x < 1.5) ? 11.0 : (x < 2.5) ? 1.0 : 9.0;
    } else {
        m = (x < 0.5) ? 15.0 : (x < 1.5) ? 7.0 : (x < 2.5) ? 13.0 : 5.0;
    }
    return (m / 16.0) - 0.5;
}

float luma_of(vec3 c) {
    return dot(c, vec3(0.299, 0.587, 0.114));
}

vec3 bright_pass(vec3 c) {
    float luma = luma_of(c);
    float maxc = max(c.r, max(c.g, c.b));
    float k = smoothstep(0.58, 0.98, max(luma, maxc * 0.90));
    return c * k;
}

/// Narkowicz ACES Filmic Tone Mapping — deep obsidian shadows & luminous gold/crimson highlights!
vec3 aces_filmic(vec3 x) {
    const float a = 2.51;
    const float b = 0.03;
    const float c = 2.43;
    const float d = 0.59;
    const float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

void main() {
    vec2 center = vec2(0.5, 0.5);
    vec2 to_c = uv - center;
    float dist = length(to_c);
    vec2 px = 1.0 / max(u_resolution, vec2(320.0, 240.0));

    // 1. Dynamic Radial Impact Chromatic Aberration + Subtle Punch Zoom
    float ca = (0.0007 + u_impact * 0.013 + u_clash * 0.0032) * dist;
    vec2 dir = (dist > 0.0001) ? (to_c / dist) : vec2(0.0);
    vec2 sample_uv = center + to_c * (1.0 - u_impact * 0.030);

    // 2. NOCTURNE SR 5.0: Contrast-Adaptive Sharpening (CAS) on the 1.5x Supersampled buffer!
    vec3 c_mid = vec3(
        texture2D(Texture, clamp(sample_uv + dir * ca, 0.001, 0.999)).r,
        texture2D(Texture, clamp(sample_uv, 0.001, 0.999)).g,
        texture2D(Texture, clamp(sample_uv - dir * ca, 0.001, 0.999)).b
    );
    vec3 c_n = texture2D(Texture, clamp(sample_uv + vec2(0.0, -px.y), 0.001, 0.999)).rgb;
    vec3 c_s = texture2D(Texture, clamp(sample_uv + vec2(0.0,  px.y), 0.001, 0.999)).rgb;
    vec3 c_e = texture2D(Texture, clamp(sample_uv + vec2( px.x, 0.0), 0.001, 0.999)).rgb;
    vec3 c_w = texture2D(Texture, clamp(sample_uv + vec2(-px.x, 0.0), 0.001, 0.999)).rgb;

    vec3 mn = min(c_mid, min(min(c_n, c_s), min(c_e, c_w)));
    vec3 mx = max(c_mid, max(max(c_n, c_s), max(c_e, c_w)));
    // Adaptive weight avoids haloing on extreme high-contrast silhouette edges
    vec3 amp = clamp(min(mn, 1.0 - mx) / max(mx, vec3(0.001)), 0.0, 1.0);
    vec3 w_cas = sqrt(amp) * (-0.175);
    vec3 col = clamp((c_mid + (c_n + c_s + c_e + c_w) * w_cas) / (1.0 + 4.0 * w_cas), 0.0, 1.5);

    // 3. Radial Impact Motion Blur on heavy hits / clashes
    if (u_impact > 0.05) {
        vec3 rblur = col * 0.5;
        rblur += texture2D(Texture, clamp(sample_uv - dir * (0.011 * u_impact), 0.001, 0.999)).rgb * 0.25;
        rblur += texture2D(Texture, clamp(sample_uv - dir * (0.024 * u_impact), 0.001, 0.999)).rgb * 0.25;
        col = mix(col, rblur, u_impact * 0.55);
    }

    // 4. Dual-Radius 12-Tap Selective HDR Bloom (crisp inner core + lush wide eclipse/flame aura!)
    float r1 = 2.4 + u_impact * 2.2;
    float r2 = 6.2 + u_impact * 4.5;
    vec3 bloom_inner = vec3(0.0);
    bloom_inner += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( r1,  0.0) * px, 0.001, 0.999)).rgb);
    bloom_inner += bright_pass(texture2D(Texture, clamp(sample_uv + vec2(-r1,  0.0) * px, 0.001, 0.999)).rgb);
    bloom_inner += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( 0.0,  r1) * px, 0.001, 0.999)).rgb);
    bloom_inner += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( 0.0, -r1) * px, 0.001, 0.999)).rgb);
    bloom_inner *= 0.25;

    vec3 bloom_wide = vec3(0.0);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( r2,  0.0) * px, 0.001, 0.999)).rgb);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2(-r2,  0.0) * px, 0.001, 0.999)).rgb);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( 0.0,  r2) * px, 0.001, 0.999)).rgb);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( 0.0, -r2) * px, 0.001, 0.999)).rgb);
    float d2 = r2 * 0.72;
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( d2,  d2) * px, 0.001, 0.999)).rgb);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2(-d2,  d2) * px, 0.001, 0.999)).rgb);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2( d2, -d2) * px, 0.001, 0.999)).rgb);
    bloom_wide += bright_pass(texture2D(Texture, clamp(sample_uv + vec2(-d2, -d2) * px, 0.001, 0.999)).rgb);
    bloom_wide *= 0.125;

    col += bloom_inner * (0.42 + u_impact * 0.35) + bloom_wide * (0.34 + u_impact * 0.30);

    // 5. Persona Kinetic Radial Speedlines around edges during RTE Clashes & Heavy Impacts!
    float speed_amt = clamp(u_clash * 0.85 + u_impact * 0.95, 0.0, 1.0);
    if (speed_amt > 0.02) {
        float ang = atan(to_c.y, to_c.x);
        float rays = pow(abs(sin(ang * 28.0 + floor(u_time * 18.0) * 1.7)), 14.0);
        float edge_mask = smoothstep(0.30, 0.72, dist);
        vec3 line_col = mix(vec3(0.95, 0.88, 0.75), vec3(0.94, 0.16, 0.22), u_clash);
        col = mix(col, line_col, rays * edge_mask * speed_amt * 0.65);
    }

    // 6. Split-Toned Cinematic Grading + ACES Filmic Curve
    vec3 warm_hi = vec3(1.05, 1.01, 0.94);
    vec3 cool_sh = vec3(0.91, 0.96, 1.07);
    float l = luma_of(col);
    col *= mix(cool_sh, warm_hi, smoothstep(0.14, 0.74, l));
    col = aces_filmic(col * 1.12);

    // 7. Ultra-subtle PS2 Remaster Micro-Dither (clean gradients without blurry noise!)
    vec2 frag_px = uv * u_resolution;
    float scan = 1.0 - 0.018 * step(0.5, fract(frag_px.y * 0.5));
    col *= scan;
    col += bayer4(frag_px) * (1.0 / 96.0);

    // 8. Atmospheric Vignette
    float vig = 1.0 - smoothstep(0.42, 0.98, dist) * (0.30 + u_clash * 0.24);
    col *= vig;

    gl_FragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;

pub struct PostFxPipeline {
    pub rt: RenderTarget,
    pub material: Material,
    pub width: u32,
    pub height: u32,
}

impl PostFxPipeline {
    /// 1.5x Supersampled internal resolution (e.g. 1920x1140 -> 1280x760 CAS downsample!)
    fn ssaa_dims(w: u32, h: u32) -> (u32, u32) {
        let sw = ((w.max(320) * 3) / 2).min(2560);
        let sh = ((h.max(240) * 3) / 2).min(1440);
        (sw, sh)
    }

    pub fn new(w: u32, h: u32) -> Self {
        let (sw, sh) = Self::ssaa_dims(w, h);
        let rt = Self::create_rt(sw, sh);
        let material = load_material(
            ShaderSource::Glsl {
                vertex: POSTFX_VERT,
                fragment: POSTFX_FRAG,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("u_time", UniformType::Float1),
                    UniformDesc::new("u_impact", UniformType::Float1),
                    UniformDesc::new("u_clash", UniformType::Float1),
                    UniformDesc::new("u_resolution", UniformType::Float2),
                ],
                ..Default::default()
            },
        )
        .expect("Failed to compile Nocturne SR 5.0 PostFX GLSL shader");

        Self {
            rt,
            material,
            width: w.max(320),
            height: h.max(240),
        }
    }

    fn create_rt(sw: u32, sh: u32) -> RenderTarget {
        let rt = render_target_ex(
            sw,
            sh,
            RenderTargetParams {
                sample_count: 1,
                depth: true,
            },
        );
        rt.texture.set_filter(FilterMode::Linear);
        rt
    }

    pub fn ensure_size(&mut self, w: u32, h: u32) {
        let w = w.max(320);
        let h = h.max(240);
        if self.width != w || self.height != h {
            let (sw, sh) = Self::ssaa_dims(w, h);
            self.rt = Self::create_rt(sw, sh);
            self.width = w;
            self.height = h;
        }
    }

    pub fn draw_to_screen(&self, w: f32, h: f32, time: f32, impact: f32, clash: f32) {
        self.material.set_uniform("u_time", time);
        self.material.set_uniform("u_impact", impact);
        self.material.set_uniform("u_clash", clash);
        self.material.set_uniform("u_resolution", (w, h));

        gl_use_material(&self.material);
        draw_texture_ex(
            &self.rt.texture,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                flip_y: true,
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}
