//! The page as pixels: what `svg` and `pdf` draw, filled in by this module itself.
//!
//! ```text
//! Doc ─► Surface (paper) ─► plan prims (clipped to the set) ─► chrome prims
//!          fills, strokes, text: polygons ─► scan (coverage) ─► blend
//!          pictures: quad ─► scan (edge coverage) ─► bilinear colour ─► blend
//! ```

use crate::canvas::{dash_array, Anchor, Doc, Geom, Prim, Pt, Rect, Stroke, Weight};
use crate::error::ExportError;
use crate::font;
use crate::image::Picture;
use crate::palette::Rgb;
use crate::rgb8::Rgb8;
use crate::scan::{scan, Bounds};
use crate::stroke::{arc_steps, outline, Closure};

/// Print resolution: one page point is 150/72 pixels.
pub(crate) const RESOLUTION_DPI: f64 = 150.0;
const PT_PER_INCH: f64 = 72.0;
const CHANNELS: usize = 3;
const HALF: f32 = 0.5;

pub(crate) struct Surface {
    pub width: u32,
    pub height: u32,
    /// RGB, row by row.
    pub pixels: Vec<u8>,
}

/// The plan page of `doc` (further sheets are not drawn, as in SVG).
pub(crate) fn render(doc: &Doc) -> Result<Surface, ExportError> {
    let scale = RESOLUTION_DPI / PT_PER_INCH;
    let width = (doc.width_pt * scale).round() as u32;
    let height = (doc.height_pt * scale).round() as u32;

    let mut pixels = Vec::with_capacity(width as usize * height as usize * CHANNELS);
    for _ in 0..width as usize * height as usize {
        pixels.extend_from_slice(&[doc.paper.r, doc.paper.g, doc.paper.b]);
    }

    let mut painter = Painter {
        surface: Surface {
            width,
            height,
            pixels,
        },
        scale,
        paper: doc.paper,
        clip: Bounds {
            left: 0.0,
            top: 0.0,
            right: f64::from(width),
            bottom: f64::from(height),
        },
    };

    // The plan is clipped to its area; the axis and the view cones to the room.
    let page = painter.clip;
    for (clip, prim) in doc.plan_clipped() {
        painter.clip = page.intersect(scaled(clip, scale));
        painter.draw(prim)?;
    }

    painter.clip = page;
    for prim in &doc.chrome {
        painter.draw(prim)?;
    }

    Ok(painter.surface)
}

/// Draws `prims` over `surface`, their coordinates in pixels: the labels of a picture.
pub(crate) fn draw_over(
    surface: Surface,
    paper: Rgb,
    prims: &[Prim],
) -> Result<Surface, ExportError> {
    let clip = Bounds {
        left: 0.0,
        top: 0.0,
        right: f64::from(surface.width),
        bottom: f64::from(surface.height),
    };
    let mut painter = Painter {
        surface,
        scale: 1.0,
        paper,
        clip,
    };
    for prim in prims {
        painter.draw(prim)?;
    }

    Ok(painter.surface)
}

fn scaled(r: Rect, scale: f64) -> Bounds {
    Bounds {
        left: r.x * scale,
        top: r.y * scale,
        right: (r.x + r.w) * scale,
        bottom: (r.y + r.h) * scale,
    }
}

struct Painter {
    surface: Surface,
    /// Pixels per page point.
    scale: f64,
    paper: Rgb,
    clip: Bounds,
}

impl Painter {
    fn draw(&mut self, prim: &Prim) -> Result<(), ExportError> {
        match prim {
            Prim::Shape {
                geom, fill, stroke, ..
            } => {
                self.shape(geom, fill.map(|f| (f.rgb, f.opacity)), *stroke);
            }
            Prim::Text {
                rotation_deg,
                at,
                anchor,
                size_pt,
                weight,
                rgb,
                text,
                ..
            } => self.text((*at, *rotation_deg), *anchor, *size_pt, *weight, *rgb, text),
            Prim::Image {
                at,
                width_pt,
                height_pt,
                rotation_deg,
                opacity,
                picture,
                ..
            } => self.image(
                *at,
                (*width_pt, *height_pt),
                *rotation_deg,
                *opacity,
                picture,
            )?,
        }

        Ok(())
    }

    fn px(&self, p: Pt) -> Pt {
        (p.0 * self.scale, p.1 * self.scale)
    }

    fn shape(&mut self, geom: &Geom, fill: Option<(Rgb, f64)>, stroke: Option<Stroke>) {
        let (points, closure) = match geom {
            Geom::Open(p) => (p.iter().map(|p| self.px(*p)).collect(), Closure::Open),
            Geom::Closed(p) => (p.iter().map(|p| self.px(*p)).collect(), Closure::Closed),
            Geom::Rect(r) => (
                vec![
                    self.px((r.x, r.y)),
                    self.px((r.x + r.w, r.y)),
                    self.px((r.x + r.w, r.y + r.h)),
                    self.px((r.x, r.y + r.h)),
                ],
                Closure::Closed,
            ),
            Geom::Circle { center, radius } => (
                circle(self.px(*center), radius * self.scale),
                Closure::Closed,
            ),
        };

        // Fill, then line over it, as in SVG and PDF.
        if let Some((rgb, opacity)) = fill {
            self.fill(std::slice::from_ref(&points), rgb, opacity);
        }

        let Some(line) = stroke else {
            return;
        };
        let dash_px: Vec<f64> = dash_array(line.dash, line.width_pt)
            .iter()
            .map(|d| d * self.scale)
            .collect();
        let polys = outline(
            &points,
            closure,
            line.width_pt * self.scale,
            &dash_px,
            self.clip,
        );
        self.fill(&polys, line.rgb, 1.0);
    }

    fn text(
        &mut self,
        (at, rotation_deg): (Pt, f64),
        anchor: Anchor,
        size_pt: f64,
        weight: Weight,
        rgb: Rgb,
        text: &str,
    ) {
        let x = match anchor {
            Anchor::Start => at.0,
            Anchor::Middle => at.0 - font::text_width_pt(text, weight, size_pt) / 2.0,
        };

        // Turned clockwise on screen about the baseline's start, as the image is.
        let (sin, cos) = rotation_deg.to_radians().sin_cos();
        let contours: Vec<Vec<Pt>> = font::text_outline(text, weight, size_pt)
            .iter()
            .map(|c| {
                let at_px = |p: &Pt| (x + p.0 * cos - p.1 * sin, at.1 + p.0 * sin + p.1 * cos);
                c.iter().map(|p| self.px(at_px(p))).collect()
            })
            .collect();
        self.fill(&contours, rgb, 1.0);
    }

    fn fill(&mut self, polys: &[Vec<Pt>], rgb: Rgb, opacity: f64) {
        let alpha = opacity.clamp(0.0, 1.0) as f32;
        if alpha <= 0.0 {
            return;
        }

        let width = self.surface.width as usize;
        let pixels = &mut self.surface.pixels;
        let source = [rgb.r, rgb.g, rgb.b].map(f32::from);
        scan(polys, self.clip, &mut |row, col, coverage| {
            blend(
                pixels,
                (row * width + col) * CHANNELS,
                source,
                coverage * alpha,
            );
        });
    }

    /// The picture's pixels where its (turned) rectangle is, sampled bilinearly.
    fn image(
        &mut self,
        at: Pt,
        (width_pt, height_pt): (f64, f64),
        rotation_deg: f64,
        opacity: f64,
        picture: &Picture,
    ) -> Result<(), ExportError> {
        let alpha = opacity.clamp(0.0, 1.0) as f32;
        if alpha <= 0.0 || width_pt <= 0.0 || height_pt <= 0.0 {
            return Ok(());
        }

        let texture = picture.rgb(self.paper)?;
        let (sin, cos) = rotation_deg.to_radians().sin_cos();
        let across = (width_pt * cos, width_pt * sin);
        let down = (-height_pt * sin, height_pt * cos);
        let quad = vec![
            self.px(at),
            self.px((at.0 + across.0, at.1 + across.1)),
            self.px((at.0 + across.0 + down.0, at.1 + across.1 + down.1)),
            self.px((at.0 + down.0, at.1 + down.1)),
        ];

        let width = self.surface.width as usize;
        let scale = self.scale;
        let pixels = &mut self.surface.pixels;
        let (tex_w, tex_h) = (f64::from(texture.width), f64::from(texture.height));
        scan(&[quad], self.clip, &mut |row, col, coverage| {
            // The pixel's centre in page points, turned back into the picture's own axes.
            let dx = (col as f64 + 0.5) / scale - at.0;
            let dy = (row as f64 + 0.5) / scale - at.1;
            let u = (dx * cos + dy * sin) / width_pt * tex_w;
            let v = (-dx * sin + dy * cos) / height_pt * tex_h;

            let source = bilinear(&texture, u, v);
            blend(
                pixels,
                (row * width + col) * CHANNELS,
                source,
                coverage * alpha,
            );
        });

        Ok(())
    }
}

/// A circle as a polygon, starting at 3 o'clock and running clockwise on screen, as SVG's
/// `<circle>` does (it matters for dashes).
fn circle(center: Pt, radius_px: f64) -> Vec<Pt> {
    let steps = arc_steps(radius_px);

    (0..steps)
        .map(|k| {
            let angle = std::f64::consts::TAU * k as f64 / steps as f64;
            (
                center.0 + radius_px * angle.cos(),
                center.1 + radius_px * angle.sin(),
            )
        })
        .collect()
}

/// `source` over the pixel at `at`, `alpha` of it.
fn blend(pixels: &mut [u8], at: usize, source: [f32; CHANNELS], alpha: f32) {
    for (dst, src) in pixels[at..at + CHANNELS].iter_mut().zip(source) {
        let below = f32::from(*dst);
        *dst = (below + (src - below) * alpha + HALF) as u8;
    }
}

/// The colour at (`u`, `v`) in texels, where texel (0, 0) is centred on (0.5, 0.5); outside
/// the picture the edge texels continue.
fn bilinear(image: &Rgb8, u: f64, v: f64) -> [f32; CHANNELS] {
    let (w, h) = (image.width as usize, image.height as usize);
    let (u, v) = (u - 0.5, v - 0.5);
    let (fx, fy) = (u.floor(), v.floor());
    let (tx, ty) = ((u - fx) as f32, (v - fy) as f32);

    let texel = |x: f64, y: f64| {
        let x = x.clamp(0.0, (w - 1) as f64) as usize;
        let y = y.clamp(0.0, (h - 1) as f64) as usize;
        let at = (y * w + x) * CHANNELS;

        [0, 1, 2].map(|c| f32::from(image.pixels[at + c]))
    };
    let (a, b) = (texel(fx, fy), texel(fx + 1.0, fy));
    let (c, d) = (texel(fx, fy + 1.0), texel(fx + 1.0, fy + 1.0));

    [0, 1, 2].map(|i| {
        let top = a[i] + (b[i] - a[i]) * tx;
        let bottom = c[i] + (d[i] - c[i]) * tx;

        top + (bottom - top) * ty
    })
}

#[cfg(test)]
mod tests;
