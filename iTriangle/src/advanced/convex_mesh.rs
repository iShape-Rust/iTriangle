use crate::advanced::convex::{ConvexPolygonBuilder, Edge, Node};
use crate::advanced::delaunay::IntDelaunay;
use crate::geom::triangle::IntTriangle;
use crate::index::{Index, NIL_INDEX};
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;
use i_overlay::i_float::int::number::int::IntNumber;
use i_overlay::i_float::int::number::wide_int::WideIntNumber;
use i_overlay::i_float::int::point::IntPoint;
use i_overlay::i_float::triangle::Triangle;


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedEdge {
    pub edge_index: usize,
    pub neighbor: usize,
}

#[derive(Clone, Default)]
struct FaceLayout {
    contour: Range<usize>,
    shared_edges: Range<usize>,
}

pub struct ConvexMesh<I: IntNumber> {
    points: Vec<IntPoint<I>>,
    shared_edges: Vec<SharedEdge>,
    faces: Vec<FaceLayout>,
}

impl<I: IntNumber> ConvexMesh<I> {
    pub fn len(&self) -> usize {
        self.faces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    pub fn contour(&self, face: usize) -> &[IntPoint<I>] {
        &self.points[self.faces[face].contour.clone()]
    }

    pub fn shared_edges(&self, face: usize) -> &[SharedEdge] {
        &self.shared_edges[self.faces[face].shared_edges.clone()]
    }

    pub fn neighbors(&self, face: usize) -> impl ExactSizeIterator<Item = usize> + '_ {
        self.shared_edges(face).iter().map(|edge| edge.neighbor)
    }
}

impl<I: IntNumber> IntDelaunay<I> {
    pub fn to_convex_mesh(&self) -> ConvexMesh<I> {
        let mut triangle_owner = vec![NIL_INDEX; self.triangles.len()];
        let mut face_count = 0;
        let mut builder = ConvexPolygonBuilder::new();

        for (index, triangle) in self.triangles.iter().enumerate() {
            if triangle_owner[index].is_not_nil() {
                continue;
            }

            triangle_owner[index] = face_count;
            builder.start(index, triangle);
            while let Some(edge) = builder.edges.pop() {
                if triangle_owner[edge.neighbor] == NIL_INDEX
                    && builder.add(edge, &self.triangles[edge.neighbor])
                {
                    triangle_owner[edge.neighbor] = face_count;
                }
            }
            face_count += 1;
        }

        let mut mesh = ConvexMesh {
            points: Vec::new(),
            shared_edges: Vec::new(),
            faces: vec![FaceLayout::default(); face_count],
        };

        for (index, triangle) in self.triangles.iter().enumerate() {
            let face = triangle_owner[index];
            if !mesh.faces[face].contour.is_empty() {
                continue;
            }
            if let Some(side) = (0..3).find(|&side| {
                triangle_owner.get(triangle.neighbors[side]) != Some(&face)
                    && triangle.vertices[(side + 1) % 3].point
                        != triangle.vertices[(side + 2) % 3].point
            }) {
                mesh.collect_face(&self.triangles, &triangle_owner, index, side);
            }
        }

        mesh
    }
}

impl<I: IntNumber> ConvexMesh<I> {
    fn collect_face(
        &mut self,
        triangles: &[IntTriangle<I>],
        triangle_owner: &[usize],
        start_triangle: usize,
        start_side: usize,
    ) {
        let face = triangle_owner[start_triangle];
        let contour_start = self.points.len();
        let shared_start = self.shared_edges.len();

        let mut triangle_index = start_triangle;
        let mut side = start_side;
        let first = &triangles[start_triangle];
        let mut previous_start = first.vertices[(start_side + 1) % 3].point;
        let mut previous_neighbor = triangle_owner.get(first.neighbors[start_side]).copied().unwrap_or(NIL_INDEX);

        loop {
            side = (side + 1) % 3;
            let triangle = &triangles[triangle_index];
            let next_triangle = triangle.neighbors[side];
            let neighbor = triangle_owner.get(next_triangle).copied().unwrap_or(NIL_INDEX);
            let a = triangle.vertices[(side + 1) % 3];
            let b = triangle.vertices[(side + 2) % 3];
            if neighbor == face {
                let next = &triangles[next_triangle];
                side = (0..3)
                    .find(|&i| {
                        next.neighbors[i] == triangle_index
                            && next.vertices[(i + 1) % 3].index == b.index
                            && next.vertices[(i + 2) % 3].index == a.index
                    })
                    .expect("Adjacent triangles must share a reversed edge");
                triangle_index = next_triangle;
                continue;
            }
            if a.point == b.point {
                continue;
            }
            if neighbor != previous_neighbor
                || Triangle::area_two(previous_start, a.point, b.point) != I::Wide::ZERO
            {
                if neighbor.is_not_nil() {
                    self.shared_edges.push(SharedEdge {
                        edge_index: self.points.len() - contour_start,
                        neighbor,
                    });
                }
                self.points.push(a.point);
            }

            if triangle_index == start_triangle && side == start_side {
                break;
            }
            previous_start = a.point;
            previous_neighbor = neighbor;
        }

        self.faces[face] = FaceLayout {
            contour: contour_start..self.points.len(),
            shared_edges: shared_start..self.shared_edges.len(),
        };
    }
}