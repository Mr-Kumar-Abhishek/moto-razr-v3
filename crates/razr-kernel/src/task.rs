use crate::cap::ServiceId;

pub const MAX_TASKS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum Priority {
    Idle = 0,
    Normal = 1,
    High = 2,
    Realtime = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Unused,
    Ready,
    Running,
    BlockedIpc,
    Sleeping,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskControlBlock {
    pub id: u8,
    pub service: ServiceId,
    pub priority: Priority,
    pub state: TaskState,
    pub ticks_run: u32,
}

impl TaskControlBlock {
    pub const EMPTY: Self = Self {
        id: 0,
        service: ServiceId::Kernel,
        priority: Priority::Idle,
        state: TaskState::Unused,
        ticks_run: 0,
    };
}

/// Preemptive priority micro-kernel scheduler.
#[derive(Debug, Clone, Copy)]
pub struct Scheduler {
    tasks: [TaskControlBlock; MAX_TASKS],
    current: Option<usize>,
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            tasks: [TaskControlBlock::EMPTY; MAX_TASKS],
            current: None,
        }
    }

    pub fn spawn(&mut self, service: ServiceId, priority: Priority) -> Option<u8> {
        for (idx, tcb) in self.tasks.iter_mut().enumerate() {
            if tcb.state == TaskState::Unused {
                *tcb = TaskControlBlock {
                    id: idx as u8,
                    service,
                    priority,
                    state: TaskState::Ready,
                    ticks_run: 0,
                };
                return Some(idx as u8);
            }
        }
        None
    }

    pub fn schedule_next(&mut self) -> Option<ServiceId> {
        if let Some(cur) = self.current {
            if self.tasks[cur].state == TaskState::Running {
                self.tasks[cur].state = TaskState::Ready;
            }
        }
        let mut best: Option<usize> = None;
        for (idx, tcb) in self.tasks.iter().enumerate() {
            if tcb.state == TaskState::Ready {
                let better = match best {
                    None => true,
                    Some(b) => tcb.priority > self.tasks[b].priority,
                };
                if better {
                    best = Some(idx);
                }
            }
        }
        if let Some(idx) = best {
            self.tasks[idx].state = TaskState::Running;
            self.tasks[idx].ticks_run = self.tasks[idx].ticks_run.saturating_add(1);
            self.current = Some(idx);
            Some(self.tasks[idx].service)
        } else {
            self.current = None;
            None
        }
    }

    pub fn block_on_ipc(&mut self, id: u8) {
        if let Some(tcb) = self.tasks.get_mut(id as usize) {
            if tcb.state != TaskState::Unused {
                tcb.state = TaskState::BlockedIpc;
            }
        }
    }

    pub fn wake(&mut self, id: u8) {
        if let Some(tcb) = self.tasks.get_mut(id as usize) {
            if matches!(tcb.state, TaskState::BlockedIpc | TaskState::Sleeping) {
                tcb.state = TaskState::Ready;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_picks_highest_priority_and_handles_ipc_block() {
        let mut sched = Scheduler::new();
        let apps = sched.spawn(ServiceId::Apps, Priority::Normal).unwrap();
        let tel = sched
            .spawn(ServiceId::Telephony, Priority::Realtime)
            .unwrap();
        assert_eq!(sched.schedule_next(), Some(ServiceId::Telephony));
        sched.block_on_ipc(tel);
        assert_eq!(sched.schedule_next(), Some(ServiceId::Apps));
        sched.wake(tel);
        assert_eq!(sched.schedule_next(), Some(ServiceId::Telephony));
        let _ = apps;
    }
}
