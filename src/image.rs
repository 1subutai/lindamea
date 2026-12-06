use anyhow::{bail, Result};
use memmap2::Mmap;
use std::{fs::File, path::Path};

const LIME_MAGIC: u32 = 0x4C69_4D45;

#[allow(dead_code)]
pub struct Range { pub start: u64, pub end: u64, pub file_off: usize }

pub struct Image {
    mmap: Mmap,
    #[allow(dead_code)]
    ranges: Vec<Range>,
}

impl Image {
    pub fn open(p: &Path) -> Result<Self> {
        let f = File::open(p)?;
        let mmap = unsafe { Mmap::map(&f)? };
        if mmap.len() < 4 { bail!("file too small"); }
        let mut ranges = Vec::new();
        let first = u32::from_le_bytes(mmap[0..4].try_into()?);
        if first != LIME_MAGIC {
            ranges.push(Range { start: 0, end: mmap.len() as u64 - 1, file_off: 0 });
            return Ok(Self { mmap, ranges });
        }
        let mut off = 0usize;
        while off + 32 <= mmap.len() {
            let magic = u32::from_le_bytes(mmap[off..off + 4].try_into()?);
            if magic != LIME_MAGIC { bail!("bad LiME magic at {off:#x}"); }
            let s = u64::from_le_bytes(mmap[off + 8..off + 16].try_into()?);
            let e = u64::from_le_bytes(mmap[off + 16..off + 24].try_into()?);
            if e < s { bail!("bad range at {off:#x}"); }
            ranges.push(Range { start: s, end: e, file_off: off + 32 });
            off += 32 + (e - s + 1) as usize;
        }
        Ok(Self { mmap, ranges })
    }

    #[allow(dead_code)]
    pub fn read_phys(&self, pa: u64, len: usize) -> Option<&[u8]> {
        let r = self.ranges.iter().find(|r| pa >= r.start && pa + len as u64 - 1 <= r.end)?;
        let o = r.file_off + (pa - r.start) as usize;
        self.mmap.get(o..o + len)
    }

    pub fn raw(&self) -> &[u8] { &self.mmap }
}
