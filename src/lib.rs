pub mod compiler;
pub mod database;
pub mod lexer;
mod value;
pub mod vm;
pub mod worker;
pub use vm::Vm;
pub use worker::{WorkerError, WorkerPool};

pub mod package;
mod stdlib;

pub fn standard_functions() -> &'static [(&'static str, usize)] {
    stdlib::BUILTINS
}
pub mod network;
#[cfg(any(windows, feature = "odbc"))]
pub mod odbc;
