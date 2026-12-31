use super::*;
pub(super) const SPOTTING: usize = 0x280c6d8;
pub(super) const HUD_VTABLE: usize = 0x1f4f638;
pub(super) fn difficulty(value: f32, special: bool) -> Option<u8> {
    if !(0.0..=1.0).contains(&value) {
        return None;
    }
    let thresholds = [0.115, 0.225, 0.335, 0.445, 0.555, 0.665, 0.775, 0.885];
    Some(if special {
        10
    } else {
        1 + thresholds.partition_point(|&v| value >= v) as u8
    })
}
#[derive(Clone, Debug)]
pub struct Target {
    pub name: String,
    pub animal: Animal,
    pub level: u8,
    pub awareness: u8,
    pub class: u8,
}
impl<M: Memory> Reader<M> {
    fn active(&self) -> Result<(usize, usize)> {
        let ui = self.ptr(self.base + SPOTTING)?;
        if self.value(ui)? != self.base + HUD_VTABLE {
            return Err(INVALID);
        }
        let control = self.ptr(ui + 0x408)?;
        if u32::from_le_bytes(self.bytes(control + 8)?) == 0 {
            return Err(WAIT);
        }
        let player = self.ptr(ui + 0x400)?;
        let component = self.ptr(player + 0x2ac8)?;
        Ok((ui, self.ptr(component + 0x168)?))
    }
    fn read_target(&self) -> Result<Target> {
        let (ui, at) = self.active()?;
        let buf = self.bytes::<0x430>(ui)?;
        let (animal, kind, state) = self.animal(at, &mut BTreeMap::new())?;
        let special = buf[0x3ce] != 0;
        if (7..=9).contains(&state)
            || integer(&buf, 0x318)? != u32::from(kind)
            || Some(buf[0x3a0].into()) != animal.gender
            || Some(special) != animal.great_one
        {
            return Err(INVALID);
        }
        let name = self.string(&buf, 0x320)?;
        let level = difficulty(float(&buf, 0x3a4)?, special).ok_or(INVALID)?;
        if self.active()? != (ui, at)
            || Some(u32::from_le_bytes(self.bytes(at + 0xcc)?).into()) != animal.id
        {
            return Err(INVALID);
        }
        Ok(Target {
            name,
            level,
            animal,
            awareness: buf[0x3a2],
            class: buf[0x3cd],
        })
    }
    pub fn target(&self) -> Option<Target> {
        self.read_target().ok()
    }
}
