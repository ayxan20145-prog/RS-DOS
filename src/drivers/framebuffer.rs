use crate::arch::mb::Info;

pub struct Framebuffer {
    pub addr: u64,
    pub pitch: u32,
    pub width: u32,
    pub height: u32,
    pub bpp: u8,
    pub red_position: u8,
    pub green_position: u8,
    pub blue_position: u8,
}

impl Framebuffer {
    pub fn new(info: Info) -> Self {
        Self {
            addr: info.fb_addr,
            pitch: info.fb_pitch,
            width: info.fb_width,
            height: info.fb_height,
            bpp: info.fb_bpp,
            red_position: info.fb_red_position,
            blue_position: info.fb_blue_position,
            green_position: info.fb_green_position,
        }
    }

    pub fn write_pixel(&mut self, x: u32, y: u32, color: u32) {
        if x >= self.width || y >= self.height {
            return;
        }

        let position = (y * self.pitch + x * 4) as usize;

        let ptr = self.addr as *mut u32;

        unsafe {
            ptr.add(position / 4).write_volatile(color);
        }
    }
}
