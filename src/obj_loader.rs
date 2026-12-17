use std::collections::HashMap;
use macroquad::prelude::*;

use crate::custom_vessel::FinishPalette;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureKind {
    StoneObsidian,
    StoneSlate,
    StoneBone,
    LacquerCrimson,
    MetalBrushed,
    ClothWeave,
    FurPainted,
    IceCrystal,
    MagmaCrust,
    FeatherJade,
    SolidEmissive,
}

pub struct Ps2Textures {
    pub stone_obsidian: Texture2D,
    pub stone_slate: Texture2D,
    pub stone_bone: Texture2D,
    pub lacquer_crimson: Texture2D,
    pub metal_brushed: Texture2D,
    pub cloth_weave: Texture2D,
    pub fur_painted: Texture2D,
    pub ice_crystal: Texture2D,
    pub magma_crust: Texture2D,
    pub feather_jade: Texture2D,
}

fn load_nearest_png(bytes: &[u8]) -> Texture2D {
    let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    tex.set_filter(FilterMode::Nearest);
    tex
}

impl Ps2Textures {
    pub fn load_embedded() -> Self {
        Self {
            stone_obsidian: load_nearest_png(include_bytes!("../assets/textures/stone_obsidian.png")),
            stone_slate: load_nearest_png(include_bytes!("../assets/textures/stone_slate.png")),
            stone_bone: load_nearest_png(include_bytes!("../assets/textures/stone_bone.png")),
            lacquer_crimson: load_nearest_png(include_bytes!("../assets/textures/lacquer_crimson.png")),
            metal_brushed: load_nearest_png(include_bytes!("../assets/textures/metal_brushed.png")),
            cloth_weave: load_nearest_png(include_bytes!("../assets/textures/cloth_weave.png")),
            fur_painted: load_nearest_png(include_bytes!("../assets/textures/fur_painted.png")),
            ice_crystal: load_nearest_png(include_bytes!("../assets/textures/ice_crystal.png")),
            magma_crust: load_nearest_png(include_bytes!("../assets/textures/magma_crust.png")),
            feather_jade: load_nearest_png(include_bytes!("../assets/textures/feather_jade.png")),
        }
    }

    pub fn get(&self, kind: TextureKind) -> Option<Texture2D> {
        match kind {
            TextureKind::StoneObsidian => Some(self.stone_obsidian.weak_clone()),
            TextureKind::StoneSlate => Some(self.stone_slate.weak_clone()),
            TextureKind::StoneBone => Some(self.stone_bone.weak_clone()),
            TextureKind::LacquerCrimson => Some(self.lacquer_crimson.weak_clone()),
            TextureKind::MetalBrushed => Some(self.metal_brushed.weak_clone()),
            TextureKind::ClothWeave => Some(self.cloth_weave.weak_clone()),
            TextureKind::FurPainted => Some(self.fur_painted.weak_clone()),
            TextureKind::IceCrystal => Some(self.ice_crystal.weak_clone()),
            TextureKind::MagmaCrust => Some(self.magma_crust.weak_clone()),
            TextureKind::FeatherJade => Some(self.feather_jade.weak_clone()),
            TextureKind::SolidEmissive => None,
        }
    }
}

fn infer_texture_kind(mat_name: &str, model_hint: &str) -> TextureKind {
    let m = mat_name.to_ascii_lowercase();
    if m.contains("eye") || m.contains("ember") {
        return TextureKind::SolidEmissive;
    }
    if model_hint == "arena" || model_hint == "colosseum" {
        if m.contains("slatetile") || m.contains("slatestone") {
            return TextureKind::StoneSlate;
        }
        if m.contains("bone") {
            return TextureKind::StoneBone;
        }
        if m.contains("crimson") {
            return TextureKind::LacquerCrimson;
        }
        if m.contains("brass") {
            return TextureKind::MetalBrushed;
        }
        return TextureKind::StoneObsidian;
    }

    // Modular Vessel Forge materials: use neutral grayscale textures so Finish palettes recolor cleanly!
    if m.contains("vesselprimary") || m.contains("vesselaccent") {
        if model_hint == "part_back_eclipse_cloak" {
            return TextureKind::ClothWeave;
        }
        return TextureKind::MetalBrushed;
    }
    if m.contains("vesselsecondary") {
        if model_hint == "frame_acolyte" {
            return TextureKind::ClothWeave;
        }
        return TextureKind::StoneSlate;
    }
    if m.contains("earthstone") {
        return TextureKind::StoneBone;
    }

    // Fighter material-to-PS2-texture mapping
    if m.contains("magma")
        || ((model_hint == "ash_slime" || model_hint == "cinder_titan" || model_hint == "magmarok")
            && (m.contains("obsidian") || m.contains("charcoal")))
    {
        return TextureKind::MagmaCrust;
    }
    if m.contains("glacier") || m.contains("frost") || m.contains("teal") {
        return TextureKind::IceCrystal;
    }
    if m.contains("jade") || m.contains("sage") || m.contains("moss") {
        return TextureKind::FeatherJade;
    }
    if m.contains("steel") || m.contains("gunmetal") || m.contains("brass") || m.contains("amber") {
        return TextureKind::MetalBrushed;
    }
    if m.contains("crimsondark")
        || model_hint == "abyss_acolyte"
        || model_hint == "voltgeist"
        || model_hint == "umbrax"
    {
        return TextureKind::ClothWeave;
    }
    if model_hint == "pyrokit" || model_hint == "aqualynx" || model_hint == "mossfang" {
        return TextureKind::FurPainted;
    }
    if m.contains("crimson") {
        return TextureKind::LacquerCrimson;
    }
    if m.contains("bone") {
        return TextureKind::StoneBone;
    }
    TextureKind::MetalBrushed
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialSlot {
    Fixed,
    VesselPrimary,
    VesselSecondary,
    VesselAccent,
}

fn infer_material_slot(mat_name: &str) -> MaterialSlot {
    let m = mat_name.to_ascii_lowercase();
    if m.contains("vesselprimary") {
        MaterialSlot::VesselPrimary
    } else if m.contains("vesselsecondary") {
        MaterialSlot::VesselSecondary
    } else if m.contains("vesselaccent") {
        MaterialSlot::VesselAccent
    } else {
        MaterialSlot::Fixed
    }
}

#[derive(Debug, Clone, Copy)]
struct MtlData {
    kd: Vec3,
    ke: Vec3,
    tex: TextureKind,
    slot: MaterialSlot,
}

#[derive(Debug, Clone, Copy)]
pub struct ObjTri {
    pub p: [Vec3; 3],
    pub n: [Vec3; 3],
    pub uv: [Vec2; 3],
    pub kd: Vec3,
    pub ke: Vec3,
    pub slot: MaterialSlot,
}

#[derive(Debug, Clone)]
pub struct ObjModel {
    pub groups: Vec<(TextureKind, Vec<ObjTri>)>,
}

pub struct LightingParams {
    pub key_dir: Vec3,
    pub key_color: Vec3,
    pub rim_dir: Vec3,
    pub rim_color: Vec3,
    pub ambient_sky: Vec3,
    pub ambient_ground: Vec3,
    pub fog_color: Vec3,
    pub fog_start: f32,
    pub fog_end: f32,
    pub cam_pos: Vec3,
    pub braziers: [Vec3; 4],
}

impl LightingParams {
    pub fn shrine_default(cam_pos: Vec3) -> Self {
        Self {
            key_dir: vec3(0.48, 0.78, 0.44).normalize(),
            key_color: vec3(1.38, 1.24, 1.08),
            rim_dir: vec3(-0.58, 0.42, -0.70).normalize(),
            rim_color: vec3(0.66, 0.82, 1.06),
            ambient_sky: vec3(0.42, 0.45, 0.52),
            ambient_ground: vec3(0.18, 0.19, 0.24),
            fog_color: vec3(0.080, 0.090, 0.120),
            fog_start: 14.0,
            fog_end: 38.0,
            cam_pos,
            braziers: [
                vec3(-5.2, 1.75, -2.2),
                vec3(7.6, 1.75, -2.2),
                vec3(-1.4, 2.35, -4.7),
                vec3(5.8, 2.35, -4.7),
            ],
        }
    }

    pub fn colosseum_default(cam_pos: Vec3) -> Self {
        Self {
            key_dir: vec3(0.42, 0.82, 0.38).normalize(),
            key_color: vec3(1.42, 1.28, 1.12),
            rim_dir: vec3(-0.52, 0.46, -0.72).normalize(),
            rim_color: vec3(0.72, 0.86, 1.08),
            ambient_sky: vec3(0.44, 0.47, 0.54),
            ambient_ground: vec3(0.20, 0.20, 0.24),
            fog_color: vec3(0.075, 0.085, 0.115),
            fog_start: 18.0,
            fog_end: 46.0,
            cam_pos,
            braziers: [
                vec3(7.84, 2.35, -6.13),
                vec3(-7.84, 2.35, -6.13),
                vec3(9.23, 2.35, 3.73),
                vec3(-9.23, 2.35, 3.73),
            ],
        }
    }
}

fn parse_mtl(mtl_src: &str, model_hint: &str) -> HashMap<String, MtlData> {
    let mut map = HashMap::new();
    let mut current: Option<String> = None;

    for line in mtl_src.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else { continue };
        match tag {
            "newmtl" => {
                if let Some(name) = parts.next() {
                    current = Some(name.to_string());
                    map.insert(
                        name.to_string(),
                        MtlData {
                            kd: vec3(0.7, 0.7, 0.7),
                            ke: Vec3::ZERO,
                            tex: infer_texture_kind(name, model_hint),
                            slot: infer_material_slot(name),
                        },
                    );
                }
            }
            "Kd" => {
                if let Some(ref name) = current {
                    let r: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.7);
                    let g: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.7);
                    let b: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.7);
                    if let Some(m) = map.get_mut(name) {
                        m.kd = vec3(r, g, b);
                    }
                }
            }
            "Ke" => {
                if let Some(ref name) = current {
                    let r: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let g: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let b: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    if let Some(m) = map.get_mut(name) {
                        m.ke = vec3(r, g, b);
                    }
                }
            }
            _ => {}
        }
    }
    map
}

fn parse_face_vert(token: &str) -> (usize, Option<usize>) {
    let mut segs = token.split('/');
    let v_idx = segs
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1)
        .saturating_sub(1);
    let _vt = segs.next();
    let vn_idx = segs
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .map(|i| i.saturating_sub(1));
    (v_idx, vn_idx)
}

/// Computes seamless box-projected UVs mapped safely into [0.01..0.99] of our
/// 2x2-tiled 256x256 PS2 textures so zero triangles bleed or stretch!
fn compute_triplanar_uvs(p: [Vec3; 3], face_n: Vec3, uv_scale: f32) -> [Vec2; 3] {
    let ax = face_n.x.abs();
    let ay = face_n.y.abs();
    let az = face_n.z.abs();

    let mut raw = [Vec2::ZERO; 3];
    for k in 0..3 {
        let (u, v) = if ay >= ax && ay >= az {
            (p[k].x * uv_scale, p[k].z * uv_scale)
        } else if ax >= az {
            (p[k].z * uv_scale, p[k].y * uv_scale)
        } else {
            (p[k].x * uv_scale, p[k].y * uv_scale)
        };
        raw[k] = vec2(u, v);
    }

    let min_u = raw[0].x.min(raw[1].x).min(raw[2].x);
    let min_v = raw[0].y.min(raw[1].y).min(raw[2].y);
    let max_u = raw[0].x.max(raw[1].x).max(raw[2].x);
    let max_v = raw[0].y.max(raw[1].y).max(raw[2].y);

    // Shift into [0..1] (with clean scale compression only if a single giant abyss quad > 1.0)
    let span_u = (max_u - min_u).max(1.0);
    let span_v = (max_v - min_v).max(1.0);
    let base_u = min_u.floor();
    let base_v = min_v.floor();

    let mut out = [Vec2::ZERO; 3];
    for k in 0..3 {
        let u = if span_u > 1.0 {
            (raw[k].x - min_u) / span_u
        } else {
            (raw[k].x - base_u) * 0.5
        };
        let v = if span_v > 1.0 {
            (raw[k].y - min_v) / span_v
        } else {
            (raw[k].y - base_v) * 0.5
        };
        out[k] = vec2(u.clamp(0.005, 0.995), v.clamp(0.005, 0.995));
    }
    out
}

impl ObjModel {
    pub fn from_obj_mtl(obj_src: &str, mtl_src: &str, model_hint: &str) -> Self {
        let mtls = parse_mtl(mtl_src, model_hint);
        let mut verts: Vec<Vec3> = Vec::new();
        let mut norms: Vec<Vec3> = Vec::new();
        let mut grouped: HashMap<TextureKind, Vec<ObjTri>> = HashMap::new();
        let mut cur_mat = MtlData {
            kd: vec3(0.6, 0.6, 0.65),
            ke: Vec3::ZERO,
            tex: TextureKind::StoneObsidian,
            slot: MaterialSlot::Fixed,
        };

        let uv_scale = if model_hint == "arena" || model_hint == "colosseum" {
            0.38
        } else {
            0.85
        };

        for line in obj_src.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split_whitespace();
            let Some(tag) = parts.next() else { continue };
            match tag {
                "v" => {
                    let x: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let y: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let z: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    verts.push(vec3(x, y, z));
                }
                "vn" => {
                    let x: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    let y: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1.0);
                    let z: f32 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                    norms.push(vec3(x, y, z).normalize_or_zero());
                }
                "usemtl" => {
                    if let Some(name) = parts.next() {
                        if let Some(&m) = mtls.get(name) {
                            cur_mat = m;
                        }
                    }
                }
                "f" => {
                    let face: Vec<(usize, Option<usize>)> = parts.map(parse_face_vert).collect();
                    if face.len() < 3 {
                        continue;
                    }
                    for i in 1..(face.len() - 1) {
                        let (i0, n0) = face[0];
                        let (i1, n1) = face[i];
                        let (i2, n2) = face[i + 1];
                        if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
                            continue;
                        }
                        let p0 = verts[i0];
                        let p1 = verts[i1];
                        let p2 = verts[i2];
                        let face_n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
                        let rn0 = n0.and_then(|k| norms.get(k).copied()).unwrap_or(face_n);
                        let rn1 = n1.and_then(|k| norms.get(k).copied()).unwrap_or(face_n);
                        let rn2 = n2.and_then(|k| norms.get(k).copied()).unwrap_or(face_n);
                        let uv = compute_triplanar_uvs([p0, p1, p2], face_n, uv_scale);
                        grouped.entry(cur_mat.tex).or_default().push(ObjTri {
                            p: [p0, p1, p2],
                            n: [rn0, rn1, rn2],
                            uv,
                            kd: cur_mat.kd,
                            ke: cur_mat.ke,
                            slot: cur_mat.slot,
                        });
                    }
                }
                _ => {}
            }
        }

        let groups = grouped.into_iter().collect();
        Self { groups }
    }

    pub fn draw_lit_textured(
        &self,
        textures: &Ps2Textures,
        transform: Mat4,
        light: &LightingParams,
        flash_amount: f32,
        dim_factor: f32,
        ally_rim_tint: Option<Vec3>,
        use_braziers: bool,
    ) {
        self.draw_lit_textured_with_finish(
            textures,
            transform,
            light,
            flash_amount,
            dim_factor,
            ally_rim_tint,
            use_braziers,
            None,
        );
    }

    pub fn draw_lit_textured_with_finish(
        &self,
        textures: &Ps2Textures,
        transform: Mat4,
        light: &LightingParams,
        flash_amount: f32,
        dim_factor: f32,
        ally_rim_tint: Option<Vec3>,
        use_braziers: bool,
        finish_override: Option<FinishPalette>,
    ) {
        const MAX_TRIS_PER_CHUNK: usize = 1200;
        let normal_mat = Mat3::from_mat4(transform);

        for (tex_kind, tris) in &self.groups {
            let texture = textures.get(*tex_kind);
            // Per-material surface response: metallic armor/blades/crystals gleam sharper than cloth/fur!
            let (spec_power, spec_strength, fresnel_strength) = match tex_kind {
                TextureKind::MetalBrushed => (28.0_f32, 0.72_f32, 0.55_f32),
                TextureKind::LacquerCrimson => (22.0, 0.52, 0.45),
                TextureKind::IceCrystal => (36.0, 0.85, 0.70),
                TextureKind::StoneBone => (14.0, 0.22, 0.32),
                TextureKind::StoneSlate | TextureKind::StoneObsidian => (16.0, 0.24, 0.22),
                TextureKind::MagmaCrust => (18.0, 0.30, 0.40),
                TextureKind::FeatherJade => (14.0, 0.28, 0.42),
                TextureKind::ClothWeave | TextureKind::FurPainted => (8.0, 0.14, 0.38),
                TextureKind::SolidEmissive => (8.0, 0.0, 0.0),
            };

            for chunk in tris.chunks(MAX_TRIS_PER_CHUNK) {
                let mut vertices = Vec::with_capacity(chunk.len() * 3);
                let mut indices = Vec::with_capacity(chunk.len() * 3);

                for tri in chunk {
                    let base_idx = vertices.len() as u16;
                    let tri_kd = match (finish_override, tri.slot) {
                        // VesselPrimary = armor plate/cape color (finish.secondary);
                        // VesselSecondary = chassis body/limbs (finish.primary);
                        // VesselAccent = trim/crest (finish.accent)
                        (Some(pal), MaterialSlot::VesselPrimary) => Vec3::from_array(pal.secondary),
                        (Some(pal), MaterialSlot::VesselSecondary) => Vec3::from_array(pal.primary),
                        (Some(pal), MaterialSlot::VesselAccent) => Vec3::from_array(pal.accent),
                        _ => tri.kd,
                    };
                    for k in 0..3 {
                        let wp = transform.transform_point3(tri.p[k]);
                        let wn = (normal_mat * tri.n[k]).normalize_or_zero();
                        let view_dir = (light.cam_pos - wp).normalize_or_zero();

                        // 1. Rich hemisphere ambient + warm ground bounce
                        let hemi = wn.y * 0.5 + 0.5;
                        let ambient = light.ambient_ground.lerp(light.ambient_sky, hemi);

                        // 2. Stylized PS2 Remaster Key Light (smooth wrap + crisp cel highlight step)
                        let ndl = wn.dot(light.key_dir).max(0.0);
                        let ps2_key = ndl * 0.80
                            + if ndl > 0.52 {
                                0.24
                            } else if ndl > 0.16 {
                                0.09
                            } else {
                                0.0
                            };
                        let key = light.key_color * ps2_key;

                        // 3. True View-Dependent Blinn-Phong Metallic Specular Glint!
                        let half_v = (light.key_dir + view_dir).normalize_or_zero();
                        let ndh = wn.dot(half_v).max(0.0);
                        let spec_val = ndh.powf(spec_power) * spec_strength;
                        let spec_col = light.key_color * vec3(1.05, 1.0, 0.94) * spec_val;

                        // 4. Directional Rim + Camera-Angle Fresnel Silhouette Glow (Persona 5 / SMT V pop!)
                        let ndr = wn.dot(light.rim_dir).max(0.0);
                        let ndv = wn.dot(view_dir).clamp(0.0, 1.0);
                        let fresnel = (1.0 - ndv).powf(2.6) * fresnel_strength;
                        let rim_col = ally_rim_tint.unwrap_or(light.rim_color);
                        let rim = rim_col * (ndr * ndr * 0.88 + fresnel * 0.72);

                        // 5. Dynamic Point-Light Shrine/Colosseum Braziers (diffuse + metallic glint)
                        let mut fire = Vec3::ZERO;
                        if use_braziers {
                            for &bp in &light.braziers {
                                let to_b = bp - wp;
                                let dist2 = to_b.length_squared().max(0.4);
                                if dist2 < 28.0 {
                                    let b_dir = to_b.normalize_or_zero();
                                    let ndb = wn.dot(b_dir).max(0.0);
                                    let atten = 1.0 / (1.0 + dist2 * 0.22);
                                    let bh = (b_dir + view_dir).normalize_or_zero();
                                    let b_spec = wn.dot(bh).max(0.0).powf(16.0) * spec_strength * 0.45;
                                    fire += vec3(1.0, 0.48, 0.15) * ((ndb + b_spec) * atten * 0.95);
                                }
                            }
                        }

                        // 6. Height Ambient Occlusion + Crevice Contrast + Emissive Glow
                        let height_ao = ((wp.y + 3.4) / 3.4).clamp(0.56, 1.0);
                        let mut col = (tri_kd * (ambient + key + fire) + spec_col + rim * (tri_kd * 0.45 + vec3(0.55, 0.55, 0.55)))
                            * height_ao
                            * dim_factor;
                        col += tri.ke * 0.96;

                        if flash_amount > 0.0 {
                            col = col.lerp(vec3(0.98, 0.96, 0.92), flash_amount.clamp(0.0, 1.0));
                        }

                        let dist = (wp - light.cam_pos).length();
                        let fog_t = ((dist - light.fog_start) / (light.fog_end - light.fog_start))
                            .clamp(0.0, 0.68);
                        let fog_smooth = fog_t * fog_t * (3.0 - 2.0 * fog_t);
                        col = col.lerp(light.fog_color, fog_smooth);

                        vertices.push(Vertex {
                            position: wp,
                            uv: tri.uv[k],
                            color: [
                                (col.x.clamp(0.0, 1.0) * 255.0) as u8,
                                (col.y.clamp(0.0, 1.0) * 255.0) as u8,
                                (col.z.clamp(0.0, 1.0) * 255.0) as u8,
                                255,
                            ],
                            normal: wn.extend(0.0),
                        });
                    }
                    indices.push(base_idx);
                    indices.push(base_idx + 1);
                    indices.push(base_idx + 2);
                }

                let mesh = Mesh {
                    vertices,
                    indices,
                    texture: texture.as_ref().map(|t| t.weak_clone()),
                };
                draw_mesh(&mesh);
            }
        }
    }
}
