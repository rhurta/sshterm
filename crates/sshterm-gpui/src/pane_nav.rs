//! Directional pane navigation for the dock's layout tree.
//!
//! The dock exposes its layout as a `PaneTree` of `Split`/`Tabs` nodes but no
//! neighbor query. This module turns that tree into normalized rectangles
//! (proportional to the split sizes, equal when a slot is unconstrained) and
//! picks the nearest pane in a direction — the same "smallest gap, largest
//! overlap" rule the Svelte workspace uses (`src/lib/splitTree.ts`).
//!
//! The pane token `T` is supplied by the caller, so this file is independent of
//! GPUI's private `NodeId` constructor and is unit-tested directly.

/// A pane leaf: the caller's pane token, and its rectangle in the dock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PaneRect<T> {
    pub node: T,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Left,
    Right,
    Up,
    Down,
}

const EPS: f32 = 1e-3;

/// A layout shape in the terms this module needs. The workspace builds it from
/// the dock's `PaneRef` values; tests build it directly.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape<T> {
    /// `horizontal` splits children left-to-right, otherwise top-to-bottom.
    /// `sizes` holds one entry per child; `None` means that slot is
    /// unconstrained and the children share the space equally.
    Split {
        horizontal: bool,
        sizes: Vec<Option<f32>>,
        children: Vec<Shape<T>>,
    },
    Tabs(T),
}

/// Collect every leaf's rectangle inside `area`.
pub fn collect<T: Copy>(shape: &Shape<T>, area: PaneRect<T>, out: &mut Vec<PaneRect<T>>) {
    match shape {
        Shape::Tabs(node) => out.push(PaneRect {
            node: *node,
            ..area
        }),
        Shape::Split {
            horizontal,
            sizes,
            children,
        } => {
            if children.is_empty() {
                return;
            }
            let total = if *horizontal { area.width } else { area.height };
            let weighted: f32 = sizes.iter().flatten().map(|size| *size).sum();
            let proportional = sizes.len() == children.len()
                && sizes.iter().all(Option::is_some)
                && weighted > EPS;
            let equal = if proportional {
                0.
            } else {
                total / children.len() as f32
            };
            let mut offset = 0.;
            for (index, child) in children.iter().enumerate() {
                let extent = if proportional {
                    sizes[index].unwrap_or(0.) / weighted * total
                } else {
                    equal
                };
                let child_area = if *horizontal {
                    PaneRect {
                        node: area.node,
                        x: area.x + offset,
                        y: area.y,
                        width: extent,
                        height: area.height,
                    }
                } else {
                    PaneRect {
                        node: area.node,
                        x: area.x,
                        y: area.y + offset,
                        width: area.width,
                        height: extent,
                    }
                };
                collect(child, child_area, out);
                offset += extent;
            }
        }
    }
}

/// The leaf nearest `from` in `dir`, or `None` when nothing lies that way.
pub fn neighbor<T: Copy + PartialEq>(rects: &[PaneRect<T>], from: T, dir: Dir) -> Option<T> {
    let start = rects.iter().find(|rect| rect.node == from)?;
    let horizontal = matches!(dir, Dir::Left | Dir::Right);
    let mut best: Option<(T, f32, f32)> = None;
    for other in rects.iter().filter(|rect| rect.node != from) {
        let gap = match dir {
            Dir::Right => other.x - (start.x + start.width),
            Dir::Left => start.x - (other.x + other.width),
            Dir::Down => other.y - (start.y + start.height),
            Dir::Up => start.y - (other.y + other.height),
        };
        if gap < -EPS {
            continue;
        }
        let overlap = if horizontal {
            (start.y + start.height).min(other.y + other.height) - start.y.max(other.y)
        } else {
            (start.x + start.width).min(other.x + other.width) - start.x.max(other.x)
        };
        if overlap <= EPS {
            continue;
        }
        let better = match best {
            None => true,
            Some((_, best_gap, best_overlap)) => {
                gap < best_gap - EPS || ((gap - best_gap).abs() <= EPS && overlap > best_overlap)
            }
        };
        if better {
            best = Some((other.node, gap, overlap));
        }
    }
    best.map(|(node, _, _)| node)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(horizontal: bool, children: Vec<Shape<u64>>) -> Shape<u64> {
        let len = children.len();
        Shape::Split {
            horizontal,
            sizes: vec![None; len],
            children,
        }
    }

    fn rects(shape: &Shape<u64>) -> Vec<PaneRect<u64>> {
        let mut out = Vec::new();
        collect(
            shape,
            PaneRect {
                node: 0,
                x: 0.,
                y: 0.,
                width: 400.,
                height: 300.,
            },
            &mut out,
        );
        out
    }

    #[test]
    fn left_right_split_orders_panes_across_the_width() {
        let shape = split(true, vec![Shape::Tabs(1), Shape::Tabs(2)]);
        let panes = rects(&shape);
        assert_eq!(panes.len(), 2);
        assert_eq!(panes[0].node, 1);
        assert!(panes[0].x < panes[1].x);
        assert!((panes[0].height - 300.).abs() < EPS);
    }

    #[test]
    fn top_bottom_split_orders_panes_down_the_height() {
        let shape = split(false, vec![Shape::Tabs(1), Shape::Tabs(2)]);
        let panes = rects(&shape);
        assert!(panes[0].y < panes[1].y);
        assert!((panes[0].width - 400.).abs() < EPS);
    }

    #[test]
    fn grid_neighbors_follow_rows_and_columns() {
        // 2x2: left column holds 1 and 3, right column holds 2 and 4.
        let shape = split(
            true,
            vec![
                split(false, vec![Shape::Tabs(1), Shape::Tabs(3)]),
                split(false, vec![Shape::Tabs(2), Shape::Tabs(4)]),
            ],
        );
        let panes = rects(&shape);
        assert_eq!(neighbor(&panes, 1, Dir::Right), Some(2));
        assert_eq!(neighbor(&panes, 1, Dir::Down), Some(3));
        assert_eq!(neighbor(&panes, 1, Dir::Left), None);
        assert_eq!(neighbor(&panes, 1, Dir::Up), None);
        assert_eq!(neighbor(&panes, 4, Dir::Left), Some(3));
        assert_eq!(neighbor(&panes, 4, Dir::Up), Some(2));
    }

    #[test]
    fn proportional_sizes_move_the_gap() {
        let shape = Shape::Split {
            horizontal: true,
            sizes: vec![Some(300.), Some(100.)],
            children: vec![Shape::Tabs(1), Shape::Tabs(2)],
        };
        let panes = rects(&shape);
        assert!((panes[0].width - 300.).abs() < EPS);
        assert!((panes[1].width - 100.).abs() < EPS);
        assert_eq!(neighbor(&panes, 1, Dir::Right), Some(2));
    }

    #[test]
    fn the_narrowest_gap_wins_when_several_panes_qualify() {
        let shape = split(true, vec![Shape::Tabs(1), Shape::Tabs(2), Shape::Tabs(3)]);
        let panes = rects(&shape);
        assert_eq!(neighbor(&panes, 1, Dir::Right), Some(2));
        assert_eq!(neighbor(&panes, 3, Dir::Left), Some(2));
    }

    #[test]
    fn a_lone_pane_has_no_neighbors() {
        let panes = rects(&Shape::Tabs(9));
        for dir in [Dir::Left, Dir::Right, Dir::Up, Dir::Down] {
            assert_eq!(neighbor(&panes, 9, dir), None);
        }
    }
}
