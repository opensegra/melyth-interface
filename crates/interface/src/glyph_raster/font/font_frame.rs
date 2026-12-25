#[derive(Clone, Copy, Debug)]
pub struct FontFrame<'a> {
    bytes: &'a [u8],
    cursor: usize,
}

impl<'a> FontFrame<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, cursor: 0 }
    }

    pub fn starting_at(bytes: &'a [u8], position: usize) -> Option<Self> {
        if position > bytes.len() {
            return None;
        }

        Some(Self { bytes, cursor: position })
    }

    pub fn position(&self) -> usize {
        self.cursor
    }

    pub fn bytes_left(&self) -> usize {
        self.bytes.len().saturating_sub(self.cursor)
    }

    pub fn seek(&mut self, position: usize) -> Option<()> {
        if position > self.bytes.len() {
            return None;
        }

        self.cursor = position;

        Some(())
    }

    pub fn seek_clamped(&mut self, position: usize) {
        self.cursor = position.min(self.bytes.len());
    }

    pub fn skip(&mut self, byte_count: usize) -> Option<()> {
        let position = self.cursor.checked_add(byte_count)?;

        self.seek(position)
    }

    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let end = self.cursor.checked_add(N)?;
        let slice = self.bytes.get(self.cursor..end)?;
        let mut taken = [0; N];

        taken.copy_from_slice(slice);
        self.cursor = end;

        Some(taken)
    }

    pub fn read_u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|taken| taken[0])
    }

    pub fn read_i8(&mut self) -> Option<i8> {
        self.take::<1>().map(i8::from_be_bytes)
    }

    pub fn read_u16(&mut self) -> Option<u16> {
        self.take::<2>().map(u16::from_be_bytes)
    }

    pub fn read_i16(&mut self) -> Option<i16> {
        self.take::<2>().map(i16::from_be_bytes)
    }

    pub fn read_u32(&mut self) -> Option<u32> {
        self.take::<4>().map(u32::from_be_bytes)
    }

    pub fn read_i32(&mut self) -> Option<i32> {
        self.take::<4>().map(i32::from_be_bytes)
    }

    pub fn frame_u8(&mut self) -> u8 {
        self.read_u8().unwrap_or(0)
    }

    pub fn frame_u16(&mut self) -> u16 {
        self.read_u16().unwrap_or(0)
    }

    pub fn frame_i16(&mut self) -> i16 {
        self.read_i16().unwrap_or(0)
    }

    pub fn frame_u32(&mut self) -> u32 {
        self.read_u32().unwrap_or(0)
    }

    pub fn frame_i32(&mut self) -> i32 {
        self.read_i32().unwrap_or(0)
    }
}
