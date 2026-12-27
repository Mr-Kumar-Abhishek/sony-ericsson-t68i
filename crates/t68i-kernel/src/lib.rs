#![cfg_attr(not(test), no_std)]

pub mod cap;
pub mod ipc;
pub mod irq;
pub mod mem;
pub mod t68fs;
pub mod task;
pub mod timer;

pub use cap::{CapError, CapSet};
pub use ipc::{IpcEndpoint, IpcError, Message};
pub use irq::{IrqRing, IrqSource};
pub use mem::{MemError, SramBudget, SRAM_BUDGET_BYTES};
pub use t68fs::{
    CallBucket, FsError, T68Fs, MAX_CALENDAR_EVENTS, MAX_CALL_LOGS_PER_BUCKET, MAX_CONTACTS,
    MAX_CONTACT_FIELDS, MAX_FLASH_BYTES, MAX_VOICE_MEMO_SECS,
};
pub use task::{Scheduler, TaskControlBlock, TaskState};
pub use timer::SysTimer;
