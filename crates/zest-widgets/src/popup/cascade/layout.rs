use super::*;
use crate::ui::Build;

struct Placement {
    depth: usize,
    panel: Panel,
}

fn height(items: &[Item], row: f64) -> f64 {
    items
        .iter()
        .map(|item| {
            if matches!(item.command, Command::Separator) {
                f64::from(rows::DIVIDER)
            } else {
                row
            }
        })
        .sum()
}

impl Open {
    // Measure with the same cached font runs as the actual labels, so both
    // wide scripts and shortcut hints participate in the placement decision.
    fn widths(&self, ui: &mut Ui<'_>) -> Result<Vec<f64>, zest_text::raster::RasterError> {
        let theme = ui.theme();
        let mut measure = |text: &str, font| ui.cache.line_width(text, font, &mut ui.build.stats);
        (0..=self.trail.path.len())
            .map(|depth| {
                let items = self.level(depth);
                let gutter = if items.iter().any(|i| i.entry.checked.is_some()) {
                    22.
                } else {
                    0.
                };
                let mut width: f64 = 176.;
                for item in items {
                    if matches!(item.command, Command::Separator) {
                        continue;
                    }
                    // Panel and row padding, plus room for a scrollbar.
                    let mut row = 44. + gutter + measure(&item.entry.label, theme.body)?;
                    if let Some(hint) = &item.entry.hint {
                        row += 8. + measure(hint, theme.caption)?;
                    }
                    if item.children().is_some() {
                        row += 22.;
                    }
                    width = width.max(row);
                }
                Ok(width.min(360.))
            })
            .collect()
    }

    // Place every column in window coordinates. Sibling panels give each
    // level its own scroll clip, so a child is never cut off by a parent.
    fn placements(
        &self,
        anchor: Anchor,
        owner: Rect<Logical>,
        content: Rect<Logical>,
        theme: Theme,
        widths: &[f64],
        offset: impl Fn(usize) -> f64,
    ) -> Vec<Placement> {
        let row = f64::from(theme.control_height);
        let left = content.origin.x + 6.;
        let top = content.origin.y + 6.;
        let right = (content.origin.x + content.size.width - 6.).max(left);
        let bottom = (content.origin.y + content.size.height - 6.).max(top);
        let base = anchor.rect(owner);
        let available = right - left;
        let width = widths[0].min(available);
        let mut x = base.origin.x;
        let mut side = false;
        if anchor.kind == Kind::Vertical {
            if x + owner.size.width + width + 4. <= right {
                x += owner.size.width + 4.;
                side = true;
            } else if x - width - 4. >= left {
                x -= width + 4.;
                side = true;
            }
        }
        x = x.clamp(left, (right - width).max(left));
        let end = self.trail.path.len();
        let needed = widths[1..].iter().sum::<f64>() + 4. * end as f64;
        let flip = x + width + needed > right;
        let compact = flip && x - needed < left && end != 0;
        let start = if compact { end } else { 0 };
        let mut y = base.origin.y;
        let mut panels = Vec::with_capacity(end - start + 1);
        for depth in start..=end {
            let items = self.level(depth);
            let width = if compact {
                widths[depth].max(240.)
            } else {
                widths[depth]
            }
            .min(available);
            x = x.clamp(left, (right - width).max(left));
            let back = if compact { row } else { 0. };
            let natural = height(items, row) + back + 12.;
            let mut h = natural.min(row * 7. + back + 12.).min(bottom - top);
            if depth == start && !side {
                let above = base.origin.y - 4. - top;
                let below = bottom - base.origin.y - base.size.height - 4.;
                h = h.min(above.max(below).max(row + back + 12.));
                y = if below >= h || below >= above {
                    base.origin.y + base.size.height + 4.
                } else {
                    base.origin.y - h - 4.
                };
            }
            y = y.clamp(top, (bottom - h).max(top));
            let panel = menu_surface(theme, h < natural)
                .absolute(x, y)
                .width(width as f32)
                .height(h as f32);
            panels.push(Placement { depth, panel });
            if let Some(&index) = self.trail.path.get(depth) {
                y += height(&items[..index], row) - offset(depth);
                x += if flip {
                    -widths[depth + 1] - 4.
                } else {
                    width + 4.
                };
            }
        }
        panels
    }
}

impl State {
    fn column(&self, depth: usize) -> Option<&Column> {
        self.columns.iter().find(|c| c.depth == depth)
    }

    pub(in crate::popup) fn reposition(
        &self,
        anchor: Anchor,
        owner: Rect<Logical>,
        content: Rect<Logical>,
        build: &mut Build,
    ) -> bool {
        let theme = build.nodes[&self.columns[0].id].theme;
        let plan = self
            .open
            .placements(anchor, owner, content, theme, &self.widths, |d| {
                self.column(d)
                    .map_or(0., |c| build.nodes[&c.viewport].style.scroll_offset.y)
            });
        if plan.len() != self.columns.len() {
            // A moving header crossed the compact layout threshold. Rebuild
            // the row hierarchy (including Back) at its settled position.
            build.request(Duration::ZERO);
            return false;
        }
        let mut changed = false;
        for (pos, col) in plan.into_iter().zip(&self.columns) {
            let node = build.nodes.get_mut(&col.id).unwrap();
            let mut style = pos.panel.style;
            style.scroll_offset = node.style.scroll_offset;
            if style != node.style {
                node.style = style;
                changed = true;
            }
        }
        changed
    }
}

impl Ui<'_> {
    pub(in crate::popup) fn show_actions(&mut self, menu: Menu) {
        let MenuBody::Actions(open) = menu.body else {
            unreachable!()
        };
        let widths = match open.widths(self) {
            Ok(widths) => widths,
            Err(e) => {
                self.build.error = Some(UiError::Text(menu.owner, e));
                return;
            }
        };
        let plan = open.placements(
            menu.anchor,
            menu.rect,
            self.content_rect(),
            menu.theme,
            &widths,
            |depth| {
                let Some(Popup {
                    body: PopupBody::Actions(state),
                    ..
                }) = self.previous.popup
                else {
                    return 0.;
                };
                state
                    .column(depth)
                    .and_then(|c| self.previous.offsets.get(&c.viewport))
                    .map_or(0., |p| p.y)
            },
        );
        let compact = plan[0].depth != 0;
        let root = Panel::column().absolute(0., 0.).fill();
        let (panel, columns) =
            self.panel_node("action-menu", root, None, SemanticRole::Menu, |ui, _| {
                plan.into_iter()
                    .map(|Placement { depth, panel }| {
                        let key = format!(
                            "level:{:?}:{:?}",
                            open.trail.root,
                            &open.trail.path[..depth]
                        );
                        let (id, (viewport, rows, back)) =
                            ui.panel_with_ref(&key, panel, |ui, _| {
                                let back = compact.then(|| {
                                    let parent = &open.level(depth - 1)[open.trail.path[depth - 1]];
                                    ui.menu_back(&parent.entry.label)
                                });
                                let items = open.level(depth);
                                // Keep Back outside the scrolling list so a touch user
                                // can always leave a long submenu at the bottom.
                                let (viewport, rows) = ui.panel_with_ref(
                                    "rows",
                                    Panel::column().height(0.).grow().scroll(),
                                    |ui, _| {
                                        ui.menu_rows(
                                            items,
                                            false,
                                            open.trail.path.get(depth).copied(),
                                        )
                                        .into_iter()
                                        .map(|r| r.map(|r| r.id))
                                        .collect::<Vec<_>>()
                                    },
                                );
                                if let Some((d, index)) = open.focus
                                    && d == depth
                                    && let Some(id) = &rows[index]
                                {
                                    ui.request_focus(id);
                                }
                                (viewport, rows, back)
                            });
                        Column {
                            id,
                            viewport,
                            depth,
                            rows,
                            back,
                        }
                    })
                    .collect()
            });
        self.build.popup = Some(Popup {
            owner: menu.owner,
            anchor: menu.anchor,
            panel,
            body: PopupBody::Actions(State {
                open,
                columns,
                widths,
            }),
        });
    }
}
