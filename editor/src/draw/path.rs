use i_mesh::path::butt::ButtStrokeBuilder;
use i_mesh::path::style::StrokeStyle;
use i_triangle::float::builder::TriangulationBuilder;
use i_triangle::i_overlay::i_float::float::point::FloatPoint;
use i_triangle::i_overlay::i_shape::int::path::{IntPath, IntPaths};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, Widget};
use iced::{mouse, Color, Vector};
use iced::{Element, Length, Rectangle, Renderer, Size, Theme};
use iced::advanced::graphics::color::pack;
use iced::advanced::graphics::mesh::{Indexed, SolidVertex2D};
use crate::geom::camera::Camera;
use crate::mesh::path_builder::append_stroke;
use crate::mesh::solid_mesh;

pub(crate) struct PathWidget {
    stroke: Option<Indexed<SolidVertex2D>>,
}

impl PathWidget {
    pub(crate) fn with_paths(paths: &IntPaths<i32>, camera: Camera, stroke_color: Color, stroke_width: f32, arrows: bool) -> Self {
        Self {
            stroke: Self::stroke_for_paths(paths, camera, stroke_color, stroke_width, arrows),
        }
    }

    fn stroke_for_paths(
        paths: &IntPaths<i32>,
        camera: Camera,
        color: Color,
        width: f32,
        arrows: bool,
    ) -> Option<Indexed<SolidVertex2D>> {
        let mut builder = TriangulationBuilder::default();

        for path in paths.iter() {
            Self::append_path(&mut builder, camera, path, width, arrows);
        }

        let triangulation = builder.build();
        if triangulation.indices.is_empty() {
            return None;
        }
        let color_pack = pack(color);
        let vertices = triangulation.points.iter().map(|&p| {
            SolidVertex2D { position: [p.x, p.y], color: color_pack }
        }).collect();

        let indices = triangulation.indices.iter().map(|&i| i as u32).collect();

        Some(Indexed { vertices, indices })
    }

    fn append_path(builder: &mut TriangulationBuilder<FloatPoint<f32>, usize>, camera: Camera, path: &IntPath<i32>, width: f32, arrows: bool) {
        let stroke_builder = ButtStrokeBuilder::new(StrokeStyle::with_width(width));
        let screen_path: Vec<FloatPoint<f32>> = path.iter().map(|&p| {
            let v = camera.int_world_to_view(p);
            FloatPoint::new(v.x, v.y)
        }).collect();

        let stroke = stroke_builder.build_closed_path_mesh(&screen_path);
        append_stroke(builder, stroke);

        let r2 = 2.0 * width;
        let r4 = 4.0 * width;

        if arrows && !screen_path.is_empty() {
            let mut a = screen_path[0];
            for &b in screen_path.iter().skip(1) {
                let m = (a + b) * 0.5;
                let n = (b - a).normalize();
                let m0 = m - n * r4;
                let t0 = FloatPoint::new(-n.y, n.x) * r2;
                let t1 = FloatPoint::new(n.y, -n.x) * r2;
                let v0 = m0 + t0;
                let v1 = m0 + t1;

                let arrow = stroke_builder.build_closed_path_mesh(&[v0, m, v1]);
                append_stroke(builder, arrow);

                a = b;
            }
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for PathWidget {
    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fill,
            height: Length::Fill,
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.max())
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        use iced::advanced::graphics::mesh::Renderer as _;

        let bounds = layout.bounds();
        if let Some(stroke) = &self.stroke {
            renderer.draw_mesh(solid_mesh(stroke.clone(), Vector::new(bounds.x, bounds.y), bounds));
        }
    }
}

impl<'a, Message: 'a> From<PathWidget> for Element<'a, Message> {
    fn from(editor: PathWidget) -> Self {
        Self::new(editor)
    }
}
