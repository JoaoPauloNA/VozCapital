use image::{Rgba, RgbaImage};
type Pixel = [u8; 4];
pub struct Canvas {
    base: RgbaImage,
    frame: RgbaImage,
    lines: Vec<Line>,
}
struct Line {
    color: Pixel,
    radius: i32,
    points: Vec<(i32, i32)>,
}
impl Canvas {
    fn check(w: u32, h: u32) -> Result<(), String> {
        if w == 0 || h == 0 || w > 8192 || h > 8192 || w as u64 * h as u64 > 12_000_000 {
            return Err("Use uma imagem de até 12 megapixels e 8192 px por lado.".into());
        }
        Ok(())
    }
    fn new(base: RgbaImage) -> Self {
        Self {
            frame: base.clone(),
            base,
            lines: vec![],
        }
    }
    pub fn region(&self, a: [f32; 2], b: [f32; 2]) -> Result<Self, String> {
        let [w, h] = self.size();
        let pos = |v: f32, d: usize| (v.clamp(0., 1.) * d as f32).floor() as u32;
        let (x, y) = (pos(a[0].min(b[0]), w), pos(a[1].min(b[1]), h));
        let ceil = |v: f32, d: usize| (v.clamp(0., 1.) * d as f32).ceil() as u32;
        if a[0] == b[0] || a[1] == b[1] {
            return Err("Escolha uma área com largura e altura.".into());
        }
        let (x2, y2) = (ceil(a[0].max(b[0]), w), ceil(a[1].max(b[1]), h));
        if x2 <= x || y2 <= y {
            return Err("Selecione uma área maior.".into());
        }
        Ok(Self::new(
            image::imageops::crop_imm(&self.frame, x, y, x2 - x, y2 - y).to_image(),
        ))
    }
    pub fn blank(w: u32, h: u32) -> Result<Self, String> {
        Self::check(w, h)?;
        Ok(Self::new(RgbaImage::from_pixel(
            w,
            h,
            Rgba([246, 248, 252, 255]),
        )))
    }
    pub fn import(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > 32 * 1024 * 1024 {
            return Err("Imagem maior que 32 MB.".into());
        }
        let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| e.to_string())?;
        let (w, h) = reader
            .into_dimensions()
            .map_err(|_| "Use um arquivo PNG ou JPEG válido.")?;
        Self::check(w, h)?;
        let decoded = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
        Ok(Self::new(decoded.to_rgba8()))
    }
    pub fn size(&self) -> [usize; 2] {
        [self.frame.width() as usize, self.frame.height() as usize]
    }
    pub fn pixels(&self) -> &[u8] {
        self.frame.as_raw()
    }
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let mut out = std::io::Cursor::new(Vec::new());
        self.frame
            .write_to(&mut out, image::ImageFormat::Png)
            .map_err(|e| e.to_string())?;
        Ok(out.into_inner())
    }
    fn coord(&self, x: f32, y: f32) -> (i32, i32) {
        let [w, h] = self.size();
        (
            (x.clamp(0., 1.) * (w - 1) as f32).round() as i32,
            (y.clamp(0., 1.) * (h - 1) as f32).round() as i32,
        )
    }
    pub fn begin(&mut self, x: f32, y: f32, color: Pixel, width: u32) {
        let a = self.coord(x, y);
        self.lines.push(Line {
            points: vec![a],
            color,
            radius: (width.clamp(1, 100) / 2) as i32,
        });
        self.trace(x, y);
    }
    pub fn trace(&mut self, x: f32, y: f32) {
        let b = self.coord(x, y);
        let Some(line) = self.lines.last_mut() else {
            return;
        };
        let a = *line.points.last().unwrap();
        if a != b {
            line.points.push(b);
        }
        plot(&mut self.frame, a, b, line);
    }
    pub fn undo(&mut self) {
        if self.lines.pop().is_none() {
            return;
        }
        self.frame.clone_from(&self.base);
        for l in &self.lines {
            let mut a = l.points[0];
            for &b in &l.points {
                plot(&mut self.frame, a, b, l);
                a = b;
            }
        }
    }
    pub fn has_strokes(&self) -> bool {
        !self.lines.is_empty()
    }
}
fn plot(img: &mut RgbaImage, a: (i32, i32), b: (i32, i32), line: &Line) {
    let r = line.radius;
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        let x = a.0 + i * dx / steps;
        let y = a.1 + i * dy / steps;
        for j in -r..=r {
            let half = ((r * r - j * j) as f32).sqrt() as i32;
            for k in -half..=half {
                if let Some(pixel) = img.get_pixel_mut_checked((x + k) as u32, (y + j) as u32) {
                    *pixel = Rgba(line.color);
                }
            }
        }
    }
}
