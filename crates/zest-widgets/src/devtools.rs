use crate::{prelude::*, ui::Node};
use std::{
    collections::{HashMap, VecDeque},
    time::Duration,
};
use std::{ops::Range, sync::Arc};
use zest_core::Scene;
use zest_layout::LayoutSnapshot;
use zest_paint::{DisplayList, Primitive};

// Keep indices into the immutable frame instead of cloning geometry. The
// second interval belongs to scrollbars drawn after the widget's children.
pub(crate) type PaintRanges = HashMap<WidgetId, [Range<usize>; 2]>;
pub(crate) struct PaintRecord {
    pub list: Arc<DisplayList>,
    pub ranges: PaintRanges,
}
impl PaintRecord {
    // Indices are local to a snapshot. Compare colors and geometry even when
    // the same slot is reused, and ignore renumbering caused by other widgets.
    fn commands(
        &self,
        range: &Range<usize>,
    ) -> impl Iterator<Item = (Primitive, Option<&Gradient>)> {
        self.list
            .primitives()
            .skip(range.start)
            .take(range.len())
            .map(|mut command| {
                let fill = if let Primitive::GradientFill { gradient, .. }
                | Primitive::GradientTriangle { gradient, .. } = &mut command
                {
                    let fill = &self.list.gradients()[*gradient];
                    *gradient = 0;
                    Some(fill)
                } else {
                    None
                };
                (command, fill)
            })
    }

    fn changed(&self, previous: &Self, id: &WidgetId) -> bool {
        let (Some(now), Some(old)) = (self.ranges.get(id), previous.ranges.get(id)) else {
            return false;
        };
        now.iter()
            .zip(old)
            .any(|(a, b)| a.len() != b.len() || !self.commands(a).eq(previous.commands(b)))
    }
}

/// Opt-in, in-memory trace. Includes text and file paths. Use a fresh context
/// with the same application state and resources when replaying.
#[derive(Default, Clone, Debug)]
pub struct Recording {
    frames: Vec<(FrameInput, Vec<Event>)>,
    pending: Vec<Event>,
}
impl Recording {
    /// Borrow captured frames in playback order, each paired with its preceding events.
    pub fn frames(&self) -> &[(FrameInput, Vec<Event>)] {
        &self.frames
    }
    /// Feed each batch to the context and rebuild the view once per recorded frame.
    /// Return the final frame, or `None` for an empty recording.
    pub fn replay(
        &self,
        context: &mut Context,
        mut view: impl FnMut(&mut Ui<'_>),
    ) -> Result<Option<Frame>, UiError> {
        let mut last = None;
        for (input, events) in &self.frames {
            for e in events {
                context.handle_event(e.clone());
            }
            last = Some(context.frame(*input, &mut view)?);
        }
        Ok(last)
    }
    /// Step a test harness through the recorded batches and timestamps in order.
    pub fn replay_harness<A>(
        &self,
        app: &mut crate::testing::Harness<A>,
    ) -> Result<(), crate::testing::TestError> {
        for (input, events) in &self.frames {
            app.step(*input, events.iter().cloned())?;
        }
        Ok(())
    }
}
impl Context {
    /// Start a fresh in-memory trace and stop any inspector playback.
    /// Input can contain private text and file paths.
    pub fn start_recording(&mut self) {
        self.inspector.manual = false;
        if let Some(playback) = self.inspector.playback.take() {
            for event in playback.finish() {
                self.dispatch_input(event);
            }
        }
        self.inspector.recording = Some(Recording::default());
    }
    /// Take the active recording, if any. Only events followed by a frame are replayed.
    pub fn stop_recording(&mut self) -> Option<Recording> {
        self.inspector.manual = false;
        self.inspector.recording.take()
    }
    /// Borrow the developer overlay and its latest observations.
    pub fn inspector(&self) -> &Inspector {
        &self.inspector
    }
    /// Access inspector options and provide host performance or atlas data.
    pub fn inspector_mut(&mut self) -> &mut Inspector {
        &mut self.inspector
    }
}
/// One sample for the inspector's performance graphs. Host measurements
/// remain optional when a platform cannot collect them.
#[derive(Default, Clone, Copy, Debug)]
pub struct PerformanceSample {
    /// Elapsed CPU time in milliseconds spent building the inspected frame.
    pub frame_ms: f32,
    /// Process CPU usage as a percentage of available processor capacity.
    pub cpu_percent: Option<f32>,
    /// Percentage of the sampling interval spent on measured GPU work.
    pub gpu_percent: Option<f32>,
    /// Resident process memory in bytes when reported by the host.
    pub memory_bytes: Option<u64>,
}
#[derive(Default)]
struct Playback {
    next: usize,
    started: Option<Duration>,
    host_blurred: bool,
}

impl Playback {
    // Recorded focus transitions belong to the replay. Resume the live host
    // even if playback stopped between a recorded blur and its matching gain.
    fn finish(&self) -> [Event; 2] {
        [Event::Cancel, Event::Focus(!self.host_blurred)]
    }
}

/// Per-context developer overlay, selection, recordings and diagnostics.
#[derive(Default)]
pub struct Inspector {
    /// Show the inspector and collect frame observations.
    pub open: bool,
    /// Use the next pointer selection to inspect a widget.
    pub picking: bool,
    /// Compare paint commands and highlight regions affected by changes.
    pub damage: bool,
    /// Show the renderer's texture atlas previews.
    pub atlas: bool,
    /// The widget currently selected for inspection, if any.
    pub selected: Option<WidgetId>,
    /// Atlas page images supplied by the host for the current preview.
    pub pages: Vec<ImageData>,
    /// Latest timing, utilization and memory readings.
    pub performance: PerformanceSample,
    history: VecDeque<PerformanceSample>,
    recording: Option<Recording>,
    manual: bool,
    last: Option<Recording>,
    playback: Option<Playback>,
    status: Option<&'static str>,
    styles: HashMap<WidgetId, (Style, Theme)>,
    previous: Option<LayoutSnapshot>,
    painted: Option<PaintRecord>,
    changes: Vec<(Rect<Logical>, String)>,
    overlay: Option<WidgetId>,
    swallow_release: bool,
    preview: Option<WidgetId>,
    left: bool,
    bottom: bool,
}
impl Inspector {
    /// Visible rectangles and reasons recorded by the latest change comparison.
    pub fn changes(&self) -> &[(Rect<Logical>, String)] {
        &self.changes
    }
    /// Last trace captured interactively. Programmatic recordings are
    /// returned by Context::stop_recording instead.
    pub fn last_recording(&self) -> Option<&Recording> {
        self.last.as_ref()
    }
    /// Whether the inspector is capturing input and frame batches.
    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }
    /// Whether interactive playback of an inspector recording is in progress.
    pub fn is_replaying(&self) -> bool {
        self.playback.is_some()
    }

    /// Advance one captured batch, preserving delays even on an idle host.
    /// Replaying never re-enters the inspector's own input controls.
    pub(crate) fn playback_step(
        &mut self,
        frame: FrameInput,
    ) -> Option<(Vec<Event>, Option<Duration>)> {
        let playback = self.playback.as_mut()?;
        let recording = self.last.as_ref()?;
        let current = recording.frames.get(playback.next);
        if self.open
            || current.is_none()
            || current.is_some_and(|(input, _)| input.viewport != frame.viewport)
        {
            self.status = Some(if self.open {
                "Replay cancelled"
            } else if current.is_none() {
                "Replay complete"
            } else {
                "Window size changed. Replay stopped."
            });
            let events = Vec::from(playback.finish());
            self.playback = None;
            self.open = true;
            return Some((events, None));
        }
        let started = *playback.started.get_or_insert(frame.time);
        let elapsed = frame.time.saturating_sub(started);
        let first = recording.frames[0].0.time;
        let wait = |input: &FrameInput| input.time.saturating_sub(first).saturating_sub(elapsed);
        let (input, events) = current?;
        let delay = wait(input);
        if !delay.is_zero() {
            return Some((Vec::new(), Some(delay)));
        }
        playback.next += 1;
        let next = recording
            .frames
            .get(playback.next)
            .map_or(Duration::ZERO, |(t, _)| wait(t));
        Some((events.clone(), Some(next)))
    }
    pub(crate) fn event(
        &mut self,
        event: &Event,
        layout: Option<&LayoutSnapshot>,
        ime_key: bool,
    ) -> bool {
        if matches!(event, Event::Cancel | Event::Focus(false)) {
            // The host may never send the release paired with a pick.
            self.swallow_release = false;
            self.preview = None;
        }
        let toggle = *event == Event::Shortcut(Shortcut::function(12));
        if let Some(playback) = &mut self.playback {
            if let Event::Focus(focused) = event {
                playback.host_blurred = !focused;
            }
            if toggle || playback.host_blurred {
                self.open = true;
            }
            return !matches!(event, Event::Focus(_));
        }
        if self.manual && toggle && !ime_key {
            self.open = true;
            return true;
        }
        if let Some(r) = &mut self.recording {
            r.pending.push(event.clone());
        }
        // Keep the original Escape in recordings, but let the editor consume
        // it before a picker or function key binding can change the overlay.
        if ime_key {
            return false;
        }
        if toggle {
            self.open = !self.open;
            self.picking = false;
            return true;
        }
        if self.swallow_release && matches!(event, Event::Release(_)) {
            self.swallow_release = false;
            return true;
        }
        if self.open
            && self.picking
            && let Some(l) = layout
        {
            let position = match event {
                Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    self.picking = false;
                    self.preview = None;
                    return true;
                }
                Event::Move(p) | Event::Press { position: p, .. } => *p,
                Event::Leave => {
                    self.preview = None;
                    return true;
                }
                _ => return false,
            };
            if !position.x.is_finite() || !position.y.is_finite() {
                return false;
            }
            let target = l.hit_test(position, |id| !self.in_overlay(id)).cloned();
            if matches!(event, Event::Move(_)) {
                self.preview = target;
            } else {
                self.selected = target;
                self.preview = None;
                self.left = position.x > l.viewport().width * 0.5;
                self.bottom = position.y < l.viewport().height * 0.5;
                self.picking = false;
                self.swallow_release = true;
            }
            return true;
        }
        false
    }
    fn in_overlay(&self, id: &WidgetId) -> bool {
        self.overlay
            .as_ref()
            .is_some_and(|o| id == o || id.is_descendant_of(o))
    }
    pub(crate) fn observe(
        &mut self,
        frame: FrameInput,
        layout: &LayoutSnapshot,
        scene: &Scene,
        nodes: &HashMap<WidgetId, Node>,
        painted: Option<PaintRecord>,
    ) {
        let stop = self.manual && self.open;
        if let Some(r) = &mut self.recording
            && (!stop || !r.pending.is_empty())
        {
            r.frames.push((frame, std::mem::take(&mut r.pending)));
        }
        if stop {
            self.manual = false;
            self.last = self.recording.take();
        }
        if !self.open {
            self.painted = None;
            if self.previous.take().is_some() {
                self.history.clear();
                self.pages.clear();
                self.styles.clear();
                self.changes.clear();
            }
            return;
        }
        self.changes.clear();
        let dirty = scene.paint_invalidation();
        let changes = self.previous.as_ref().map(|old| layout.changes_since(old));
        let mut note = |id: &WidgetId, reason: &str, snapshot: &LayoutSnapshot| {
            if self
                .overlay
                .as_ref()
                .is_some_and(|root| id == root || id.is_descendant_of(root))
            {
                return;
            }
            if let Some(b) = snapshot.visible_bounds(id) {
                self.changes
                    .push((b, format!("{reason} · {:?}", id.role())));
            }
        };
        for id in &dirty.widgets {
            note(id, "Paint invalidated", layout);
        }
        if let (Some(changes), Some(old)) = (changes, &self.previous) {
            for id in changes.added {
                note(&id, "Added", layout);
            }
            for id in changes.removed {
                note(&id, "Removed", old);
            }
            for id in changes.changed {
                note(&id, "Previous bounds", old);
                note(&id, "Layout or scroll", layout);
            }
        }
        for (id, node) in nodes {
            if self
                .styles
                .get(id)
                .is_some_and(|s| *s != (node.style, node.theme))
            {
                note(id, "Style or theme", layout);
            } else if let (Some(now), Some(old)) = (&painted, &self.painted)
                && now.changed(old, id)
            {
                note(id, "Draw commands changed", layout);
            }
        }
        self.painted = painted;
        self.styles = nodes
            .iter()
            .map(|(id, n)| (id.clone(), (n.style, n.theme)))
            .collect();
        self.previous = Some(layout.clone());
    }
    pub(crate) fn show(&mut self, ui: &mut Ui<'_>) {
        if !self.open {
            if self.manual || self.playback.is_some() {
                let width = ui.viewport().width.min(226.);
                ui.panel(
                    Panel::row()
                        .absolute(ui.viewport().width - width, 0.)
                        .padding(6.)
                        .width(width as f32)
                        .background(ui.theme().colors.surface),
                    |ui| {
                        ui.caption(if self.manual {
                            "Recording · F12 to stop"
                        } else {
                            "Replaying · F12 to cancel"
                        });
                    },
                );
            }
            return;
        }
        if self.picking {
            // Let the hit test reach widgets normally hidden by the inspector.
            let panel = Panel::row()
                .absolute(0., 0.)
                .padding(6.)
                .background(ui.theme().colors.surface);
            let (id, _) = ui.panel_with_ref("zest-inspector", panel, |ui, _| {
                ui.caption("Pick a widget · Escape to cancel");
            });
            self.overlay = Some(id);
            ui.set_cursor(Cursor::Crosshair);
            ui.build.outline.clone_from(&self.preview);
            return;
        }
        if self.manual {
            // The last input batch is sealed by observe after this view.
            ui.request_repaint();
        }
        if self.history.len() >= 120 {
            self.history.pop_front();
        }
        self.history.push_back(self.performance);
        let size = ui.viewport();
        let narrow = size.width < 520.;
        let width = if narrow {
            size.width
        } else {
            (size.width * 0.42).clamp(260., 410.)
        };
        let height = if narrow {
            size.height * 0.48
        } else {
            size.height
        };
        let panel = Panel::column()
            .absolute(
                if self.left { 0. } else { size.width - width },
                if self.bottom {
                    size.height - height
                } else {
                    0.
                },
            )
            .width(width as f32)
            .height(height as f32)
            .background(ui.theme().colors.surface)
            .gap(6.)
            .padding(12.)
            .scroll();
        let (id, _) = ui.panel_with_ref("zest-inspector", panel, |ui, _| {
            ui.row(|ui| {
                ui.heading("Inspector");
                if ui.button("Close").clicked() {
                    self.open = false;
                    ui.request_repaint();
                }
            });
            if ui.selectable(self.picking, "Pick widget").clicked() {
                self.picking = true;
                self.preview = None;
                ui.request_repaint();
            }
            ui.checkbox(&mut self.damage, "Show repaint regions");
            if self.recording.is_none() {
                ui.caption("Captures text and file paths in memory.");
                if ui.button("Record until F12").clicked() {
                    self.open = false;
                    self.picking = false;
                    self.manual = true;
                    self.status = None;
                    self.recording = Some(Recording::default());
                    ui.request_repaint();
                }
                if let Some(trace) = &self.last {
                    ui.caption(format!(
                        "{} frames. Repeats actions in the current window.",
                        trace.frames.len()
                    ));
                    ui.row(|ui| {
                        if ui.button("Replay").clicked() {
                            self.picking = false;
                            self.open = false;
                            self.playback = Some(Playback::default());
                            ui.request_repaint();
                        }
                        if ui.button("Discard").clicked() {
                            self.open = true;
                            self.playback = None;
                            self.last = None;
                            self.status = None;
                            ui.request_repaint();
                        }
                    });
                }
                if let Some(message) = self.status {
                    ui.caption(message);
                }
            }
            ui.checkbox(&mut self.atlas, "Texture atlas");
            if self.atlas {
                if self.pages.is_empty() {
                    ui.caption("No live atlas pages");
                }
                for (i, page) in self.pages.iter().enumerate() {
                    ui.add_keyed(i, Image::new(page).width((width - 48.).max(1.) as f32));
                }
            }
            if let Some(id) = &self.selected {
                ui.label(format!("{id:?}"));
                if let Some((style, theme)) = self.styles.get(id) {
                    ui.caption(format!("{style:?}"));
                    ui.caption(format!(
                        "Body {:.1} px · radius {:.1} · accent {}",
                        theme.body.size,
                        theme.radius,
                        theme.colors.accent.to_hex()
                    ));
                }
                if let Some(r) = ui.previous_layout().and_then(|l| l.visible_bounds(id)) {
                    ui.caption(format!(
                        "x {:.1}  y {:.1}  {:.1} × {:.1}  focus {}",
                        r.origin.x,
                        r.origin.y,
                        r.size.width,
                        r.size.height,
                        ui.previous_scene().focused() == Some(id)
                    ));
                    ui.build.outline = Some(id.clone());
                } else {
                    ui.caption("Widget removed");
                }
            }
            if self.damage {
                for (b, _) in &self.changes {
                    ui.build.highlights.push((*b, Color::rgb(0xe05c29)));
                }
                ui.scroll_area(84., |ui| {
                    for (i, (_, reason)) in self.changes.iter().enumerate() {
                        ui.add_keyed(i, Label::new(reason));
                    }
                });
            }
            self.graphs(ui);
            let root = ui.previous_scene().roots().first().cloned();
            if let Some(root) = root
                && let Some(id) = ui.frame_inspector(&root)
            {
                self.selected = Some(id);
                ui.request_repaint();
            }
            ui.request_repaint_after(Duration::from_millis(100));
        });
        self.overlay = Some(id);
    }
    fn graphs(&self, ui: &mut Ui<'_>) {
        for (index, name) in ["Frame ms", "CPU %", "GPU %", "Memory MiB"]
            .into_iter()
            .enumerate()
        {
            ui.push_id(name, |ui| {
                let values: Vec<_> = self
                    .history
                    .iter()
                    .map(|s| match index {
                        0 => Some(s.frame_ms),
                        1 => s.cpu_percent,
                        2 => s.gpu_percent,
                        _ => s.memory_bytes.map(|v| v as f32 / 1048576.),
                    })
                    .collect();
                if let Some(Some(last)) = values.last() {
                    ui.caption(format!("{name}  {last:.2}"));
                } else {
                    ui.caption(format!("{name}  unavailable"));
                    return;
                }
                let max = if index == 1 || index == 2 {
                    100.
                } else {
                    values.iter().flatten().copied().fold(1., f32::max)
                };
                ui.canvas(
                    name,
                    Style {
                        height: Length::Px(36.),
                        shrink: 0.,
                        ..Default::default()
                    },
                    false,
                    move |p, info| {
                        let b = info.bounds;
                        for (i, pair) in values.windows(2).enumerate() {
                            if let [Some(a), Some(z)] = pair {
                                let at = |n: usize, v: f32| {
                                    Point::new(
                                        b.origin.x + b.size.width * n as f64 / 119.,
                                        b.origin.y + b.size.height * (1. - f64::from(v / max)),
                                    )
                                };
                                p.line(Line::new(
                                    at(i, *a),
                                    at(i + 1, *z),
                                    1.6,
                                    info.theme.colors.accent.linear(),
                                ))?;
                            }
                        }
                        Ok(())
                    },
                );
            });
        }
    }
}
impl Ui<'_> {
    /// Embeddable hierarchy, also used by the Gallery.
    pub fn frame_inspector(&mut self, root: &WidgetId) -> Option<WidgetId> {
        self.heading("Frame inspector");
        let stats = self.previous_stats();
        let snapshot = self.previous_scene().semantic_snapshot();
        let layout = self.previous_layout()?.clone();
        let mut selected = None;
        self.caption(format!(
            "{} nodes · {} primitives · {} shapes · {} bitmaps",
            snapshot.nodes().len(),
            stats.primitives,
            stats.shaped,
            stats.rasterized
        ));
        let panel = Panel::column().scroll().height(230.).gap(self.theme().gap);
        self.panel_with_ref("inspector-hierarchy", panel, |ui, tree| {
            let mut depth = HashMap::new();
            // An embedded inspector can itself be below the inspected root.
            // Exclude its rows so each frame cannot describe the preceding rows.
            for (i, node) in snapshot
                .nodes()
                .iter()
                .enumerate()
                .filter(|(_, n)| n.id.is_within(root) && !n.id.is_within(tree))
            {
                let Some(b) = layout.bounds(&node.id) else {
                    continue;
                };
                let level = node
                    .parent
                    .as_ref()
                    .and_then(|p| depth.get(p))
                    .map_or(0, |n: &usize| n + 1);
                depth.insert(node.id.clone(), level);
                let state = if node.state.focused {
                    "Focused"
                } else if node.state.hovered {
                    "Hovered"
                } else if !node.state.enabled {
                    "Disabled"
                } else {
                    ""
                };
                let line = format!(
                    "{}{:?} {} {:.0} × {:.0} {state}",
                    "  ".repeat(level.min(16)),
                    node.role,
                    node.name,
                    b.size.width,
                    b.size.height
                );
                if ui
                    .add_keyed(
                        i,
                        Button::new(line)
                            .align(Align::Start)
                            .style(ButtonStyle::Quiet),
                    )
                    .clicked()
                {
                    selected = Some(node.id.clone());
                }
            }
        });
        selected
    }
}
