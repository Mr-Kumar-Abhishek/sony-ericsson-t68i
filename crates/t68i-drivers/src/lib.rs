#![cfg_attr(not(test), no_std)]

pub mod audio;
pub mod communicam;
pub mod connectivity;
pub mod display;
pub mod flash;
pub mod gsm_modem;
pub mod joystick;
pub mod pmu;

pub use audio::{AudioDriver, AudioMode};
pub use communicam::{CamError, CommuniCamDriver, CommuniCamFrame};
pub use connectivity::{ConnectivityDriver, ConnectivityError};
pub use display::{DisplayMode, Rgb332, StnDisplayDriver, STN_COLORS, STN_HEIGHT, STN_WIDTH};
pub use flash::{NorFlashDriver, NOR_FLASH_BYTES, NOR_SECTORS, NOR_SECTOR_BYTES};
pub use gsm_modem::{DataBearer, GsmBand, GsmModemDriver, ModemError, MmsMessage};
pub use joystick::{JoystickDir, JoystickDriver, SideKey};
pub use pmu::{PmuDriver, BATTERY_MAH, STANDBY_HOURS, TALK_HOURS};
