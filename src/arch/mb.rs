use core::ptr::read_unaligned;

pub struct Info {
    pub fb_addr: u64,
    pub fb_pitch: u32,
    pub fb_width: u32,
    pub fb_height: u32,
    pub fb_bpp: u8,
    pub fb_red_position: u8,
    pub fb_green_position: u8,
    pub fb_blue_position: u8,
}

pub unsafe fn parse_mbi(mbi: *const u8) -> Option<Info> {
    unsafe {
        let total_size = read_u32(mbi, 0) as usize;

        let mut offset = 8;

        while offset + 8 <= total_size {
            let tag = mbi.add(offset);

            let typee = read_u32(tag, 0);
            let size = read_u32(tag, 4) as usize;

            if size < 8 || size > total_size - offset {
                return None;
            }

            if typee == 0 {
                break;
            }

            if typee == 8 {
                if size < 38 {
                    return None;
                }

                let fb_type = *tag.add(29);

                if fb_type != 1 {
                    return None;
                }

                return Some(Info {
                    fb_addr: read_u64(tag, 8),
                    fb_pitch: read_u32(tag, 16),
                    fb_width: read_u32(tag, 20),
                    fb_height: read_u32(tag, 24),
                    fb_bpp: *tag.add(28),
                    fb_red_position: *tag.add(32),
                    fb_green_position: *tag.add(34),
                    fb_blue_position: *tag.add(36),
                });
            }
            offset += (size + 7) & !7;
        }
    }

    None
}

unsafe fn read_u32(ptr: *const u8, offset: usize) -> u32 {
    unsafe { read_unaligned(ptr.add(offset) as *const u32) }
}

unsafe fn read_u64(ptr: *const u8, offset: usize) -> u64 {
    unsafe { read_unaligned(ptr.add(offset) as *const u64) }
}
