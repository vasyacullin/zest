//! Two native windows share tab ownership while documents stay in the model.
#![cfg_attr(
    all(windows, feature = "windows-gui", not(test)),
    windows_subsystem = "windows"
)]
use std::{cell::RefCell, collections::BTreeMap, time::Duration};
use zest::{
    extras::{Dock, DockWindows, Edge},
    prelude::*,
};
use zest_demo::Result;

struct Workspace {
    docks: DockWindows<String>,
    notes: BTreeMap<String, TextBuffer>,
    saved: Option<[String; 2]>,
    status: String,
}

impl Workspace {
    fn new() -> Result<Self> {
        let mut docks = DockWindows::default();
        let mut draft = Dock::new(["Brief".to_string(), "Copy".to_string()])?;
        draft.split(
            draft.first_pane(),
            Edge::Bottom,
            0.32,
            ["Changes".to_owned()],
        )?;
        docks.insert(0, draft);
        docks.insert(1, Dock::new(["Paper".to_owned(), "Ink".to_owned()])?);
        let notes = [
            ("Brief", "A set of three prints for the winter collection."),
            ("Copy", "First light over the water"),
            ("Changes", "Check the paper samples before the next proof."),
            ("Paper", "Linen, 300 gsm\nCotton, 250 gsm"),
            ("Ink", "Indigo\nBurnt sienna"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), TextBuffer::new(v)))
        .collect();
        Ok(Self {
            docks,
            notes,
            saved: None,
            status: "Drag tabs between windows or to a pane edge.".into(),
        })
    }

    fn save(&mut self) -> Result {
        let snapshot = |key| -> Result<String> {
            let dock = self
                .docks
                .dock(key)
                .ok_or("Open both windows to save a layout.")?;
            Ok(dock.save_layout()?)
        };
        self.saved = Some([snapshot(0)?, snapshot(1)?]);
        self.status = "Saved both layouts for this session.".into();
        Ok(())
    }

    fn restore(&mut self) -> Result {
        let [a, b] = self.saved.as_ref().ok_or("Save the layout first.")?;
        // Decode both trees before replacing either. Text edits remain in notes.
        let first = Dock::load_layout(a)?;
        let second = Dock::load_layout(b)?;
        self.docks.insert(0, first);
        self.docks.insert(1, second);
        self.status = "Restored pane sizes, tabs and selections.".into();
        Ok(())
    }

    fn ui(&mut self, ui: &mut Ui<'_>, key: u64, peer: &RepaintSignal) {
        ui.row(|ui| {
            let save = ui.button("Save layout").clicked();
            let restore = ui
                .add_enabled(self.saved.is_some(), Button::new("Restore layout"))
                .clicked();
            if save || restore {
                if !peer.request() || self.docks.dock(1 - key).is_none() {
                    self.status = "This action needs both windows.".into();
                } else if let Err(error) = if restore { self.restore() } else { self.save() } {
                    self.status = error.to_string();
                }
                ui.request_repaint();
            }
        });
        ui.caption(&self.status);
        let room = Size::new(
            (ui.viewport().width - 24.).max(1.),
            (ui.viewport().height - 112.).max(1.),
        );
        self.docks.show(ui, key, room, |ui, tab, space| {
            if let Some(text) = self.notes.get_mut(tab) {
                ui.panel(Panel::column().padding(14.).gap(8.), |ui| {
                    ui.heading(tab);
                    ui.add(
                        TextEdit::new(text)
                            .named(format!("Edit {tab}"))
                            .multiline((space.height - 76.).max(64.) as f32),
                    );
                });
            }
        });
    }
}

fn context() -> Context {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().padding(12.).gap(8.);
    ctx
}

fn main() -> Result {
    let smoke = std::env::args().any(|arg| arg == "--window-smoke");
    let workspace = RefCell::new(Workspace::new()?);
    let windows = [context(), context()];
    let signals = windows.each_ref().map(Context::repaint_signal);
    let views = windows.into_iter().enumerate().map(|(index, ctx)| {
        let mut options =
            WindowOptions::new(["Zest / Draft", "Zest / Materials"][index]).with_native_theme(true);
        options.size = Size::new(620., 580.);
        options.min_size = Some(Size::new(420., 360.));
        let model = &workspace;
        let peer = &signals[1 - index];
        let mut first = None;
        DesktopWindow::new(options, ctx, move |ui| {
            model.borrow_mut().ui(ui, index as u64, peer);
            if smoke {
                let start = *first.get_or_insert(ui.time());
                let delay =
                    Duration::from_millis(720).saturating_sub(ui.time().saturating_sub(start));
                if delay.is_zero() {
                    ui.close();
                } else {
                    ui.request_repaint_after(delay);
                }
            }
        })
    });
    run_windows(views)
}

#[test]
fn restoring_both_windows_retains_the_document() {
    let mut app = Workspace::new().unwrap();
    app.save().unwrap();
    let mut one = app.docks.remove(0).unwrap();
    let mut two = app.docks.remove(1).unwrap();
    let tab = "Copy".to_owned();
    one.close(&tab).unwrap();
    two.add(two.first_pane(), tab.clone()).unwrap();
    app.docks.insert(0, one);
    app.docks.insert(1, two);
    app.notes
        .insert(tab.clone(), TextBuffer::new("Edited after save"));
    app.restore().unwrap();
    assert!(app.docks.dock(0).unwrap().pane_of(&tab).is_some());
    assert!(app.docks.dock(1).unwrap().pane_of(&tab).is_none());
    assert_eq!(app.notes[&tab].text(), "Edited after save");
    let mut one = context();
    let mut two = context();
    let frames = FrameInput::new(620., 580.);
    for _ in 0..3 {
        one.frame(frames, |ui| app.ui(ui, 0, &two.repaint_signal()))
            .unwrap();
        two.frame(frames, |ui| app.ui(ui, 1, &one.repaint_signal()))
            .unwrap();
    }
}
