pub use flipr_macros::{function, lazy_function};

pub mod backend;
pub use backend::*;

pub mod core;
pub use core::*;

pub mod num;
pub use num::*;

pub mod real;
pub use real::*;

pub mod switch;
pub use switch::*;

pub mod tuple;
pub use tuple::*;
