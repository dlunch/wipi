use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnThreadContext {
    pub reserved: [u32; 9],
    pub java_sp: u32,
    pub unk1: u32,
    pub ptr_exception_handler: u32,
    pub exception_state: u32,
    pub native_sp: u32,
    pub class_base: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnExceptionFrameHeader {
    pub ptr_method: u32,
    pub ptr_this: u32,
    pub ptr_previous: u32,
    pub unk1: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnExceptionFrame {
    pub header: MnExceptionFrameHeader,
    pub current_pc: u32,
    pub exception_state: u32,
    pub sp: u32,
    pub return_pc: u32,
    pub r4: u32,
    pub r5: u32,
    pub r6: u32,
    pub r7: u32,
    pub r8: u32,
    pub r9: u32,
    pub ptr_exception: u32,
    pub r10: u32,
}
