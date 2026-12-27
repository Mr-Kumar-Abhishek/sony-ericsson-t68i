use crate::cap::CapSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    BlockedOnIpc,
    Suspended,
}

#[derive(Debug, Clone, Copy)]
pub struct TaskControlBlock {
    pub id: u8,
    pub name: &'static str,
    pub priority: u8,
    pub state: TaskState,
    pub caps: CapSet,
}

impl TaskControlBlock {
    pub const EMPTY: Self = Self {
        id: 0,
        name: "",
        priority: 0,
        state: TaskState::Suspended,
        caps: CapSet::NONE,
    };

    pub const fn new(id: u8, name: &'static str, priority: u8, caps: CapSet) -> Self {
        Self {
            id,
            name,
            priority,
            state: TaskState::Ready,
            caps,
        }
    }
}

/// Fixed-slot priority scheduler (higher `priority` value wins).
pub struct Scheduler<const N: usize> {
    tasks: [TaskControlBlock; N],
    count: usize,
}

impl<const N: usize> Default for Scheduler<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> Scheduler<N> {
    pub const fn new() -> Self {
        Self {
            tasks: [TaskControlBlock::EMPTY; N],
            count: 0,
        }
    }

    pub fn spawn(&mut self, tcb: TaskControlBlock) -> bool {
        if self.count >= N {
            return false;
        }
        self.tasks[self.count] = tcb;
        self.count += 1;
        true
    }

    pub fn set_state(&mut self, id: u8, state: TaskState) {
        let mut i = 0;
        while i < self.count {
            if self.tasks[i].id == id {
                self.tasks[i].state = state;
                return;
            }
            i += 1;
        }
    }

    pub fn pick_next(&self) -> Option<u8> {
        let mut best: Option<(u8, u8)> = None;
        let mut i = 0;
        while i < self.count {
            let t = &self.tasks[i];
            if t.state == TaskState::Ready {
                match best {
                    None => best = Some((t.id, t.priority)),
                    Some((_, prio)) if t.priority > prio => best = Some((t.id, t.priority)),
                    _ => {}
                }
            }
            i += 1;
        }
        best.map(|(id, _)| id)
    }

    pub fn task(&self, id: u8) -> Option<&TaskControlBlock> {
        let mut i = 0;
        while i < self.count {
            if self.tasks[i].id == id {
                return Some(&self.tasks[i]);
            }
            i += 1;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_picks_highest_priority_and_handles_ipc_block() {
        let mut sched = Scheduler::<4>::new();
        assert!(sched.spawn(TaskControlBlock::new(1, "ui", 10, CapSet::DISPLAY)));
        assert!(sched.spawn(TaskControlBlock::new(2, "modem", 30, CapSet::MODEM)));
        assert_eq!(sched.pick_next(), Some(2));
        sched.set_state(2, TaskState::BlockedOnIpc);
        assert_eq!(sched.pick_next(), Some(1));
    }
}
