use bytemuck::{Pod, Zeroable};

pub const MN_STRING_LITERAL_HEADER: u32 = 0x280;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnStringLiteral {
    pub ptr_fields: u32,
    pub class_header: u32,
    pub ptr_chars: u32,
    pub offset: u32,
    pub count: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnCharArrayLiteral {
    pub ptr_fields: u32,
    pub class_header: u32,
    pub length: u32,
}
