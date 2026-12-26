//! Deterministic window-free UI tests using the same event routing, layout
//! and paint as a desktop frame. Use [Harness::step] for exact frame boundaries
//! or [Harness::find] for a user action followed by immediate repaints.
//!
//! ```
//! # #[cfg(feature = "default-fonts")]
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use zest_widgets::{prelude::*, testing::{Harness, Query}};
//! let mut app = Harness::new(Context::new(), FrameInput::new(320., 240.), 0, |count, ui| {
//!     if ui.button("Add").clicked() { *count += 1; }
//!     ui.label(format!("{count} items"));
//! })?;
//! app.find(Query::new().named("Add"))?.tap()?;
//! assert_eq!(app.state, 1);
//! app.find(Query::new().named("1 items"))?;
//! # Ok(())
//! # }
//! # #[cfg(not(feature = "default-fonts"))]
//! # fn main() {}
//! ```
use crate::*;
use std::{fmt, time::Duration};
pub use zest_core::semantics::SemanticQuery as Query;
use zest_core::semantics::{FindError, SemanticTarget};

/// A frame, query or interaction failed during a headless test.
#[derive(Debug)]
pub enum TestError {
    /// The supplied view returned a UI error while building a frame.
    Frame(UiError),
    /// A semantic query failed to identify exactly one control.
    Find(FindError),
    /// The observed widget could not perform the action. A coordinate
    /// action also requires a visible center unobstructed by other controls.
    Rejected(&'static str, WidgetId),
    /// The view still requested an immediate redraw after eight settling frames.
    RepaintLoop,
    /// The supplied timestamp precedes the harness clock.
    ClockReversed,
}
impl fmt::Display for TestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(e) => e.fmt(f),
            Self::Find(e) => e.fmt(f),
            Self::Rejected(action, id) => write!(f, "cannot {action} {id:?}"),
            Self::RepaintLoop => f.write_str(
                "still repainting after 8 immediate frames, use step for continuous animations",
            ),
            Self::ClockReversed => f.write_str("test time must advance monotonically"),
        }
    }
}
impl std::error::Error for TestError {}
impl From<UiError> for TestError {
    fn from(error: UiError) -> Self {
        Self::Frame(error)
    }
}
impl From<FindError> for TestError {
    fn from(error: FindError) -> Self {
        Self::Find(error)
    }
}

/// Own the tested state, a deterministic clock and an in-memory clipboard.
/// No sleeps, window, system clipboard or GPU are involved. `view` can be a
/// method such as `Journal::ui`. The first frame runs during construction.
pub struct Harness<A> {
    /// Application model passed to the view on every frame.
    pub state: A,
    context: Context,
    view: fn(&mut A, &mut Ui<'_>),
    input: FrameInput,
    frame: Frame,
    clipboard: Option<String>,
}
impl<A> Harness<A> {
    /// Take ownership of the model and context and build the first frame at `input.time`.
    pub fn new(
        mut context: Context,
        input: FrameInput,
        mut state: A,
        view: fn(&mut A, &mut Ui<'_>),
    ) -> Result<Self, TestError> {
        let frame = context.frame(input, |ui| view(&mut state, ui))?;
        let clipboard = frame.clipboard.clone();
        Ok(Self {
            context,
            input,
            state,
            view,
            frame,
            clipboard,
        })
    }
    /// Borrow the context for state, layout or accessibility assertions.
    pub fn context(&self) -> &Context {
        &self.context
    }
    /// Inspect the most recently completed frame.
    pub fn frame(&self) -> &Frame {
        &self.frame
    }
    /// Read the current logical viewport, scale and simulated clock.
    pub fn input(&self) -> FrameInput {
        self.input
    }
    /// Most recent application copy, including earlier frames of a command.
    pub fn clipboard(&self) -> Option<&str> {
        self.clipboard.as_deref()
    }

    /// Deliver an ordered batch of events against the displayed layout, then
    /// draw exactly one frame. A slice of `(FrameInput, Vec<Event>)` pairs can
    /// be replayed verbatim against a fresh harness with the same initial state.
    pub fn step(
        &mut self,
        input: FrameInput,
        events: impl IntoIterator<Item = Event>,
    ) -> Result<(), TestError> {
        if input.time < self.input.time {
            return Err(TestError::ClockReversed);
        }
        for event in events {
            self.context.handle_event(event);
        }
        self.frame = self
            .context
            .frame(input, |ui| (self.view)(&mut self.state, ui))?;
        self.input = input;
        if let Some(text) = &self.frame.clipboard {
            self.clipboard = Some(text.clone());
        }
        Ok(())
    }

    /// Follow only zero-delay redraws. Scheduled animations and carets wait
    /// for an explicit clock change. Continuous views can use [Self::step].
    pub fn settle(&mut self) -> Result<(), TestError> {
        for _ in 0..8 {
            if self.frame.repaint_after != Some(Duration::ZERO) || self.frame.close_requested {
                return Ok(());
            }
            self.step(self.input, [])?;
        }
        if self.frame.repaint_after == Some(Duration::ZERO) && !self.frame.close_requested {
            return Err(TestError::RepaintLoop);
        }
        Ok(())
    }

    /// Deliver the event batch at the current time, then settle immediate redraws.
    pub fn send(&mut self, events: impl IntoIterator<Item = Event>) -> Result<(), TestError> {
        self.step(self.input, events)?;
        self.settle()
    }

    /// Send a key down and up together with no modifiers, then settle.
    pub fn key(&mut self, key: Key) -> Result<(), TestError> {
        self.send([Event::key(key, true), Event::key(key, false)])
    }

    /// Advance the simulated clock by `elapsed` and draw without sleeping.
    pub fn advance(&mut self, elapsed: Duration) -> Result<(), TestError> {
        self.step(
            FrameInput {
                time: self.input.time.saturating_add(elapsed),
                ..self.input
            },
            [],
        )?;
        self.settle()
    }

    /// Change the viewport and pixel density while keeping the current timestamp.
    pub fn resize(&mut self, viewport: Size<Logical>, scale: ScaleFactor) -> Result<(), TestError> {
        self.step(
            FrameInput {
                viewport,
                scale,
                ..self.input
            },
            [],
        )?;
        self.settle()
    }

    /// Require one unique match, including disabled or clipped widgets.
    pub fn find(&mut self, query: Query<'_>) -> Result<Control<'_, A>, TestError> {
        let target = self.context.semantics().find_target(query)?;
        Ok(Control { app: self, target })
    }
    /// Apply rectangular visibility before requiring a unique match.
    pub fn find_visible(&mut self, query: Query<'_>) -> Result<Control<'_, A>, TestError> {
        let target = self
            .context
            .semantic_view()
            .ok_or(FindError::NotFound)?
            .find_visible_target(query)?;
        Ok(Control { app: self, target })
    }
}

/// A semantic match holds the harness until the action finishes.
pub struct Control<'a, A> {
    app: &'a mut Harness<A>,
    target: SemanticTarget,
}
impl<A> Control<'_, A> {
    /// Borrow the generation-checked semantic target matched by the query.
    pub fn target(&self) -> &SemanticTarget {
        &self.target
    }
    /// Visible logical bounds, or `None` when fully clipped.
    pub fn bounds(&self) -> Option<Rect<Logical>> {
        self.app.frame.layout.visible_bounds(self.target.id())
    }
    fn rejected(&self, action: &'static str) -> TestError {
        TestError::Rejected(action, self.target.id().clone())
    }
    fn center(&self, action: &'static str) -> Result<Point<Logical>, TestError> {
        let b = self.bounds().ok_or_else(|| self.rejected(action))?;
        let center = Point::new(
            b.origin.x + b.size.width * 0.5,
            b.origin.y + b.size.height * 0.5,
        );
        if self.app.context.press_target(center).as_ref() != Some(&self.target) {
            return Err(self.rejected(action));
        }
        Ok(center)
    }
    /// Press and release the primary button at the visible center after a hit test.
    pub fn click(self) -> Result<(), TestError> {
        let p = self.center("click")?;
        self.app.send([Event::press(p), Event::Release(p)])
    }
    /// Right-click the center, requiring the matched widget to own the menu.
    pub fn context_menu(self) -> Result<(), TestError> {
        let b = self
            .bounds()
            .ok_or_else(|| self.rejected("open menu for"))?;
        let p = Point::new(
            b.origin.x + b.size.width * 0.5,
            b.origin.y + b.size.height * 0.5,
        );
        if self.app.context.context_menu_target(Some(p)).as_ref() != Some(&self.target) {
            return Err(self.rejected("open menu for"));
        }
        self.app.send([Event::ContextMenu(Some(p))])
    }
    /// Send a touch start and end at the visible center after a hit test.
    pub fn tap(self) -> Result<(), TestError> {
        let position = self.center("tap")?;
        self.app.send(
            [TouchPhase::Start, TouchPhase::End].map(|phase| Event::Touch {
                id: 1,
                phase,
                position,
            }),
        )
    }
    fn act(
        self,
        name: &'static str,
        f: impl FnOnce(&mut Context, &SemanticTarget) -> bool,
    ) -> Result<(), TestError> {
        if !f(&mut self.app.context, &self.target) {
            return Err(self.rejected(name));
        }
        self.app.send([])
    }
    /// Semantic activation may reveal an offscreen control.
    pub fn activate(self) -> Result<(), TestError> {
        self.act("activate", Context::activate)
    }
    /// Give this control keyboard focus and reveal it if possible.
    pub fn focus(self) -> Result<(), TestError> {
        self.act("focus", Context::focus)
    }
    /// Focus a text field and insert text at its current selection.
    pub fn type_text(self, text: impl Into<String>) -> Result<(), TestError> {
        self.act("type into", |ctx, t| ctx.type_text(t, text))
    }
    /// Focus a field and select a range of committed UTF-8 bytes.
    pub fn select_text(self, selection: zest_text::Selection) -> Result<(), TestError> {
        self.act("select text in", |ctx, t| ctx.select_text(t, selection))
    }
    /// Replace the entire field value through the editor's normal edit path.
    pub fn replace_text(self, text: impl Into<String>) -> Result<(), TestError> {
        self.act("replace text in", |ctx, t| ctx.replace_text(t, text))
    }
    /// Request a finite slider value and let the slider apply its range and step.
    pub fn set_value(self, value: f64) -> Result<(), TestError> {
        self.act("set value of", |ctx, t| ctx.set_value(t, value))
    }
    /// Returns an error if no scrollable ancestor consumed any of the delta.
    pub fn scroll(self, delta: Point<Logical>) -> Result<(), TestError> {
        self.act("scroll", |ctx, t| ctx.scroll(t, delta))
    }
}
