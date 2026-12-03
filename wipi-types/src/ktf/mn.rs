pub mod context;
pub mod interface;
pub mod literals;

use bytemuck::{Pod, Zeroable};

pub const MN_IMAGE_MARKER: u32 = 0x1358_0001;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnImageHeader {
    pub bss_size: u32,
    pub relocation_count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnImageDescriptor {
    pub ptr_class_table: u32,
    pub unk1: u32,
    pub ptr_bss_data: u32,
    pub ptr_runtime_strings: u32,
    pub ptr_symbols: u32,
    pub ptr_dispatch: u32,
    pub ptr_got_start: u32,
    pub ptr_got_end: u32,
    pub marker1: u32,
    pub fn_entry: u32,
    pub marker2: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnClassTable {
    pub ptr_buckets: u32,
    pub class_count: u32,
    pub bucket_count: u32,
    pub unk1: u32,
    pub unk2: u32,
}
