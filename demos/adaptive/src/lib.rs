//! Shared field journal UI. The host supplies the window and event loop.
mod app;
mod art;
mod editor;
mod journal;
#[cfg(test)]
mod tests;

pub use app::{Journal, context};
