use crate::chord::{PitchClass, Triad};
use crate::error::PlrError;
use crate::voice::{minimal_voice_leading, voice_leading_distance};

/// Species counterpoint rules checker.
#[derive(Debug, Clone)]
pub struct CounterpointRules {
    /// Prohibit parallel fifths
    pub no_parallel_fifths: bool,
    /// Prohibit parallel octaves
    pub no_parallel_octaves: bool,
    /// Maximum allowed voice-leading distance
    pub max_voice_distance: Option<u32>,
}

impl Default for CounterpointRules {
    fn default() -> Self {
        Self {
            no_parallel_fifths: true,
            no_parallel_octaves: true,
            max_voice_distance: Some(7),
        }
    }
}

impl CounterpointRules {
    pub fn new() -> Self {
        Self::default()
    }

    /// Check whether a voice leading between two triads satisfies counterpoint rules.
    pub fn check(&self, from: Triad, to: Triad) -> Result<(), PlrError> {
        // The voicing is the one `minimal_voice_leading` chooses: three upper
        // voices and a bass on the root.
        let leading = minimal_voice_leading(from, to);
        let [a, b, c] = from.pitch_classes();
        let voices = [a, b, c, a];

        if self.no_parallel_fifths && has_parallel_interval(voices, leading.movements, 7) {
            return Err(PlrError::CounterpointViolation(
                "parallel fifths detected".into(),
            ));
        }

        if self.no_parallel_octaves && has_parallel_interval(voices, leading.movements, 0) {
            return Err(PlrError::CounterpointViolation(
                "parallel octaves detected".into(),
            ));
        }

        if let Some(max) = self.max_voice_distance {
            if leading.distance > max {
                return Err(PlrError::CounterpointViolation(format!(
                    "voice-leading distance {} exceeds max {}",
                    leading.distance, max
                )));
            }
        }

        Ok(())
    }

    /// Find the nearest PLR neighbor of `from` that satisfies counterpoint rules
    /// when moving toward `target`.
    pub fn legal_plr_step(
        &self,
        from: Triad,
        target: Triad,
    ) -> Option<(crate::transform::PLR, Triad)> {
        use crate::transform::{apply, PLR};

        let mut candidates: Vec<(PLR, Triad, u32)> = Vec::new();
        for &op in &[PLR::P, PLR::L, PLR::R] {
            let neighbor = apply(op, from);
            if self.check(from, neighbor).is_ok() {
                let dist = voice_leading_distance(neighbor, target);
                candidates.push((op, neighbor, dist));
            }
        }
        candidates.sort_by_key(|c| c.2);
        candidates.into_iter().next().map(|(op, t, _)| (op, t))
    }

    /// The shortest sequence of allowed PLR steps from `start` to `target`, or
    /// `None` if there is none within `max_steps`.
    pub fn legal_path(
        &self,
        start: Triad,
        target: Triad,
        max_steps: usize,
    ) -> Option<Vec<(crate::transform::PLR, Triad)>> {
        use crate::transform::{apply, PLR};

        let mut seen = std::collections::HashSet::from([start]);
        let mut queue = std::collections::VecDeque::from([(start, Vec::new())]);
        while let Some((current, path)) = queue.pop_front() {
            if current == target {
                return Some(path);
            }
            if path.len() >= max_steps {
                continue;
            }
            for op in [PLR::P, PLR::L, PLR::R] {
                let next = apply(op, current);
                if self.check(current, next).is_ok() && seen.insert(next) {
                    let mut longer = path.clone();
                    longer.push((op, next));
                    queue.push_back((next, longer));
                }
            }
        }
        None
    }
}

/// Two voices move by the same amount while holding `interval` between them.
/// Pitch classes carry no register, so an interval and its inversion (a fifth and
/// a fourth) are not told apart.
fn has_parallel_interval(voices: [PitchClass; 4], movements: [i8; 4], interval: u8) -> bool {
    let step = |m: i8| m.rem_euclid(12);
    (0..4).any(|i| {
        (0..4).any(|j| {
            i != j
                && step(movements[i]) != 0
                && step(movements[i]) == step(movements[j])
                && (voices[j] + 12 - voices[i]) % 12 == interval
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Quality;

    #[test]
    fn test_self_transition_legal() {
        let rules = CounterpointRules::new();
        let c = Triad::new_unchecked(0, Quality::Major);
        assert!(rules.check(c, c).is_ok());
    }

    #[test]
    fn test_p_transition_legal() {
        let rules = CounterpointRules::new();
        let c = Triad::new_unchecked(0, Quality::Major);
        let cm = Triad::new_unchecked(0, Quality::Minor);
        assert!(rules.check(c, cm).is_ok());
    }

    #[test]
    fn test_legal_plr_step() {
        let rules = CounterpointRules::new();
        let c = Triad::new_unchecked(0, Quality::Major);
        let cm = Triad::new_unchecked(0, Quality::Minor);
        let result = rules.legal_plr_step(c, cm);
        assert!(result.is_some());
    }

    #[test]
    fn test_legal_path() {
        let rules = CounterpointRules::new();
        let c = Triad::new_unchecked(0, Quality::Major);
        let am = Triad::new_unchecked(9, Quality::Minor);
        let path = rules.legal_path(c, am, 10);
        // Should reach Am in a few steps
        assert_eq!(path.unwrap().last().map(|s| s.1), Some(am));
    }
}
