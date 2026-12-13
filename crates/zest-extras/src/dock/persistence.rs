use super::*;
use serde::{Deserialize, Serialize, de::Error};
use std::collections::BTreeSet;

#[derive(Deserialize)]
struct Snapshot<T> {
    version: u32,
    root: Layout,
    groups: Vec<(PaneId, Group<T>)>,
    next: u64,
}

impl Layout {
    fn check(&self, panes: &mut BTreeSet<PaneId>) -> bool {
        match self {
            Self::Pane(id) => panes.insert(*id),
            Self::Split {
                divider,
                first,
                second,
            } => divider.valid() && first.check(panes) && second.check(panes),
        }
    }
}

impl<T> Dock<T> {
    /// Versioned JSON. Persist stable tab identifiers, not application data.
    /// Pointer captures and unfinished drags never survive a reload.
    pub fn save_layout(&self) -> serde_json::Result<String>
    where
        T: Serialize,
    {
        #[derive(Serialize)]
        struct Saved<'a, T> {
            version: u32,
            root: &'a Layout,
            groups: Vec<(&'a PaneId, &'a Group<T>)>,
            next: u64,
        }
        serde_json::to_string_pretty(&Saved {
            version: 1,
            root: &self.root,
            groups: self.groups.iter().collect(),
            next: self.next,
        })
    }

    /// Validate the entire tree before replacing an existing dock.
    pub fn load_layout<'a>(json: &'a str) -> serde_json::Result<Self>
    where
        T: Deserialize<'a> + Eq,
    {
        let Snapshot {
            version,
            root,
            groups,
            next,
        } = serde_json::from_str(json)?;
        let mut panes = BTreeSet::new();
        if version != 1
            || next == u64::MAX
            || !root.check(&mut panes)
            || groups.len() != panes.len()
        {
            return Err(serde_json::Error::custom(
                "invalid dock version, handles or split tree",
            ));
        }
        let mut tabs = Vec::new();
        for (id, group) in &groups {
            if !panes.remove(id) || id.0 >= next || group.active >= group.tabs.len() {
                return Err(serde_json::Error::custom("invalid pane or active tab"));
            }
            tabs.extend(group.tabs.iter());
        }
        validate(&tabs).map_err(serde_json::Error::custom)?;
        Ok(Self {
            root,
            groups: groups.into_iter().collect(),
            next,
            drag: None,
        })
    }
}
