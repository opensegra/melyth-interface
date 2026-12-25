#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlastRadius {
    pub widgets_refreshed: u32,
    pub widgets_repainted: u32,
    pub instances_rewritten: u32,
    pub nodes_laid_out: u32,
    pub upload_bytes: u64,
    pub damage_rects: u32,
}

impl BlastRadius {
    pub fn add(&mut self, other: BlastRadius) {
        self.widgets_refreshed += other.widgets_refreshed;
        self.widgets_repainted += other.widgets_repainted;
        self.instances_rewritten += other.instances_rewritten;
        self.nodes_laid_out += other.nodes_laid_out;
        self.upload_bytes += other.upload_bytes;
        self.damage_rects += other.damage_rects;
    }
}
