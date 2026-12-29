use crate::photo::{Photo, SEROST};
use std::fmt::Write;

pub const THEMES: [[u32; 3]; 4] = [
    [0x4235a8, 0x369aff, 0x95fff5],
    [0x791242, 0xff584a, 0xffdc79],
    [0x075952, 0x24cd91, 0xd3ff92],
    [0x532697, 0xd271ff, 0xffc7e7],
];
pub fn rgb(c: u32) -> String {
    format!("{};{};{}", c >> 16, (c >> 8) & 255, c & 255)
}
type V = [f32; 3];
fn rot(x: f32, y: f32, (s, c): (f32, f32)) -> (f32, f32) {
    (x * c - y * s, x * s + y * c)
}
pub(crate) fn segment(x: f32, y: f32, dx: f32, dy: f32) -> f32 {
    let t = ((x * dx + y * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
    ((x - t * dx).powi(2) + (y - t * dy).powi(2)).sqrt()
}
fn dist([x, y, z]: V, shape: usize, photo: &Photo) -> f32 {
    match shape {
        3.. => crate::logos::distance(x, y, z, shape, photo),
        0 => {
            // Fold the cross section into one of six identical arms.
            let (mut u, mut v) = (x.abs(), y.abs());
            if v > u * 0.5773503 {
                (u, v) = (0.5 * u + 0.8660254 * v, (0.5 * v - 0.8660254 * u).abs())
            }
            let d = segment(u, v, 0.93, 0.).min(segment(u - 0.46, v, 0.23, 0.22)) - 0.043;
            let h = z.abs() - 0.068;
            (d.max(0.).powi(2) + h.max(0.).powi(2)).sqrt() + d.max(h).min(0.) - 0.035
        }
        1 => {
            let r = (x * x + y * y).sqrt() - 0.67;
            (r * r + z * z).sqrt() - 0.32
        }
        _ => {
            let a = x.abs() - 0.49;
            let b = y.abs() - 0.49;
            let c = z.abs() - 0.49;
            (a.max(0.).powi(2) + b.max(0.).powi(2) + c.max(0.).powi(2)).sqrt()
                + a.max(b).max(c).min(0.)
                - 0.15
        }
    }
}
pub(crate) fn mix(a: u32, b: u32, t: f32) -> u32 {
    let f = |i: u32| {
        let v = ((a >> i) & 255) as f32;
        (v + (((b >> i) & 255) as f32 - v) * t) as u32
    };
    f(16) << 16 | f(8) << 8 | f(0)
}
pub fn draw(
    h: usize,
    time: f32,
    motion: usize,
    shape: usize,
    pal: [u32; 3],
    color: bool,
    photo: Option<&Photo>,
) -> Vec<String> {
    let photo = photo.unwrap_or(&SEROST);
    let (roll, tilt, yaw) = match motion {
        0 if shape >= 3 => (
            0.13 * (time * 0.68).sin(),
            0.22 * (time * 0.74).sin(),
            0.99 * time.sin(),
        ),
        1 => (time * 1.6, 0.65, 0.32),
        2 => (0.25, time * 1.8, 0.2),
        3 => (0.5 * (time * 2.).sin(), 0.24, 1.15 * (time * 1.6).sin()),
        _ => (
            time * 0.43 + 0.18,
            0.24 + 0.55 * (time * 0.76).sin(),
            if shape == 0 {
                0.98 * (time + 0.22).sin()
            } else {
                time + 0.49
            },
        ),
    };
    let (roll, tilt, yaw) = (roll.sin_cos(), tilt.sin_cos(), yaw.sin_cos());
    let local = |x, y, z| {
        let (x, y) = rot(x, y, roll);
        let (y, z) = rot(y, z, tilt);
        let (x, z) = rot(x, z, yaw);
        [x, y, z]
    };
    let field = |x, y, z| dist(local(x, y, z), shape, photo);
    // Trace orthographic rays. Each terminal cell holds two square pixels.
    let pixel = |i: usize, j: usize| {
        let scale = 1.09 / h as f32;
        let x = (i as f32 + 0.5 - h as f32) * scale;
        let y = (j as f32 + 0.5 - h as f32) * scale;
        let mut z = 1.12;
        for _ in 0..56 {
            let d = field(x, y, z);
            if d < 0.002 {
                let e = 0.002;
                let a = field(x + e, y, z) - field(x - e, y, z);
                let b = field(x, y + e, z) - field(x, y - e, z);
                let c = field(x, y, z + e) - field(x, y, z - e);
                let len = (a * a + b * b + c * c).sqrt().max(0.00001);
                let light = ((-0.45 * a - 0.65 * b + 0.61 * c) / len).max(0.);
                let gloss = ((-0.25 * a - 0.36 * b + 0.899 * c) / len).max(0.).powi(18);
                if shape == crate::logos::SEROST {
                    let p = local(x, y, z);
                    if p[2].abs() > 0.092 {
                        let [u, v, w] = p;
                        let face = if w < 0. {
                            if motion == 2 {
                                [u, -v, w]
                            } else {
                                [-u, v, w]
                            }
                        } else {
                            p
                        };
                        return Some(texture(photo, face, light));
                    }
                }
                let t = (0.29 + 0.44 * light - 0.27 * y + 0.15 * x + 0.12 * z).clamp(0., 1.);
                let pal = if shape == 9 && pal == crate::logos::palette(9) {
                    let [u, v, _] = local(x, y, z);
                    crate::logos::pane_color(u, v)
                } else {
                    pal
                };
                let base = if t < 0.5 {
                    mix(pal[0], pal[1], t * 2.)
                } else {
                    mix(pal[1], pal[2], 2. * t - 1.)
                };
                return Some(mix(
                    base,
                    0xffffff,
                    0.75 * gloss + 0.24 * (1. - c.abs() / len).powi(3),
                ));
            }
            z -= d;
            if z < -1.1 {
                break;
            }
        }
        None
    };
    (0..h)
        .map(|row| {
            let mut line = String::new();
            for i in 0..2 * h {
                let (a, b) = (pixel(i, row * 2), pixel(i, row * 2 + 1));
                if !color {
                    if shape == crate::logos::SEROST {
                        if let (Some(top), Some(bottom)) = (a, b) {
                            line.push(shade(mix(top, bottom, 0.5)));
                            continue;
                        }
                    }
                    line.push(match (a, b) {
                        (Some(_), Some(_)) => '█',
                        (Some(_), _) => '▀',
                        (_, Some(_)) => '▄',
                        _ => ' ',
                    });
                    continue;
                }
                match (a, b) {
                    (Some(a), Some(b)) => {
                        write!(line, "\x1b[38;2;{};48;2;{}m▀", rgb(a), rgb(b)).unwrap()
                    }
                    (Some(a), _) => write!(line, "\x1b[49;38;2;{}m▀", rgb(a)).unwrap(),
                    (_, Some(b)) => write!(line, "\x1b[49;38;2;{}m▄", rgb(b)).unwrap(),
                    _ => line.push_str("\x1b[49m "),
                }
            }
            if color {
                line.push_str("\x1b[0m")
            }
            line
        })
        .collect()
}

// Bilinear filtering keeps the photograph stable as the badge turns.
fn texture(photo: &Photo, [x, y, _]: V, light: f32) -> u32 {
    let uv = |x: f32, n: usize| (x * 30. + (n - 1) as f32 * 0.5).clamp(0., (n - 1) as f32);
    let u = uv(x, photo.width);
    let v = uv(y, photo.height);
    let pixels = &photo.pixels;
    let row = |j: usize| {
        let read = |i: usize| {
            let k = (j * photo.width + i) * 3;
            u32::from_be_bytes([0, pixels[k], pixels[k + 1], pixels[k + 2]])
        };
        mix(read(u.floor() as usize), read(u.ceil() as usize), u.fract())
    };
    let rgb = mix(row(v.floor() as usize), row(v.ceil() as usize), v.fract());
    mix(0, rgb, 0.78 + 0.22 * light)
}

fn shade(c: u32) -> char {
    let luma = ((c >> 16) * 3 + ((c >> 8) & 255) * 6 + (c & 255)) / 10;
    [' ', '░', '▒', '▓', '█'][(luma.saturating_add(10) / 39).min(4) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn badge_has_two_textured_faces() {
        let eye = texture(&SEROST, [-0.43, -0.085, 0.1], 1.);
        let front = draw(24, 0., 0, crate::logos::SEROST, THEMES[0], true, None);
        let back = draw(
            24,
            std::f32::consts::PI / 1.8,
            2,
            crate::logos::SEROST,
            THEMES[0],
            true,
            None,
        );
        for face in [front, back] {
            assert!(face.join("").matches("38;2;").count() > 400);
        }
        assert!(eye >> 16 > (eye & 255));
        let frame = draw(24, 0., 0, crate::logos::SEROST, THEMES[0], false, None).join("");
        for ch in ['░', '▒', '▓', '█'] {
            assert!(frame.contains(ch));
        }
    }
}
