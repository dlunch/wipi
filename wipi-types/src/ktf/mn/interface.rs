use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnPlatform {
    pub fn_get_interface: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnInterface {
    pub ptr_name: u32,
    pub reserved: [u32; 5],
    pub fn_new_string: u32,
    pub fn_string_operation: u32,
    pub fn_throw: u32,
    pub fn_throw_instance: u32,
    pub fn_alloc: u32,
    pub fn_alloc_zeroed: u32,
    pub fn_get_heap_top: u32,
    pub fn_set_heap_top: u32,
    pub fn_new: u32,
    pub fn_new_array: u32,
    pub fn_load_class: u32,
    pub fn_get_class: u32,
    pub fn_is_instance: u32,
    pub fn_string_to_utf8: u32,
    pub fn_utf8_to_string: u32,
    pub fn_get_field: u32,
    pub fn_get_interface_method: u32,
    pub unk1: u32,
    pub fn_initialize_class: u32,
    pub fn_get_method: u32,
    pub fn_get_virtual_method: u32,
    pub fn_get_array_class: u32,
    pub fn_new_primitive_array: u32,
    pub fn_new_multi_array: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct MnImageDispatch {
    pub fn_call_java: u32,
    pub fn_call_native: u32,
    pub fn_class_monitor_enter: u32,
    pub fn_monitor_exit: u32,
    pub fn_safepoint: u32,
    pub fn_monitor_enter: u32,
}
