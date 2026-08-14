use crate::scheduler::task::Task;

pub struct TaskQueue {
    /// Always points to a `None` in [`Self::tasks`] and always the lowest `None`.
    next_free_index: usize,
    tasks: Vec<Option<Task>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TaskQueueId(usize);

impl Default for TaskQueue {
    fn default() -> Self {
        Self {
            next_free_index: 0,
            tasks: vec![None],
        }
    }
}

impl TaskQueue {
    pub fn add(&mut self, task: Task) -> TaskQueueId {
        let task_id = TaskQueueId(self.next_free_index);

        self.tasks[self.next_free_index] = Some(task);

        loop {
            self.next_free_index += 1;

            let Some(probe) = self.tasks.get(self.next_free_index) else {
                self.tasks.push(None);
                break;
            };

            if let None = probe {
                break;
            }
        }

        task_id
    }

    pub fn remove(&mut self, task_id: TaskQueueId) -> Option<Task> {
        let task = self.tasks.get_mut(task_id.0)?.take()?;

        if task_id.0 < self.next_free_index {
            self.next_free_index = task_id.0;
        }

        Some(task)
    }

    pub fn iter(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter().filter_map(Option::as_ref)
    }
}
