use i_triangle::i_overlay::i_float::int::point::IntPoint;
use iced::Vector;

pub(crate) trait VectorExt {
    fn round_to_int_point(&self) -> IntPoint;
}

impl VectorExt for Vector<f32> {
    fn round_to_int_point(&self) -> IntPoint {
        IntPoint::new(
            self.x.round() as i32,
            self.y.round() as i32,
        )
    }
}
