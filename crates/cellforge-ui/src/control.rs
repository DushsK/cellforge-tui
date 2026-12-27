use cellforge_core::UnicodeSegmentation;
/// Visual and interaction modes.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub enum State {
    #[default]
    /// Unfocused.
    Normal,
    /// Keyboard target.
    Focused,
    /// Engaged control.
    Active,
    /// Reject input.
    Disabled,
}
/// Ordered focus ring. An empty or entirely disabled ring has no selection.
#[derive(Default)]
pub struct Focus(pub Option<usize>);
impl Focus {
    /// Skip disabled controls in either direction.
    pub fn step(&mut self, disabled: &[bool], reverse: bool) {
        let n = disabled.len();
        let mut i = self
            .0
            .unwrap_or(if reverse { 0 } else { n.saturating_sub(1) })
            .min(n.saturating_sub(1));
        self.0 = None;
        for _ in 0..n {
            i = if reverse {
                (i + n - 1) % n
            } else {
                (i + 1) % n
            };
            if !disabled[i] {
                self.0 = Some(i);
                break;
            }
        }
    }
}
/// Keyboard-neutral control actions.
#[derive(Clone, Copy)]
pub enum Action {
    /// Move left or up.
    Previous,
    /// Move right or down.
    Next,
    /// Engage or toggle.
    Activate,
    /// Leave active mode.
    Cancel,
    /// Insert at the cursor.
    Insert(char),
    /// Delete the preceding grapheme.
    Backspace,
}
/// Selection, toggle and editable value. Cursor is a byte offset at a grapheme boundary.
#[derive(Default)]
pub struct Control {
    /// Interaction state.
    pub state: State,
    /// Selected item.
    pub index: usize,
    /// Toggle value.
    pub checked: bool,
    value: String,
    pub(super) cursor: usize,
}
impl Control {
    /// Start with empty text, an unchecked toggle and the first row selected.
    pub fn new(state: State) -> Self {
        Self {
            state,
            ..Self::default()
        }
    }
    /// Current input.
    pub fn value(&self) -> &str {
        &self.value
    }
    /// Handle a focused action. Pass item count for selectors, zero for editing and toggles.
    pub fn handle(&mut self, a: Action, count: usize) -> bool {
        use Action::*;
        if matches!(self.state, State::Normal | State::Disabled) {
            return false;
        }
        let left = |s: &str| s.grapheme_indices(true).next_back().map_or(0, |(i, _)| i);
        match a {
            Activate => {
                self.checked = !self.checked;
                self.state = if self.state == State::Active {
                    State::Focused
                } else {
                    State::Active
                }
            }
            Cancel => self.state = State::Focused,
            Previous | Next if count > 0 => {
                let current = self.index.min(count - 1);
                self.index = if matches!(a, Previous) {
                    current.checked_sub(1).unwrap_or(count - 1)
                } else {
                    (current + 1) % count
                }
            }
            Previous => self.cursor = left(&self.value[..self.cursor]),
            Next => {
                self.cursor += self.value[self.cursor..]
                    .graphemes(true)
                    .next()
                    .map_or(0, str::len)
            }
            Insert(c) if !c.is_control() => {
                self.value.insert(self.cursor, c);
                self.cursor = self
                    .value
                    .grapheme_indices(true)
                    .find(|(i, _)| *i > self.cursor)
                    .map_or(self.value.len(), |(i, _)| i)
            }
            Backspace => {
                let i = left(&self.value[..self.cursor]);
                self.value.drain(i..self.cursor);
                self.cursor = self
                    .value
                    .grapheme_indices(true)
                    .find(|(pos, _)| *pos >= i)
                    .map_or(self.value.len(), |(pos, _)| pos)
            }
            _ => return false,
        }
        true
    }
}
