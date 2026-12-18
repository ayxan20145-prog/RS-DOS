use core::ptr;

const BLOCK_SIZE: usize = 32;
const MAX_BLOCKS: usize = 512;

pub struct Allocator {
    heap_start: usize,
    heap_end: usize,
    block_count: usize,
    used: [bool; MAX_BLOCKS],
}

impl Allocator {
    pub const fn new(heap_start: usize, heap_end: usize) -> Self {
        let total_bytes = heap_end.saturating_sub(heap_start);
        let raw_blocks = total_bytes / BLOCK_SIZE;
        let block_count = if raw_blocks < MAX_BLOCKS {
            raw_blocks
        } else {
            MAX_BLOCKS
        };

        Self {
            heap_start,
            heap_end,
            block_count,
            used: [false; MAX_BLOCKS],
        }
    }

    pub unsafe fn alloc(&mut self, size: usize) -> *mut u8 {
        if size == 0 {
            return ptr::null_mut();
        }

        let needed = size.div_ceil(BLOCK_SIZE);
        if needed > self.block_count {
            return ptr::null_mut(); // out of memory
        }

        let mut streak = 0;
        for i in 0..self.block_count {
            if self.used[i] {
                streak = 0;
                continue;
            }
            streak += 1;
            if streak == needed {
                let start = i + 1 - needed;
                for j in start..=i {
                    self.used[j] = true;
                }
                let addr = self.heap_start + start * BLOCK_SIZE;
                return addr as *mut u8;
            }
        }
        ptr::null_mut()
    }

    pub unsafe fn dealloc(&mut self, ptr: *mut u8, size: usize) {
        let addr = ptr as usize;
        if addr < self.heap_start || addr >= self.heap_end || size == 0 {
            return;
        }
        let start = (addr - self.heap_start) / BLOCK_SIZE;
        let needed = size.div_ceil(BLOCK_SIZE);
        for i in start..(start + needed) {
            self.used[i] = false;
        }
    }
}
