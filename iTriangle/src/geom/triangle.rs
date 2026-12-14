use crate::geom::point::IndexPoint;
use i_overlay::i_float::int::number::int::IntNumber;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Corner {
    A = 0,
    B = 1,
    C = 2,
}

#[derive(Debug, Clone)]
pub struct Abc<I: IntNumber> {
    pub v0: ABCVertex<I>,
    pub v1: ABCVertex<I>,
    pub v2: ABCVertex<I>,
}

#[derive(Debug, Clone, Copy)]
pub struct ABCVertex<I: IntNumber> {
    pub vertex: IndexPoint<I>,
    pub position: usize,
    pub neighbor: usize,
}

#[derive(Debug, Clone)]
pub struct IntTriangle<I: IntNumber> {
    pub vertices: [IndexPoint<I>; 3],
    pub neighbors: [usize; 3],
}

impl Corner {
    #[inline(always)]
    pub const fn next_index(self) -> usize {
        (self as usize + 1) % 3
    }

    #[inline(always)]
    pub const fn prev_index(self) -> usize {
        (self as usize + 2) % 3
    }
}

impl<I: IntNumber> IntTriangle<I> {
    #[inline]
    pub fn a(&self) -> &IndexPoint<I> {
        &self.vertices[0]
    }

    #[inline]
    pub fn b(&self) -> &IndexPoint<I> {
        &self.vertices[1]
    }

    #[inline]
    pub fn c(&self) -> &IndexPoint<I> {
        &self.vertices[2]
    }

    #[inline]
    pub fn abc(a: IndexPoint<I>, b: IndexPoint<I>, c: IndexPoint<I>) -> Self {
        Self {
            vertices: [a, b, c],
            neighbors: [usize::MAX; 3],
        }
    }

    #[inline]
    pub fn set_neighbor(&mut self, order: Corner, neighbor: usize) {
        self.neighbors[order as usize] = neighbor;
    }

    #[inline]
    pub fn remove_neighbor(&mut self, order: Corner) {
        self.neighbors[order as usize] = usize::MAX;
    }

    #[inline]
    pub fn other_vertex(&self, a: usize, b: usize) -> Corner {
        if self.a().index != a && self.a().index != b {
            Corner::A
        } else if self.b().index != a && self.b().index != b {
            Corner::B
        } else {
            Corner::C
        }
    }

    #[inline]
    pub fn opposite(&self, neighbor: usize) -> Corner {
        match self.neighbors {
            [a, _, _] if a == neighbor => Corner::A,
            [_, b, _] if b == neighbor => Corner::B,
            [_, _, c] => {
                debug_assert!(c == neighbor, "Neighbor is not present");
                Corner::C
            }
        }
    }

    #[inline]
    pub(crate) fn abc_by_neighbor(&self, neighbor: usize) -> Abc<I> {
        if neighbor == self.neighbors[0] {
            self.abc_by_a()
        } else if neighbor == self.neighbors[1] {
            self.abc_by_b()
        } else {
            self.abc_by_c()
        }
    }

    #[inline]
    pub(crate) fn abc_by_a(&self) -> Abc<I> {
        let a = ABCVertex {
            vertex: self.vertices[0],
            position: 0,
            neighbor: self.neighbors[0],
        };
        let b = ABCVertex {
            vertex: self.vertices[1],
            position: 1,
            neighbor: self.neighbors[1],
        };
        let c = ABCVertex {
            vertex: self.vertices[2],
            position: 2,
            neighbor: self.neighbors[2],
        };
        Abc {
            v0: a,
            v1: b,
            v2: c,
        }
    }

    #[inline]
    pub(crate) fn abc_by_b(&self) -> Abc<I> {
        let a = ABCVertex {
            vertex: self.vertices[1],
            position: 1,
            neighbor: self.neighbors[1],
        };
        let b = ABCVertex {
            vertex: self.vertices[2],
            position: 2,
            neighbor: self.neighbors[2],
        };
        let c = ABCVertex {
            vertex: self.vertices[0],
            position: 0,
            neighbor: self.neighbors[0],
        };
        Abc {
            v0: a,
            v1: b,
            v2: c,
        }
    }

    #[inline]
    pub(crate) fn abc_by_c(&self) -> Abc<I> {
        let a = ABCVertex {
            vertex: self.vertices[2],
            position: 2,
            neighbor: self.neighbors[2],
        };
        let b = ABCVertex {
            vertex: self.vertices[0],
            position: 0,
            neighbor: self.neighbors[0],
        };
        let c = ABCVertex {
            vertex: self.vertices[1],
            position: 1,
            neighbor: self.neighbors[1],
        };
        Abc {
            v0: a,
            v1: b,
            v2: c,
        }
    }
}
