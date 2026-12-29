use std::sync::OnceLock;

type Field = [u8; 128 * 128];

struct Icon {
    name: &'static str,
    color: u32,
    field: OnceLock<Box<Field>>,
}

impl Icon {
    // Decompress only the selected contour, once per process.
    fn field(&self) -> &Field {
        self.field.get_or_init(|| {
            let mut pack = include_bytes!("../assets/icons.pack").as_slice();
            while !pack.is_empty() {
                let end = pack
                    .iter()
                    .position(|&b| b == 0)
                    .expect("missing glyph name");
                let (name, rest) = pack.split_at(end);
                let len = u16::from_le_bytes([rest[1], rest[2]]) as usize;
                let (data, next) = rest[3..].split_at(len);
                if name == self.name.as_bytes() {
                    let mut bytes =
                        miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, 128 * 128)
                            .expect("invalid SDF data");
                    // Undo the byte deltas produced by tools/pack.py.
                    for i in 1..bytes.len() {
                        bytes[i] = bytes[i].wrapping_add(bytes[i - 1]);
                    }
                    return bytes
                        .into_boxed_slice()
                        .try_into()
                        .expect("invalid SDF size");
                }
                pack = next;
            }
            panic!("missing glyph {}", self.name);
        })
    }
}

macro_rules! icons {
    ($(($name:literal, $glyph:literal, $color:expr)),+ $(,)?) => {
        pub const NAMES: &[&str] = &[
            "snow", "ring", "cube", "arch", "ubuntu", "debian", "manjaro", "nixos", "netbsd",
            "windows7", "windows8", "windows8.1", "windows10", "windows11",
            "bedrock", "venom", "chimera", "adelie", "dahliaos",
            $($name),+, "serost"
        ];
        const COUNT: usize = [$($glyph),+].len();
        static ICONS: [Icon; COUNT] = [
            $(Icon { name: $glyph, color: $color, field: OnceLock::new() }),+
        ];
    };
}

icons! {
    ("cachyos", "linux-cachyos", 0x00caaa),
    ("gentoo", "linux-gentoo", 0x998ad9),
    ("freebsd", "linux-freebsd", 0xe83220),
    ("openbsd", "linux-openbsd", 0xffc225),
    ("almalinux", "linux-almalinux", 0x13b7a4),
    ("alpine", "linux-alpine", 0x318abe),
    ("aosc", "linux-aosc", 0x358cdf),
    ("archcraft", "linux-archcraft", 0x62cbca),
    ("archlabs", "linux-archlabs", 0x94a1af),
    ("arcolinux", "linux-arcolinux", 0x4ab3df),
    ("artix", "linux-artix", 0x329bd3),
    ("centos", "linux-centos", 0xab54b5),
    ("coreos", "linux-coreos", 0x5797de),
    ("deepin", "linux-deepin", 0x22b4fa),
    ("devuan", "linux-devuan", 0x996cde),
    ("elementary", "linux-elementary", 0x66acde),
    ("endeavouros", "linux-endeavour", 0x9953df),
    ("fedora", "linux-fedora", 0x4185ce),
    ("garuda", "linux-garuda", 0xe652a4),
    ("guix", "linux-gnu_guix", 0xf6a628),
    ("hyperbola", "linux-hyperbola", 0xa2bbbf),
    ("kali", "linux-kali_linux", 0x4789d8),
    ("kde-neon", "linux-kde_neon", 0x23c6b0),
    ("kubuntu", "linux-kubuntu", 0x238fe3),
    ("linuxmint", "linux-linuxmint", 0x81bf46),
    ("mageia", "linux-mageia", 0x339eda),
    ("mandriva", "linux-mandriva", 0x477ede),
    ("mxlinux", "linux-mxlinux", 0x9caabd),
    ("nobara", "linux-nobara", 0x8a6ded),
    ("opensuse", "linux-opensuse", 0x75b934),
    ("openwrt", "linux-openwrt", 0x13a4db),
    ("parabola", "linux-parabola", 0x9878d6),
    ("parrot", "linux-parrot", 0x19c4df),
    ("popos", "linux-pop_os", 0x46bacc),
    ("postmarketos", "linux-postmarketos", 0x27bc69),
    ("puppy", "linux-puppy", 0x9eaaca),
    ("qubes", "linux-qubesos", 0x4688dc),
    ("redhat", "linux-redhat", 0xf13228),
    ("rocky", "linux-rocky_linux", 0x18b487),
    ("sabayon", "linux-sabayon", 0x5195e4),
    ("slackware", "linux-slackware", 0x729bd0),
    ("solus", "linux-solus", 0x5395cc),
    ("tails", "linux-tails", 0x9752ce),
    ("trisquel", "linux-trisquel", 0x4a92ef),
    ("tumbleweed", "linux-tumbleweed", 0x38baa7),
    ("vanilla", "linux-vanilla", 0xffb835),
    ("void", "linux-void", 0x66ae43),
    ("zorin", "linux-zorin", 0x27baff),
    ("biglinux", "linux-biglinux", 0x28b7db),
    ("crystal", "linux-crystal", 0xb075ef),
    ("locos", "linux-locos", 0xff9f35),
    ("lxle", "linux-lxle", 0x82bd45),
    ("xerolinux", "linux-xerolinux", 0x8376ef),
    ("peppermint", "rare-peppermint", 0xe52837),
    ("tinfoilhat", "rare-tinfoilhat", 0xb1c4d6),
    ("sourcemage", "rare-sourcemage", 0x8190b4),
    ("lfs", "rare-lfs", 0xffbb29),
    ("absolute", "rare-absolute", 0xcc985b),
    ("academix", "rare-academix", 0xff9236),
    ("antix", "rare-antix", 0xafb6c8),
    ("archbang", "rare-archbang", 0x219fd4),
    ("archman", "rare-archman", 0xcd3028),
    ("aryalinux", "rare-aryalinux", 0x52bb35),
    ("backbox", "rare-backbox", 0x459ad3),
    ("blackarch", "rare-blackarch", 0xe33442),
    ("bodhi", "rare-bodhi", 0x80b728),
    ("bunsenlabs", "rare-bunsenlabs", 0xf3ab26),
    ("calculate", "rare-calculate", 0x69bded),
    ("condres", "rare-condres", 0xe4b647),
    ("kaos", "rare-kaos", 0x148bdb),
    ("korora", "rare-korora", 0x72accb),
    ("linuxlite", "rare-linuxlite", 0xf4bf12),
    ("netrunner", "rare-netrunner", 0x4792ba),
    ("pisilinux", "rare-pisilinux", 0xdb5698),
    ("pureos", "rare-pureos", 0x9ca5b0),
    ("rosa", "rare-rosa", 0x4969bd),
    ("salentos", "rare-salentos", 0x53c75e),
}

pub const SEROST: usize = NAMES.len() - 1;
const FIRST_ICON: usize = SEROST - COUNT;

// Bilinear interpolation of signed distances stored in quarter pixels.
// Outside the tile, advance to its boundary without sampling beyond it.
fn sample(field: &Field, x: f32, y: f32) -> f32 {
    let (u, v) = (x * 58. + 63.5, y * 58. + 63.5);
    if !(0. ..127.).contains(&u) || !(0. ..127.).contains(&v) {
        return x.abs().max(y.abs()) - 1.;
    }
    let i = v as usize * 128 + u as usize;
    let row = |j: usize| {
        let a = field[j] as f32;
        a + (field[j + 1] as f32 - a) * u.fract()
    };
    let a = row(i);
    (a + (row(i + 128) - a) * v.fract() - 128.) / (4. * 58.)
}

fn netbsd(x: f32, y: f32) -> f32 {
    let pole = super::render::segment(x + 0.68, y + 0.69, 0.65, 1.58) - 0.055;
    let wave = y + 0.49 + 0.14 * (5.2 * x).sin();
    let flag = (wave.abs() - 0.29).max((x - y * 0.41 - 0.24).abs() - 0.64);
    pole.min(flag * 0.8)
}
pub fn palette(shape: usize) -> [u32; 3] {
    match shape {
        3 => [0x03446d, 0x1793d1, 0x82eaff],
        4 => [0x952212, 0xe95420, 0xffaf68],
        5 => [0x71002d, 0xd70a53, 0xff91b7],
        6 => [0x005444, 0x28b592, 0x87ffcc],
        7 => [0x273676, 0x5277c3, 0x9fe5ff],
        8 => [0x982e0c, 0xff7216, 0xffdaa1],
        9 => [0x1661a5, 0x32b5ea, 0xb7ecff],
        10 => [0x00517e, 0x00a4ef, 0x88e9ff],
        11 => [0x361c79, 0x8856d2, 0xd1b7ff],
        12 => [0x003597, 0x0078d7, 0x82deff],
        13 => [0x052895, 0x1684fa, 0x96dfff],
        14 => [0x424957, 0xaab3bf, 0xffffff],
        15 => [0x195631, 0x68bb44, 0xd1ff81],
        16 => [0x093d65, 0x1bafa9, 0x9dffe2],
        17 => [0x352665, 0x8770cd, 0xe5ccff],
        18 => [0xaf2529, 0xff6538, 0xffcf68],
        SEROST => [0x303443, 0x929fb8, 0xffb03f],
        FIRST_ICON.. => {
            let base = ICONS[shape - FIRST_ICON].color;
            [
                super::render::mix(base, 0, 0.58),
                base,
                super::render::mix(base, 0xffffff, 0.55),
            ]
        }
        _ => super::THEMES[0],
    }
}
fn polygon(x: f32, y: f32, points: &[(f32, f32)]) -> f32 {
    let mut d = 10f32;
    let mut inside = false;
    let mut a = points[points.len() - 1];
    for &b in points {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let (px, py) = (x - a.0, y - a.1);
        let t = ((px * dx + py * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        d = d.min((px - dx * t).powi(2) + (py - dy * t).powi(2));
        if (a.1 > y) != (b.1 > y) && px < dx * py / dy {
            inside = !inside
        }
        a = b
    }
    if inside {
        -d.sqrt()
    } else {
        d.sqrt()
    }
}
fn arch(x: f32, y: f32) -> f32 {
    let body = polygon(
        x,
        y,
        &[
            (0., -0.99),
            (-0.2, -0.53),
            (-0.045, -0.36),
            (-0.25, -0.45),
            (-0.53, 0.11),
            (-0.92, 0.76),
            (-0.58, 0.57),
            (-0.24, 0.45),
            (0.24, 0.45),
            (0.58, 0.57),
            (0.92, 0.76),
            (0.77, 0.51),
            (0.49, 0.29),
            (0.70, 0.39),
            (0.37, -0.18),
            (0.16, -0.63),
        ],
    );
    let cutout = (x * x + ((y - 0.42) * 0.71).powi(2)).sqrt() - 0.207;
    body.max(-cutout)
}
fn ubuntu(x: f32, y: f32) -> f32 {
    let mut ring = ((x * x + y * y).sqrt() - 0.61).abs() - 0.138;
    let mut head = 2f32;
    let (mut u, mut v) = (x, y);
    for _ in 0..3 {
        let r = ((u + 0.805).powi(2) + v * v).sqrt();
        head = head.min(r - 0.137);
        ring = ring.max(0.255 - r).max(u.min(0.067 - v.abs()));
        (u, v) = (-0.5 * u - 0.8660254 * v, 0.8660254 * u - 0.5 * v);
    }
    ring.min(head)
}
fn debian(x: f32, y: f32) -> f32 {
    // Taper the stroke towards the centre and the tail of the swirl.
    let mut a = (0.16, 0.99);
    let mut d = 2f32;
    for (bx, by, r) in [
        (-0.25, 0.84, 0.051),
        (-0.58, 0.54, 0.085),
        (-0.77, 0.10, 0.107),
        (-0.74, -0.36, 0.116),
        (-0.54, -0.72, 0.116),
        (-0.17, -0.91, 0.11),
        (0.27, -0.89, 0.10),
        (0.61, -0.69, 0.10),
        (0.77, -0.34, 0.09),
        (0.73, 0.05, 0.083),
        (0.53, 0.33, 0.075),
        (0.24, 0.45, 0.07),
        (-0.08, 0.39, 0.066),
        (-0.3, 0.19, 0.063),
        (-0.35, -0.10, 0.059),
        (-0.22, -0.36, 0.05),
        (0.03, -0.47, 0.04),
        (0.25, -0.42, 0.033),
        (0.37, -0.23, 0.03),
        (0.31, -0.018, 0.018),
        (0.13, 0.052, 0.008),
    ] {
        d = d.min(super::render::segment(x - a.0, y - a.1, bx - a.0, by - a.1) - r);
        a = (bx, by)
    }
    d
}
fn manjaro(x: f32, y: f32) -> f32 {
    let outer = x.abs().max(y.abs()) - 0.76;
    let left = (x + 0.33).min(y + 0.33).max(x - 0.18);
    let middle = x.abs() - 0.18;
    let middle = middle.max(-0.18 - y);
    outer.max(left.min(middle).min(0.33 - x))
}
fn nixos(x: f32, y: f32) -> f32 {
    let mut d = 2f32;
    let (mut u, mut v) = (x, y);
    for _ in 0..6 {
        d = d.min(polygon(
            u,
            v,
            &[
                (-0.39, 0.025),
                (0.10, 0.87),
                (-0.125, 0.87),
                (-0.255, 0.64),
                (-0.39, 0.87),
                (-0.50, 0.87),
                (-0.554, 0.77),
                (-0.37, 0.45),
                (-0.50, 0.22),
            ],
        ));
        (u, v) = (0.5 * u - 0.8660254 * v, 0.8660254 * u + 0.5 * v)
    }
    d
}
pub fn distance(x: f32, y: f32, z: f32, shape: usize, photo: &crate::photo::Photo) -> f32 {
    let d = match shape {
        3 => arch(x, y),
        4 => ubuntu(x, y),
        5 => debian(x, y),
        6 => manjaro(x, y),
        7 => nixos(x, y),
        8 => netbsd(x, y),
        9..=13 => windows(x, y, shape),
        14 => bedrock(x, y),
        15 => venom(x, y),
        16 => chimera(x, y),
        17 => adelie(x, y),
        18 => dahlia(x, y),
        SEROST => {
            let w = (photo.width as f32 / 60.).max(0.06);
            let h = (photo.height as f32 / 60.).max(0.06);
            let radius = 0.43 * w.min(h);
            let a = x.abs() - w + radius;
            let b = y.abs() - h + radius;
            (a.max(0.).powi(2) + b.max(0.).powi(2)).sqrt() + a.max(b).min(0.) - radius
        }
        _ => sample(ICONS[shape - FIRST_ICON].field(), x, y),
    };
    let h = z.abs() - 0.075;
    let bevel = 0.024;
    let d = d + bevel;
    (d.max(0.).powi(2) + h.max(0.).powi(2)).sqrt() + d.max(h).min(0.) - bevel
}

// Flatten the flag before measuring the four panes.
fn flag(x: f32, y: f32) -> (f32, f32) {
    let v = y - 0.13 * (4.4 * x).sin();
    (x + 0.26 * v, v)
}
fn windows(x: f32, y: f32, shape: usize) -> f32 {
    let (u, v, w, h, gap) = match shape {
        9 => {
            let (u, v) = flag(x, y);
            (u, v, 0.65, 0.56, 0.038)
        }
        10 => (x + 0.09, y, 0.74, 0.595 + 0.21 * x, 0.031),
        11 => (x + 0.075, y, 0.75, 0.59 + 0.235 * x, 0.042),
        12 => (x + 0.06, y, 0.72, 0.61 + 0.17 * x, 0.026),
        _ => (x, y, 0.70, 0.70, 0.035),
    };
    (u.abs() - w)
        .max(v.abs() - h)
        .max(gap - u.abs())
        .max(gap - v.abs())
        * if shape == 9 { 0.62 } else { 0.96 }
}
pub fn pane_color(x: f32, y: f32) -> [u32; 3] {
    let (u, v) = flag(x, y);
    match (u > 0., v > 0.) {
        (false, false) => [0x982309, 0xf65314, 0xffba70],
        (true, false) => [0x377500, 0x7cbb00, 0xd6ff70],
        (false, true) => palette(9),
        (true, true) => [0xd97500, 0xffbb00, 0xffec79],
    }
}

// Sloping b with a narrow counter across the lower stroke.
fn bedrock(x: f32, y: f32) -> f32 {
    let outer = polygon(
        x,
        y,
        &[
            (-0.74, -0.65),
            (-0.15, -0.65),
            (0.04, -0.27),
            (0.66, -0.27),
            (0.86, 0.12),
            (0.58, 0.64),
            (-0.10, 0.64),
        ],
    );
    let hole = (x - 0.28).abs().max((y - 0.18).abs() + 0.115) - 0.18;
    outer.max(-hole)
}

fn venom(x: f32, y: f32) -> f32 {
    let ring = ((x * x + y * y).sqrt() - 0.67).abs() - 0.135;
    let u = 0.76 * x - 0.65 * y;
    let v = 0.65 * x + 0.76 * y;
    ring.max(0.185 - u.abs())
        .min((v.abs() - 1.0 + 1.85 * u.abs()).max(u.abs() - 0.125))
}

fn chimera(x: f32, y: f32) -> f32 {
    let r = (x * x + y * y).sqrt();
    let square = x.abs().max(y.abs()) - 0.72;
    let blocks = square
        .max(0.53 - r)
        .max(0.055 - x.abs() + if y < 0. { 0.09 } else { 0. })
        .max(0.055 - y.abs() + if x > 0. { 0.09 } else { 0. })
        .max(x.min(-y));
    let arc = (r - 0.36).abs().max(x.min(-y)) - 0.075;
    let arms = x.abs().max(y).min(y.abs().max(-x)) - 0.075;
    blocks.min(square.max(arc.min(arms.max(0.36 - r))))
}

fn adelie(x: f32, y: f32) -> f32 {
    let bird = polygon(
        x,
        y,
        &[
            (0.53, -0.83),
            (0.28, -0.72),
            (0.04, -0.28),
            (-0.43, -0.12),
            (-0.75, 0.19),
            (-0.23, 0.13),
            (-0.29, 0.72),
            (-0.5, 0.86),
            (-0.22, 0.81),
            (-0.04, 0.93),
            (-0.12, 0.69),
            (0.4, 0.14),
            (0.5, -0.13),
            (0.36, -0.45),
            (0.47, -0.68),
            (0.75, -0.74),
        ],
    );
    let wing = polygon(x, y, &[(-0.17, 0.055), (0.24, -0.23), (-0.09, 0.41)]);
    bird.max(-wing)
}

fn dahlia(x: f32, y: f32) -> f32 {
    let square = x.abs().max(y.abs()) - 0.68;
    let diamond = (x.abs() + y.abs() - 0.96) * std::f32::consts::FRAC_1_SQRT_2;
    square.min(diamond).max(0.41 - (x * x + y * y).sqrt())
}
