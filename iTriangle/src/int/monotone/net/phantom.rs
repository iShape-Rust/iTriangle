use crate::index::NIL_INDEX;
use alloc::vec::Vec;

pub(crate) struct PhantomEdgePool {
    triangles: Vec<usize>,
    unused: Vec<usize>,
}

impl PhantomEdgePool {
    const INIT_LEN: usize = 8;

    pub(crate) fn new() -> Self {
        let mut store = Self {
            triangles: Vec::with_capacity(Self::INIT_LEN),
            unused: Vec::with_capacity(Self::INIT_LEN),
        };
        store.reserve(Self::INIT_LEN);
        store
    }

    #[inline]
    fn reserve(&mut self, length: usize) {
        debug_assert!(length > 0);
        let n = self.triangles.len();
        self.triangles.resize(n + length, NIL_INDEX);
        self.unused.reserve(length);
        self.unused.extend((n..n + length).rev());
    }

    #[inline]
    pub(crate) fn triangle(&self, edge: usize) -> Option<usize> {
        let triangle = self.triangles[edge];
        (triangle != NIL_INDEX).then_some(triangle)
    }

    #[inline]
    pub(crate) fn link(&mut self, edge: usize, triangle: usize) {
        debug_assert_eq!(self.triangles[edge], NIL_INDEX);
        self.triangles[edge] = triangle;
    }

    #[inline]
    pub(crate) fn alloc(&mut self) -> usize {
        if self.unused.is_empty() {
            self.reserve(self.unused.capacity());
        }
        self.unused.pop().unwrap()
    }

    #[inline]
    pub(crate) fn free(&mut self, edge: usize) {
        self.triangles[edge] = NIL_INDEX;
        self.unused.push(edge);
    }
}
