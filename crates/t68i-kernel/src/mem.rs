/// 128 KB static SRAM budget for Sony Ericsson T68i kernel + servers.
pub const SRAM_BUDGET_BYTES: usize = 128 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemError {
    OutOfSram,
}

/// Static bump/region tracker enforcing the 128 KB SRAM ceiling.
#[derive(Debug, Clone, Copy)]
pub struct SramBudget {
    allocated: usize,
}

impl Default for SramBudget {
    fn default() -> Self {
        Self::new()
    }
}

impl SramBudget {
    pub const fn new() -> Self {
        Self { allocated: 0 }
    }

    pub fn alloc(&mut self, bytes: usize) -> Result<usize, MemError> {
        let next = self
            .allocated
            .checked_add(bytes)
            .ok_or(MemError::OutOfSram)?;
        if next > SRAM_BUDGET_BYTES {
            return Err(MemError::OutOfSram);
        }
        let offset = self.allocated;
        self.allocated = next;
        Ok(offset)
    }

    pub const fn used(&self) -> usize {
        self.allocated
    }

    pub const fn remaining(&self) -> usize {
        SRAM_BUDGET_BYTES - self.allocated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sram_budget_enforces_128kb_cap() {
        let mut sram = SramBudget::new();
        assert_eq!(sram.alloc(64 * 1024), Ok(0));
        assert_eq!(sram.remaining(), 64 * 1024);
        assert_eq!(sram.alloc(64 * 1024 + 1), Err(MemError::OutOfSram));
    }
}
