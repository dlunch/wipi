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

#[derive(Debug, Eq, PartialEq)]
#[repr(i32)]
pub enum WIPICError {
    ImageDone = 1,
    Success = 0,
    Error = -1,
    BadFileDescriptor = -2,
    BadFileName = -3,
    AlreadyExists = -5,
    Invalid = -9,
    NameTooLong = -11,
    NoSuchEntry = -12,
    NotEmpty = -15,
    NotSupported = -16,
    NoMemory = -17,
    InsufficientBufferSize = -18,
    DataTooBig = -21,
    BadRecordId = -22,
    EndOfFile = -23,
    Access = -24,
    InvalidHandle = -25,
}

impl WIPICError {
    pub fn from_raw(raw: i32) -> Self {
        unsafe { core::mem::transmute(raw) }
    }
}
