/// Hardware interrupt sources on the Motorola RAZR V3 Neptune platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrqSource {
    Timer1kHz,
    Keypad(u8),
    LidHallSensor(bool),
    BasebandUart,
    CameraVsync,
    BluetoothHci,
    UsbVbus(bool),
}

pub const IRQ_RING_CAP: usize = 32;

/// Fixed-size lock-free-style IRQ event ring buffer.
#[derive(Debug, Clone, Copy)]
pub struct IrqRing {
    buf: [Option<IrqSource>; IRQ_RING_CAP],
    head: usize,
    tail: usize,
    len: usize,
}

impl Default for IrqRing {
    fn default() -> Self {
        Self::new()
    }
}

impl IrqRing {
    pub const fn new() -> Self {
        Self {
            buf: [None; IRQ_RING_CAP],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn push(&mut self, irq: IrqSource) -> bool {
        if self.len >= IRQ_RING_CAP {
            return false;
        }
        self.buf[self.tail] = Some(irq);
        self.tail = (self.tail + 1) % IRQ_RING_CAP;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<IrqSource> {
        if self.len == 0 {
            return None;
        }
        let irq = self.buf[self.head].take();
        self.head = (self.head + 1) % IRQ_RING_CAP;
        self.len -= 1;
        irq
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn irq_ring_preserves_order() {
        let mut ring = IrqRing::new();
        assert!(ring.push(IrqSource::Timer1kHz));
        assert!(ring.push(IrqSource::LidHallSensor(false)));
        assert_eq!(ring.len(), 2);
        assert_eq!(ring.pop(), Some(IrqSource::Timer1kHz));
        assert_eq!(ring.pop(), Some(IrqSource::LidHallSensor(false)));
        assert!(ring.is_empty());
    }
}
