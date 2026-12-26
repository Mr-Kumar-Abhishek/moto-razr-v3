/// Motorola RAZR V3 internal NOR flash user storage: 5.5 MB (no microSD slot).
pub const FLASH_TOTAL_BYTES: usize = 5_767_168;
pub const SECTOR_SIZE: usize = 4_096;
pub const TOTAL_SECTORS: usize = FLASH_TOTAL_BYTES / SECTOR_SIZE; // 1,408 sectors
pub const MAX_FILES: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    PhotoVga,
    VideoQcif,
    RingtoneMp3,
    RingtoneMidi,
    JavaMidlet,
    SystemConfig,
}

#[derive(Debug, Clone, Copy)]
pub struct FlashFile {
    pub active: bool,
    pub name: [u8; 20],
    pub name_len: u8,
    pub kind: FileKind,
    pub size_bytes: u32,
}

impl FlashFile {
    pub const EMPTY: Self = Self {
        active: false,
        name: [0; 20],
        name_len: 0,
        kind: FileKind::SystemConfig,
        size_bytes: 0,
    };

    pub fn name_bytes(&self) -> &[u8] {
        &self.name[..self.name_len as usize]
    }
}

/// Fixed-capacity 5.5 MB P2kFs internal flash filesystem.
#[derive(Debug, Clone, Copy)]
pub struct P2kFs {
    files: [FlashFile; MAX_FILES],
    used_bytes: usize,
}

impl Default for P2kFs {
    fn default() -> Self {
        Self::new()
    }
}

impl P2kFs {
    pub const fn new() -> Self {
        Self {
            files: [FlashFile::EMPTY; MAX_FILES],
            used_bytes: 0,
        }
    }

    pub fn write_file(&mut self, name: &[u8], kind: FileKind, size_bytes: u32) -> bool {
        let sz = size_bytes as usize;
        if name.is_empty() || name.len() > 20 || self.used_bytes + sz > FLASH_TOTAL_BYTES {
            return false;
        }
        if let Some(slot) = self.files.iter_mut().find(|f| !f.active) {
            slot.active = true;
            slot.name = [0; 20];
            slot.name[..name.len()].copy_from_slice(name);
            slot.name_len = name.len() as u8;
            slot.kind = kind;
            slot.size_bytes = size_bytes;
            self.used_bytes += sz;
            true
        } else {
            false
        }
    }

    pub fn delete_file(&mut self, name: &[u8]) -> bool {
        if let Some(slot) = self
            .files
            .iter_mut()
            .find(|f| f.active && f.name_bytes() == name)
        {
            self.used_bytes = self.used_bytes.saturating_sub(slot.size_bytes as usize);
            *slot = FlashFile::EMPTY;
            true
        } else {
            false
        }
    }

    pub fn file_count(&self) -> usize {
        self.files.iter().filter(|f| f.active).count()
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn free_bytes(&self) -> usize {
        FLASH_TOTAL_BYTES.saturating_sub(self.used_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn p2kfs_enforces_5_5mb_limit() {
        let mut fs = P2kFs::new();
        assert_eq!(TOTAL_SECTORS, 1_408);
        assert!(fs.write_file(b"hello_moto.mp3", FileKind::RingtoneMp3, 512_000));
        assert!(fs.write_file(b"selfie01.jpg", FileKind::PhotoVga, 64_000));
        assert_eq!(fs.file_count(), 2);
        assert!(!fs.write_file(b"too_big.bin", FileKind::SystemConfig, 6_000_000));
        assert!(fs.delete_file(b"selfie01.jpg"));
        assert_eq!(fs.file_count(), 1);
    }
}
