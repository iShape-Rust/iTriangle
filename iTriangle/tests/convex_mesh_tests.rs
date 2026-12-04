use i_overlay::i_float::int::point::IntPoint;
use i_overlay::i_float::int_pnt;
use i_overlay::i_shape::float::area::Area;
use i_overlay::i_shape::int_path;
use i_triangle::advanced::delaunay::IntDelaunay;
use i_triangle::float::triangulatable::Triangulatable;
use i_triangle::geom::convex_mesh::ConvexMesh;
use i_triangle::geom::point::IndexPoint;
use i_triangle::geom::triangle::IntTriangle;
use i_triangle::int::triangulatable::IntTriangulatable;

fn shared_edges<P: Copy>(mesh: &ConvexMesh<P>, face: usize) -> Vec<(P, P, usize)> {
    let contour = mesh.contour(face);
    mesh.shared_edges(face)
        .iter()
        .map(|edge| {
            let a = contour[edge.edge_index];
            let b = contour[(edge.edge_index + 1) % contour.len()];
            (a, b, edge.neighbor)
        })
        .collect()
}

#[test]
fn cross_keeps_vertices_where_the_neighbor_changes() {
    let cross = int_path![
        [-3, 1],
        [-3, -1],
        [-1, -1],
        [-1, -3],
        [1, -3],
        [1, -1],
        [3, -1],
        [3, 1],
        [1, 1],
        [1, 3],
        [-1, 3],
        [-1, 1],
    ];
    let mesh = cross.triangulate().into_delaunay().to_convex_mesh();

    assert_eq!(mesh.len(), 3);
    let face_at = |point| {
        (0..mesh.len())
            .find(|&i| mesh.contour(i).contains(&point))
            .unwrap()
    };
    let middle = face_at(int_pnt!(3, 1));
    let bottom = face_at(int_pnt!(1, -3));
    let top = face_at(int_pnt!(1, 3));
    let bottom_left = int_pnt!(-1, -1);
    let bottom_right = int_pnt!(1, -1);
    let top_left = int_pnt!(-1, 1);
    let top_right = int_pnt!(1, 1);

    assert_eq!(mesh.contour(middle).len(), 8);

    let middle_edges = shared_edges(&mesh, middle);
    assert_eq!(middle_edges.len(), 2);
    assert!(middle_edges.contains(&(bottom_left, bottom_right, bottom)));
    assert!(middle_edges.contains(&(top_right, top_left, top)));
    assert_eq!(
        shared_edges(&mesh, bottom),
        [(bottom_right, bottom_left, middle)]
    );
    assert_eq!(shared_edges(&mesh, top), [(top_left, top_right, middle)]);
}

#[test]
fn collinear_edges_to_the_same_face_form_one_shared_edge() {
    let square = int_path![[-2, -2], [2, -2], [2, 2], [-2, 2]];
    let center = IntPoint::new(0, 0);
    let delaunay = square
        .triangulate_with_steiner_points(&[center])
        .into_delaunay();
    assert_eq!(delaunay.triangles.len(), 4);
    let mesh = delaunay.to_convex_mesh();

    assert_eq!(mesh.len(), 2);
    for face in 0..2 {
        let contour = mesh.contour(face);
        assert_eq!(contour.len(), 3);
        assert!(!contour.contains(&center));
        assert!(mesh.neighbors(face).eq([1 - face]));
    }
    let (a, b, neighbor) = shared_edges(&mesh, 0)[0];
    assert_eq!(neighbor, 1);
    assert_eq!((a.x + b.x, a.y + b.y), (0, 0));
    assert_eq!(shared_edges(&mesh, 1), [(b, a, 0)]);
}

#[test]
fn repeated_steiner_points_produce_the_same_faces_and_links() {
    let square = int_path![[-4, -4], [4, -4], [4, 4], [-4, 4]];
    let a = int_pnt!(1, -1);
    let b = int_pnt!(1, 1);
    let unique = square
        .triangulate_with_steiner_points(&[a, b])
        .into_delaunay();
    let repeated = square
        .triangulate_with_steiner_points(&[a, b, a])
        .into_delaunay();
    assert_eq!(repeated.triangles.len(), unique.triangles.len());

    let expected = unique.to_convex_mesh();
    let mesh = repeated.to_convex_mesh();
    assert_eq!(mesh.len(), expected.len());
    for face in 0..mesh.len() {
        assert_eq!(mesh.contour(face), expected.contour(face));
        assert_eq!(mesh.shared_edges(face), expected.shared_edges(face));
    }
}

#[test]
fn boundary_walk_distinguishes_two_sides_with_the_same_triangle_neighbor() {
    let points = int_path![[0, 0], [4, 4], [4, 0], [0, 4]];
    let triangle = |indices: [usize; 3], neighbors| IntTriangle {
        vertices: indices.map(|i| IndexPoint::new(i, points[i])),
        neighbors,
    };
    let outside = usize::MAX;
    let triangles = vec![
        triangle([1, 0, 2], [outside, outside, 1]),
        triangle([0, 1, 1], [2, 2, 0]),
        triangle([0, 1, 1], [1, 3, 1]),
        triangle([0, 1, 3], [outside, outside, 2]),
    ];
    let mesh = IntDelaunay {
        triangles,
        points: points.to_vec(),
    }
    .to_convex_mesh();

    assert_eq!(mesh.len(), 1);

    let contour = mesh.contour(0);
    assert_eq!(contour.len(), 4);
    assert!(points.iter().all(|p| contour.contains(p)));
    assert!(mesh.shared_edges(0).is_empty());
}

#[test]
fn float_mesh_preserves_hole_area_and_shared_edges() {
    let shape: Vec<Vec<[f64; 2]>> = vec![
        vec![[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]],
        vec![[5.0, 5.0], [5.0, 15.0], [15.0, 15.0], [15.0, 5.0]],
    ];
    let mesh = shape.triangulate().into_delaunay().to_convex_mesh();

    let mut area = 0.0;
    let mut shared_edge_count = 0;
    for face in 0..mesh.len() {
        let face_area = mesh.contour(face).area();
        assert!(face_area > 0.0, "face {face} has area {face_area}");
        area += face_area;

        let edges = shared_edges(&mesh, face);
        shared_edge_count += edges.len();
        for (a, b, neighbor) in edges {
            assert_ne!(face, neighbor);
            assert!(
                shared_edges(&mesh, neighbor).contains(&(b, a, face)),
                "face {neighbor} is missing the reverse edge {b:?} -> {a:?} to face {face}"
            );
        }
    }
    assert!(shared_edge_count > 0);
    assert!((area - shape.area()).abs() < 1e-6, "mesh area: {area}");
}
