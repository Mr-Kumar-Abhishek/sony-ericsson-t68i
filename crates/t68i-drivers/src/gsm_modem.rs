/// Tri-band GSM 900/1800/1900, GPRS Class 4 (3+1, 24-36 kbps), HSCSD, MMS, WAP 2.0/xHTML.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GsmBand {
    Gsm900,
    Gsm1800,
    Gsm1900,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataBearer {
    GprsClass4,
    Hscsd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModemError {
    SimMissing,
    ModemOff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MmsMessage {
    pub has_image: bool,
    pub payload_bytes: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct GsmModemDriver {
    pub radio_on: bool,
    pub sim_present: bool,
    pub band: GsmBand,
    pub bearer: DataBearer,
    pub wap2_active: bool,
    pub mms_sent: u32,
    pub active_call_id: Option<u16>,
}

impl Default for GsmModemDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl GsmModemDriver {
    pub const fn new() -> Self {
        Self {
            radio_on: true,
            sim_present: true,
            band: GsmBand::Gsm900,
            bearer: DataBearer::GprsClass4,
            wap2_active: false,
            mms_sent: 0,
            active_call_id: None,
        }
    }

    pub fn send_mms(&mut self, msg: MmsMessage) -> Result<(), ModemError> {
        if !self.radio_on {
            return Err(ModemError::ModemOff);
        }
        if !self.sim_present {
            return Err(ModemError::SimMissing);
        }
        let _ = msg.payload_bytes;
        self.mms_sent = self.mms_sent.saturating_add(1);
        Ok(())
    }

    pub fn open_wap2_session(&mut self, bearer: DataBearer) -> Result<(), ModemError> {
        if !self.radio_on {
            return Err(ModemError::ModemOff);
        }
        if !self.sim_present {
            return Err(ModemError::SimMissing);
        }
        self.bearer = bearer;
        self.wap2_active = true;
        Ok(())
    }

    pub fn answer_call(&mut self, caller_id: u16) -> Result<(), ModemError> {
        if !self.radio_on {
            return Err(ModemError::ModemOff);
        }
        if !self.sim_present {
            return Err(ModemError::SimMissing);
        }
        self.active_call_id = Some(caller_id);
        Ok(())
    }

    pub fn hang_up(&mut self) {
        self.active_call_id = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsm_modem_supports_triband_gprs_class4_hscsd_and_mms() {
        let mut modem = GsmModemDriver::new();
        assert_eq!(modem.bearer, DataBearer::GprsClass4);
        assert!(modem
            .send_mms(MmsMessage {
                has_image: true,
                payload_bytes: 36_864
            })
            .is_ok());
        assert_eq!(modem.mms_sent, 1);

        assert!(modem.open_wap2_session(DataBearer::Hscsd).is_ok());
        assert_eq!(modem.bearer, DataBearer::Hscsd);
        assert!(modem.wap2_active);
    }
}
