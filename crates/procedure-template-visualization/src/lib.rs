#![doc = include_str!("../README.md")]

#[cfg(all(test, target_os = "linux"))]
#[global_allocator]
static ALLOCATOR: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

mod errors;
mod flowchart;
mod table_icons;

pub use errors::Error;
pub use flowchart::flowchart;
