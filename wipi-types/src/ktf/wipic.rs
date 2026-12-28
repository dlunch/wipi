use crate::wipic::TargetPtr;

#[cfg(not(target_os = "none"))]
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICInterface {
    pub util_interface: TargetPtr,
    pub misc_interface: TargetPtr,
    pub graphics_interface: TargetPtr,
    pub interface_3: TargetPtr,
    pub database_interface: TargetPtr,
    pub interface_5: TargetPtr,
    pub fs_interface: TargetPtr,
    pub interface_7: TargetPtr,
    pub uic_interface: TargetPtr,
    pub media_interface: TargetPtr,
    pub net_interface: TargetPtr,
    pub phone_interface: TargetPtr,
    pub interface_12: TargetPtr,
    pub interface_13: TargetPtr,
    pub interface_14: TargetPtr,
    pub interface_15: TargetPtr,
    pub interface_16: TargetPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICFsInterface {
    pub open: TargetPtr,
    pub read: TargetPtr,
    pub write: TargetPtr,
    pub close: TargetPtr,
    pub seek: TargetPtr,
    pub file_attribute: TargetPtr,
    pub remove: TargetPtr,
    pub rename: TargetPtr,
    pub make_directory: TargetPtr,
    pub remove_directory: TargetPtr,
    pub list: TargetPtr,
    pub total_space: TargetPtr,
    pub available: TargetPtr,
    pub set_mode: TargetPtr,
    pub get_counts: TargetPtr,
    pub tell: TargetPtr,
    pub exists: TargetPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICMediaInterface {
    pub clip_create: TargetPtr,
    pub unk1: TargetPtr,
    pub unk2: TargetPtr,
    pub clip_free: TargetPtr,
    pub clip_put_data: TargetPtr,
    pub unk5: TargetPtr,
    pub unk6: TargetPtr,
    pub unk7: TargetPtr,
    pub play: TargetPtr,
    pub pause: TargetPtr,
    pub resume: TargetPtr,
    pub stop: TargetPtr,
    pub unk12: TargetPtr,
    pub unk13: TargetPtr,
    pub get_volume: TargetPtr,
    pub unk15: TargetPtr,
    pub vibrator: TargetPtr,
    pub unk17: TargetPtr,
    pub unk18: TargetPtr,
    pub unk19: TargetPtr,
    pub unk20: TargetPtr,
    pub unk21: TargetPtr,
    pub unk22: TargetPtr,
    pub unk23: TargetPtr,
    pub unk24: TargetPtr,
    pub clip_get_volume: TargetPtr,
    pub clip_set_volume: TargetPtr,
}
