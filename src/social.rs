use super::*;

// A dropped fox meets the closest eligible neighbour along its short fall.
pub fn nearby(pets: &[&RefCell<AppState>], i: usize, allow_game: bool) -> Option<usize> {
    let a = pets[i].borrow();
    let (x, y) = a.grab.release;
    let sc = a.logical_scale();
    let mut nearest = None;
    let mut best = f64::INFINITY;
    for (j, cell) in pets.iter().enumerate() {
        if i == j {
            continue;
        }
        let b = cell.borrow();
        if a.screen != b.screen || b.grab.down || b.grab.falling || b.reaction > 0. {
            continue;
        }
        let distance = |bx: f64, by: f64| {
            (bx - x)
                .hypot(by - by.clamp(y.min(a.y), y.max(a.y)))
                .min((a.x - bx).hypot(a.y - by))
                .min((x - bx).hypot(y - by))
        };
        let d = match b.state {
            State::Sleep => distance(b.x, b.y - 23. * sc) / (88. * sc + 12.),
            State::Play if allow_game => {
                distance(b.x, b.y - 32. * sc)
                    .min(b.solo.distance(x, y))
                    .min(b.solo.distance(a.x, a.y))
                    / (145. * sc + 24.)
            }
            _ => continue,
        };
        if a.grab.neighbour == Some(j) {
            return Some(j);
        }
        if d <= 1. && d < best {
            best = d;
            nearest = Some(j);
        }
    }
    nearest
}
pub fn landed(
    pets: &[&RefCell<AppState>],
    i: usize,
    ball: &mut ball::Ball,
    allow_game: bool,
) -> Option<ball::Rally> {
    let j = nearby(pets, i, allow_game)?;
    let mut a = pets[i].borrow_mut();
    let (x, y) = a.grab.release;
    let sc = a.logical_scale();

    let mut b = pets[j].borrow_mut();
    if b.state == State::Play {
        return Some(ball::Rally::join([j, i], &mut b, &mut a, ball));
    }
    let on_top =
        (x - b.x).hypot(y - b.y + 23. * sc) < 42. * sc || (a.x - b.x).hypot(a.y - b.y) < 45. * sc;
    let angry = b.rng.f64() < if on_top { 0.54 } else { 0.15 };
    settle(&mut a, &mut b, angry);
    None
}

fn settle(a: &mut AppState, b: &mut AppState, angry: bool) {
    let sc = a.logical_scale();
    let side = if a.x < b.x { 1. } else { -1. };
    let half = if angry { 68. } else { 60. } * sc;
    let mid = ((a.x + b.x) * 0.5).clamp(a.min_x() + half, a.max_x() - half);
    let y = b.y;
    let duration = b.rng.range(9., 15.);
    for (p, d) in [(&mut *a, side), (&mut *b, -side)] {
        p.facing = d;
        p.music = Music::Off;
        p.greeting = false;
        p.znotes.clear();
        p.sparks.clear();
        p.target_x = mid - half * d;
        p.target_y = y;
        p.next_play = p.t + duration + 4.;
        if !angry {
            p.state = State::Sleep;
            p.state_timer = duration;
            p.cuddle = 0.001;
            p.breath_phase = 0.;
            p.reaction = 0.;
        }
    }
    if angry {
        a.state = State::Sit;
        a.state_timer = 2.;
        a.reaction = 1.6;
        a.mood = 1;
        b.state = State::Sit;
        b.state_timer = 2.;
        b.reaction = 1.6;
        b.mood = ANGRY;
        a.grab.recoil = 0.55;
        b.grab.recoil = 0.55;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pet(x: f64) -> AppState {
        let mut p = AppState::new(ptr::null_mut());
        p.initialized = true;
        p.x = x;
        p.y = 500.;
        p.cfg.speed = 1.;
        p.cfg.scale = 0.53;
        p.state = State::Sit;
        p.rng = Rng(93023);
        p
    }
    #[test]
    fn fall_rebounds_and_settles() {
        let mut p = pet(410.);
        p.grab.held = true;
        p.drop_pet();
        let mut up = false;
        for _ in 0..40 {
            let y = p.y;
            p.step(0.02);
            if p.y < y {
                up = true;
            }
        }
        assert!(p.grab.landed && up && p.y > 530. && !p.grab.falling);
    }
    #[test]
    fn two_sleep_responses() {
        for angry in [true, false] {
            let mut a = pet(400.);
            let mut b = pet(420.);
            b.state = State::Sleep;
            settle(&mut a, &mut b, angry);
            for _ in 0..40 {
                a.step(0.02);
                b.step(0.02);
            }
            assert!(a.x < b.x - 40.);
            if angry {
                assert!(b.mood == ANGRY && b.reaction > 0. && a.mood == 1);
            } else {
                assert!(
                    a.cuddle > 0. && b.cuddle > 0. && a.sleep_blend > 0.9 && a.facing != b.facing
                );
            }
        }
    }
    #[test]
    fn handoff_uses_live_ball() {
        let mut a = pet(400.);
        a.play();
        let mut high = false;
        for _ in 0..180 {
            a.cfg_timer = 0.;
            a.step(0.025);
            high |= a.watch > 4.;
        }
        assert!(high && a.x > 445.);
        let mut b = pet(a.x + 25.);
        b.grab.release = (a.x, a.y);
        let pets = [RefCell::new(a), RefCell::new(b)];
        let mut ball = ball::Ball::default();
        let mut game = landed(&[&pets[0], &pets[1]], 1, &mut ball, true).unwrap();
        let mut a = pets[0].borrow_mut();
        let mut b = pets[1].borrow_mut();
        assert!(a.state == State::Pass && b.state == State::Pass);
        for i in 0..1300 {
            for p in [&mut *a, &mut *b] {
                p.cfg_timer = 0.;
                p.step(0.025);
            }
            if !unsafe { game.tick(&mut ball, &mut a, &mut b, 0.025) } {
                assert!(i > 100);
                return;
            }
        }
        panic!("No terminó el juego");
    }
}
