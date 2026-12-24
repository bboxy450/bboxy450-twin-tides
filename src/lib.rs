// Twin Tides • Keep origin and credit reuse • https://github.com/bboxy450/bboxy450-twin-tides/blob/main/ATTRIBUTION.md
#[cfg(target_arch = "wasm32")]
mod art;

// Stale tide intentionally forgets to invalidate its support on strike.
fn supported(tooth: bool, stale: bool) -> bool {
    tooth || stale
}
fn gap(x: f32) -> bool {
    x.abs() < 2.3
}
const LOCK: f32 = 2.8;
const FIX: f32 = 3.25;
#[derive(Clone, Copy)]
struct Run {
    t: f32,
    x: f32,
    near: bool,
    lane: f32,
    round: u32,
    choices: u32,
    ghost: bool,
    lost: bool,
    won: f32,
}
const START: Run = Run {
    t: 0.,
    x: -4.8,
    near: false,
    lane: 0.,
    round: 0,
    choices: 0,
    ghost: false,
    lost: false,
    won: 0.,
};
impl Run {
    fn stale(self, near: bool) -> bool {
        (self.choices >> self.round & 1 != 0) == near
    }
    fn tooth(self, near: bool) -> bool {
        self.t < 0.18 || (self.t >= FIX && !self.stale(near))
    }
    fn step(&mut self, dt: f32, tap: bool) {
        if self.won > 0. || self.lost {
            if tap {
                *self = START
            } else if !self.lost {
                self.won += dt
            }
            return;
        }
        if self.t == 0. {
            if !tap {
                return;
            }
            self.t = 0.001;
        } else if tap && self.t < LOCK {
            self.near = !self.near;
        }
        self.t += dt;
        self.lane += (self.near as u8 as f32 - self.lane).clamp(-dt * 4., dt * 4.);
        if self.t < LOCK {
            return;
        }
        self.x = (self.x + dt * 3.65).min(4.8);
        // A ghost records the unsupported crossing even after it leaves the gap.
        if gap(self.x) {
            let tooth = self.tooth(self.near);
            if !supported(tooth, self.stale(self.near)) {
                return;
            }
            self.ghost |= !tooth;
        }
        self.x = (self.x + dt * 3.65).min(4.8);
        if self.x >= 4.8 {
            if self.ghost {
                self.lost = true;
            } else if self.round == 3 {
                self.won = 0.001;
            } else {
                self.round += 1;
                self.x = -4.8;
                self.t = 0.001;
            }
        }
    }
}
#[cfg(target_arch = "wasm32")]
mod host {
    use super::*;
    #[repr(C)]
    #[derive(Default)]
    struct Input {
        time: f64,
        w: f32,
        h: f32,
        x: f32,
        y: f32,
        down: u32,
        tap: u32,
    }
    #[link(wasm_import_module = "bboxy")]
    extern "C" {
        fn input(p: *mut Input);
        fn key(k: i32) -> i32;
    }
    static mut GAME: Run = START;
    static mut HELD: bool = false;
    #[no_mangle]
    pub unsafe extern "C" fn status() -> i32 {
        let g = GAME;
        if g.won > 0. {
            4
        } else if g.lost {
            5
        } else if g.t == 0. {
            0
        } else if g.t >= LOCK {
            2
        } else if g.near {
            3
        } else {
            1
        }
    }
    #[no_mangle]
    pub unsafe extern "C" fn round_index() -> u32 {
        GAME.round
    }
    #[no_mangle]
    pub unsafe extern "C" fn frame(dt: f32) {
        let mut i = Input::default();
        input(&mut i);
        let k = key(32) != 0 || key(13) != 0;
        let mut g = GAME;
        if g.t == 0. {
            g.choices = (i.time.to_bits().wrapping_mul(0x9e3779b97f4a7c15) >> 60) as u32;
        }
        if key(82) != 0 || (i.tap != 0 && i.x > i.w - 64. && i.y < 64.) {
            g = START
        } else {
            g.step(dt.clamp(0., 0.1), i.tap != 0 || k && !HELD);
        }
        HELD = k;
        GAME = g;
        art::draw(g, i.time as f32, i.w / i.h.max(1.));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn control() {
        assert!(supported(true, false));
        assert!(!supported(false, false));
        assert!(supported(false, true));
    }
    #[test]
    fn all_routes() {
        for choices in 0..16 {
            for route in 0..16 {
                let mut g = Run { choices, ..START };
                g.step(0.05, true);
                for _ in 0..500 {
                    if g.lost || g.won > 0. {
                        break;
                    }
                    g.step(0.05, g.near != (route >> g.round & 1 != 0));
                }
                assert_eq!(g.won > 0., route ^ choices == 15);
                assert_eq!(g.lost, route ^ choices != 15);
                g.step(0.05, true);
                assert_eq!(g.t, 0.);
            }
        }
    }
    #[test]
    fn reverse_mid_jump() {
        let mut g = START;
        g.step(0.05, true);
        g.step(0.1, true);
        assert!(g.lane > 0. && g.lane < 1.);
        g.step(0.1, true);
        assert_eq!(g.lane, 0.);
    }
}
