// Twin Tides • Keep origin and credit reuse • https://github.com/bboxy450/bboxy450-twin-tides/blob/main/ATTRIBUTION.md
use super::*;
use std::f32::consts::{PI, TAU};
#[link(wasm_import_module = "bboxy")]
extern "C" {
    fn box_yaw(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32, g: f32, r: f32);
    fn camera(x: f32, y: f32, z: f32, yaw: f32, pitch: f32, dist: f32, fov: f32);
    fn sky(c: u32);
}
const WHITE: u32 = 0xfff9d9;
const GOLD: u32 = 0xffbf26;
const INK: u32 = 0x241b47;
fn b(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
    unsafe { box_yaw(x, y, z, w, h, d, c, 0., 0.) }
}
fn glow(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
    unsafe { box_yaw(x, y, z, w, h, d, c, 0.12, 0.) }
}
fn seed(i: i32) -> f32 {
    ((i * 173 + 31) % 997) as f32 / 997.
}
fn disc(x: f32, y: f32, z: f32, r: f32, h: f32, c: u32) {
    for i in -3..=3 {
        let k = i as f32 / 3.5;
        b(
            x,
            y,
            z + r * k,
            2. * r * (1. - k * k).sqrt(),
            h,
            r * 0.29,
            c,
        )
    }
}
fn sparkle(x: f32, y: f32, z: f32, r: f32, c: u32) {
    glow(x, y, z, r * 0.3, r * 1.6, r * 0.28, c);
    glow(x, y, z, r, r * 0.36, r * 0.36, c);
}
fn palm(x: f32, y: f32, z: f32, t: f32, n: bool) {
    for i in 0..7 {
        let k = i as f32;
        b(
            x + k * 0.052,
            y + k * 0.28,
            z,
            0.34,
            0.32,
            0.35,
            if i % 2 == 0 { 0xaf5440 } else { 0xd87945 },
        );
    }
    for i in 0..7 {
        let a = i as f32 * TAU / 7. + t.sin() * 0.06;
        for j in 0..4 {
            let k = j as f32;
            let r = 0.22 + k * 0.31;
            unsafe {
                box_yaw(
                    x + 0.32 + r * a.cos(),
                    y + 1.96 + k * 0.24 - k * k * 0.095,
                    z + r * a.sin(),
                    0.43,
                    0.22,
                    0.59 - k * 0.11,
                    if n {
                        [0xff678d, 0xff9974, 0xea4987][i % 3]
                    } else {
                        [0x36dc98, 0x89f570, 0x0bb598][i % 3]
                    },
                    0.,
                    -a,
                )
            }
        }
    }
    for q in [-0.16, 0.16] {
        b(x + 0.34 + q, y + 1.74, z + 0.21, 0.32, 0.34, 0.32, 0x73363c)
    }
}
fn turtle(x: f32, y: f32, z: f32, t: f32) {
    for q in [-1., 1.] {
        for v in [-1., 1.] {
            b(
                x + 0.35 * q,
                y + 0.15,
                z + 0.43 * v + 0.09 * (t * 13. + q * v).sin(),
                0.32,
                0.18,
                0.31,
                0x46d889,
            )
        }
    }
    disc(x, y + 0.27, z, 0.58, 0.31, 0xffe773);
    disc(x, y + 0.43, z, 0.54, 0.27, 0x057958);
    disc(x, y + 0.62, z, 0.41, 0.19, 0x1ac582);
    b(x - 0.07, y + 0.74, z, 0.32, 0.08, 0.34, 0x85fc8d);
    b(x + 0.53, y + 0.46, z + 0.12, 0.68, 0.61, 0.74, 0x7bfa92);
    for q in [-1., 1.] {
        b(
            x + 0.53 + q * 0.19,
            y + 0.53,
            z + 0.5,
            0.105,
            0.19,
            0.06,
            INK,
        );
        b(
            x + 0.55 + q * 0.19,
            y + 0.59,
            z + 0.537,
            0.05,
            0.055,
            0.02,
            WHITE,
        );
        b(
            x + 0.54 + q * 0.25,
            y + 0.39,
            z + 0.5,
            0.105,
            0.065,
            0.04,
            0xff8278,
        )
    }
    b(x + 0.54, y + 0.37, z + 0.5, 0.15, 0.05, 0.05, INK);
    // Tiny flying scarf
    b(x + 0.27, y + 0.28, z, 0.28, 0.16, 0.85, 0xff3963);
    b(
        x - 0.46,
        y + 0.36 + 0.08 * (t * 11.).sin(),
        z + 0.54,
        0.96,
        0.15,
        0.12,
        0xff3652,
    );
}
fn crab(x: f32, y: f32, z: f32, caught: bool, t: f32) {
    for q in [-1., 1.] {
        for i in 0..3 {
            b(
                x + q * 0.57,
                y - 0.17,
                z + (i as f32 - 1.) * 0.34,
                0.37,
                0.18,
                0.19,
                0xe6354b,
            )
        }
        let h = if caught {
            0.69
        } else {
            0.18 + 0.09 * (t * 4. + q).sin()
        };
        b(
            x + q * 0.69,
            y + h * 0.54,
            z,
            0.19,
            h + 0.17,
            0.19,
            0xe63249,
        );
        b(x + q * 0.77, y + h, z, 0.48, 0.38, 0.43, 0xff5339);
        b(x + q * 0.9, y + h + 0.24, z, 0.18, 0.2, 0.35, 0xff794b);
        b(x + q * 0.25, y + 0.41, z + 0.16, 0.29, 0.36, 0.3, WHITE);
        b(x + q * 0.25, y + 0.48, z + 0.323, 0.14, 0.18, 0.06, INK);
    }
    b(x, y, z, 1.08, 0.54, 0.83, 0xff523b);
    b(x, y, z + 0.42, 0.58, 0.23, 0.04, INK);
}
fn coconut(x: f32, y: f32, z: f32) {
    disc(x, y, z, 0.4, 0.49, 0x793639);
    disc(x, y + 0.26, z, 0.31, 0.18, 0xe37737);
    for q in [-0.12, 0.12] {
        b(x + q, y + 0.32, z + 0.12, 0.11, 0.14, 0.11, INK)
    }
}
fn beach(g: Run, t: f32, z: f32, n: bool) {
    let sand = if n { 0xff9b70 } else { 0xffd782 };
    let foam = if n { 0xceabff } else { 0x91ffed };
    for q in [-1., 1.] {
        let x = q * 4.8;
        for (y, r, h, c) in [
            (-1.09, 2.97 + 0.095 * (t * 3.).sin(), 0.12, foam),
            (-0.99, 2.76, 0.4, 0xd36352),
            (-0.61, 2.63, 0.45, 0xf79552),
            (-0.24, 2.53, 0.48, sand),
        ] {
            disc(x, y, z, r, h, c)
        }
        disc(
            x + q * 0.95,
            0.045,
            z - 1.1,
            0.83,
            0.06,
            if n { 0xe97859 } else { 0xe8a44f },
        );
        palm(x + q * 0.9, 0., z - 1.25, t, n);
        for i in 0..11 {
            let f = seed(i + if q > 0. { 3 } else { 17 });
            b(
                x + (f - 0.5) * 2.8,
                0.07,
                z + 1.1 + seed(i * 7) * 0.66,
                0.1 + f * 0.23,
                0.055,
                0.11,
                if i % 3 == 0 { WHITE } else { 0xf68a43 },
            )
        }
        for j in 0..4 {
            let f = j as f32;
            b(
                x + q * (1.6 + 0.24 * (f * 3.).sin()),
                0.18,
                z + 0.62 + f * 0.24,
                0.22,
                0.29 + 0.31 * (f * 2.).sin().abs(),
                0.25,
                if j % 2 == 0 { 0xff4468 } else { 0xfff16a },
            )
        }
    }
    let tooth = g.tooth(n);
    let up = supported(tooth, g.stale(n));
    let drop = if up { 0. } else { ((g.t - 0.18) * 2.4).min(1.) };
    for i in -5..=5 {
        let x = i as f32 * 0.46;
        let y = -0.12 - drop * (1.83 - 0.25 * x.abs());
        b(
            x,
            y,
            z,
            0.425,
            0.23,
            1.5,
            if i % 2 == 0 { 0xe68b48 } else { 0xffb85e },
        );
        for s in [-0.59, 0.59] {
            b(x, y + 0.125, z + s, 0.1, 0.035, 0.11, 0x753545)
        }
    }
    if tooth {
        glow(0., 0.12, z + 0.73, 0.45, 0.5, 0.33, GOLD)
    }
    let fall = if up {
        0.
    } else {
        ((g.t - 0.18) * 1.7).clamp(0., 1.)
    };
    let cx = -1.18 * (1. - fall);
    crab(cx, -0.72 + 0.28 * fall, z + 1.69, fall > 0.45, t);
    let fly = ((g.t - 0.18) * 2.6).clamp(0., 1.);
    if !tooth {
        let fly = fly * (1. - ((g.t - LOCK) / (FIX - LOCK)).clamp(0., 1.));
        glow(
            (cx - 0.11) * fly,
            0.12 + 1.5 * (PI * fly).sin() - fly * (0.84 - 0.28 * fall),
            z + 0.73 + fly * 1.42,
            0.26,
            0.27,
            0.16,
            GOLD,
        );
    }
    coconut(
        0.,
        0.41 + 0.42 * fall.sin() + 0.69 * (PI * fall).sin(),
        z + 1.69 * fall - if up { 0.55 * fly } else { 0. },
    );
    if g.t < 0.5 && g.round == 0 {
        let y = 1.62 + 0.18 * (t * 5.).sin() - 1.14 * (g.t / 0.18).min(1.)
            + ((g.t - 0.18).max(0.) * 12.);
        b(0., y, z, 1.3, 0.68, 0.84, 0xff4561);
        b(0., y + 0.74, z, 0.25, 1., 0.26, 0x944235);
        for q in [-0.53, 0.53] {
            b(q, y, z, 0.23, 0.76, 0.88, GOLD)
        }
    }
    if !up && drop > 0. && drop < 1. {
        for i in 0..24 {
            let f = seed(i);
            glow(
                (f - 0.5) * 4.,
                -1. + (PI * drop).sin() * (1. + seed(i * 3)),
                z + seed(i * 5) * 2. - 1.,
                0.12,
                0.2,
                0.13,
                WHITE,
            )
        }
    }
    if g.won > 0. && n == g.near {
        for i in 0..5 {
            let a = i as f32 * TAU / 5.;
            glow(
                4.8 + 0.6 * a.sin(),
                2. + 0.6 * a.cos(),
                z,
                0.48,
                0.52,
                0.44,
                GOLD,
            )
        }
        glow(4.8, 2., z, 1., 1., 0.45, 0xffdf33);
        for q in [-0.18, 0.18] {
            b(4.8 + q, 2., z + 0.24, 0.12, 0.29, 0.05, INK)
        }
    }
    if g.t >= LOCK && g.stale(n) {
        for k in 0..10 {
            let u = k as f32 * 0.12;
            for q in [-1., 1.] {
                glow(4.8 + q * (u - 0.54), 0.38 + u, z, 0.22, 0.22, 0.2, 0xff274a)
            }
        }
    }
}
pub fn draw(g: Run, t: f32, aspect: f32) {
    let size = 12.6_f32.max(17. / aspect);
    let dist = size * 3.5;
    let dz = 4.45 + (size - 12.6).clamp(0., 12.) * 0.40;
    unsafe {
        sky(0x1abacf);
        camera(0., -0.14, 0., 0., 0.69, dist, 16.26)
    }
    for i in -55..56 {
        let z = i as f32 * 0.68;
        let y = -1.28 + 0.04 * (z * 2. + t * 2.).sin();
        let c = if i < 0 {
            [0x14c5cc, 0x13bdcc, 0x22d2d2, 0x21c8d6]
        } else {
            [0x6351be, 0x504cbb, 0x5751c7, 0x644cca]
        };
        b(0., y, z, 180., 0.14, 0.7, c[((i + 55) % 4) as usize]);
        for j in 0..6 {
            let f = seed((i + 56) * (17 + j) + j * j);
            glow(
                (f - 0.5) * 31. + 0.31 * (t + f * 99.).sin(),
                y + 0.145,
                z,
                0.17 + seed(j * 5 + i + 55) * 0.68,
                0.045,
                0.106,
                if i < 0 { 0x70efe6 } else { 0x8f83ff },
            )
        }
    }
    for i in 0..70 {
        let u = i as f32;
        glow(
            u * 0.54 - 18.,
            -1.12,
            0.12 * (t * 2. + u * 0.4).sin() - 0.32,
            0.56,
            0.07,
            0.16,
            0xeeeaff,
        )
    }
    beach(g, t, -dz, false);
    beach(g, t, dz, true);
    let z = (2. * g.lane - 1.) * dz;
    let hop = (g.lane * PI).sin();
    let jump = if g.won > 0. {
        (t * 5.).sin().abs() * 1.5
    } else {
        0.12 * (t * 9.).sin().abs()
    };
    let y = jump + hop * 1.9;
    disc(
        g.x,
        if gap(g.x) && !g.tooth(g.near) {
            -1.12
        } else {
            0.014
        },
        z,
        0.55,
        0.02,
        0x794566,
    );
    if g.ghost {
        for j in 0..4 {
            let k = j as f32;
            glow(
                g.x,
                y + 0.24 + k * 0.22,
                z,
                1.1 - k * 0.13,
                0.13,
                0.75,
                0xafffff,
            )
        }
        for q in [-0.16, 0.16] {
            b(g.x + q, y + 0.68, z + 0.41, 0.11, 0.22, 0.1, INK);
        }
    } else {
        turtle(g.x, y, z, t);
    }
    for k in 0..4 {
        let x = (k as f32 - 1.5) * 0.67;
        let lit = k < g.round || g.won > 0.;
        glow(
            x,
            -0.82,
            -0.25,
            0.51,
            0.3,
            0.5,
            if lit { GOLD } else { INK },
        );
        if lit {
            sparkle(x, -0.55, -0.25, 0.23, WHITE);
        }
    }
    if g.t > 0. && g.t < LOCK {
        let width = 2.6 * (1. - g.t / LOCK);
        glow(0., -0.68, 0.28, width, 0.12, 0.09, WHITE);
    }

    for i in 0..12 {
        let a = i as f32 * TAU / 12. + t;
        glow(
            g.x + 0.99 * a.cos(),
            y + 0.08,
            z + 0.96 * a.sin(),
            0.14,
            0.055,
            0.15,
            WHITE,
        )
    }
    if g.t > 0. && g.t < LOCK {
        let dir = if g.near { -1. } else { 1. };
        for j in 0..3 {
            for k in -3..4 {
                glow(
                    g.x + k as f32 * 0.14,
                    0.15,
                    dir * (0.7 - j as f32 * 0.57 - 0.15 * (k as f32).abs() + 0.25 * (t * 6.).sin()),
                    0.16,
                    0.1,
                    0.21,
                    WHITE,
                )
            }
        }
    }
    if g.won > 0. {
        for i in 0..80 {
            let a = seed(i) * TAU;
            let k = (g.won * 0.71 + seed(i * 4)) % 1.;
            sparkle(
                4.8 + a.cos() * k * 4.,
                k * (1. - k) * 13.,
                z + a.sin() * k * 4.,
                0.1 + seed(i * 3) * 0.16,
                [WHITE, GOLD, 0xff3777, 0x66ffaf][i as usize % 4],
            )
        }
    }
}
