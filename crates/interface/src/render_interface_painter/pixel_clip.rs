use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PixelClip {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

impl PixelClip {
    pub fn covering_target(size_pixels: (u32, u32)) -> Self {
        Self { min_x: 0.0, min_y: 0.0, max_x: size_pixels.0 as f32, max_y: size_pixels.1 as f32 }
    }

    pub fn from_points(rect: PointRect, pixels_per_point: f32) -> Self {
        Self {
            min_x: rect.x * pixels_per_point,
            min_y: rect.y * pixels_per_point,
            max_x: rect.max_x() * pixels_per_point,
            max_y: rect.max_y() * pixels_per_point,
        }
    }

    pub fn intersected(&self, other: &Self) -> Self {
        Self {
            min_x: self.min_x.max(other.min_x),
            min_y: self.min_y.max(other.min_y),
            max_x: self.max_x.min(other.max_x),
            max_y: self.max_y.min(other.max_y),
        }
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.min_x < other.max_x && other.min_x < self.max_x && self.min_y < other.max_y && other.min_y < self.max_y
    }

    pub fn is_empty(&self) -> bool {
        self.max_x <= self.min_x || self.max_y <= self.min_y
    }

    pub fn as_shader_rect(&self) -> [f32; 4] {
        [self.min_x, self.min_y, self.max_x, self.max_y]
    }

    pub fn scissor(&self) -> PixelScissor {
        let min_x = self.min_x.max(0.0).floor() as u32;
        let min_y = self.min_y.max(0.0).floor() as u32;
        let max_x = self.max_x.max(0.0).ceil() as u32;
        let max_y = self.max_y.max(0.0).ceil() as u32;

        PixelScissor { x: min_x, y: min_y, width: max_x.saturating_sub(min_x), height: max_y.saturating_sub(min_y) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelScissor {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Default)]
pub struct PixelClipStack {
    target_clip: Option<PixelClip>,
    pushed_clips: Vec<PixelClip>,
}

impl PixelClipStack {
    pub fn restart(&mut self, size_pixels: (u32, u32)) {
        self.target_clip = Some(PixelClip::covering_target(size_pixels));
        self.pushed_clips.clear();
    }

    pub fn push(&mut self, clip: PixelClip) {
        let narrowed = self.current().intersected(&clip);

        self.pushed_clips.push(narrowed);
    }

    pub fn pop(&mut self) {
        self.pushed_clips.pop();
    }

    pub fn current(&self) -> PixelClip {
        if let Some(innermost) = self.pushed_clips.last() {
            return *innermost;
        }

        self.target_clip.unwrap_or(PixelClip { min_x: 0.0, min_y: 0.0, max_x: 0.0, max_y: 0.0 })
    }
}
