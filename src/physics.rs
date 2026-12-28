/// Framer-Motion-matched spring integrator (stiffness=420, damping=34, mass=0.74)
/// Gives MeNotch-rs the exact tactile bounce and immediate snap feel of MeNotch.
#[derive(Debug, Clone, Copy)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub mass: f32,
    pub eps_pos: f32,
    pub eps_vel: f32,
}

impl Spring {
    pub fn notch(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness: 420.0,
            damping: 34.0,
            mass: 0.74,
            eps_pos: 0.08,
            eps_vel: 0.15,
        }
    }

    pub fn gaze(initial: f32) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            target: initial,
            stiffness: 680.0,
            damping: 38.0,
            mass: 0.42,
            eps_pos: 0.004,
            eps_vel: 0.015,
        }
    }

    pub fn snap(&mut self, value: f32) {
        self.value = value;
        self.target = value;
        self.velocity = 0.0;
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    /// Semi-implicit Euler with sub-stepping for unconditional stability even at 30fps or 144fps
    pub fn step(&mut self, dt_secs: f32) {
        let clamped_dt = dt_secs.clamp(0.001, 0.05);
        let substeps = 2;
        let h = clamped_dt / substeps as f32;
        for _ in 0..substeps {
            let force = -self.stiffness * (self.value - self.target) - self.damping * self.velocity;
            let accel = force / self.mass;
            self.velocity += accel * h;
            self.value += self.velocity * h;
        }
        if self.is_settled() {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }

    pub fn is_settled(&self) -> bool {
        (self.value - self.target).abs() < self.eps_pos && self.velocity.abs() < self.eps_vel
    }
}

#[derive(Debug, Clone)]
pub struct NotchSprings {
    pub width: Spring,
    pub height: Spring,
    pub radius: Spring,
    pub ear: Spring,
    pub top_gap: Spring,
    pub expand_t: Spring,
    pub gaze_x: Spring,
    pub gaze_y: Spring,
    pub ambient_phase: f32,
    pub blink_timer: f32,
    pub blink_amount: f32,
}

impl NotchSprings {
    pub fn new(w: f32, h: f32, r: f32, ear: f32, top_gap: f32) -> Self {
        Self {
            width: Spring::notch(w),
            height: Spring::notch(h),
            radius: Spring::notch(r),
            ear: Spring::notch(ear),
            top_gap: Spring::notch(top_gap),
            expand_t: Spring::notch(0.0),
            gaze_x: Spring::gaze(0.0),
            gaze_y: Spring::gaze(0.0),
            ambient_phase: 0.0,
            blink_timer: 3.4,
            blink_amount: 0.0,
        }
    }

    pub fn set_targets(&mut self, w: f32, h: f32, r: f32, ear: f32, top_gap: f32, expanded: bool, immediate: bool) {
        if immediate {
            self.width.snap(w);
            self.height.snap(h);
            self.radius.snap(r);
            self.ear.snap(ear);
            self.top_gap.snap(top_gap);
            self.expand_t.snap(if expanded { 1.0 } else { 0.0 });
        } else {
            self.width.set_target(w);
            self.height.set_target(h);
            self.radius.set_target(r);
            self.ear.set_target(ear);
            self.top_gap.set_target(top_gap);
            self.expand_t.set_target(if expanded { 1.0 } else { 0.0 });
        }
    }

    pub fn step(&mut self, dt: f32, animate_ambient: bool) {
        self.width.step(dt);
        self.height.step(dt);
        self.radius.step(dt);
        self.ear.step(dt);
        self.top_gap.step(dt);
        self.expand_t.step(dt);
        self.gaze_x.step(dt);
        self.gaze_y.step(dt);

        if animate_ambient {
            self.ambient_phase = (self.ambient_phase + dt * 0.78) % (std::f32::consts::TAU * 100.0);
        }

        // Natural Mẻ eye blink cycle every ~4.2s lasting 150ms
        self.blink_timer -= dt;
        if self.blink_timer <= 0.0 {
            self.blink_timer = 4.2;
        }
        if self.blink_timer < 0.16 {
            let u = (0.16 - self.blink_timer) / 0.16;
            self.blink_amount = (u * std::f32::consts::PI).sin().clamp(0.0, 1.0);
        } else {
            self.blink_amount = 0.0;
        }
    }

    pub fn is_geometry_settled(&self) -> bool {
        self.width.is_settled()
            && self.height.is_settled()
            && self.radius.is_settled()
            && self.ear.is_settled()
            && self.top_gap.is_settled()
            && self.expand_t.is_settled()
            && self.gaze_x.is_settled()
            && self.gaze_y.is_settled()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_converges_cleanly_to_target() {
        let mut s = Spring::notch(248.0);
        s.set_target(536.0);
        for _ in 0..120 {
            s.step(1.0 / 60.0);
        }
        assert!((s.value - 536.0).abs() < 0.5, "got {}", s.value);
        assert!(s.is_settled());
    }

    #[test]
    fn gaze_spring_tracks_subtle_movements_without_deadzone() {
        let mut g = Spring::gaze(0.0);
        g.set_target(0.06);
        assert!(!g.is_settled());
        for _ in 0..30 {
            g.step(1.0 / 60.0);
        }
        assert!((g.value - 0.06).abs() < 0.005, "got {}", g.value);
    }
}
