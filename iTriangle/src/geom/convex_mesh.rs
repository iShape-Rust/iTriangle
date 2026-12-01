use alloc::vec::Vec;
use core::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedEdge {
    pub edge_index: usize,
    pub neighbor: usize,
}

#[derive(Clone, Default)]
pub(crate) struct FaceLayout {
    pub(crate) contour: Range<usize>,
    pub(crate) shared_edges: Range<usize>,
}

pub struct ConvexMesh<P> {
    pub(crate) points: Vec<P>,
    pub(crate) shared_edges: Vec<SharedEdge>,
    pub(crate) faces: Vec<FaceLayout>,
}

impl<P> ConvexMesh<P> {
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    pub fn contour(&self, face: usize) -> &[P] {
        &self.points[self.faces[face].contour.clone()]
    }

    pub fn shared_edges(&self, face: usize) -> &[SharedEdge] {
        &self.shared_edges[self.faces[face].shared_edges.clone()]
    }

    pub fn neighbors(&self, face: usize) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.shared_edges(face).iter().map(|edge| edge.neighbor)
    }
}
