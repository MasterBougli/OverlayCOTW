use super::*;
impl<M: Memory> Reader<M> {
    pub fn journal(&self) -> Result<Vec<cotw_parser::HarvestEntry>> {
        self.check_solo()?;
        let world = self.ptr(self.base + WORLD)?;
        let log = self.ptr(world + 0x1f8)?;
        if self.value(log)? != log || self.value(log + 8)? != self.base + 0x1df7828 {
            return Err("Journal en mémoire non reconnu");
        }
        let header = self.bytes::<32>(log + 0xa0)?;
        let capacity = word(&header, 8)?;
        let first = word(&header, 16)?;
        let count = word(&header, 24)?;
        if count == 0 {
            return Ok(Vec::new());
        }
        if !capacity.is_power_of_two()
            || capacity > 4096
            || count > capacity
            || count > 256
            || first >= capacity
        {
            return Err("Index du journal incompatible");
        }
        let table = address(word(&header, 0)?)?;
        let mut rows = Vec::with_capacity(count);
        for i in 0..count {
            let slot = table + 8 * ((first + i) % capacity);
            let item = self.ptr(slot)?;
            let row = self.bytes::<24>(item)?;
            let entry = cotw_parser::HarvestEntry {
                species: integer(&row, 0)?,
                score_bits: integer(&row, 4)?,
                rank: integer(&row, 8)?,
                coat: integer(&row, 12)?,
                timestamp: integer(&row, 16)?,
                region: integer(&row, 20)?,
            };
            if !entry.valid() || self.ptr(slot)? != item || self.bytes::<24>(item)? != row {
                return Err("Champs du journal en mémoire non reconnus");
            }
            rows.push(entry);
        }
        if self.ptr(self.base + WORLD)? != world
            || self.ptr(world + 0x1f8)? != log
            || self.bytes::<32>(log + 0xa0)? != header
        {
            return Err("Journal en cours de modification");
        }
        self.check_solo()?;
        Ok(rows)
    }
}
