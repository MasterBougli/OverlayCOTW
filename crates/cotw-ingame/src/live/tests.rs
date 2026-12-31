use super::spotting::{HUD_VTABLE, SPOTTING, difficulty};
use super::*;
#[derive(Default)]
pub(super) struct Fixture(pub(super) BTreeMap<usize, Vec<u8>>);
impl Memory for Fixture {
    fn copy(&self, at: usize, out: &mut [u8]) -> Result<()> {
        for (offset, byte) in out.iter_mut().enumerate() {
            let pos = at + offset;
            let (&start, block) = self.0.range(..=pos).next_back().ok_or(INVALID)?;
            *byte = *block.get(pos - start).ok_or(INVALID)?;
        }
        Ok(())
    }
}
pub(super) const ROOT: usize = 0x100000;
const MANAGER: usize = 0x110000;
const POOL: usize = 0x120000;
pub(super) const FIRST: usize = 0x140000;
pub(super) const SECOND: usize = 0x150000;
const DESC: usize = 0x160000;
const HUD: usize = 0x170000;
fn put(block: &mut [u8], offset: usize, value: usize) {
    block[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}
pub(super) fn fixture() -> Reader<Fixture> {
    let mut f = Fixture::default();
    for (addr, v) in [
        (WORLD, ROOT),
        (ROOT + 0xa8, MANAGER),
        (MANAGER + 0xc8, 0x130000),
        (MANAGER + 0xd0, 0x130008),
        (0x130000, POOL),
        (POOL + 0x88, 0x131000),
        (POOL + 0x90, 0x131010),
        (POOL + 0x210, 0x132000),
        (POOL + 0x218, 2),
        (0x131000, FIRST),
        (0x131008, SECOND),
        (0x132000, 231),
        (0x132008, (1usize << 32) + 2952),
    ] {
        f.0.insert(addr, v.to_le_bytes().to_vec());
    }
    let mut desc = vec![0; 0x88];
    desc[0] = 12;
    desc[0x68..0x6d].copy_from_slice(b"moose");
    put(&mut desc, 0x78, 5);
    put(&mut desc, 0x80, 15);
    f.0.insert(DESC, desc);
    for (at, id) in [(FIRST, 231), (SECOND, 2952)] {
        let mut a = vec![0; 0x1b4];
        put(&mut a, 0x28, DESC);
        put(&mut a, 0xcc, id);
        a[0xd4] = 0x8a;
        put(&mut a, 0x19c, 368.2806f32.to_bits() as usize);
        a[0x1b0..].copy_from_slice(&938463919u32.to_le_bytes());
        f.0.insert(at, a);
    }
    Reader { memory: f, base: 0 }
}
#[test]
fn resident_animals_without_a_rendered_entity_or_spot_are_counted_even_with_equal_seeds() {
    let r = fixture();
    let animals = r.population().unwrap();
    assert_eq!(animals.len(), 2);
    assert_eq!(animals[0].species.as_deref(), Some("Moose"));
    assert_ne!(animals[0].id, animals[1].id);
    assert!(r.target().is_none());
}
#[test]
fn corrupt_or_changing_lists_never_produce_partial_counts() {
    for (addr, v) in [
        (0x131008, FIRST),
        (0x132008, 2952),
        (POOL + 0x218, 1),
        (POOL + 0x90, usize::MAX),
        (MANAGER + 0xd0, 0x12ffff),
    ] {
        let mut r = fixture();
        r.memory.0.insert(addr, v.to_le_bytes().to_vec());
        assert!(r.population().is_err(), "{addr:x}");
    }
}
#[test]
fn spotted_moose_disappears_when_the_player_releases_it() {
    let mut r = fixture();
    for (at, value) in [
        (SPOTTING, HUD),
        (0x180000 + 8, 1),
        (0x190000 + 0x2ac8, 0x1a0000),
        (0x1a0168, FIRST),
    ] {
        r.memory.0.insert(at, value.to_le_bytes().to_vec());
    }
    let mut ui = vec![0; 0x430];
    put(&mut ui, 0, HUD_VTABLE);
    put(&mut ui, 0x400, 0x190000);
    put(&mut ui, 0x408, 0x180000);
    ui[0x318] = 12;
    ui[0x320..0x325].copy_from_slice("ÉLAN".as_bytes());
    put(&mut ui, 0x330, 5);
    put(&mut ui, 0x338, 15);
    ui[0x3a0] = 2;
    put(&mut ui, 0x3a4, 0.04023384f32.to_bits() as usize);
    r.memory.0.insert(HUD, ui);
    let target = r.target().unwrap();
    assert_eq!(target.name, "ÉLAN");
    assert_eq!(target.level, 1);
    assert_eq!(target.awareness, 0);
    r.memory.0.get_mut(&HUD).unwrap()[0x318] = 0;
    assert!(r.target().is_none());
    r.memory.0.get_mut(&HUD).unwrap()[0x318] = 12;
    r.memory.0.remove(&0x1a0168);
    assert!(r.target().is_none());
}
#[test]
fn difficulty_matches_spots_and_exact_boundaries() {
    assert_eq!(difficulty(0.1223091, false), Some(2));
    assert_eq!(difficulty(0.115, false), Some(2));
    assert_eq!(difficulty(0.885, false), Some(9));
    assert_eq!(difficulty(0.5, true), Some(10));
    assert_eq!(difficulty(f32::NAN, false), None);
}
