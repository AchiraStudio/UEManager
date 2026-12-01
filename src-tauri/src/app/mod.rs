//! Application-wide state and errors.

mod error;
mod state;

pub use error::{AppError, AppResult};
pub use state::AppState;
