// SPDX-License-Identifier: AGPL-3.0-or-later

pub struct AdaptivePreview {
    tier: usize,
    last: Option<i64>,
    expected: u64,
    missed: u64,
    good: u8,
    bad: u8,
}

impl Default for AdaptivePreview {
    fn default() -> Self {
        Self {
            tier: 1,
            last: None,
            expected: 0,
            missed: 0,
            good: 0,
            bad: 0,
        }
    }
}

impl AdaptivePreview {
    const SIZES: [u32; 3] = [640, 960, 1280];

    pub fn cap(&self) -> u32 {
        Self::SIZES[self.tier]
    }

    pub fn reset_samples(&mut self) {
        self.last = None;
        self.expected = 0;
        self.missed = 0;
        self.good = 0;
        self.bad = 0;
    }

    pub fn observe(
        &mut self,
        index: i64,
        fps: f64,
    ) -> Option<u32> {
        if !fps.is_finite() || fps <= 0.0 {
            return None;
        }

        let last = self.last.replace(index)?;
        let gap = index.saturating_sub(last);

        if gap < 0 || gap > fps.ceil() as i64 {
            self.reset_samples();
            self.last = Some(index);
            return None;
        }

        if gap == 0 {
            return None;
        }

        self.expected += gap as u64;
        self.missed += (gap - 1) as u64;

        // Evaluate approximately four seconds of timeline.
        if self.expected < (fps * 4.0).ceil() as u64 {
            return None;
        }

        let loss =
            self.missed as f64 / self.expected as f64;

        self.expected = 0;
        self.missed = 0;

        let previous = self.tier;

        if loss >= 0.08 {
            self.bad = self.bad.saturating_add(1);
            self.good = 0;

            if self.bad >= 2 {
                self.tier = self.tier.saturating_sub(1);
                self.bad = 0;
            }
        } else if loss <= 0.02 {
            self.good = self.good.saturating_add(1);
            self.bad = 0;

            if self.good >= 3 {
                self.tier = (self.tier + 1).min(2);
                self.good = 0;
            }
        } else {
            self.good = 0;
            self.bad = 0;
        }

        if previous != self.tier {
            Some(self.cap())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_balanced_low_resolution() {
        assert_eq!(AdaptivePreview::default().cap(), 960);
    }

    #[test]
    fn sustained_loss_reduces_resolution() {
        let mut a = AdaptivePreview::default();

        for i in 0..=96 {
            a.observe(i * 2, 24.0);
        }

        assert_eq!(a.cap(), 640);
    }

    #[test]
    fn sustained_smoothness_increases_resolution() {
        let mut a = AdaptivePreview::default();

        for i in 0..=288 {
            a.observe(i, 24.0);
        }

        assert_eq!(a.cap(), 1280);
    }
}
