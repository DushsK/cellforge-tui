use cellforge_core::Rect;
/// Split along columns or rows.
#[derive(Clone, Copy)]
pub enum Axis {
    /// Allocate columns.
    Horizontal,
    /// Allocate rows.
    Vertical,
}
/// Fixed cells, flexible weight or minimum plus unit weight.
#[derive(Clone, Copy)]
pub enum Constraint {
    /// Reserve cells.
    Fixed(u16),
    /// Share the remaining cells.
    Weight(u16),
    /// Reserve cells and participate in sharing.
    Min(u16),
}
/// Reserve fixed and minimum sizes first. Distribute rounding residue to later children.
pub fn split<const N: usize>(r: Rect, axis: Axis, c: [Constraint; N]) -> [Rect; N] {
    use Constraint::*;
    let horizontal = matches!(axis, Axis::Horizontal);
    let mut free = if horizontal { r.2 } else { r.3 };
    let weights = c.map(|k| match k {
        Min(_) => 1,
        Weight(w) => w,
        _ => 0,
    });
    let mut total = weights.iter().map(|&v| u64::from(v)).sum::<u64>();
    let base = c.map(|k| {
        let v = free.min(match k {
            Fixed(n) | Min(n) => n,
            _ => 0,
        });
        free -= v;
        v
    });
    let mut pos = 0;
    std::array::from_fn(|i| {
        let w = u64::from(weights[i]);
        let extra = (u64::from(free) * w / total.max(1)) as u16;
        free -= extra;
        total -= w;
        let n = base[i] + extra;
        let start = pos;
        pos += n;
        if horizontal {
            Rect(r.0.saturating_add(start), r.1, n, r.3)
        } else {
            Rect(r.0, r.1.saturating_add(start), r.2, n)
        }
    })
}
/// Horizontal text placement.
#[derive(Clone, Copy)]
pub enum Align {
    /// Start of line.
    Left,
    /// Center within the row.
    Center,
    /// End of line.
    Right,
}
