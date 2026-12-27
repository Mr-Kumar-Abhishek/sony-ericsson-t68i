/// 1 MB internal NOR flash (256 x 4 KB sectors), no memory card slot.
pub const NOR_SECTOR_BYTES: usize = 4096;
pub const NOR_SECTORS: usize = 256;
pub const NOR_FLASH_BYTES: usize = NOR_SECTOR_BYTES * NOR_SECTORS;

#[derive(Debug, Clone, Copy)]
pub struct NorFlashDriver {
    pub erased_sectors: u32,
}

impl Default for NorFlashDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl NorFlashDriver {
    pub const fn new() -> Self {
        Self { erased_sectors: 0 }
    }

    pub fn erase_sector(&mut self, sector: usize) -> bool {
        if sector >= NOR_SECTORS {
            return false;
        }
        self.erased_sectors = self.erased_sectors.saturating_add(1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nor_flash_has_256_sectors_totaling_1mb() {
        assert_eq!(NOR_FLASH_BYTES, 1_048_576);
        let mut flash = NorFlashDriver::new();
        assert!(flash.erase_sector(0));
        assert!(!flash.erase_sector(NOR_SECTORS));
        assert_eq!(flash.erased_sectors, 1);
    }
}
