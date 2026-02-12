use image::DynamicImage;

pub struct ImagePreview;

impl ImagePreview {
    pub fn load(path: &std::path::PathBuf) -> anyhow::Result<DynamicImage> {
        let img = image::open(path)?;
        Ok(img)
    }

    pub fn resize_to_fit(img: &DynamicImage, max_width: u32, max_height: u32) -> DynamicImage {
        let (width, height) = (img.width(), img.height());

        let scale_x = max_width as f32 / width as f32;
        let scale_y = max_height as f32 / height as f32;
        let scale = scale_x.min(scale_y).min(1.0);

        let new_width = (width as f32 * scale) as u32;
        let new_height = (height as f32 * scale) as u32;

        img.resize(new_width, new_height, image::imageops::FilterType::Lanczos3)
    }
}
