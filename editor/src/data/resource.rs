use crate::data::triangle::TriangleResource;

pub struct AppResource {
    pub(crate) triangle: TriangleResource,
}

impl AppResource {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn desktop() -> Self {
        Self {
            triangle: TriangleResource::with_path(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/triangle"
            )),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn with_content(triangle: String) -> Self {
        Self {
            triangle: TriangleResource::with_content(triangle)
        }
    }

}
