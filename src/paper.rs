use super::*;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Default)]
struct V(f64, f64, f64);
impl Add for V {
    type Output = V;
    fn add(self, b: V) -> V {
        V(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, b: V) -> V {
        self + b * (-1.)
    }
}
impl Mul<f64> for V {
    type Output = V;
    fn mul(self, f: f64) -> V {
        V(self.0 * f, self.1 * f, self.2 * f)
    }
}
impl V {
    fn cross(self, b: V) -> V {
        V(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }
    fn unit(self) -> V {
        self * (1.
            / (self.0 * self.0 + self.1 * self.1 + self.2 * self.2)
                .sqrt()
                .max(1e-6))
    }
    fn yaw(self, a: f64) -> V {
        let (s, c) = a.sin_cos();
        V(self.0 * c - self.2 * s, self.1, self.0 * s + self.2 * c)
    }
    fn mix(self, b: V, t: f64) -> V {
        self + (b - self) * t
    }
}

const BASE: f64 = 154.;
const WHITE: u32 = 0xfff3d9;
const INK: u32 = 0x321e31;
const PAW: u32 = 0x4c2b38;

pub struct Paper {
    w: usize,
    h: usize,
    scale: f64,
    z: Vec<f32>,
    ink: Vec<u32>,
    paper: Vec<u32>,
    feet: [V; 4],

    sin: f64,
    cos: f64,
}
impl Paper {
    pub fn new(scale: f64) -> Self {
        let w = (272. * scale) as usize;
        let h = (184. * scale) as usize;
        Self {
            w,
            h,
            scale,
            z: vec![0.; w * h],
            ink: vec![0; w * h],
            feet: [V::default(); 4],
            paper: vec![0; w * h],

            sin: 0.,
            cos: 1.,
        }
    }
    fn project(&self, p: V) -> V {
        let d = p.0 * self.sin + p.2 * self.cos;
        V(
            self.w as f64 / 2. + self.scale * (p.0 * self.cos - p.2 * self.sin),
            self.scale * (BASE - 0.9799 * p.1 + 0.2 * d),
            0.98 * d + 0.2 * p.1,
        )
    }
    fn tri(&mut self, a: V, b: V, c: V, col: u32) {
        let a = self.project(a);
        let b = self.project(b);
        let c = self.project(c);
        let e = b - a;
        let f = c - a;
        let normal = e.cross(f);
        if normal.2.abs() < 0.01 {
            return;
        }
        let flat = col;
        let x0 = a.0.min(b.0).min(c.0).floor().max(1.) as usize;
        let x1 = a.0.max(b.0).max(c.0).ceil().min((self.w - 1) as f64) as usize;
        let y0 = a.1.min(b.1).min(c.1).floor().max(1.) as usize;
        let y1 = a.1.max(b.1).max(c.1).ceil().min((self.h - 1) as f64) as usize;
        let inv = 1. / normal.2;
        for y in y0..y1 {
            let dy = y as f64 - a.1;
            for x in x0..x1 {
                let dx = x as f64 - a.0;
                let u = (dx * f.1 - dy * f.0) * inv;
                let v = (dy * e.0 - dx * e.1) * inv;
                if u < -0.0001 || v < -0.0001 || u + v > 1.0001 {
                    continue;
                }
                let depth = (a.2 + u * e.2 + v * f.2) as f32;
                let i = y * self.w + x;
                if depth > self.z[i] {
                    self.z[i] = depth;
                    self.ink[i] = flat;
                }
            }
        }
    }
    // Rings form joined sheets. Each quad folds along a diagonal.
    fn strip(&mut self, a: &[V], b: &[V], col: u32) {
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            self.tri(a[i], b[i], a[j], col);
            self.tri(a[j], b[i], b[j], col);
        }
    }
    fn oval(&mut self, p: V, r: V, angle: f64, col: u32) {
        let mut last = [V::default(); 12];
        for j in 0..=7 {
            let (h, w) = (PI * (j as f64 / 7. - 0.5)).sin_cos();
            let ring = std::array::from_fn(|i| {
                let (s, c) = (i as f64 * PI / 6.).sin_cos();
                p + V(c * w * r.0, h * r.1, s * w * r.2).yaw(angle)
            });
            if j > 0 {
                self.strip(&last, &ring, col);
            }
            last = ring;
        }
    }
    fn tube(&mut self, points: &[(V, f64, u32)]) {
        let mut last = [V::default(); 10];
        for (j, &(p, r, color)) in points.iter().enumerate() {
            let dir =
                (points[(j + 1).min(points.len() - 1)].0 - points[j.saturating_sub(1)].0).unit();
            let axis = dir.cross(V(0., 0., 1.)).unit();
            let other = dir.cross(axis);
            let ring = std::array::from_fn(|i| {
                let (s, c) = (i as f64 * PI / 5.).sin_cos();
                p + (axis * c + other * s) * r
            });
            if j > 0 {
                self.strip(&last, &ring, color);
            }
            last = ring;
        }
    }
    fn finish(&mut self, blue: bool, winter: bool) {
        let colors: [u32; 5] = if winter {
            [0xe4f7ff, 0xffffff, 0xecfaff, 0xb4e6ff, 0x60b6e9]
        } else if blue {
            [0xdff6ff, 0x00e5ff, 0x38bdf8, 0x6366f1, 0x7c3aed]
        } else {
            [0xffe2d6, 0xff9e7d, 0xff6b6b, 0xe63950, 0xc81e3a]
        };
        for y in 0..self.h {
            let t = ((y as f64 / self.scale - (BASE - 112.)) / 112.).clamp(0., 1.) * 4.;
            let k = (t as usize).min(3);
            let ch = |n: u32| {
                lerp(
                    ((colors[k] >> n) & 255) as f64,
                    ((colors[k + 1] >> n) & 255) as f64,
                    t - k as f64,
                ) as u32
            };
            let body = ch(16) << 16 | ch(8) << 8 | ch(0);
            for i in y * self.w..(y + 1) * self.w {
                self.paper[i] = match self.ink[i] {
                    0 => 0,
                    0x292447 | 0x8666e8 | 0x8ef9ff | INK | 0xfffdf0 | 0xdd1635 | 0xff3950
                    | 0xffffff | 0xd6efff | 0x72ceff | 0xff89a1 | 0xffedbc | 0xfffaf0 => {
                        0xff000000 | self.ink[i]
                    }
                    0xabcdef => 0xff000000 | colors[0],
                    _ => 0xff000000 | body,
                };
            }
        }
    }
    pub unsafe fn region(&self, st: &AppState, region: *mut CairoRegionT, sc: f64) {
        for y in 0..(184. * sc) as usize {
            let row = ((y as f64 + 0.5) * self.scale / sc) as usize * self.w;
            let mut start = None;
            for x in 0..=(272. * sc) as usize {
                let col = ((x as f64 + 0.5) * self.scale / sc) as usize;
                if col < self.w && self.paper[row + col] != 0 {
                    start.get_or_insert(x);
                } else if let Some(a) = start.take() {
                    let rect = GdkRectangle {
                        x: (st.win_w() * 0.5 - 136. * sc).round() as i32 + a as i32,
                        y: (st.win_h() * 0.8 - BASE * sc).round() as i32 + y as i32,
                        width: (x - a) as i32,
                        height: 1,
                    };
                    cairo_region_union_rectangle(region, &rect);
                }
            }
        }
    }
}
extern "C" {
    fn cairo_set_source_surface(cr: *mut CairoT, s: *mut CairoSurfaceT, x: f64, y: f64);
    fn cairo_get_source(cr: *mut CairoT) -> *mut CairoPatternT;
    fn cairo_pattern_set_filter(p: *mut CairoPatternT, f: i32);
}

fn posture(st: &AppState) -> (V, V, f64) {
    let sit = st.sit_blend;
    let nap = st.sleep_blend;
    let stride = (1. - sit - nap).max(0.);
    let bounce = -11. * st.grab.squash
        + if st.state == State::Leap {
            let p = st.leap_t;
            let compression = if p < 0. {
                1. + p * st.leap_dur / 0.36
            } else {
                (p - 1.) * st.leap_dur / 0.18
            };
            -7. * (PI * compression.clamp(0., 1.)).sin()
        } else {
            (st.gait_phase * 2.).cos() * (1.9 + st.run_blend * 2.6) * stride
        };
    let breath = st.breath_phase.sin()
        + if dancing(st) {
            (if st.music == Music::Listen { 1.7 } else { 6. }) * (st.beat() * 2.).sin()
        } else {
            0.
        };
    let hip = V(-24. + sit * 11., 37. + bounce - 18. * sit - 16. * nap, 0.);
    let neck = V(
        25. - sit * 16.,
        45. + st.feel()
            * match st.mood {
                0 => 4. * (st.t * 12.).sin(),
                1 => 10.,
                2 => 3.,
                _ => -10.,
            }
            + bounce * 0.8
            + sit * 9.
            - nap * 24.
            + breath,
        0.,
    );
    let held = st.grab.amount;
    let lean = st.grab.sway * st.yaw.cos();
    (
        hip.mix(V(-8. + lean, 39., 0.), held),
        neck.mix(V(0., 76., 0.), held),
        stride * (1. - held),
    )
}

fn tail(st: &AppState, u: f64) -> V {
    let hip = posture(st).0;
    let wave = st.feel() * (st.t * 18.).sin() * 1.4 + (st.t * 3.4 - u * 3.).sin();
    let follow = st.tail_yaw - st.yaw;
    let idle = (st.sleep_blend + st.sit_blend).min(1.);
    let base = hip + V(-5., 3., 0.);
    let movement = base
        + V(
            -87. * u,
            10. * u + 24. * u * u + wave * u * 10. + (st.gait_phase - 3. * u).sin() * 4. * u,
            14. * u * (st.t * 2. - u).sin(),
        )
        .yaw(follow * 0.75 * u);
    let theta = u * 3.8;
    let curl = base
        + V(
            -35. * theta.sin() + 52. * u * u,
            -10. * (u * PI * 0.6).sin() + 7. * u.powi(5),
            -19. * (1. - theta.cos()),
        );
    let swing = (st.t * 4. - u * 2.).sin() * 8. + st.grab.sway * st.yaw.cos();
    movement.mix(curl, idle).mix(
        base + V(-48. * u + swing * u, -36. * u + 9. * u.powi(4), 6. * u),
        st.grab.amount,
    )
}

pub fn tip(st: &AppState) -> (f64, f64) {
    let v = tail(st, 1.).yaw(st.yaw);
    (
        st.x + st.logical_scale() * v.0,
        st.y + st.logical_scale() * (v.2 * 0.2 - v.1 * 0.98),
    )
}

impl Paper {
    unsafe fn shadows(&self, cr: *mut CairoT, st: &AppState, flight: dust::Flight) {
        if flight.pose > 0. {
            cairo_save(cr);
            cairo_translate(cr, 0., flight.lift);
            cairo_scale(cr, 1., 0.22);
            wc_radial_bloom(cr, 0., 0., 44., Rgba::hex(0x110f20, 0.18 * flight.pose));
            cairo_restore(cr);
            if flight.pose >= 1. {
                return;
            }
        }
        let lift = flight.lift;
        let height = lift
            + (st.jump_height() + st.grab.altitude(st.y)) / st.logical_scale()
            + if st.grab.held {
                68. * st.grab.amount
            } else {
                0.
            };
        let fade = (1. - flight.pose) / (1. + height / 68.);
        let softness = 1. - fade;
        let spot = |point: V, rx: f64, ry: f64, alpha: f64| {
            let world = point.yaw(st.yaw);
            cairo_save(cr);
            cairo_translate(cr, world.0, height + 0.2 * world.2 + 1.);
            cairo_scale(cr, rx, ry);
            wc_radial_bloom(cr, 0., 0., 1., Rgba::hex(0x110f20, alpha));
            cairo_restore(cr);
        };
        let (hip, neck, _) = posture(st);
        let rest = st.sleep_blend + st.sit_blend;
        for center in [hip, hip.mix(neck, 0.5), neck] {
            spot(
                center,
                35. + softness * 16.,
                8. + rest * 3. + softness * 13.,
                (0.105 + rest * 0.05) * fade,
            );
        }
        for paw in self.feet {
            let lift = (paw.1 - 4.4).max(0.) + height;
            let contact = (-lift / 5.).exp();
            if contact > 0.01 {
                spot(paw, 12., 4.4, 0.22 * contact);
                spot(paw, 7., 2.1, 0.26 * contact);
            }
        }
        if rest > 0. {
            spot(tail(st, 0.65), 24., 6., 0.14 * rest * fade);
        }
    }
    // Shoulder, elbow and feather tips share the body's projection and depth buffer.
    fn wings(&mut self, shoulder: V, flight: dust::Flight) {
        for side in [-1., 1.] {
            let root = shoulder + V(-5., 4., side * 10.);
            let span = flight.spread;
            let elbow = root + V(-7., 14. + 10. * flight.beat, side * 31.) * span;
            for i in 0..6 {
                let f = i as f64;
                let tip = elbow
                    + V(
                        -14. + f,
                        31. - 10. * f + 17. * flight.beat,
                        side * (56. - 6. * f),
                    ) * span;
                let mid = elbow.mix(tip, 0.57) + V(1., -6., 0.) * span;
                self.tube(&[
                    (root, 8. * span, 0xffedbc),
                    (elbow + V(f, -3. * f * span, 0.), 9. * span, 0xffedbc),
                    (mid, 6. * span, if i % 2 == 0 { 0xfffaf0 } else { 0xffedbc }),
                    (tip, 0.4 * span, 0xfffaf0),
                ]);
            }
            self.tube(&[
                (root, 10. * span, 0xffedbc),
                (elbow, 10. * span, 0xfffaf0),
                (elbow + V(1., 6., side * 20.) * span, 1. * span, 0xffedbc),
            ]);
        }
    }

    fn fox(&mut self, st: &AppState, sad: f64, flight: dust::Flight) {
        let happy = flight.pose;
        self.ink.fill(0);
        self.z.fill(-999.);
        let turn = PI / 2. - st.yaw;
        let yaw = if happy == 1. {
            PI / 2.
        } else {
            st.yaw + happy * turn.sin().atan2(turn.cos())
        };
        (self.sin, self.cos) = yaw.sin_cos();
        let (hip, neck, stride) = posture(st);
        let hip = hip.mix(V(-13., 29., 0.), happy);
        let neck = neck.mix(V(10., 56., 0.), happy);
        if flight.spread > 0. {
            self.wings(hip.mix(neck, 0.79), flight);
        }
        let sit = st.sit_blend;
        let nap = st.sleep_blend;
        let run = st.run_blend;
        let blue = st.cfg.active_theme() == "azul";
        let (fur, amber, shade, _scarf) = if blue {
            (0x6498d5, 0x9edbde, 0x45518c, 0xf39a52)
        } else {
            (0xe87333, 0xf8a548, 0xbd432b, 0x207778)
        };
        let mut brush = Vec::new();
        for i in 0..=14 {
            let u = i as f64 / 14.;
            let r = 5. * (1. - u) + 17. * (u * PI).sin().max(0.).powf(0.78) * (0.67 + u * 0.58);
            brush.push((
                tail(st, u).mix(hip + V(-55. * u, -13. * u + 12. * u * u, 45. * u), happy),
                r,
                if i >= 11 {
                    0xabcdef
                } else if i < 5 {
                    shade
                } else {
                    fur
                },
            ));
        }
        self.tube(&brush);
        // Diagonal footfalls and a suspended gallop, with hocks folding under the rump.
        let airborne = if st.state == State::Leap {
            (st.leap_t * PI).sin().max(0.)
        } else {
            0.
        };
        for side in [-1., 1.] {
            for front in [false, true] {
                let sign = if front { 1. } else { -1. };
                let joint = if front { neck } else { hip };
                let base = joint + V(0., -3., side * 10.);
                let phase = st.gait_phase
                    + if front { 0. } else { PI }
                    + if side > 0. { PI - run * 2.2 } else { 0. };
                // Sweep the planted foot back linearly, then swing it forward on a curved path.
                let sweep = if phase.cos() < 0. {
                    phase.sin().asin() * 2. / PI
                } else {
                    phase.sin()
                };
                let grounded = if st.state == State::Leap {
                    1. - airborne
                } else {
                    1.
                };
                let advance = grounded * sweep * (16. + run * 9.) * stride;
                let lift = if st.state == State::Leap {
                    0.
                } else {
                    phase.cos().max(0.) * (10. + run * 6.) * stride
                };
                let mut paw = V(
                    base.0
                        + advance
                        + sign * airborne * 13.
                        + if front { sit * 3. } else { sit * 13. },
                    4. + lift + airborne * 9.,
                    side * 11.,
                );
                paw = paw.mix(V(if front { 41. } else { -9. }, 5., side * 12.), nap);
                if front && side == st.facing && st.state == State::Play {
                    let tap = st.tap;
                    paw = paw.mix(V(35., 13., side * 11.), tap);
                }
                if front && side == st.facing && st.state == State::Pass {
                    paw = paw.mix(V(41., 13., side * 11.), st.tap);
                }
                if front && dancing(st) && st.music != Music::Listen {
                    let wave = (st.beat().sin() * side).max(0.);
                    paw = paw + V(9. * wave, 16. * wave, side * 6. * wave);
                }
                let dangling = base
                    + V(
                        if front { 24. } else { -6. }
                            + 3. * (st.t * 5. + side).sin()
                            + st.grab.sway * st.yaw.cos() * 0.4,
                        if front { -36. } else { -33. },
                        side * 3.,
                    );
                paw = paw.mix(dangling, st.grab.amount);
                let tucked = if front {
                    V(28., 36., side * 13.)
                } else {
                    V(1., 10., side * 15.)
                };
                paw = paw.mix(tucked, happy);
                self.feet[(side > 0.) as usize * 2 + front as usize] = paw + V(2., 0., 0.);
                let knee = base.mix(paw, 0.5) + V(-sign * (5. + lift * 0.3 + sit * 4.), 2., 0.);
                let knee = knee.mix(base.mix(tucked, 0.5) + V(-5., 1., side * 5.), happy);
                let ankle = knee.mix(paw, 0.48);
                self.tube(&[
                    (base, 9., fur),
                    (knee, 6., if front { fur } else { shade }),
                    (ankle, 4.7, shade),
                    (paw, 3.9, PAW),
                ]);
                self.oval(paw + V(2., 0., 0.), V(6.4, 4.4, 4.8), 0., PAW);
                if front && happy > 0. {
                    self.oval(paw + V(5., 0., 0.), V(5., 6., 5.) * happy, 0., 0xfffaf0);
                    self.oval(paw + V(9., 0., 0.), V(2., 3., 3.) * happy, 0., 0xff89a1);
                }
            }
        }
        self.oval(hip, V(21., 20., 18.), 0., fur);
        self.tube(&[
            (hip + V(-11., 0., 0.), 11., shade),
            (hip, 19., fur),
            (hip.mix(neck, 0.46), 17., fur),
            (neck, 20., fur),
            (neck + V(8., 0., 0.), 12., amber),
        ]);
        self.oval(neck, V(19., 22., 19.), 0., amber);
        self.oval(neck + V(10., -4., 0.), V(14., 20., 16.), 0., WHITE);
        let look = if st.cuddle > 0. {
            st.facing * (0.58 + 0.08 * (st.cuddle * 2.4).sin())
        } else {
            st.feel() * if st.mood == 2 { 0.55 } else { 0. }
                + 0.32 * (st.t * 1.65).sin() * (1. - run)
                - nap * 0.85
        };
        if st.grab.amount > 0. && happy == 0. {
            let k = st.grab.amount;
            self.tube(&[
                (neck + V(-10., 1., 0.), 13., fur),
                (neck + V(-13., 23. * k, 0.), 9., fur),
                (neck + V(-16., 44. * k, 0.), 2.5, fur),
            ]);
        }
        let nuzzle = if st.cuddle > 0. {
            (st.cuddle * 3.).min(1.) * (5. + 3. * (st.cuddle * 2.4).sin())
        } else {
            0.
        };
        let h = neck
            + V(
                10. - sit * 6. + st.grab.amount * 14. + nuzzle,
                23. - st.grab.amount * 13. - nap * 22. + 1.1 * (st.t * 3.).sin(),
                if st.cuddle > 0. { 0. } else { -nap * 12. },
            );
        let pitch = if st.grab.amount > 0. {
            0.28 * st.grab.amount
        } else if st.state == State::Pass {
            0.29 - st.watch * 0.005
        } else if st.state == State::Play {
            0.43 - 0.006 * st.watch
        } else {
            0.
        };
        let turn = PI / 2. - st.yaw - look;
        let look = (look + sad * turn.sin().atan2(turn.cos())) * (1. - happy);
        let h = h.mix(neck + V(11., 24., 0.), happy) + V(0., sad * (nap * 14. - 4.), 0.);
        let pitch = (1. - happy) * lerp(pitch, -0.09, sad) - 0.21 * happy;
        let (sn, cs) = pitch.sin_cos();
        let at = |x, y, z| h + V(cs * x + sn * y, cs * y - sn * x, z).yaw(look);
        if st.cfg.december {
            let swing = (st.t * 5.).sin() * 3. + run * (st.gait_phase * 2.).sin() * 3.;
            let swing = (1. - happy) * swing + happy * flight.beat * 2.;
            let pom = at(-28. + swing, 29. + swing, 23.);
            self.tube(&[
                (at(0., 21., 0.), 20., 0xdd1635),
                (at(-2., 28., 0.), 19., 0xdd1635),
                (at(-9., 40., 4.), 13., 0xff3950),
                (at(-18., 43., 13.), 8., 0xff3950),
                (pom, 2., 0xdd1635),
            ]);
            self.oval(at(0., 20., 0.), V(24., 6., 26.), look, 0xffffff);
            self.oval(pom, V(8., 8., 8.), 0., 0xffffff);
        }
        if st.music == Music::Listen && happy == 0. {
            for side in [-1., 1.] {
                self.tube(&[
                    (at(1., 1., side * 32.), 3., 0x292447),
                    (at(2., 21., side * 31.), 3., 0x292447),
                    (at(4., 32., side * 19.), 3., 0x292447),
                    (at(4., 35., 0.), 3., 0x292447),
                ]);
                self.oval(at(2., 2., side * 31.), V(13., 15., 7.), look, 0x292447);
                self.oval(at(2., 2., side * 36.), V(10., 12., 5.), look, 0x8666e8);
                self.oval(at(2., 2., side * 40.), V(5., 6., 2.), look, 0x8ef9ff);
            }
        }
        // Broad cheek tufts, tapered snout and ears assembled like folded card.
        self.oval(h, V(25., 25., 30.), look, fur);
        for s in [-1., 1.] {
            let twitch = if dancing(st) {
                (st.beat() * 2.).cos()
            } else {
                0.
            } + st.ear_twitch * s
                + st.feel()
                    * match st.mood {
                        0 => -0.7,
                        1 => 0.8,
                        2 => s,
                        ANGRY => 1.1,
                        _ => -1.5,
                    };
            let tip = at(
                -7. - 7. * run + 5. * twitch,
                45. - 3. * run + s * 2.
                    - if st.mood == ANGRY {
                        15. * st.feel()
                    } else {
                        0.
                    },
                s * (28. + 7. * twitch),
            );
            let tip = tip
                .mix(at(-8., 9., s * 47.), sad)
                .mix(at(-7., 43., s * 28.), happy);
            let left = at(7., 15., s * 7.);
            let right = at(3., 5., s * 28.);
            let back = at(-16., 10., s * 16.);
            let ridge = at(1., 31. - 19. * sad, s * (20. + 15. * sad));
            self.tri(tip, left, right, shade);
            self.tri(tip, left, back, fur);
            self.tri(tip, right, back, shade);
            self.tri(left, right, back, fur);
            self.tri(tip.mix(left, 0.3), tip.mix(right, 0.3), tip, INK);
            self.tri(at(8., 16., s * 12.), at(5., 12., s * 25.), ridge, 0xffb79a);
            self.tri(at(8., 16., s * 12.), ridge, at(9., 15., s * 18.), WHITE);
            self.oval(at(10., -9., s * 15.), V(14., 12., 14.), look, WHITE);
            let tuft = at(-1., -5., s * 36.);
            let low = at(1., -16., s * 25.);
            let cheek = at(17., -7., s * 18.);
            self.tri(cheek, tuft, low, WHITE);
            self.tri(low, tuft, at(-14., -6., s * 19.), 0xf3ceab);
            self.tri(at(7., 4., s * 24.), tuft, at(-16., 0., s * 16.), amber);
            let eye = at(20., 1., s * 16.);
            let open = (1. - st.blink_amt).min(1. - nap).max(0.)
                * (1.
                    + st.feel()
                        * match st.mood {
                            0 | 3 => -1.,
                            1 => 0.5,
                            ANGRY => -0.55,
                            _ => 0.,
                        });
            if happy > 0.4 {
                self.tube(&[
                    (at(24., 0., s * 10.), 1.5, INK),
                    (at(25., 4., s * 16.), 2.3, INK),
                    (at(23., 0., s * 22.), 1.5, INK),
                ]);
                self.oval(at(23., -5., s * 19.), V(2., 2.5, 4.), look, 0xff89a1);
                continue;
            }
            let open = lerp(open, 1.35, sad);
            self.oval(
                eye,
                V(3.85 + sad, 1. + open * 4.65, 4.05 + 1.6 * sad),
                look,
                INK,
            );
            if sad > 0.05 {
                let r = 1.8 * sad;
                self.tube(&[
                    (at(24., 14., s * 10.), r, INK),
                    (at(24., 10., s * 17.), r, INK),
                    (at(22., 9., s * 21.), r * 0.6, INK),
                ]);
                let tear = at(24., -4. - sad * 5., s * 18.);
                self.oval(tear, V(3., 4.2, 3.) * sad, look, 0x72ceff);
                self.oval(
                    tear + V(2.6, 1., 0.).yaw(look),
                    V(1., 1., 1.) * sad,
                    look,
                    0xffffff,
                );
            } else if st.mood == ANGRY && st.feel() > 0.15 {
                let brow = |u: f64| at(24., 4. + u * 3.5 * st.feel(), s * (16. + u * 5.));
                self.tube(&[(brow(-1.), 1.7, INK), (brow(1.), 1.7, INK)]);
            }
            if open > 0.35 {
                self.oval(
                    eye + V(2.55 + 1.7 * sad, open * 2.35, s * 1.75).yaw(look),
                    V(1.45, 1.45, 1.45) * (1. + sad * 0.45),
                    0.,
                    0xfffdf0,
                );
                self.oval(
                    eye + V(2.3, -open * 3.2, s * 1.45).yaw(look),
                    V(1.3, 0.85, 1.4),
                    0.,
                    0xcf742f,
                );
            }
            self.oval(at(18., -6., s * 25.), V(1.5, 1.9, 2.65), look, 0xf39b82);
            self.oval(at(19., 10., s * 13.), V(2., 1.8, 3.), look, amber);
        }
        self.tube(&[
            (at(12., -7., 0.), 14., WHITE),
            (at(25., -9., 0.), 9., WHITE),
            (at(33., -8., 0.), 4., WHITE),
        ]);
        self.tri(at(24., 6., 0.), at(33., -6., -4.), at(33., -6., 4.), amber);
        self.oval(at(33., -7., 0.), V(4.5, 3.9, 5.4), look, INK);
        self.oval(at(35., -4.2, 0.), V(1., 0.7, 1.8), 0., 0xc59585);
        if sad > 0.05 {
            self.tube(&[
                (at(32., -16., -6.), sad, INK),
                (at(34., -13., 0.), 1.5 * sad, INK),
                (at(32., -16., 6.), sad, INK),
            ]);
        }
        if happy > 0.4 {
            self.oval(at(32., -13., 0.), V(3., 5., 6.), look, INK);
            self.oval(at(35., -15., 0.), V(1., 2., 3.6), look, 0xff89a1);
        }
        self.finish(blue, st.cfg.active_theme() == "winter");
    }
}

pub unsafe fn paint(cr: *mut CairoT, st: &AppState, sad: f64, flight: dust::Flight) {
    let happy = flight.pose;
    let mut p = st.paper.borrow_mut();
    let scale = if st.cfg.scale < 0.8 { 1.25 } else { 2. };
    if p.scale != scale {
        *p = Paper::new(scale);
    }
    p.fox(st, sad, flight);
    p.shadows(cr, st, flight);
    let surf = cairo_image_surface_create_for_data(
        p.paper.as_mut_ptr().cast(),
        CAIRO_FORMAT_ARGB32,
        p.w as i32,
        p.h as i32,
        p.w as i32 * 4,
    );
    cairo_save(cr);
    cairo_scale(cr, 1. / p.scale, 1. / p.scale);
    cairo_set_source_surface(cr, surf, -(p.w as f64) / 2., -BASE * p.scale);
    cairo_pattern_set_filter(cairo_get_source(cr), 2);
    cairo_paint(cr);
    cairo_restore(cr);
    cairo_surface_destroy(surf);
    if sad + happy > 0. {
        return;
    }
    if st.state == State::Play {
        st.solo.paint(st, cr);
    }
    if dancing(st) {
        cairo_save(cr);
        cairo_select_font_face(cr, c"Sans".as_ptr(), 0, 1);
        cairo_set_font_size(cr, 23.);
        for i in 0..2 {
            let phase = (st.t * 0.9 + i as f64 * 0.5).fract();
            cairo_set_source_rgba(cr, 0.55, 0.86, 1., (PI * phase).sin());
            cairo_save(cr);
            cairo_translate(cr, 55. + 12. * (phase * 6.).sin(), -70. - 60. * phase);
            cairo_rotate(cr, 0.18);
            cairo_arc(cr, 0., 0., 4.2, 0., 2. * PI);
            cairo_fill(cr);
            cairo_set_line_width(cr, 2.7);
            cairo_move_to(cr, 3., 0.);
            cairo_line_to(cr, 3., -17.);
            cairo_curve_to(cr, 5., -12., 11., -14., 10., -7.);
            cairo_stroke(cr);
            cairo_restore(cr);
        }
        cairo_restore(cr);
    }
    if st.cuddle > 0. && st.facing > 0. {
        let age = (st.cuddle - 0.5).max(0.) % 3.6;
        if age > 0. && age < 1.65 {
            cairo_save(cr);
            cairo_translate(cr, 60. + 4. * (age * 4.).sin(), -64. - age * 23.);
            let a = (PI * age / 1.65).sin();
            cairo_scale(cr, 0.7 * a, 0.7 * a);
            cairo_set_source_rgba(cr, 1., 0.28, 0.42, a);
            cairo_move_to(cr, 0., 12.);
            cairo_curve_to(cr, -29., -7., -8., -19., 0., -7.);
            cairo_curve_to(cr, 8., -19., 29., -7., 0., 12.);
            cairo_fill(cr);
            cairo_restore(cr);
        }
    }
    emote(cr, st);
}

unsafe fn emote(cr: *mut CairoT, st: &AppState) {
    let a = st.feel();
    if a <= 0. {
        return;
    }
    let age = 1.6 - st.reaction;
    cairo_save(cr);
    cairo_translate(cr, 52. + 5. * (age * 6.).sin(), -88. - 16. * age);
    let size = a * (1. + 0.13 * (age * 11.).sin());
    cairo_scale(cr, size, size);
    let (r, g, b) = [
        (1., 0.24, 0.44),
        (1., 0.81, 0.19),
        (0.18, 0.85, 1.),
        (0.68, 0.57, 1.),
        (1., 0.14, 0.08),
    ][st.mood];
    cairo_set_source_rgba(cr, r, g, b, a);
    if st.mood == ANGRY {
        cairo_rotate(cr, 0.18 * (age * 23.).sin());
        cairo_set_line_width(cr, 4.);
        cairo_set_line_cap(cr, 1);
        for _ in 0..4 {
            cairo_move_to(cr, 3., -13.);
            cairo_curve_to(cr, 3., -6., 6., -3., 13., -3.);
            cairo_stroke(cr);
            cairo_rotate(cr, PI / 2.);
        }
        cairo_restore(cr);
        return;
    }
    if st.mood == 0 {
        cairo_move_to(cr, 0., 12.);
        cairo_curve_to(cr, -29., -7., -8., -19., 0., -7.);
        cairo_curve_to(cr, 8., -19., 29., -7., 0., 12.);
        cairo_fill(cr);
    } else {
        cairo_select_font_face(cr, c"Sans".as_ptr(), 0, 1);
        cairo_set_font_size(cr, 32.);
        cairo_move_to(cr, -9., 9.);
        cairo_show_text(cr, [c"", c"!", c"?", c"z"][st.mood].as_ptr());
    }
    for sign in [-1., 1.] {
        let x = sign * (17. + age * 5.);
        let y = sign * 9.;
        let d = 3. + (age * 9. + sign).sin();
        cairo_move_to(cr, x - d, y);
        cairo_line_to(cr, x, y - d * 1.65);
        cairo_line_to(cr, x + d, y);
        cairo_line_to(cr, x, y + d * 1.65);
        cairo_fill(cr);
    }
    cairo_restore(cr);
}

pub unsafe fn sphere(cr: *mut CairoT, snow: bool, height: f64, a: f64, spin: f64) {
    cairo_save(cr);
    cairo_save(cr);
    cairo_scale(cr, 16. + height * 0.1, 4.);
    wc_radial_bloom(
        cr,
        0.,
        0.,
        1.,
        Rgba::hex(0x101528, a * 0.34 / (1. + height / 14.)),
    );
    cairo_restore(cr);
    cairo_translate(cr, 0., -12. - height);
    cairo_scale(cr, a, a);
    let dot = |x: f64, y: f64, r: f64, col: u32| {
        let c = Rgba::hex(col, 1.);
        cairo_set_source_rgba(cr, c.r, c.g, c.b, 1.);
        cairo_arc(cr, x, y, r, 0., 2. * PI);
        cairo_fill(cr);
    };
    dot(0., 0., 12., if snow { 0x91c9ec } else { 0xc53a54 });
    dot(-1., -1.5, 10.5, if snow { 0xf4fcff } else { 0xff7648 });
    cairo_save(cr);
    cairo_rotate(cr, spin);
    if snow {
        for (x, y, r) in [(5., 2., 1.7), (-4., 5., 1.2), (2., -5., 1.)] {
            dot(x, y, r, 0xc5eaff);
        }
    } else {
        cairo_set_source_rgba(cr, 1., 0.86, 0.35, 1.);
        cairo_set_line_width(cr, 4.);
        cairo_move_to(cr, -10., 0.);
        cairo_curve_to(cr, -5., 6., 5., 6., 10., 0.);
        cairo_stroke(cr);
    }
    cairo_restore(cr);
    dot(-4., -5., 2.7, 0xffffff);
    cairo_restore(cr);
}

fn dancing(st: &AppState) -> bool {
    st.music != Music::Off
        && st.reaction == 0.
        && !matches!(st.state, State::Sleep | State::Leap | State::Play)
}

#[test]
fn flight_is_independent_of_previous_activity() {
    let mut st = AppState::new(ptr::null_mut());
    let mut paper = Paper::new(1.25);
    let flight = dust::Flight::at(0.57);
    paper.fox(&st, 0., flight);
    let reference = paper.paper.clone();
    for state in [State::Sleep, State::Play, State::Leap, State::Music] {
        st.state = state;
        st.sleep_blend = if state == State::Sleep { 1. } else { 0. };
        st.music = if state == State::Music {
            Music::Listen
        } else {
            Music::Off
        };
        st.yaw = -2.4;
        st.tail_yaw = 1.2;
        st.t = 3.8;
        st.gait_phase = 2.1;
        st.run_blend = 0.;
        st.ear_twitch = 0.7;
        paper.fox(&st, 0., flight);
        assert!(reference == paper.paper);
    }
}
