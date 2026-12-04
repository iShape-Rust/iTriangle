use crate::int::monotone::v_segment::VSegment;
use alloc::vec;
use alloc::vec::Vec;
use i_overlay::i_float::int::number::int::IntNumber;
use i_overlay::i_float::int::point::IntPoint;
use i_overlay::i_float::triangle::Triangle;
use i_overlay::i_shape::int::shape::IntShape;
use i_tree::key::exp::KeyExpCollection;
use i_tree::key::tree::KeyExpTree;
use i_tree::{Expiration, ExpiredKey};

#[derive(Debug, Clone, Copy)]
struct ShapeEdge<I: IntNumber> {
    a: IntPoint<I>,
    b: IntPoint<I>,
    shape_index: usize,
}

#[derive(Debug, Clone, Copy)]
struct VEdge<I: IntNumber> {
    min_y: I,
    max_y: I,
    x: I,
}

#[derive(Debug, Clone, Copy)]
struct TargetSegment<I: IntNumber> {
    edge: ShapeEdge<I>,
    v_segment: VSegment<I>,
}

impl<I: IntNumber + Expiration> ExpiredKey<I> for VSegment<I> {
    fn expiration(&self) -> I {
        self.b.x
    }
}

pub(super) trait SteinerInference<I: IntNumber> {
    fn group_by_shapes(&self, points: &[IntPoint<I>]) -> Vec<Vec<IntPoint<I>>>;
}

impl<I: IntNumber + Expiration> SteinerInference<I> for [IntShape<I>] {
    fn group_by_shapes(&self, points: &[IntPoint<I>]) -> Vec<Vec<IntPoint<I>>> {
        if points.is_empty() {
            return vec![Vec::new(); self.len()];
        }

        let mut points = points.to_vec();
        points.sort_unstable();
        points.dedup();

        let x_min = points[0].x;
        let x_max = points.last().unwrap().x;

        let mut segments = Vec::new();
        let mut v_edges = Vec::new();
        let mut x_points = Vec::new();

        for (shape_index, shape) in self.iter().enumerate() {
            for path in shape.iter() {
                let mut a = *path.last().unwrap();
                for &b in path.iter() {
                    if a.x < x_min && b.x < x_min || a.x > x_max && b.x > x_max {
                        a = b;
                        continue;
                    }

                    x_points.push(a);

                    if a.x == b.x {
                        v_edges.push(VEdge::new(a, b));
                        a = b;
                        continue;
                    };

                    let v_segment = if a.x < b.x {
                        VSegment { a, b }
                    } else {
                        VSegment { a: b, b: a }
                    };
                    segments.push(TargetSegment {
                        edge: ShapeEdge { a, b, shape_index },
                        v_segment,
                    });

                    a = b;
                }
            }
        }

        if segments.is_empty() {
            return vec![Vec::new(); self.len()];
        }

        segments.sort_unstable_by_key(|s| s.v_segment.a);
        v_edges.sort_unstable_by_key(|e| e.x);
        x_points.sort_unstable_by_key(|p| p.x);

        let mut groups = vec![Vec::new(); self.len()];
        let capacity = segments.len().ilog2() as usize;
        let mut tree = KeyExpTree::new(capacity);

        let empty_edge = ShapeEdge {
            a: IntPoint::EMPTY,
            b: IntPoint::EMPTY,
            shape_index: usize::MAX,
        };

        let mut i = 0;
        let mut j = 0;
        let mut t = 0;
        'loop_by_points: for &p in points.iter() {
            while i < segments.len() {
                let id_segment = &segments[i];
                if p.x < id_segment.v_segment.a.x {
                    break;
                }

                if p.x < id_segment.v_segment.b.x {
                    tree.insert(id_segment.v_segment, id_segment.edge, p.x);
                }
                i += 1
            }

            // scroll to relevant x
            while j < v_edges.len() {
                let e = &v_edges[j];
                if p.x <= e.x {
                    break;
                }
                j += 1
            }

            // TODO can be adjusted for binary search
            let mut k = j;
            while k < v_edges.len() && v_edges[k].x == p.x {
                if v_edges[k].contains(p.y) {
                    continue 'loop_by_points;
                }
                k += 1;
            }

            // scroll to relevant x
            while t < x_points.len() {
                let xp = &x_points[t];
                if p.x <= xp.x {
                    break;
                }
                t += 1
            }

            // TODO can be adjusted for binary search
            let mut k = t;
            while k < x_points.len() && x_points[k].x == p.x {
                if x_points[k].y == p.y {
                    continue 'loop_by_points;
                }
                k += 1;
            }

            let edge = tree.first_less_or_equal_by(p.x, empty_edge, |s| s.is_under_point_order(p));

            if edge.shape_index < groups.len() && edge.not_contains(p) && edge.is_direct() {
                groups[edge.shape_index].push(p);
            }
        }

        groups
    }
}

impl<I: IntNumber> ShapeEdge<I> {
    #[inline]
    fn not_contains(&self, p: IntPoint<I>) -> bool {
        Triangle::is_not_line(self.a, p, self.b)
    }

    #[inline]
    fn is_direct(&self) -> bool {
        self.a < self.b
    }
}

impl<I: IntNumber> VEdge<I> {
    #[inline]
    fn new(a: IntPoint<I>, b: IntPoint<I>) -> Self {
        let (min_y, max_y) = if a.y < b.y { (a.y, b.y) } else { (b.y, a.y) };

        Self {
            min_y,
            max_y,
            x: a.x,
        }
    }

    #[inline]
    fn contains(&self, y: I) -> bool {
        self.min_y <= y && y <= self.max_y
    }
}

#[cfg(test)]
mod tests {
    use crate::int::binder::SteinerInference;
    use alloc::vec;
    use i_overlay::i_float::int::point::IntPoint;
    use i_overlay::i_shape::int::path::IntPath;

    fn path(slice: &[[i32; 2]]) -> IntPath<i32> {
        slice.iter().map(|p| IntPoint::new(p[0], p[1])).collect()
    }

    #[test]
    fn test_0() {
        let shapes = [vec![path(&[[0, 0], [10, 0], [10, 10], [0, 10]])]];

        let groups = shapes.group_by_shapes(&[
            IntPoint::new(5, 5),
            IntPoint::new(15, 5),
            IntPoint::new(-15, 5),
        ]);

        assert_eq!(groups[0].len(), 1);
    }

    #[test]
    fn test_1() {
        let shapes = [
            vec![path(&[[0, 0], [10, 0], [10, 10], [0, 10]])],
            vec![path(&[[20, 0], [30, 0], [30, 10], [20, 10]])],
        ];

        let groups = shapes.group_by_shapes(&[
            IntPoint::new(5, 5),
            IntPoint::new(15, 5),
            IntPoint::new(25, 5),
            IntPoint::new(-15, 5),
        ]);

        assert_eq!(groups[0].len(), 1);
        assert_eq!(groups[1].len(), 1);
    }

    #[test]
    fn test_2() {
        let shapes = [
            vec![path(&[[0, 0], [10, 0], [10, 10], [0, 10]])],
            vec![path(&[[0, 20], [10, 20], [10, 30], [0, 30]])],
            vec![path(&[[0, 40], [10, 40], [10, 50], [0, 50]])],
            vec![path(&[[0, 60], [10, 60], [10, 70], [0, 70]])],
            vec![path(&[[0, 80], [10, 80], [10, 90], [0, 90]])],
        ];

        let groups = shapes.group_by_shapes(&[
            IntPoint::new(5, 5),
            IntPoint::new(15, 5),
            IntPoint::new(5, 25),
            IntPoint::new(6, 25),
            IntPoint::new(7, 25),
            IntPoint::new(25, 5),
            IntPoint::new(-15, 5),
        ]);

        assert_eq!(groups[0].len(), 1);
        assert_eq!(groups[1].len(), 3);
    }

    #[test]
    fn test_3() {
        let shapes = [vec![path(&[[-10, 0], [0, -10], [10, 0], [0, 10]])]];

        let groups = shapes.group_by_shapes(&[IntPoint::new(-3, 7)]);

        assert_eq!(groups[0].len(), 0);
    }

    #[test]
    fn test_4() {
        let shapes = [vec![path(&[[3, -2], [-5, 3], [0, -1], [-2, -3]])]];
        let groups = shapes.group_by_shapes(&[IntPoint::new(0, -1)]);

        assert_eq!(groups[0].len(), 0);
    }

    #[test]
    fn test_5() {
        let shapes = [vec![path(&[[-1, 2], [-5, -2], [2, -2], [3, 4]])]];
        let groups = shapes.group_by_shapes(&[IntPoint::new(1, 5)]);

        assert_eq!(groups[0].len(), 0);
    }

    #[test]
    fn test_6() {
        let shapes = [vec![path(&[[-5, 0], [0, -5], [5, 0], [0, 5]])]];
        let a = IntPoint::new(1, -1);
        let b = IntPoint::new(1, 1);
        let groups = shapes.group_by_shapes(&[a, b, a]);

        assert_eq!(groups[0], [a, b]);
    }

    #[test]
    fn test_7() {
        let shapes = [vec![path(&[[-5, 0], [0, -5], [5, 0], [0, 5]])]];
        let groups = shapes.group_by_shapes(&[IntPoint::new(-4, 3), IntPoint::new(0, 3)]);

        assert_eq!(groups[0].len(), 1);
    }

    #[test]
    fn test_8() {
        let shapes = [vec![path(&[
            [1, 0],
            [-4, -2],
            [3, 0],
            [5, 1],
            [4, 1],
            [-4, -1],
        ])]];
        let groups = shapes.group_by_shapes(&[IntPoint::new(0, 3), IntPoint::new(4, 3)]);

        assert_eq!(groups[0].len(), 0);
    }

    #[test]
    fn test_9() {
        let shapes = [vec![path(&[[-10, -10], [10, -10], [10, 10], [-10, 10]])]];
        let groups = shapes.group_by_shapes(&[
            IntPoint::new(-10, 10),
            IntPoint::new(-10, 5),
            IntPoint::new(-10, 0),
            IntPoint::new(-10, -5),
            IntPoint::new(-10, -10),
            IntPoint::new(10, 10),
            IntPoint::new(10, 5),
            IntPoint::new(10, 0),
            IntPoint::new(10, -5),
            IntPoint::new(10, -10),
        ]);

        assert_eq!(groups[0].len(), 0);
    }
}
