/// Bluetooth 1.0b and Infrared (IrDA) wireless transceivers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectivityError {
    BluetoothDisabled,
    IrdaDisabled,
}

#[derive(Debug, Clone, Copy)]
pub struct ConnectivityDriver {
    pub bt_1_0b_on: bool,
    pub irda_on: bool,
    pub bt_transfers: u32,
    pub irda_transfers: u32,
}

impl Default for ConnectivityDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl ConnectivityDriver {
    pub const fn new() -> Self {
        Self {
            bt_1_0b_on: false,
            irda_on: false,
            bt_transfers: 0,
            irda_transfers: 0,
        }
    }

    pub fn set_bluetooth(&mut self, on: bool) {
        self.bt_1_0b_on = on;
    }

    pub fn set_irda(&mut self, on: bool) {
        self.irda_on = on;
    }

    pub fn send_bt_obex(&mut self) -> Result<(), ConnectivityError> {
        if !self.bt_1_0b_on {
            return Err(ConnectivityError::BluetoothDisabled);
        }
        self.bt_transfers = self.bt_transfers.saturating_add(1);
        Ok(())
    }

    pub fn send_irda_frame(&mut self) -> Result<(), ConnectivityError> {
        if !self.irda_on {
            return Err(ConnectivityError::IrdaDisabled);
        }
        self.irda_transfers = self.irda_transfers.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bluetooth_1_0b_and_irda_require_radio_on() {
        let mut conn = ConnectivityDriver::new();
        assert_eq!(
            conn.send_bt_obex(),
            Err(ConnectivityError::BluetoothDisabled)
        );
        assert_eq!(conn.send_irda_frame(), Err(ConnectivityError::IrdaDisabled));

        conn.set_bluetooth(true);
        conn.set_irda(true);
        assert!(conn.send_bt_obex().is_ok());
        assert!(conn.send_irda_frame().is_ok());
        assert_eq!(conn.bt_transfers, 1);
        assert_eq!(conn.irda_transfers, 1);
    }
}
