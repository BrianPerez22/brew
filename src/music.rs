use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Music {
    #[default]
    Off,
    Solo,
    Listen,
    Duo,
}

pub fn arrange(pets: &[&RefCell<AppState>], mode: Music) {
    // Wait for the landing before assigning a new formation.
    if mode != Music::Off && pets.iter().any(|p| p.borrow().state == State::Leap) {
        return;
    }
    for (idx, pair) in pets.chunks(2).enumerate() {
        let duo = mode == Music::Duo
            && pair.len() == 2
            && pair[0].borrow().screen == pair[1].borrow().screen;
        let mut center = (0., 0.);
        let mut left = 0;
        if duo {
            let a = pair[0].borrow();
            let b = pair[1].borrow();
            let margin = 230. * a.logical_scale();
            center.0 = if pets.len() == 4 {
                a.width * (0.27 + 0.46 * idx as f64)
            } else {
                ((a.x + b.x) * 0.5).clamp(margin, a.width.max(2. * margin) - margin)
            };
            center.1 = ((a.y + b.y) * 0.5).clamp(a.min_y(), a.ground_y());
            left = usize::from(a.x > b.x);
        }
        let refresh = pair.iter().any(|p| p.borrow().music != mode);
        for (i, cell) in pair.iter().enumerate() {
            let mut p = cell.borrow_mut();
            let wanted = if mode == Music::Duo && !duo {
                Music::Solo
            } else {
                mode
            };
            if p.music == wanted && !(refresh && duo) {
                continue;
            }
            p.music = wanted;
            p.greeting = false;
            if wanted == Music::Off {
                p.state = State::Sit;
                p.state_timer = p.rng.range(0.3, 2.);
                continue;
            }
            p.state = State::Music;
            p.znotes.clear();
            p.sparks.clear();
            if duo {
                p.facing = if i == left { 1. } else { -1. };
                p.target_x = center.0;
                p.target_y = center.1;
            } else {
                p.target_x = p.x;
                p.target_y = p.y;
                p.facing = if p.x < p.width * 0.5 { 1. } else { -1. };
            }
        }
    }
}

impl AppState {
    pub fn beat(&self) -> f64 {
        if self.music == Music::Duo {
            (self.last_frame_us as f64 * 0.000001 % 60.) * 2. * PI
        } else {
            self.t * self.tempo * 2. * PI
        }
    }
    pub fn move_to_music(&mut self, dt: f64) {
        let b = self.beat();
        let sc = self.logical_scale();
        let (x, y) = match self.music {
            Music::Listen | Music::Off => return,
            Music::Duo => (
                self.target_x - self.facing * sc * (79. + 15. * b.cos()),
                self.target_y - 7. * sc * (1. - (2. * b).cos()),
            ),
            Music::Solo => {
                let dx = (52. + 38. * b.cos()) * dt * self.cfg.speed;
                self.target_x += self.facing * dx;
                if self.target_x >= self.max_x() || self.target_x <= self.min_x() {
                    self.target_x = self.target_x.clamp(self.min_x(), self.max_x());
                    self.facing = if self.target_x >= self.max_x() {
                        -1.
                    } else {
                        1.
                    };
                }
                (self.target_x, self.target_y - 13. * sc * (1. - b.cos()))
            }
        };
        let dx = x.clamp(self.min_x(), self.max_x()) - self.x;
        let dy = y.clamp(self.min_y(), self.ground_y()) - self.y;
        let dist = dx.hypot(dy);
        let factor = (dt * 205. * self.cfg.speed / dist.max(0.001)).min(1.);
        self.x += dx * factor;
        self.y += dy * factor;
        self.gait_phase = if dist > 35. {
            self.gait_phase + dt * 12.
        } else {
            b
        };
    }
    pub fn music_yaw(&self) -> f64 {
        let beat = self.beat();
        match self.music {
            Music::Listen => 1.12 + 0.08 * (beat * 0.5).sin(),
            Music::Duo => PI * 0.5 - self.facing * (1.17 + 0.29 * beat.sin()),
            _ => PI * 0.5 - self.facing * (0.52 + 0.5 * beat.sin()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formations_and_pause() {
        let pets: Vec<_> = (0..3)
            .map(|i| {
                let mut p = AppState::new(ptr::null_mut());
                p.x = 300. + 500. * i as f64;
                p.y = 600.;
                p.initialized = true;
                p.cfg.scale = 0.51;
                p.cfg.speed = 1.;
                RefCell::new(p)
            })
            .collect();
        let refs = pets.iter().collect::<Vec<_>>();
        arrange(&refs, Music::Solo);
        assert_eq!(pets[0].borrow().music, Music::Solo);
        arrange(&refs, Music::Listen);
        for pet in &pets {
            let mut p = pet.borrow_mut();
            let xy = (p.x, p.y);
            p.step(0.03);
            assert_eq!(xy, (p.x, p.y));
            assert_eq!(p.music, Music::Listen);
        }
        arrange(&refs, Music::Duo);
        assert_eq!(pets[2].borrow().music, Music::Solo);
        for i in 1..150 {
            for pet in &pets {
                let mut p = pet.borrow_mut();
                p.last_frame_us = i * 30000;
                p.cfg_timer = 0.;
                p.step(0.03);
            }
        }
        let a = pets[0].borrow();
        let b = pets[1].borrow();
        assert_eq!(a.music, Music::Duo);
        assert!((a.x + b.x - 1100.).abs() < 0.01 && a.x < b.x);
        assert!((a.y - b.y).abs() < 0.01);
        drop(a);
        drop(b);
        arrange(&refs, Music::Off);
        assert!(pets.iter().all(|p| p.borrow().state == State::Sit));
    }
}
