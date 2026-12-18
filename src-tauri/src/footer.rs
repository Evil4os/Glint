//! Sidebar geometry shared by the input window, halo, cover and update probe.
use crate::update_priority::UpdateTarget;

pub const INVITE_HEIGHT: f64 = 48.0;

#[derive(Default)]
pub struct Footer {
    pub width: usize,
    pub generation: u64,
    hint: bool,
    target: Option<UpdateTarget>,
    observed: Option<bool>,
}

impl Footer {
    pub fn update(&mut self, width: Option<usize>, hint: bool, switched: bool) -> bool {
        let old = (self.width, self.hint);
        if switched {
            self.generation += 1;
            self.target = None;
            self.observed = None;
        }
        if let Some(width) = width {
            self.width = width;
        }
        self.hint = hint;
        switched || old != (self.width, self.hint)
    }

    pub fn offset(&mut self, target: UpdateTarget) -> f64 {
        if self
            .target
            .is_some_and(|t| (t.pid, t.window_id) != (target.pid, target.window_id))
        {
            self.observed = None;
        }
        self.target = Some(target);
        if self.observed.unwrap_or(self.hint) {
            INVITE_HEIGHT
        } else {
            0.0
        }
    }

    pub fn request(&self) -> Option<(UpdateTarget, u64)> {
        Some((self.target?, self.generation))
    }

    pub fn record(&mut self, request: (UpdateTarget, u64), row: bool) -> bool {
        if self.request() != Some(request) {
            return false;
        }
        let changed = self.observed.unwrap_or(self.hint) != row;
        self.observed = Some(row);
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const HOST: UpdateTarget = UpdateTarget {
        pid: 5,
        window_id: 4,
        x: 256.,
        y: 900.,
    };

    #[test]
    fn switches_even_at_equal_width_and_rejects_previous_account_reply() {
        let mut f = Footer::default();
        f.update(Some(290), false, false);
        assert_eq!(f.offset(HOST), 0.);
        let first = f.request().unwrap();
        f.update(Some(290), true, true);
        assert_eq!(f.offset(HOST), 48.);
        assert!(!f.record(first, false));
        assert_eq!(f.offset(HOST), 48.);
        f.update(Some(240), false, true);
        assert_eq!((f.width, f.offset(HOST)), (240, 0.));
    }

    #[test]
    fn live_layout_wins_over_plan_and_follows_late_button_changes() {
        let mut f = Footer::default();
        f.update(Some(290), true, false);
        f.offset(HOST);
        let req = f.request().unwrap();
        assert!(f.record(req, false));
        assert_eq!(f.offset(HOST), 0.);
        assert!(f.record(req, true));
        assert_eq!(f.offset(HOST), 48.);
        assert_eq!(f.offset(UpdateTarget { x: 210., ..HOST }), 48.);
        assert!(!f.record(req, false));
        f.update(None, false, true);
        assert_eq!(f.offset(HOST), 0.);
    }
}
