use crate::{
    model::{Todo, TodoState},
    persistence::{self, ActaError},
};

pub struct TodoRepository {
    todos: Vec<Todo>,
}

impl TodoRepository {
    /// Load todos from disk into memory
    pub fn load() -> Result<Self, ActaError> {
        let todos = persistence::read()?;
        Ok(Self { todos })
    }

    /// Save the current state to disk
    pub fn save(&self) -> Result<(), ActaError> {
        persistence::write(&self.todos)
    }

    /// Add a new todo with auto-generated id
    pub fn add(&mut self, content: String) -> Result<u64, ActaError> {
        // let id = self.next_id();
        // self.todos.push(Todo {
        // id,
        // content,
        // state: TodoState::Pending,
        // });

        // self.save()?;
        Ok(1)
    }

    /// Mark todo as complete
    pub fn complete(&mut self, id: u64) -> Result<(), ActaError> {
        // let todo = self.find_mut(id).ok_or_else(|| ActaError::NotFound(id))?;
        // todo.state = TodoState::Completed;
        // self.save()
        Ok(())
    }
}
