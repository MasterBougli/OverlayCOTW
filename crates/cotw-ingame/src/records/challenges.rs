use super::*;
impl Book {
    pub(super) fn completed(&self) -> std::collections::BTreeSet<String> {
        self.entries[self.start..]
            .iter()
            .filter(|h| {
                matches!(
                    h.medal,
                    Some(Filter::Gold | Filter::Diamond | Filter::GreatOne)
                )
            })
            .map(|h| {
                cotw_rarity::catalogue_name(&h.species)
                    .unwrap_or(&h.species)
                    .to_owned()
            })
            .collect()
    }
    pub(super) fn progress(&self) -> [usize; 2] {
        let mut counts = [0; 2];
        for e in &self.entries[self.start..] {
            if matches!(
                e.medal,
                Some(Filter::Gold | Filter::Diamond | Filter::GreatOne)
            ) {
                counts[0] += 1;
            }
            if e.medal == Some(Filter::GreatOne) {
                counts[1] += 1;
            }
        }
        counts
    }
    pub(super) fn new_challenge(&mut self, goals: [i32; 2]) {
        self.start = self.entries.len();
        self.goals = goals.map(|v| v.clamp(0, 99999));
    }
}
