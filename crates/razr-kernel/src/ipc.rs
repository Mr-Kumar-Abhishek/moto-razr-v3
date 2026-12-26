use crate::cap::ServiceId;

pub const MAILBOX_CAP: usize = 16;

/// Typed fixed-size micro-kernel IPC message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Message {
    pub sender: ServiceId,
    pub opcode: u16,
    pub payload: [u32; 4],
}

impl Message {
    pub const EMPTY: Self = Self {
        sender: ServiceId::Kernel,
        opcode: 0,
        payload: [0; 4],
    };

    pub const fn new(sender: ServiceId, opcode: u16, payload: [u32; 4]) -> Self {
        Self {
            sender,
            opcode,
            payload,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Mailbox {
    buf: [Message; MAILBOX_CAP],
    head: usize,
    tail: usize,
    len: usize,
}

impl Mailbox {
    const fn new() -> Self {
        Self {
            buf: [Message::EMPTY; MAILBOX_CAP],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    fn push(&mut self, msg: Message) -> bool {
        if self.len >= MAILBOX_CAP {
            return false;
        }
        self.buf[self.tail] = msg;
        self.tail = (self.tail + 1) % MAILBOX_CAP;
        self.len += 1;
        true
    }

    fn pop(&mut self) -> Option<Message> {
        if self.len == 0 {
            return None;
        }
        let msg = self.buf[self.head];
        self.head = (self.head + 1) % MAILBOX_CAP;
        self.len -= 1;
        Some(msg)
    }
}

/// Static message-passing IPC bus connecting all micro-kernel servers.
#[derive(Debug, Clone, Copy)]
pub struct IpcBus {
    mailboxes: [Mailbox; ServiceId::COUNT],
    total_sent: u32,
}

impl Default for IpcBus {
    fn default() -> Self {
        Self::new()
    }
}

impl IpcBus {
    pub const fn new() -> Self {
        Self {
            mailboxes: [Mailbox::new(); ServiceId::COUNT],
            total_sent: 0,
        }
    }

    pub fn send(&mut self, target: ServiceId, msg: Message) -> bool {
        if self.mailboxes[target.index()].push(msg) {
            self.total_sent = self.total_sent.saturating_add(1);
            true
        } else {
            false
        }
    }

    pub fn recv(&mut self, target: ServiceId) -> Option<Message> {
        self.mailboxes[target.index()].pop()
    }

    pub fn pending(&self, target: ServiceId) -> usize {
        self.mailboxes[target.index()].len
    }

    pub fn total_sent(&self) -> u32 {
        self.total_sent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_send_recv_fifo_and_bounds() {
        let mut bus = IpcBus::new();
        for i in 0..MAILBOX_CAP {
            let msg = Message::new(ServiceId::Telephony, i as u16, [i as u32, 0, 0, 0]);
            assert!(bus.send(ServiceId::Compositor, msg));
        }
        assert!(!bus.send(ServiceId::Compositor, Message::EMPTY));
        assert_eq!(bus.pending(ServiceId::Compositor), MAILBOX_CAP);

        let first = bus.recv(ServiceId::Compositor).unwrap();
        assert_eq!(first.opcode, 0);
        assert_eq!(first.sender, ServiceId::Telephony);
        assert_eq!(bus.total_sent(), MAILBOX_CAP as u32);
    }
}
