//! Types related to task management

use super::TaskContext;

/// The size of syscall stat array.
pub const SYSCALL_STAT_SIZE: usize = 512;

/// The task control block (TCB) of a task.
#[derive(Copy, Clone)]
pub struct TaskControlBlock {
    /// The task status in it's lifecycle
    pub task_status: TaskStatus,
    /// The task context
    pub task_cx: TaskContext,
    /// The syscall times of current task.
    pub syscall_times: [usize; SYSCALL_STAT_SIZE],
}

/// The status of a task
#[derive(Copy, Clone, PartialEq)]
pub enum TaskStatus {
    /// uninitialized
    UnInit,
    /// ready to run
    Ready,
    /// running
    Running,
    /// exited
    Exited,
}
