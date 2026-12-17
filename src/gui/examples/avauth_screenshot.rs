//! Renders the real review window with help open, headless and without a GPU.
//! cargo run -p rv-avauth-gui --example avauth_screenshot -- help-fr.png fr

use eframe::{egui, icon_data::IconDataExt};
use egui::epaint::{ClippedPrimitive, Color32, ImageData, Primitive, TextureId};
use rv_avauth_gui::app::AvAuthApp;
use std::collections::HashMap;
use std::path::PathBuf;

const WIDTH: usize = 1280;
const HEIGHT: usize = 1920;

fn text_position(shape: &egui::Shape, text: &str) -> Option<egui::Pos2> {
    match shape {
        egui::Shape::Text(t) if t.galley.text() == text => {
            Some(t.galley.rect.translate(t.pos.to_vec2()).center())
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|s| text_position(s, text)),
        _ => None,
    }
}

fn click(
    app: &mut AvAuthApp,
    frame: &mut impl FnMut(&mut AvAuthApp, Vec<egui::Event>) -> egui::FullOutput,
    output: &egui::FullOutput,
    text: &str,
) {
    let pos = output
        .shapes
        .iter()
        .find_map(|s| text_position(&s.shape, text))
        .unwrap_or_else(|| panic!("missing UI text {text:?}"));
    let button = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(app, vec![egui::Event::PointerMoved(pos)]);
    frame(app, vec![button(true)]);
    frame(app, vec![button(false)]);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = PathBuf::from(args.next().unwrap_or_else(|| "help.png".into()));
    let lang = args.next().unwrap_or_else(|| "en".into());
    let language = match lang.as_str() {
        "en" => "English",
        "es" => "Español",
        "fr" => "Français",
        _ => return Err(format!("unknown language: {lang}").into()),
    };
    let mut app = AvAuthApp::with_inputs([PathBuf::from("evidence/interview.mov")]);
    let ctx = egui::Context::default();
    let mut textures = HashMap::new();
    let mut time = 0.0;
    let mut frame = |app: &mut AvAuthApp, events| {
        time += 0.1;
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(WIDTH as f32, HEIGHT as f32),
            )),
            time: Some(time),
            focused: true,
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(raw, |ui| app.draw(ui));
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                let ImageData::Color(img) = &delta.image;
                let [w, h] = img.size;
                if let Some([x, y]) = delta.pos {
                    let tex: &mut Tex = textures.get_mut(id).expect("existing texture");
                    for (row, pixels) in img.pixels.chunks_exact(w).enumerate() {
                        let start = (y + row) * tex.w + x;
                        tex.px[start..start + w].copy_from_slice(pixels);
                    }
                } else {
                    textures.insert(
                        *id,
                        Tex {
                            w,
                            h,
                            px: img.pixels.clone(),
                        },
                    );
                }
            }
        }
        // Applied to the CPU textures above; nothing else will consume them.
        output.textures_delta.clear();
        output
    };
    frame(&mut app, vec![]);
    let output = frame(&mut app, vec![]);
    if lang != "en" {
        click(&mut app, &mut frame, &output, "English");
        let output = frame(&mut app, vec![]);
        click(&mut app, &mut frame, &output, language);
        assert_eq!(app.state().ui_lang, lang);
    }
    let output = frame(&mut app, vec![]);
    let catalog = rv_avauth_core::i18n::catalog(&lang);
    let label = catalog.root()["help"]["panel"]["open"].as_str().unwrap();
    click(&mut app, &mut frame, &output, label);
    assert!(app.help().is_open());
    assert_eq!(app.help().shown_screen(), "main");
    for _ in 0..3 {
        frame(&mut app, vec![]);
    }
    let output = frame(&mut app, vec![]);
    let ppp = output.pixels_per_point;
    let primitives = ctx.tessellate(output.shapes, ppp);
    let canvas = rasterise(&primitives, &textures, ppp, (WIDTH, HEIGHT));
    let image = egui::IconData {
        width: WIDTH as u32,
        height: HEIGHT as u32,
        rgba: canvas
            .iter()
            .flat_map(|pixel| pixel.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8))
            .collect(),
    };
    std::fs::write(&path, image.to_png_bytes()?)?;
    println!("Wrote {} ({WIDTH}x{HEIGHT}, {lang})", path.display());
    Ok(())
}

// CPU rasterizer adapted from the RV Hub screenshot example.
struct Tex {
    w: usize,
    h: usize,
    px: Vec<Color32>,
}

impl Tex {
    /// Bilinear sample of premultiplied texels, clamped at the edges.
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = (u * self.w as f32 - 0.5).clamp(0.0, (self.w - 1) as f32);
        let y = (v * self.h as f32 - 0.5).clamp(0.0, (self.h - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize| {
            let c = self.px[y * self.w + x];
            [c.r() as f32, c.g() as f32, c.b() as f32, c.a() as f32]
        };
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        let mut o = [0.0; 4];
        for i in 0..4 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bot = c[i] + (d[i] - c[i]) * fx;
            o[i] = (top + (bot - top) * fy) / 255.0;
        }
        o
    }
}

fn rasterise(
    prims: &[ClippedPrimitive],
    textures: &HashMap<TextureId, Tex>,
    ppp: f32,
    (w, h): (usize, usize),
) -> Vec<[f32; 4]> {
    let mut canvas = vec![[0.0f32, 0.0, 0.0, 1.0]; w * h];
    for p in prims {
        let Primitive::Mesh(mesh) = &p.primitive else {
            continue;
        };
        let Some(tex) = textures.get(&mesh.texture_id) else {
            continue;
        };
        let cx0 = (p.clip_rect.min.x * ppp).max(0.0).floor() as i64;
        let cy0 = (p.clip_rect.min.y * ppp).max(0.0).floor() as i64;
        let cx1 = ((p.clip_rect.max.x * ppp).ceil() as i64).min(w as i64);
        let cy1 = ((p.clip_rect.max.y * ppp).ceil() as i64).min(h as i64);
        for t in mesh.indices.chunks_exact(3) {
            let v = [
                &mesh.vertices[t[0] as usize],
                &mesh.vertices[t[1] as usize],
                &mesh.vertices[t[2] as usize],
            ];
            let pt: Vec<[f32; 2]> = v.iter().map(|v| [v.pos.x * ppp, v.pos.y * ppp]).collect();
            let area = (pt[1][0] - pt[0][0]) * (pt[2][1] - pt[0][1])
                - (pt[2][0] - pt[0][0]) * (pt[1][1] - pt[0][1]);
            if area.abs() < 1e-9 {
                continue;
            }
            let minx = pt.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor() as i64;
            let maxx = pt.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil() as i64;
            let miny = pt.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor() as i64;
            let maxy = pt.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil() as i64;
            for y in miny.max(cy0)..maxy.min(cy1) {
                for x in minx.max(cx0)..maxx.min(cx1) {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let e = |a: [f32; 2], b: [f32; 2]| {
                        (b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])
                    };
                    let w0 = e(pt[1], pt[2]) / area;
                    let w1 = e(pt[2], pt[0]) / area;
                    let w2 = e(pt[0], pt[1]) / area;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let u = w0 * v[0].uv.x + w1 * v[1].uv.x + w2 * v[2].uv.x;
                    let vv = w0 * v[0].uv.y + w1 * v[1].uv.y + w2 * v[2].uv.y;
                    let s = tex.sample(u, vv);
                    let col = |i: usize| {
                        let c = |v: &egui::epaint::Vertex| v.color.to_array()[i] as f32 / 255.0;
                        w0 * c(v[0]) + w1 * c(v[1]) + w2 * c(v[2])
                    };
                    let src = [s[0] * col(0), s[1] * col(1), s[2] * col(2), s[3] * col(3)];
                    let d = &mut canvas[y as usize * w + x as usize];
                    for i in 0..4 {
                        d[i] = src[i] + d[i] * (1.0 - src[3]);
                    }
                }
            }
        }
    }
    canvas
}
