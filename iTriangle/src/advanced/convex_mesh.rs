use crate::advanced::convex::ConvexPolygonBuilder;
use crate::advanced::delaunay::IntDelaunay;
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

        // first tour
        // fill triangle_owner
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

        // second tour
        // collect the contours, this time we know our neighbors

        let mut visited = vec![false; self.triangles.len()];
        let mut neighbor_by_node = Vec::new();
        for (index, triangle) in self.triangles.iter().enumerate() {
            if visited[index] {
                continue;
            }

            let face = triangle_owner[index];
            visited[index] = true;
            builder.start(index, triangle);
            neighbor_by_node.clear();
            neighbor_by_node.resize(builder.nodes.len(), NIL_INDEX);
            while let Some(edge) = builder.edges.pop() {
                let next = edge.neighbor;
                let neighbor = triangle_owner[next];
                if neighbor == face && !visited[next] && builder.add(edge, &self.triangles[next]) {
                    visited[next] = true;
                    neighbor_by_node.push(NIL_INDEX);
                } else {
                    neighbor_by_node[edge.a] = neighbor;
                }
            }
            builder.write_face(face, &neighbor_by_node, &mut mesh);
        }

        mesh
    }
}

impl<I: IntNumber> ConvexPolygonBuilder<I> {
    fn write_face(&self, face: usize, neighbor_by_node: &[usize], mesh: &mut ConvexMesh<I>) {
        let contour_start = mesh.points.len();
        let shared_start = mesh.shared_edges.len();
        let mut index = self.nodes.len() - 1;

        for _ in 0..self.nodes.len() {
            let node = self.nodes[index];
            let neighbor = neighbor_by_node[index];
            index = node.next;
            if neighbor == face {
                continue;
            }

            let prev = self.nodes[node.prev];
            let next = self.nodes[index];
            if neighbor_by_node[node.prev] == neighbor
                && Triangle::area_two(prev.point, node.point, next.point) == I::Wide::ZERO
            {
                continue;
            }

            if neighbor.is_not_nil() {
                mesh.shared_edges.push(SharedEdge {
                    edge_index: mesh.points.len() - contour_start,
                    neighbor,
                });
            }
            mesh.points.push(node.point);
        }

        mesh.faces[face] = FaceLayout {
            contour: contour_start..mesh.points.len(),
            shared_edges: shared_start..mesh.shared_edges.len(),
        };
    }
}
