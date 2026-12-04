use i_mesh::path::butt::ButtStrokeBuilder;
use i_mesh::path::mesh::Mesh as StrokeMesh;
use i_mesh::path::style::StrokeStyle;
use i_triangle::float::builder::TriangulationBuilder;
use i_triangle::float::triangulation::Triangulation;
use i_triangle::i_overlay::i_float::float::point::FloatPoint;
use i_triangle::i_overlay::i_float::int::point::IntPoint;
use iced::{Color, Rectangle, Vector};
use iced::advanced::graphics::color::pack;
use iced::advanced::graphics::Mesh;
use iced::advanced::graphics::mesh::{Indexed, SolidVertex2D};
use crate::compat::convert::Convert;
use crate::geom::camera::Camera;
use crate::mesh::solid_mesh;

pub(crate) struct PathBuilder {
    camera: Camera,
    builder: TriangulationBuilder<FloatPoint<f32>, usize>,
}

impl PathBuilder {

    #[inline]
    pub(crate) fn new(camera: Camera) -> Self {
        Self { camera, builder: TriangulationBuilder::default() }
    }

    #[inline]
    pub(crate) fn add_int_segment(&mut self, a: IntPoint, b: IntPoint, width: f32) {
        let p0 = self.camera.int_world_to_view(a).convert();
        let p1 = self.camera.int_world_to_view(b).convert();

        let stroke_builder = ButtStrokeBuilder::new(StrokeStyle::with_width(width));
        let stroke = stroke_builder.build_open_path_mesh(&[p0, p1]);
        append_stroke(&mut self.builder, stroke);
    }

    #[inline]
    pub(crate) fn add_paths(&mut self, points: &[IntPoint], closed: bool, width: f32) {
        let float_points: Vec<_> = points.iter()
            .map(|&point| self.camera.int_world_to_view(point).convert())
            .collect();

        let stroke_builder = ButtStrokeBuilder::new(StrokeStyle::with_width(width));
        let stroke = if closed {
            stroke_builder.build_closed_path_mesh(&float_points)
        } else {
            stroke_builder.build_open_path_mesh(&float_points)
        };
        append_stroke(&mut self.builder, stroke);
    }


    pub(crate) fn into_mesh(self, color: Color, bounds: Rectangle) -> Option<Mesh> {
        let triangulation = self.builder.build();
        if triangulation.indices.is_empty() {
            return None;
        }
        let color_pack = pack(color);
        let vertices = triangulation.points.iter().map(|point| {
            SolidVertex2D { position: [point.x, point.y], color: color_pack }
        }).collect();

        let indices = triangulation.indices.iter().map(|&i| i as u32).collect();

        Some(solid_mesh(Indexed { vertices, indices }, Vector::new(bounds.x, bounds.y), bounds))
    }
}

pub(crate) fn append_stroke(
    builder: &mut TriangulationBuilder<FloatPoint<f32>, usize>,
    stroke: StrokeMesh<FloatPoint<f32>, usize>,
) {
    let StrokeMesh { points, indices } = stroke;
    builder.append(Triangulation { points, indices });
}
