//! Optional editor components. Application models own their data and accept
//! typed actions. The same controls work in headless tests and desktop hosts.
mod commands;
#[cfg(all(
    feature = "dialogs",
    any(target_os = "windows", target_os = "macos", target_os = "linux")
))]
pub use rfd::{AsyncFileDialog, FileDialog};
mod date;
mod dock;
mod drag;
mod notification;
mod plot;
mod rich;
pub use date::{Date, DatePicker};
pub use drag::DragDrop;
pub use notification::Toast;
pub use plot::Plot;
pub use rich::RichText;
pub use zest_widgets::CodeEditor;
mod history;
mod split;
mod table;
mod tree;

pub use commands::{Command, CommandError, CommandPalette, CommandRegistry};
pub use dock::{Dock, DockError, DockResponse, DockWindows, Edge, PaneId};
pub use history::{History, Transaction};
pub use split::{Side, SplitPane};
pub use table::{Column, DataGrid, Sort, SortDirection, Table, TableResponse};
pub use tree::{Tree, TreeError, TreeItem, TreeResponse};
