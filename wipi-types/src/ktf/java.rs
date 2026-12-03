use bytemuck::{Pod, Zeroable};

use crate::ktf::TargetPtr;

cfg_if::cfg_if! {
    if #[cfg(target_os = "none")] {
        use core::ffi::c_char;

        pub type JavaClassPtrNext = *const u32;
        pub type JavaClassDescriptorPtr = *mut JavaClassDescriptor;
        pub type JavaClassPtr = *const JavaClass;
        pub type StringPtr = *const c_char;
        pub type JavaNativeMethodBody = extern "C" fn (*const *const ()) -> *const ();
        pub type JavaMethodArrayPtr = *const JavaMethodDefinition;
        pub type GetJavaMethodPtr = extern "C" fn (*const JavaClass, *const c_char) -> *const JavaMethodDefinition;
    } else {
        pub type JavaClassPtrNext = u32;
        pub type JavaClassDescriptorPtr = u32;
        pub type JavaClassPtr = u32;
        pub type StringPtr = u32;
        pub type JavaNativeMethodBody = u32;
        pub type JavaMethodArrayPtr = u32;
        pub type GetJavaMethodPtr = u32;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct JavaClass {
    pub ptr_next: JavaClassPtrNext,
    pub unk1: u32,
    pub ptr_descriptor: JavaClassDescriptorPtr,
    pub ptr_vtable: u32,
    pub vtable_count: u16,
    pub unk_flag: u16,
}

unsafe impl Sync for JavaClass {}
unsafe impl Send for JavaClass {}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct JavaClassDescriptor {
    pub ptr_name: StringPtr,
    pub unk1: u32,
    pub ptr_parent_class: TargetPtr,
    pub ptr_methods: JavaMethodArrayPtr,
    /// Array of interface class pointers with `interface_count` entries.
    pub ptr_interfaces: u32,
    pub ptr_fields_or_element_type: u32, // for array class, this is element type
    pub method_count: u16,
    pub fields_size: u16,
    pub access_flag: u16,
    /// Number of entries in `ptr_interfaces`.
    pub interface_count: u16,
    pub unk7: u16,
    pub unk8: u16,
}

unsafe impl Sync for JavaClassDescriptor {}
unsafe impl Send for JavaClassDescriptor {}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct JavaClassInstance {
    pub ptr_fields: u32,
    pub ptr_class: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct JavaClassInstanceFields {
    pub class_offset: u32, // class address relative to the init base address, left shifted by 5
    pub fields: [u32; 1],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct JavaFieldDefinition {
    pub access_flags: u32,
    pub ptr_class: u32,
    pub ptr_name: u32,
    pub offset_or_value: u32,
}

#[repr(transparent)]
pub struct JavaMethodArray<const N: usize>(pub [*const JavaMethodDefinition; N]);

unsafe impl<const N: usize> Sync for JavaMethodArray<N> {}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct JavaMethodDefinition {
    pub fn_body: TargetPtr,
    pub ptr_class: JavaClassPtr,
    pub fn_body_native_or_exception_table: JavaNativeMethodBody,
    pub ptr_name: StringPtr,
    pub exception_table_count: u16,
    /// Stack bytes checked against the thread stack limit on method entry.
    pub frame_size: u16,
    pub index_in_vtable: u16,
    pub access_flags: u16,
    pub unk6: u32,
}

unsafe impl Sync for JavaMethodDefinition {}
unsafe impl Send for JavaMethodDefinition {}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct JavaMethodExceptionTableEntry {
    pub from_pc: u32,
    pub to_pc: u32,
    pub target: u32,
    pub ptr_class: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct JavaExceptionHandler {
    pub ptr_method: u32,
    pub ptr_this: u32,
    pub ptr_old_handler: u32,
    pub current_pc: u32,
    pub ptr_exception_class_instance: u32,
    pub ptr_functions: u32, // function table to restore context
    pub context: [u32; 11], // r4-lr
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(
    all(not(target_os = "none"), not(feature = "simulation")),
    derive(Pod, Zeroable)
)]
pub struct WIPIJBInterface {
    pub unk1: u32,
    pub fn_java_jump_1: TargetPtr,
    pub fn_java_jump_2: TargetPtr,
    pub fn_java_jump_3: TargetPtr,
    pub fn_get_java_method: GetJavaMethodPtr,
    pub fn_get_field: TargetPtr,
    pub fn_safepoint: u32,
    /// Called on method entry when the frame would cross the thread stack limit.
    pub fn_stack_overflow: u32,
    pub fn_monitor_enter: u32,
    pub fn_monitor_exit: u32,
    pub fn_register_class: TargetPtr,
    pub fn_register_java_string: TargetPtr,
    pub fn_call_native: TargetPtr,
}
