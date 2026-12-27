#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrqSource {
    None,
    TimerTick,
    Joystick,
    CommuniCamPlug,
    GsmRx,
    IncomingCall,
    Bluetooth,
    IrDa,
}

/// Fixed-capacity ring buffer for hardware interrupts routed to user-space servers.
pub struct IrqRing<const N: usize> {
    ring: [IrqSource; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> Default for IrqRing<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> IrqRing<N> {
    pub const fn new() -> Self {
        Self {
            ring: [IrqSource::None; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, irq: IrqSource) -> bool {
        if self.len >= N {
            return false;
        }
        self.ring[self.tail] = irq;
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<IrqSource> {
        if self.len == 0 {
            return None;
        }
        let item = self.ring[self.head];
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(item)
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irq_ring_preserves_order() {
        let mut ring = IrqRing::<4>::new();
        assert!(ring.push(IrqSource::Joystick));
        assert!(ring.push(IrqSource::CommuniCamPlug));
        assert!(ring.push(IrqSource::IncomingCall));
        assert_eq!(ring.pop(), Some(IrqSource::Joystick));
        assert_eq!(ring.pop(), Some(IrqSource::CommuniCamPlug));
        assert_eq!(ring.pop(), Some(IrqSource::IncomingCall));
        assert_eq!(ring.pop(), None);
    }
}
