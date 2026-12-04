pub(crate) mod path_builder;

use iced::advanced::graphics::Mesh;
use iced::advanced::graphics::mesh::{Indexed, SolidVertex2D};
use iced::{Rectangle, Transformation, Vector};

pub(crate) fn solid_mesh(
    buffers: Indexed<SolidVertex2D>,
    origin: Vector,
    bounds: Rectangle,
) -> Mesh {
    Mesh::Solid {
        buffers,
        transformation: Transformation::translate(origin.x, origin.y),
        clip_bounds: Rectangle::new(bounds.position() - origin, bounds.size()),
    }
}