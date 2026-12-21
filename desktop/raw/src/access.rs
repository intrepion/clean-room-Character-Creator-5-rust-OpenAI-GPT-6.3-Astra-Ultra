use super::*;
use accesskit::{Action as A, ActionData, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use std::hash::{DefaultHasher, Hash, Hasher};

// Semantic keys survive scrolling, filtering and layout changes.
fn id(a: Action) -> NodeId {
    let mut hash = DefaultHasher::new();
    a.hash(&mut hash);
    NodeId(hash.finish() | 1)
}

impl Editor {
    pub fn accessibility(&self, f: &Frame, scale: f32) -> TreeUpdate {
        let root = NodeId(0);
        let mut window = Node::new(Role::Window);
        window.set_label(format!(
            "Sitterlight, {}. {}",
            self.project.name(),
            self.status
        ));
        let mut nodes = Vec::new();
        let mut focus = root;
        for (a, r, label) in &f.hits {
            let key = id(*a);
            let mut node = if *a == Action::Field {
                let mut n = Node::new(Role::TextInput);
                if let Some(prompt) = &self.prompt {
                    n.set_value(prompt.value.clone());
                    n.set_description(prompt.hint.clone());
                }
                n.add_action(A::SetValue);
                n
            } else if let Action::Slider(name) = *a {
                let c = control(name);
                let mut n = Node::new(Role::Slider);
                n.set_numeric_value(self.shown().get(name) as f64);
                n.set_min_numeric_value(c.min as f64);
                n.set_max_numeric_value(c.max as f64);
                n.set_numeric_value_step(1.);
                n.add_action(A::Increment);
                n.add_action(A::Decrement);
                n.add_action(A::SetValue);
                n
            } else {
                let mut n = Node::new(Role::Button);
                n.add_action(A::Click);
                n
            };
            node.set_label(label.clone());
            node.set_bounds(accesskit::Rect {
                x0: (r.x * scale) as f64,
                y0: (r.y * scale) as f64,
                x1: ((r.x + r.w) * scale) as f64,
                y1: ((r.y + r.h) * scale) as f64,
            });
            node.add_action(A::Focus);
            if Some(*a) == f.focus {
                focus = key;
            }
            window.push_child(key);
            nodes.push((key, node));
        }
        nodes.push((root, window));
        TreeUpdate {
            tree: Some(TreeInfo::new(root)),
            tree_id: TreeId::ROOT,
            nodes,
            focus,
        }
    }

    pub fn access_action(
        &mut self,
        f: &Frame,
        target: NodeId,
        action: A,
        data: Option<ActionData>,
    ) {
        let Some(&(a, _, _)) = f.hits.iter().find(|h| id(h.0) == target) else {
            return;
        };
        self.focus = Some(a);
        match (action, a, data) {
            (A::Increment, _, _) => self.adjust(1),
            (A::Decrement, _, _) => self.adjust(-1),
            (A::SetValue, Action::Slider(name), Some(ActionData::NumericValue(v)))
                if v.is_finite() =>
            {
                self.set(name, v.round() as i16)
            }
            (A::SetValue, Action::Field, Some(ActionData::Value(value))) => {
                if let Some(prompt) = self.prompt.as_mut() {
                    prompt.selected = true;
                }
                self.input(&value);
            }
            (A::Click, _, _) => self.invoke(a),
            _ => {}
        }
    }

    pub fn adjust(&mut self, delta: i16) {
        if let Some(Action::Slider(id)) = self.focus {
            let c = control(id);
            self.set(
                id,
                (self.project.character().get(id) + delta).clamp(c.min, c.max),
            );
        } else {
            self.invoke(Action::Scroll(delta));
        }
    }
}
