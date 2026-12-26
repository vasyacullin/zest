use super::*;
use zest_core::semantics::SemanticRole as S;

fn role(ctx: &Context, item: &SemanticNode) -> Role {
    match item.role {
        S::Group if item.name.is_empty() => Role::GenericContainer,
        S::Group => Role::Group,
        S::Table => Role::Table,
        S::Row
            if ctx
                .layout()
                .is_some_and(|l| l.path_to_root(&item.id).any(|b| b.id.role() == S::Table)) =>
        {
            Role::Row
        }
        S::Row => Role::ListItem,
        S::Tree => Role::Tree,
        S::TreeItem => Role::TreeItem,
        S::Tab => Role::Tab,
        S::Button => Role::Button,
        S::Label => Role::Label,
        S::Heading => Role::Heading,
        S::Checkbox => Role::CheckBox,
        S::Switch => Role::Switch,
        S::Radio => Role::RadioButton,
        S::Selectable => Role::ListBoxOption,
        S::ComboBox => Role::ComboBox,
        S::MenuBar => Role::MenuBar,
        S::Menu => Role::Menu,
        S::MenuItem
            if matches!(
                item.value,
                Some(SemanticValue::Checked(_) | SemanticValue::Mixed)
            ) =>
        {
            Role::MenuItemCheckBox
        }
        S::MenuItem => Role::MenuItem,
        S::Disclosure => Role::DisclosureTriangle,
        S::Slider => Role::Slider,
        S::ProgressBar => Role::ProgressIndicator,
        S::TextField if ctx.is_multiline(&item.id) => Role::MultilineTextInput,
        S::TextField => Role::TextInput,
        S::Separator => Role::Splitter,
        S::Image => Role::Image,
        S::Canvas | S::InteractiveCanvas => Role::Canvas,
    }
}

pub(super) fn project(ctx: &Context, scale: ScaleFactor, item: &SemanticNode, modal: bool) -> Node {
    let mut node = Node::new(if modal && item.role != S::Menu {
        Role::Dialog
    } else {
        role(ctx, item)
    });
    if modal {
        node.set_modal();
    }
    if item.name.is_empty() {
        if matches!(item.role, S::Label | S::Canvas | S::Image | S::Separator) {
            node.set_hidden();
        }
    } else if item.role == S::Label {
        node.set_value(item.name.as_str());
    } else {
        node.set_label(item.name.as_str());
    }
    if let Some(description) = &item.description {
        node.set_description(description.as_str());
    }

    if let Some(layout) = ctx.layout()
        && let Some(bounds) = layout.bounds(&item.id)
    {
        let b = bounds.to_physical(scale);
        node.set_bounds(accesskit::Rect::new(
            b.origin.x,
            b.origin.y,
            b.origin.x + b.size.width,
            b.origin.y + b.size.height,
        ));
        if layout.clips_children(&item.id) {
            node.set_clips_children();
        }
        if let Some(scroll) = layout.scroll(&item.id) {
            let dpi = scale.get();
            if scroll.max_offset.x > 0. {
                node.set_scroll_x(scroll.offset.x * dpi);
                node.set_scroll_x_min(0.);
                node.set_scroll_x_max(scroll.max_offset.x * dpi);
                if item.state.input_allowed {
                    node.add_action(Action::ScrollLeft);
                    node.add_action(Action::ScrollRight);
                    node.add_action(Action::SetScrollOffset);
                }
            }
            if scroll.max_offset.y > 0. {
                node.set_scroll_y(scroll.offset.y * dpi);
                node.set_scroll_y_min(0.);
                node.set_scroll_y_max(scroll.max_offset.y * dpi);
                if item.state.input_allowed {
                    node.add_action(Action::ScrollUp);
                    node.add_action(Action::ScrollDown);
                    node.add_action(Action::SetScrollOffset);
                }
            }
            if !modal
                && item.role == S::Group
                && (scroll.max_offset.x > 0. || scroll.max_offset.y > 0.)
            {
                node.set_role(Role::ScrollView);
            }
        }
        if layout.visible_bounds(&item.id) != Some(bounds) && item.state.input_allowed {
            if layout.reveal_plan(&item.id).is_some() {
                node.add_action(Action::ScrollIntoView);
            } else {
                node.set_hidden();
            }
        }
    }

    match &item.value {
        Some(SemanticValue::Text(text)) => node.set_value(text.as_str()),
        Some(SemanticValue::Choice { selected, expanded }) => {
            if let Some(value) = selected {
                node.set_value(value.as_str());
            }
            node.set_expanded(*expanded);
        }
        Some(SemanticValue::Checked(value)) => node.set_toggled(if *value {
            accesskit::Toggled::True
        } else {
            accesskit::Toggled::False
        }),
        Some(SemanticValue::Mixed) => node.set_toggled(accesskit::Toggled::Mixed),
        Some(SemanticValue::Selected(value)) => node.set_selected(*value),
        Some(SemanticValue::Expanded(value)) => {
            node.set_expanded(*value);
            if matches!(item.role, S::Button | S::MenuItem) {
                node.set_has_popup(accesskit::HasPopup::Menu);
            }
        }
        Some(SemanticValue::TreeItem {
            level,
            selected,
            expanded,
        }) => {
            node.set_level(*level);
            node.set_selected(*selected);
            if let Some(open) = expanded {
                node.set_expanded(*open);
            }
        }
        Some(SemanticValue::Range(range)) => {
            node.set_numeric_value(range.current());
            node.set_min_numeric_value(range.min());
            node.set_max_numeric_value(range.max());
        }
        None => {}
    }
    if item.state.input_allowed && !node.is_hidden() && ctx.has_context_menu(&item.id) {
        node.add_action(Action::ShowContextMenu);
    }
    if !item.state.input_allowed {
        node.set_disabled();
    } else if item.role.focusable() && !node.is_hidden() {
        node.add_action(Action::Focus);
        match item.role {
            S::Slider => {
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
                node.add_action(Action::SetValue);
            }
            S::TextField => node.add_action(Action::SetValue),
            _ => node.add_action(Action::Click),
        }
        if let Some(expanded) = node.is_expanded() {
            node.add_action(if expanded {
                Action::Collapse
            } else {
                Action::Expand
            });
        }
    }
    node
}
