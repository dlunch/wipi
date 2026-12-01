#[cfg(not(target_os = "none"))]
use bytemuck::{Pod, Zeroable};

#[cfg(any(target_os = "none", not(feature = "simulation")))]
pub type WIPICWord = u32;
#[cfg(all(not(target_os = "none"), feature = "simulation"))]
pub type WIPICWord = usize;

#[cfg(target_os = "none")]
pub type TargetPtr = *const ();
#[cfg(all(not(target_os = "none"), feature = "simulation"))]
pub type TargetPtr = usize;
#[cfg(all(not(target_os = "none"), not(feature = "simulation")))]
pub type TargetPtr = u32;

#[repr(C)]
#[derive(Default, Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICIndirectPtr(pub TargetPtr);

// MC_GrpDisplayInfo
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICDisplayInfo {
    pub bpp: WIPICWord,
    pub depth: WIPICWord,
    pub width: WIPICWord,
    pub height: WIPICWord,
    pub bpl: WIPICWord,
    pub color_type: WIPICWord,
    pub red_mask: WIPICWord,
    pub blue_mask: WIPICWord,
    pub green_mask: WIPICWord,
}

// MC_GrpFrameBuffer
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICFramebuffer {
    pub width: WIPICWord,
    pub height: WIPICWord,
    pub bpl: WIPICWord,
    pub bpp: WIPICWord,
    pub buf: WIPICIndirectPtr,
}

// MC_GrpImage
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(
    all(not(target_os = "none"), not(feature = "simulation")),
    derive(Pod, Zeroable)
)]
pub struct WIPICImage {
    pub img: WIPICIndirectPtr,
    pub mask: WIPICIndirectPtr,
    pub loop_count: i32,
    pub delay: i32,
    pub animated: i32,
    pub buf: WIPICIndirectPtr,
    pub offset: i32,
    pub current: i32,
    pub len: i32,
}

// MC_GrpContext
#[repr(C, packed(4))]
#[derive(Default, Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICGraphicsContext {
    pub mask: u32,
    /// top-left x, y, bottom-right x, y
    pub clip: [i32; 4],
    pub fgpxl: u32,
    pub bgpxl: u32,
    pub transpxl: u32,
    pub alpha: u32,
    /// x, y
    pub offset: [i32; 2],
    pub pixel_op_func_ptr: WIPICWord, // MC_GrpPixelOpProc
    pub param1: WIPICWord,
    pub reserved: WIPICWord,
    pub font: WIPICWord,
    pub style: WIPICWord,
}

#[derive(Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum WIPICError {
    ImageDone = 1,
    Success = 0,
    Invalid = -9,
    NoSuchEntry = -12,
    InsufficientBufferSize = -18,
    BadRecordId = -22,
    InvalidHandle = -25,
}

impl WIPICError {
    pub fn from_raw(raw: i32) -> Self {
        unsafe { core::mem::transmute(raw) }
    }
}
