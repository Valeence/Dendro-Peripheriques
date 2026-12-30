//! Maillages et vignettes issus des scènes Blender de Dendro.
//! Le rendu interactif reste local et ne requiert ni Blender ni réseau.
use crate::{
    canvas::{Canvas, Ink},
    peripherals::studio::{Camera, Device, Studio, View, HERO},
};
use std::cell::{OnceCell, RefCell};
use tiny_skia::Pixmap;

type V = [f32; 3];
const WHEEL: [i32; 2] = [526, 418];
const TOP_VIEW: [i32; 2] = [242, 304];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Wheel,
    Detail,
    Workshop,
}
impl Stage {
    fn dimensions(self) -> [i32; 2] {
        match self {
            Self::Wheel => WHEEL,
            Self::Detail => [HERO[2], HERO[3]],
            Self::Workshop => TOP_VIEW,
        }
    }
    fn background(self) -> Ink {
        match self {
            Self::Detail | Self::Wheel => crate::canvas::BG,
            Self::Workshop => super::studio::PANEL,
        }
    }
}

#[derive(Clone, Copy)]
enum Finish {
    Polymer,
    Brushed,
    Knit,
    Glass,
    Gap,
    Print,
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, k: f32) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn mix(a: V, b: V, t: f32) -> V {
    add(a, mul(sub(b, a), t))
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn color(ink: Ink) -> V {
    [
        (ink >> 16 & 255) as f32,
        (ink >> 8 & 255) as f32,
        (ink & 255) as f32,
    ]
}
#[derive(Clone, Copy)]
struct Vertex {
    p: V,
    n: V,
    rgb: V,
    finish: Finish,
    part: u8,
    ao: f32,
}
struct Mesh {
    vertices: Vec<Vertex>,
    faces: Vec<[u32; 3]>,
}
impl Mesh {
    // Ces données sont intégrées à la compilation. Le même maillage sert au
    // rendu et au choix du bouton sous la souris, y compris pendant la rotation.
    fn blender(device: Device) -> Self {
        let data: &[u8] = match device {
            Device::Mouse => include_bytes!("mouse.mesh"),
            Device::Headset => include_bytes!("astro.mesh"),
        };
        let number = |b: &[u8], i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        assert_eq!(&data[..4], b"D3G1");
        let (nv, nt) = (number(data, 4) as usize, number(data, 8) as usize);
        assert_eq!(data.len(), 12 + 16 * nv + 12 * nt);
        let (points, indices) = data[12..].split_at(16 * nv);
        let vertices = points
            .chunks_exact(16)
            .map(|p| {
                let coord = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]) as f32 / 128.;
                let normal = |i: usize| p[i] as i8 as f32 / 127.;
                let finish = match p[10] {
                    1 => Finish::Brushed,
                    2 => Finish::Knit,
                    3 => Finish::Glass,
                    4 => Finish::Gap,
                    5 => Finish::Print,
                    _ => Finish::Polymer,
                };
                Vertex {
                    p: [coord(0), coord(2), coord(4)],
                    n: [normal(6), normal(7), normal(8)],
                    rgb: [p[11] as f32, p[12] as f32, p[13] as f32],
                    finish,
                    part: p[9],
                    ao: p[14] as f32 / 255.,
                }
            })
            .collect();
        let faces = indices
            .chunks_exact(12)
            .map(|p| [number(p, 0), number(p, 4), number(p, 8)])
            .collect();
        Self { vertices, faces }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct Key {
    device: Device,
    camera: Camera,
    highlight: u8,
    level: u8,
    fast: bool,
    stage: Stage,
}
#[derive(Clone, Copy)]
struct Point {
    p: V,
    col: V,
}
impl Point {
    fn mix(self, b: Self, t: f32) -> Self {
        Self {
            p: mix(self.p, b.p, t),
            col: mix(self.col, b.col, t),
        }
    }
}
struct Raster {
    buf: Pixmap,
    depth: Vec<f32>,
    parts: Vec<u8>,
    size: [i32; 2],
}
impl Raster {
    fn new(key: Key, [w, h]: [i32; 2]) -> Self {
        let mut buf = Pixmap::new(w as u32, h as u32).unwrap();
        let base = color(key.stage.background());
        buf.fill(tiny_skia::Color::from_rgba8(
            base[0] as u8,
            base[1] as u8,
            base[2] as u8,
            255,
        ));
        Self {
            buf,
            depth: vec![f32::NEG_INFINITY; (w * h) as usize],
            parts: vec![0; (w * h) as usize],
            size: [w, h],
        }
    }
    fn triangle(&mut self, mut a: Point, mut b: Point, mut c: Point, part: u8) {
        if b.p[1] < a.p[1] {
            std::mem::swap(&mut a, &mut b);
        }
        if c.p[1] < a.p[1] {
            std::mem::swap(&mut a, &mut c);
        }
        if c.p[1] < b.p[1] {
            std::mem::swap(&mut b, &mut c);
        }
        let [w, h] = self.size;
        let top = (a.p[1].ceil() as i32).max(0);
        let bottom = (c.p[1].ceil() as i32).min(h);
        if bottom <= top {
            return;
        }
        let pixels = self.buf.data_mut().as_chunks_mut::<4>().0;
        for y in top..bottom {
            let t = y as f32;
            let (u, v) = if t < b.p[1] { (a, b) } else { (b, c) };
            let mut l = a.mix(c, (t - a.p[1]) / (c.p[1] - a.p[1]));
            let mut r = u.mix(v, (t - u.p[1]) / (v.p[1] - u.p[1]));
            if l.p[0] > r.p[0] {
                std::mem::swap(&mut l, &mut r)
            }
            let first = (l.p[0].ceil() as i32).max(0);
            let end = (r.p[0].ceil() as i32).min(w);
            if first >= end {
                continue;
            }
            let step = (r.p[0] - l.p[0]).recip();
            for x in first..end {
                let p = l.mix(r, (x as f32 - l.p[0]) * step);
                let i = (y * w + x) as usize;
                if p.p[2] > self.depth[i] {
                    self.depth[i] = p.p[2];
                    self.parts[i] = part;
                    pixels[i] = [p.col[0] as u8, p.col[1] as u8, p.col[2] as u8, 255];
                }
            }
        }
    } // Le grain reste attaché à l'image au repos. Il n'y a pas d'animation
      // périodique ni de post-traitement pendant la rotation.
    fn finish(&mut self, scale: f32, highlight: u8) {
        let [w, _] = self.size;
        let pixels = self.buf.data_mut().as_chunks_mut::<4>().0;
        let stride = w as usize;
        let threshold = 3.0 / scale;
        let reach = 18.0 / scale;
        for (i, p) in pixels.iter_mut().enumerate() {
            let z = self.depth[i];
            if !z.is_finite() {
                continue;
            }
            // Contour HITS dans le tampon de visibilité : il suit la forme
            // des boutons et ne déborde pas sur la molette ou la coque.
            let part = self.parts[i];
            if matches!(part, 1 | 2)
                && (part == highlight || highlight == 11)
                && i >= 2 * stride
                && i + 2 * stride < self.parts.len()
                && (2..stride - 2).contains(&(i % stride))
                && [i - 2, i + 2, i - 2 * stride, i + 2 * stride]
                    .iter()
                    .any(|j| self.parts[*j] != part)
            {
                *p = [0, 161, 255, 255];
                continue;
            }
            let mut ao = 0.;
            if i >= 6 * stride
                && i + 6 * stride < self.depth.len()
                && (6..stride - 6).contains(&(i % stride))
            {
                for j in [
                    i - 3,
                    i + 3,
                    i - 3 * stride,
                    i + 3 * stride,
                    i - 6 * stride - 6,
                    i - 6 * stride + 6,
                    i + 6 * stride - 6,
                    i + 6 * stride + 6,
                ] {
                    let dist = self.depth[j] - z;
                    if dist > threshold {
                        ao += ((dist - threshold) / reach).min(1.0);
                    }
                }
            }
            let n = (i as u32).wrapping_mul(0x9e3779b9);
            let n = (n ^ (n >> 16)).wrapping_mul(0x27d4eb2d);
            let grain = ((n >> 24) as f32 - 127.5) * 0.043;
            for c in &mut p[..3] {
                *c = (*c as f32 * (1. - ao * 0.076) + grain + 0.5) as u8;
            }
        }
    }
}
// Éclairage de studio dans le repère de la caméra. Deux grandes sources
// réfléchies, un liseré froid et une source plus étroite sur les glissières.
fn shade(v: &Vertex, n: V, key: Key) -> V {
    if v.part == 10 {
        return mul(v.rgb, 0.10 + 0.009 * key.level as f32);
    }
    let lit = dot(n, [-0.52, 0.76, 0.39]).max(0.);
    let fill = dot(n, [0.81, 0.48, 0.33]).max(0.);
    let side = (1. - n[2]).clamp(0., 1.);
    let rim = side.powi(3) * (0.65 + 0.35 * n[1]);
    let soft = dot(n, [-0.401, 0.523, 0.752]).clamp(0., 1.).powi(10);
    let strip = dot(n, [0.76, 0.28, 0.586]).clamp(0., 1.).powi(32);
    let mut col = match v.finish {
        Finish::Gap => mul(v.rgb, 0.60 + lit * 0.38),
        Finish::Print => mul(v.rgb, 0.76 + lit * 0.23),
        Finish::Knit => add(
            mul(v.rgb, 0.53 + lit * 0.5 + fill * 0.25),
            mul([32., 34., 40.], rim * 0.78 + soft * 0.2),
        ),
        Finish::Brushed => {
            let shine = (0.5 + 0.5 * (n[0] * 12.0 + 1.6).cos()).powi(4);
            let light = 0.28 + 0.68 * lit + 0.24 * fill + shine * 0.92 + 0.28 * rim;
            mul(v.rgb, light)
        }
        Finish::Glass => add(
            mul(v.rgb, 0.55 + 0.6 * lit),
            mul(
                [120., 130., 149.],
                rim * 0.34 + soft.powi(6) * 0.57 + strip.powi(3) * 0.64,
            ),
        ),
        Finish::Polymer => {
            let diffuse = 0.39 + lit * 0.48 + fill * 0.24;
            let low = dot(n, [0.3, -0.89, 0.34]).clamp(0., 1.).powi(8);
            let highlight = soft * 0.39 + strip * 0.33 + rim * 0.54 + low * 0.17;
            add(mul(v.rgb, diffuse), mul([104., 109., 121.], highlight))
        }
    };
    col = mul(col, v.ao);
    if v.part != 0 && (v.part == key.highlight || key.highlight == 11 && matches!(v.part, 1 | 2)) {
        col = add(mul(col, 0.65), [0., 55., 96.]);
    }
    col
}
fn render(mesh: &Mesh, key: Key) -> (Pixmap, Vec<u8>) {
    let [w, h] = key
        .stage
        .dimensions()
        .map(|n| if key.fast { n } else { n * 2 });
    let (a, b) = (key.camera.yaw as f32).to_radians().sin_cos();
    let (s, c) = (key.camera.pitch as f32).to_radians().sin_cos();
    let eye = [a * c, s, b * c];
    let right = [b, 0., -a];
    let up = [-a * s, c, -b * s];
    let mouse = key.device == Device::Mouse;

    let distance = if mouse { 510. } else { 820. };
    let center = if mouse { [0., 18., 0.] } else { [0., -4., 0.] };
    let screen = |p: V| [dot(p, right), dot(p, up), dot(p, eye)];
    let (mut left, mut right_edge, mut bottom, mut top) = (
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
    );
    let mut points: Vec<_> = mesh
        .vertices
        .iter()
        .map(|v| {
            let p = screen(sub(v.p, center));
            let k = distance / (distance - p[2]);
            let x = p[0] * k;
            let y = p[1] * k;
            left = left.min(x);
            right_edge = right_edge.max(x);
            top = top.max(y);
            bottom = bottom.min(y);
            let mut n = screen(v.n);
            if n[2] < 0. {
                n = mul(n, -1.);
            }
            Point {
                // Le Z projeté reste affine à l'écran. Les décors très proches
                // de la coque ne passent pas sous les grands triangles.
                p: [x, y, p[2] * k],
                col: shade(v, n, key),
            }
        })
        .collect();
    // À 100 %, conserver les extrémités dans le cadre sous tous les angles.
    // Le zoom choisi par l'utilisateur s'applique ensuite à ce cadrage.
    let scale = (h as f32 / if mouse { 116. } else { 258. })
        .min(h as f32 * 0.91 / (top - bottom))
        .min(w as f32 * 0.94 / (right_edge - left))
        * key.camera.zoom as f32
        * 0.01;
    let dx = w as f32 * 0.5 - (left + right_edge) * 0.5 * scale;
    let dy = if key.stage == Stage::Wheel {
        h as f32 * 0.042 + top * scale
    } else {
        h as f32 * 0.49 + (top + bottom) * 0.5 * scale
    };
    for v in &mut points {
        v.p[0] = dx + v.p[0] * scale;
        v.p[1] = dy - v.p[1] * scale;
    }
    let mut scene = Raster::new(key, [w, h]);
    for &face in &mesh.faces {
        let [a, b, c] = face.map(|i| i as usize);
        scene.triangle(points[a], points[b], points[c], mesh.vertices[a].part);
    }
    if !key.fast {
        scene.finish(scale, key.highlight);
    }
    (scene.buf, scene.parts)
}
struct Cache {
    // La galerie seule ne doit pas décompresser les deux maillages en mémoire.
    mesh: OnceCell<Mesh>,
    cover: Option<Pixmap>,
    top: Option<Pixmap>,
    wheel: Option<Pixmap>,
    view: Option<(Key, Pixmap, Vec<u8>)>,
}
impl Cache {
    fn new() -> Self {
        Self {
            mesh: OnceCell::new(),
            cover: None,
            top: None,
            wheel: None,
            view: None,
        }
    }
    fn image(&mut self, key: Key) -> &Pixmap {
        if self.view.as_ref().is_none_or(|(last, _, _)| *last != key) {
            let mesh = self.mesh.get_or_init(|| Mesh::blender(key.device));
            let (img, parts) = render(mesh, key);
            self.view = Some((key, img, parts));
        }
        &self.view.as_ref().unwrap().1
    }
}
thread_local! {static CACHE:RefCell<[Option<Cache>;2]>=const{RefCell::new([None,None])};}
fn cached<T>(device: Device, f: impl FnOnce(&mut Cache) -> T) -> T {
    CACHE.with_borrow_mut(|slots| {
        let i = usize::from(device == Device::Headset);
        f(slots[i].get_or_insert_with(Cache::new))
    })
}
pub(super) fn showcase(c: &mut Canvas, device: Device, area: [i32; 4]) {
    cached(device, |cache| {
        // Les deux rendus Cycles partagent la transparence de la carte.
        let img = cache.cover.get_or_insert_with(|| {
            let bytes: &[u8] = match device {
                Device::Mouse => include_bytes!("mouse.png"),
                Device::Headset => include_bytes!("astro.png"),
            };
            Pixmap::decode_png(bytes).expect("vignette Blender intégrée")
        });
        c.model(area, img);
    })
}
pub(super) fn scroll_wheel(c: &mut Canvas) {
    cached(Device::Mouse, |cache| {
        let img = cache.wheel.get_or_insert_with(|| {
            render(
                cache.mesh.get_or_init(|| Mesh::blender(Device::Mouse)),
                Key {
                    device: Device::Mouse,
                    camera: Camera {
                        yaw: 0,
                        pitch: 90,
                        zoom: 225,
                    },
                    highlight: 0,
                    level: 0,
                    fast: false,
                    stage: Stage::Wheel,
                },
            )
            .0
        });
        c.model([463, 243, WHEEL[0], WHEEL[1]], img);
    });
}
pub(super) fn workshop(c: &mut Canvas) {
    cached(Device::Mouse, |cache| {
        let img = cache.top.get_or_insert_with(|| {
            render(
                cache.mesh.get_or_init(|| Mesh::blender(Device::Mouse)),
                Key {
                    device: Device::Mouse,
                    camera: Camera {
                        yaw: 0,
                        pitch: 90,
                        zoom: 100,
                    },
                    highlight: 0,
                    level: 0,
                    fast: false,
                    stage: Stage::Workshop,
                },
            )
            .0
        });
        c.model([125, 262, TOP_VIEW[0], TOP_VIEW[1]], img);
    })
}
pub(super) fn draw(c: &mut Canvas, s: &Studio, d: Device, focus: Option<u8>) {
    with_model(s, d, false, |img| c.model(HERO, img));
    let Some(id) = focus else {
        return;
    };
    // Le masque de sélection provient du tampon de visibilité déjà calculé.
    // On ne redessine aucune face et la vue en cache reste intacte.
    cached(d, |cache| {
        let Some((_, img, parts)) = &cache.view else {
            return;
        };
        let Some(mut mask) = Pixmap::new(HERO[2] as u32, HERO[3] as u32) else {
            return;
        };
        let stride = img.width() as usize;
        for (i, pixel) in mask
            .data_mut()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            let width = HERO[2] as usize;
            let x = (i % width) * 2 + 1;
            let y = (i / width) * 2 + 1;
            let idx = y * stride + x;
            if parts[idx] != id {
                continue;
            }
            let edge = x < 2
                || x + 2 >= stride
                || y < 2
                || y + 2 >= img.height() as usize
                || [idx - 2, idx + 2, idx - stride * 2, idx + stride * 2]
                    .iter()
                    .any(|&j| parts[j] != id);
            *pixel = if edge {
                [0, 144, 230, 230]
            } else {
                [0, 26, 44, 44]
            };
        }
        c.model(HERO, &mask);
    });
}
pub(super) fn pick(s: &Studio, x: i32, y: i32) -> Option<u8> {
    if !s.model_visible() || s.hub.popup.is_some() || !crate::canvas::contains(HERO, x, y) {
        return None;
    }
    CACHE.with_borrow(|slots| {
        let slot = &slots[usize::from(s.view.device()? == Device::Headset)];
        let (key, img, parts) = slot.as_ref()?.view.as_ref()?;
        if key.camera != s.camera() || Some(key.device) != s.view.device() {
            return None;
        }
        let u = (x - HERO[0]) * img.width() as i32 / HERO[2];
        let v = (y - HERO[1]) * img.height() as i32 / HERO[3];
        parts
            .get(v as usize * img.width() as usize + u as usize)
            .copied()
            .filter(|v| *v != 0)
    })
}
pub(super) fn clear() {
    CACHE.with_borrow_mut(|cache| *cache = [None, None]);
}
pub(super) fn with_model<T>(
    s: &Studio,
    d: Device,
    fast: bool,
    use_image: impl FnOnce(&Pixmap) -> T,
) -> T {
    let highlight = match s.view {
        _ if s.hub.display == crate::peripherals::studio::Display::Inspect => 0,
        View::Clicks if s.sync => 11,
        View::Clicks => 1 + s.side as u8,
        View::Buttons => s.mapping.map_or(0, |i| i as u8 + 1),
        View::Microphone => 6,
        _ => 0,
    };
    let key = Key {
        device: d,
        camera: s.camera(),
        highlight,
        level: if d == Device::Mouse {
            0
        } else {
            s.ht.light.unwrap_or(35)
        },
        fast,
        stage: Stage::Detail,
    };
    cached(d, |cache| use_image(cache.image(key)))
}
#[cfg(test)]
mod tests;
