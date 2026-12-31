use super::*;
#[derive(Clone)]
pub(super) struct Species {
    pub(super) name: String,
    pub(super) hash: u32,
    pub(super) kind: u8,
}
#[derive(PartialEq, Debug)]
pub(super) struct List {
    pub(super) owner: usize,
    pub(super) begin: usize,
    pub(super) entries: Vec<usize>,
}
#[derive(PartialEq, Debug)]
pub(super) struct Index {
    pub(super) manager: usize,
    pub(super) pools: List,
    pub(super) records: Vec<(List, Vec<u8>)>,
}
impl<M: Memory> Reader<M> {
    fn list(&self, owner: usize, offset: usize, limit: usize) -> Result<List> {
        let begin = self.value(owner + offset)?;
        let end = self.value(owner + offset + 8)?;
        let len = end
            .checked_sub(begin)
            .filter(|n| n.is_multiple_of(8) && n / 8 <= limit)
            .ok_or(INVALID)?;
        let mut buf = vec![0; len];
        if len > 0 {
            self.memory.copy(address(begin)?, &mut buf)?;
        }
        let entries = (0..len)
            .step_by(8)
            .map(|i| address(word(&buf, i)?))
            .collect::<Result<_>>()?;
        Ok(List {
            owner,
            begin,
            entries,
        })
    }
    // The game's ID lookup traverses the manager's pool vector, then resolves
    // (animal ID, slot) pairs in each pool's index against its dense pointer list.
    pub(super) fn index(&self) -> Result<Index> {
        let root = self.ptr(self.base + WORLD)?;
        let manager = self.ptr(root + 0xa8)?;
        let pools = self.list(manager, 0xc8, 512)?;
        let mut records = Vec::new();
        let mut remaining = LIMIT;
        for &pool in &pools.entries {
            let list = self.list(pool, 0x88, remaining)?;
            let n = list.entries.len();
            if n != self.value(pool + 0x218)? {
                return Err("Index de population en cours de mise à jour");
            }
            remaining -= n;
            let mut ids = vec![0; 8 * n];
            if n > 0 {
                self.memory.copy(self.ptr(pool + 0x210)?, &mut ids)?
            }
            records.push((list, ids));
        }
        if remaining == LIMIT {
            return Err(WAIT);
        }
        Ok(Index {
            manager,
            pools,
            records,
        })
    }
    fn species(&self, at: usize) -> Result<Species> {
        let info = self.bytes::<0x88>(at)?;
        let raw = self.string(&info, 0x68)?;
        let name = raw
            .split('_')
            .filter(|w| !w.is_empty())
            .map(|w| {
                let mut chars = w.chars();
                chars
                    .next()
                    .map(|c| c.to_uppercase().collect::<String>())
                    .unwrap_or_default()
                    + chars.as_str()
            })
            .collect::<Vec<_>>()
            .join(" ");
        if name.is_empty() {
            return Err(INVALID);
        }
        let id = integer(&info, 4)?;
        // Use a silhouette ID only if both the name and ID agree with the catalogue.
        let hash = if cotw_core::species_name(id).is_some_and(|n| n.eq_ignore_ascii_case(&name)) {
            id
        } else {
            0
        };
        Ok(Species {
            name,
            hash,
            kind: info[0],
        })
    }
    pub(super) fn animal(
        &self,
        at: usize,
        cache: &mut BTreeMap<usize, Species>,
    ) -> Result<(Animal, u8, u8)> {
        let buf = self.bytes::<0x1b4>(at)?;
        let desc = address(word(&buf, 0x28)?)?;
        let species = match cache.entry(desc) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => e.insert(self.species(desc)?),
        };
        let id = integer(&buf, 0xcc)?;
        let gender = buf[0xd4] & 3;
        let weight = float(&buf, 0x19c)?;
        let score = float(&buf, 0x1a0)?;
        if id == 0xdeadbeef
            || !matches!(gender, 1 | 2)
            || !weight.is_finite()
            || weight <= 0.
            || !score.is_finite()
        {
            return Err(INVALID);
        }
        Ok((
            Animal {
                species_hash: species.hash,
                species: Some(species.name.clone()),
                id: Some(id.into()),
                seed: Some(integer(&buf, 0x1b0)?),
                gender: Some(gender.into()),
                weight: Some(weight),
                score: Some(score),
                great_one: Some(buf[0xd8] & 1 != 0),
                evidence: None,
                confidence: Confidence::Potential,
            },
            species.kind,
            buf[0xe0],
        ))
    }
    pub fn population(&self) -> Result<Vec<Animal>> {
        let index = self.index()?;
        let mut seen = BTreeSet::new();
        let mut cache = BTreeMap::new();
        let mut animals = Vec::new();
        for (list, ids) in &index.records {
            let mut prev = None;
            for entry in ids.as_chunks::<8>().0 {
                let id = integer(entry, 0)?;
                if prev.is_some_and(|last| last >= id) {
                    return Err("Ordre des identifiants incohérent");
                }
                prev = Some(id);
                let at = *list
                    .entries
                    .get(integer(entry, 4)? as usize)
                    .ok_or("Position d’animal hors limites")?;
                if !seen.insert(at) {
                    return Err("Doublon dans la population");
                }
                let (animal, _, _) = self
                    .animal(at, &mut cache)
                    .map_err(|_| "Fiche animale illisible dans la population")?;
                if animal.id != Some(id.into()) {
                    return Err("Liste des animaux et identifiants désynchronisés");
                }
                animals.push(animal);
            }
        }
        if index != self.index()? {
            return Err("Population modifiée pendant la lecture");
        }
        Ok(animals)
    }
}
