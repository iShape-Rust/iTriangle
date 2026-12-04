use iced::Color;

#[derive(Debug, Clone, Copy)]
pub(crate) struct MeshViewerColorSchema {
    pub(crate) main: Color,
}

impl Default for MeshViewerColorSchema {
    fn default() -> Self {
        Self {
            main: Color::from_rgb8(255, 100, 100),
        }
    }
}
