//! Optional editor components. Application models own their data and accept
//! typed actions. The same controls work in headless tests and desktop hosts.
mod commands;
mod dock;
mod history;
mod split;
mod table;
mod tree;

pub use commands::{Command, CommandError, CommandPalette, CommandRegistry};
pub use dock::{Dock, DockError, DockResponse, Edge, PaneId};
pub use history::{History, Transaction};
pub use split::{Side, SplitPane};
pub use table::{Column, Sort, SortDirection, Table, TableResponse};
pub use tree::{Tree, TreeError, TreeItem, TreeResponse};
