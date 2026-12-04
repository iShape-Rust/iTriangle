use alloc::vec::Vec;
use core::ops::Range;

/// An edge shared by two faces of a [`ConvexMesh`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedEdge {
    /// Index of the edge's first vertex in the face's contour.
    /// The edge ends at the next vertex, wrapping to the first vertex at the end.
    pub edge_index: usize,
    /// Index of the adjacent face in the mesh.
    pub neighbor: usize,
}

#[derive(Clone, Default)]
pub(crate) struct FaceLayout {
    pub(crate) contour: Range<usize>,
    pub(crate) shared_edges: Range<usize>,
}

/// A mesh of convex polygon faces with shared edge information.
pub struct ConvexMesh<P> {
    pub(crate) points: Vec<P>,
    pub(crate) shared_edges: Vec<SharedEdge>,
    pub(crate) faces: Vec<FaceLayout>,
}

impl<P> ConvexMesh<P> {
    /// Returns the number of faces in the mesh.
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    /// Returns `true` if the mesh has no faces.
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Returns the vertices of a face in counter-clockwise order.
    /// The last vertex connects back to the first.
    ///
    /// # Panics
    ///
    /// Panics if `face >= self.len()`.
    pub fn contour(&self, face: usize) -> &[P] {
        &self.points[self.faces[face].contour.clone()]
    }

    /// Returns the shared edges of a face in contour order.
    ///
    /// # Panics
    ///
    /// Panics if `face >= self.len()`.
    pub fn shared_edges(&self, face: usize) -> &[SharedEdge] {
        &self.shared_edges[self.faces[face].shared_edges.clone()]
    }

    /// Iterates over the indices of adjacent faces in contour order.
    /// The iterator yields one index per shared edge.
    ///
    /// # Panics
    ///
    /// Panics if `face >= self.len()`.
    pub fn neighbors(&self, face: usize) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.shared_edges(face).iter().map(|edge| edge.neighbor)
    }
}
