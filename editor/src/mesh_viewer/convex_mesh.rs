use crate::geom::camera::Camera;
use crate::mesh::path_builder::PathBuilder;
use i_triangle::advanced::convex_mesh::{ConvexMesh, SharedEdge};
use i_triangle::i_overlay::i_float::int::point::IntPoint;
use iced::advanced::graphics::mesh::Renderer as _;
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Widget, layout, renderer};
use iced::{Element, Length, Rectangle, Renderer, Size, Theme, Vector, alignment, mouse};

pub(crate) struct ConvexMeshWidget<'a> {
    mesh: &'a ConvexMesh<i32>,
    camera: Camera,
}

impl<'a> ConvexMeshWidget<'a> {
    pub(crate) fn new(mesh: &'a ConvexMesh<i32>, camera: Camera) -> Self {
        Self { mesh, camera }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for ConvexMeshWidget<'_> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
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
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else {
            return;
        };
        let palette = theme.palette();
        let text_color = palette.background.base.text;
        let mut outlines = PathBuilder::new(self.camera);
        let mut shared = PathBuilder::new(self.camera);

        for polygon in 0..self.mesh.len() {
            for (a, b, is_shared) in
                polygon_edges(self.mesh.contour(polygon), self.mesh.shared_edges(polygon))
            {
                if is_shared {
                    shared.add_int_segment(a, b, 3.0);
                } else {
                    outlines.add_int_segment(a, b, 1.5);
                }
            }
        }

        if let Some(mesh) = outlines.into_mesh(text_color.scale_alpha(0.6), bounds) {
            renderer.draw_mesh(mesh);
        }
        if let Some(mesh) = shared.into_mesh(palette.primary.base.color, bounds) {
            renderer.draw_mesh(mesh);
        }

        let label = text::Text {
            content: (),
            bounds: bounds.size(),
            size: 14.into(),
            line_height: text::LineHeight::default(),
            font: renderer.default_font(),
            align_x: text::Alignment::Center,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::default(),
            wrapping: text::Wrapping::None,
            ellipsis: text::Ellipsis::None,
            hint_factor: None,
        };

        for polygon in 0..self.mesh.len() {
            let contour = self.mesh.contour(polygon);
            let sum = contour.iter().fold(Vector::ZERO, |sum, &point| {
                sum + self.camera.int_world_to_view(point)
            });
            let center = bounds.position() + sum * (1.0 / contour.len() as f32);
            if clip.contains(center) {
                renderer.fill_text(
                    label.with_content(polygon.to_string()),
                    center,
                    text_color,
                    clip,
                );
            }
        }
    }
}

impl<'a, Message: 'a> From<ConvexMeshWidget<'a>> for Element<'a, Message> {
    fn from(widget: ConvexMeshWidget<'a>) -> Self {
        Self::new(widget)
    }
}

fn polygon_edges<'a>(
    contour: &'a [IntPoint<i32>],
    shared_edges: &'a [SharedEdge],
) -> impl Iterator<Item = (IntPoint<i32>, IntPoint<i32>, bool)> + 'a {
    let mut shared_edges = shared_edges.iter().peekable();
    contour.iter().enumerate().filter_map(move |(index, &a)| {
        let b = contour[(index + 1) % contour.len()];
        let shared = shared_edges
            .next_if(|edge| edge.edge_index == index)
            .is_some();
        (!shared || a < b).then_some((a, b, shared))
    })
}