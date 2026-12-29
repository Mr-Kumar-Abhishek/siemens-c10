use c10_arch::mmio::{ReadOnly, WriteOnly};

const GSM_BASE: usize = 0x5000_3000;
const GSM_BAND_REG: usize = GSM_BASE;
const SIM_STATUS_REG: usize = GSM_BASE + 0x04;

/// Siemens C10 supports single-band 2G GSM 900 only (no GPRS, no EDGE).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GsmBand {
    Gsm900,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Absent,
    Ready,
    PinLocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallState {
    Idle,
    Dialing,
    Ringing,
    Active,
}

#[derive(Debug, Clone, Copy)]
pub struct Gsm900Modem {
    pub band: GsmBand,
    pub sim: SimState,
    pub registered: bool,
    pub rssi: u8,
    pub operator: [u8; 12],
    pub operator_len: u8,
    pub call_state: CallState,
    pub active_number: [u8; 16],
    pub active_num_len: u8,
}

impl Gsm900Modem {
    pub const fn new() -> Self {
        let mut op = [b' '; 12];
        op[0] = b'S';
        op[1] = b'I';
        op[2] = b'E';
        op[3] = b'M';
        op[4] = b'E';
        op[5] = b'N';
        op[6] = b'S';
        op[7] = b' ';
        op[8] = b'9';
        op[9] = b'0';
        op[10] = b'0';
        Self {
            band: GsmBand::Gsm900,
            sim: SimState::Ready,
            registered: true,
            rssi: 24,
            operator: op,
            operator_len: 11,
            call_state: CallState::Idle,
            active_number: [0; 16],
            active_num_len: 0,
        }
    }

    pub unsafe fn init(&mut self, band: GsmBand) {
        self.band = band;
        let reg = WriteOnly::<u32>::new(GSM_BAND_REG);
        unsafe {
            reg.write(900);
        }
    }

    pub unsafe fn read_sim_hardware(&mut self) -> SimState {
        let raw = unsafe { ReadOnly::<u32>::new(SIM_STATUS_REG).read() };
        self.sim = match raw & 0x3 {
            0 => SimState::Ready,
            1 => SimState::PinLocked,
            _ => SimState::Absent,
        };
        self.sim
    }

    pub fn signal_bars(&self) -> u8 {
        if !self.registered || self.sim != SimState::Ready {
            return 0;
        }
        match self.rssi {
            0..=5 => 1,
            6..=13 => 2,
            14..=21 => 3,
            _ => 4,
        }
    }

    pub fn operator_str(&self) -> &str {
        core::str::from_utf8(&self.operator[..self.operator_len as usize]).unwrap_or("GSM 900")
    }

    pub fn dial(&mut self, number: &[u8]) -> bool {
        if self.sim != SimState::Ready || !self.registered || number.is_empty() {
            return false;
        }
        let n = number.len().min(16);
        self.active_number[..n].copy_from_slice(&number[..n]);
        self.active_num_len = n as u8;
        self.call_state = CallState::Dialing;
        true
    }

    pub fn answer(&mut self) -> bool {
        if self.call_state == CallState::Ringing || self.call_state == CallState::Dialing {
            self.call_state = CallState::Active;
            true
        } else {
            false
        }
    }

    pub fn hangup(&mut self) {
        self.call_state = CallState::Idle;
        self.active_num_len = 0;
    }

    pub fn active_number_str(&self) -> &str {
        core::str::from_utf8(&self.active_number[..self.active_num_len as usize]).unwrap_or("")
    }
}

impl Default for Gsm900Modem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gsm900_dial_answer_hangup() {
        let mut modem = Gsm900Modem::new();
        assert_eq!(modem.band, GsmBand::Gsm900);
        assert_eq!(modem.signal_bars(), 4);
        assert!(modem.dial(b"112"));
        assert_eq!(modem.call_state, CallState::Dialing);
        assert!(modem.answer());
        assert_eq!(modem.call_state, CallState::Active);
        assert_eq!(modem.active_number_str(), "112");
        modem.hangup();
        assert_eq!(modem.call_state, CallState::Idle);
    }
}
