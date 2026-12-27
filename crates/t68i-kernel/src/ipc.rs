#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message {
    pub sender: u8,
    pub opcode: u16,
    pub arg0: u32,
    pub arg1: u32,
}

impl Message {
    pub const EMPTY: Self = Self {
        sender: 0,
        opcode: 0,
        arg0: 0,
        arg1: 0,
    };

    pub const fn new(sender: u8, opcode: u16, arg0: u32, arg1: u32) -> Self {
        Self {
            sender,
            opcode,
            arg0,
            arg1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IpcError {
    MailboxFull,
    MailboxEmpty,
}

/// Bounded zero-allocation FIFO IPC endpoint.
pub struct IpcEndpoint<const N: usize> {
    buf: [Message; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> Default for IpcEndpoint<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> IpcEndpoint<N> {
    pub const fn new() -> Self {
        Self {
            buf: [Message::EMPTY; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    pub fn send(&mut self, msg: Message) -> Result<(), IpcError> {
        if self.len >= N {
            return Err(IpcError::MailboxFull);
        }
        self.buf[self.tail] = msg;
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        Ok(())
    }

    pub fn recv(&mut self) -> Result<Message, IpcError> {
        if self.len == 0 {
            return Err(IpcError::MailboxEmpty);
        }
        let msg = self.buf[self.head];
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Ok(msg)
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
    fn ipc_send_recv_fifo_and_bounds() {
        let mut ep = IpcEndpoint::<2>::new();
        assert_eq!(ep.recv(), Err(IpcError::MailboxEmpty));
        assert!(ep.send(Message::new(1, 10, 100, 200)).is_ok());
        assert!(ep.send(Message::new(2, 20, 300, 400)).is_ok());
        assert_eq!(
            ep.send(Message::new(3, 30, 0, 0)),
            Err(IpcError::MailboxFull)
        );

        let m1 = ep.recv().unwrap();
        assert_eq!(m1.sender, 1);
        assert_eq!(m1.opcode, 10);
        let m2 = ep.recv().unwrap();
        assert_eq!(m2.sender, 2);
        assert!(ep.is_empty());
    }
}
