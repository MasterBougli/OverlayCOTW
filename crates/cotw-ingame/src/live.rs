//! COTW Steam 27286122. Copy bounded records from the current host only.
//! Never hold a reference or call a game function across a frame.
use cotw_core::{Animal, Confidence};

use std::collections::{BTreeMap, BTreeSet};
use windows::Win32::System::{
    Diagnostics::Debug::ReadProcessMemory, LibraryLoader::GetModuleHandleW,
    Threading::GetCurrentProcess,
};

const NETWORK: usize = 0x27cd8c8;
const WORLD: usize = 0x27ceee8;
const LIMIT: usize = 50_000;
const INVALID: &str = "Lecture instable ou données incompatibles";
const WAIT: &str = "En attente du chargement de la réserve";
type Result<T> = std::result::Result<T, &'static str>;

pub struct Host;
pub(crate) trait Memory {
    fn copy(&self, at: usize, out: &mut [u8]) -> Result<()>;
}
impl Memory for Host {
    fn copy(&self, at: usize, out: &mut [u8]) -> Result<()> {
        if at < 0x10000
            || at
                .checked_add(out.len())
                .is_none_or(|end| end > 0x7fff_ffff_ffff)
        {
            return Err(INVALID);
        }
        let mut copied = 0;
        // SAFETY: the OS validates the source range in this process. The destination
        // is an exclusively borrowed initialized byte buffer of exactly this size.
        unsafe {
            ReadProcessMemory(
                GetCurrentProcess(),
                at as *const _,
                out.as_mut_ptr().cast(),
                out.len(),
                Some(&mut copied),
            )
            .map_err(|_| INVALID)?;
        }
        if copied != out.len() {
            return Err(INVALID);
        }
        Ok(())
    }
}
pub struct Reader<M = Host> {
    memory: M,
    base: usize,
}
impl Reader<Host> {
    pub fn open() -> Result<Self> {
        // SAFETY: borrow the main image handle. No corresponding FreeLibrary.
        let base = unsafe { GetModuleHandleW(None) }.map_err(|_| INVALID)?.0 as usize;
        let r = Self { memory: Host, base };
        // The launcher checks the full game digest. Also refuse other hosts, including the DX11 test host.
        if !std::env::current_exe()
            .ok()
            .and_then(|p| p.file_name()?.to_str().map(str::to_owned))
            .is_some_and(|s| s.eq_ignore_ascii_case("theHunterCotW_F.exe"))
        {
            return Err("Lecture directe réservée à COTW");
        }
        for (offset, bytes) in [
            (0x5bf11a, [0x48, 0x8b, 0x0d, 0xc7, 0xfd, 0x20, 0x02, 0x8b]),
            (0x8834d0, [0x48, 0x89, 0x5c, 0x24, 0x08, 0x48, 0x89, 0x7c]),
            (0x677b20, [0x48, 0x8b, 0x81, 0x68, 0x01, 0, 0, 0xc3]),
            (0xba398d, [0x48, 0x8b, 0x05, 0x44, 0x8d, 0xc6, 0x01, 0x48]),
        ] {
            if r.bytes::<8>(base + offset)? != bytes {
                return Err("Version de COTW incompatible");
            }
        }
        Ok(r)
    }
}
fn number<const N: usize>(data: &[u8], at: usize) -> Result<[u8; N]> {
    data.get(at..at + N)
        .and_then(|s| s.try_into().ok())
        .ok_or(INVALID)
}
fn word(data: &[u8], at: usize) -> Result<usize> {
    Ok(usize::from_le_bytes(number(data, at)?))
}
fn integer(data: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(number(data, at)?))
}
fn float(data: &[u8], at: usize) -> Result<f32> {
    Ok(f32::from_le_bytes(number(data, at)?))
}
fn address(value: usize) -> Result<usize> {
    if value == 0 {
        return Err(WAIT);
    }
    if !(0x10000..0x7fff_ffff_0000).contains(&value) || !value.is_multiple_of(8) {
        return Err(INVALID);
    }
    Ok(value)
}
mod journal;
mod population;
mod spotting;
pub use spotting::Target;
impl<M: Memory> Reader<M> {
    pub(crate) fn check_solo(&self) -> Result<()> {
        // Two independent telemetry paths set is_multiplayer from this bit.
        // The game's null session branch returns false. Unreadable state fails closed.
        let network = self.ptr(self.base + NETWORK)?;
        let session = self.value(network + 0x20)?;
        if session != 0 && self.bytes::<1>(address(session)?)?[0] & 1 != 0 {
            return Err("Réservé au mode solo");
        }
        Ok(())
    }
    fn bytes<const N: usize>(&self, at: usize) -> Result<[u8; N]> {
        let mut buf = [0; N];
        self.memory.copy(at, &mut buf)?;
        Ok(buf)
    }
    fn value(&self, at: usize) -> Result<usize> {
        Ok(usize::from_le_bytes(self.bytes(at)?))
    }
    fn ptr(&self, at: usize) -> Result<usize> {
        address(self.value(at)?)
    }
    fn string(&self, buf: &[u8], at: usize) -> Result<String> {
        let len = word(buf, at + 16)?;
        let cap = word(buf, at + 24)?;
        if len == 0 || len > 192 || cap < len || cap > 4096 {
            return Err(INVALID);
        }
        let mut out = vec![0; len];
        if cap < 16 {
            out.copy_from_slice(buf.get(at..at + len).ok_or(INVALID)?)
        } else {
            self.memory.copy(address(word(buf, at)?)?, &mut out)?
        }
        let s = String::from_utf8(out).map_err(|_| INVALID)?;
        if s.chars().any(char::is_control) {
            return Err(INVALID);
        }
        Ok(s)
    }
}
#[cfg(test)]
mod tests;
