//! Link-time optimization: what an object built with `-flto` carries to the
//! link beside its machine code, and what the link makes of it.

pub mod resolve;
pub mod symbols;
pub mod unit;
