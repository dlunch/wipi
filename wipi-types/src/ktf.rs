pub mod java;
pub mod mn;
pub mod wipic;

use bytemuck::{Pod, Zeroable};

use crate::wipic::TargetPtr;

cfg_if::cfg_if! {
    if #[cfg(target_os = "none")] {
        use core::ffi::c_char;

        use self::java::JavaClass;

        // The third argument is the base address that instance headers offset their class from.
        type ExeInterfaceInitPtr = extern "C" fn(*const InitParam0, *const InitParam1, *const (), *const InitParam3, *const InitParam4) -> u32;
        type ExeInterfaceGetClassPtr = extern "C" fn(*const c_char) -> *const ();
        type ExeInterfaceFunctionsPtr = *const ExeInterfaceFunctions;
        type StringPtr = *const c_char;
        type ExeInterfacePtr = *const ExeInterface;
        type WipiExeInitPtr = extern "C" fn() -> u32;
        type GetInterfacePtr = extern "C" fn(*const c_char) -> *const ();
        type JavaClassLoadPtr = extern "C" fn(*mut *const JavaClass, *const c_char) -> u32;
        type JavaClassNewPtr = extern "C" fn(*const JavaClass) -> *const ();
    } else {
        type ExeInterfaceInitPtr = u32;
        type ExeInterfaceGetClassPtr = u32;
        type ExeInterfaceFunctionsPtr = u32;
        type StringPtr = u32;
        type ExeInterfacePtr = u32;
        type WipiExeInitPtr = u32;
        type GetInterfacePtr = u32;
        type JavaClassLoadPtr = u32;
        type JavaClassNewPtr = u32;
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct InitParam0 {
    /// Compiled code polls this byte at method entry and loop back-edges and calls
    /// [`java::WIPIJBInterface::fn_safepoint`] while it is nonzero.
    pub safepoint_requested: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct InitParam1 {
    pub ptr_jvm_exception_context: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct InitParam3 {
    pub unk1: u32,
    pub unk2: u32,
    pub unk3: u32,
    pub unk4: u32,
    // array classes for primitive element types, passed back to `fn_java_array_new`
    pub boolean: u32,
    pub char: u32,
    pub float: u32,
    pub double: u32,
    pub byte: u32,
    pub short: u32,
    pub int: u32,
    pub long: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct InitParam4 {
    pub fn_get_interface: GetInterfacePtr,
    pub fn_java_throw: u32,
    /// Throws an existing exception instance.
    pub fn_java_throw_instance: u32,
    /// Called without arguments when `fn_java_array_new` returns null.
    pub unk2: u32,
    pub fn_java_is_instance: u32,
    pub fn_java_new: JavaClassNewPtr,
    pub fn_java_array_new: u32,
    /// Receives each root reference from [`WipiExe::fn_visit_gc_roots`].
    pub fn_visit_gc_root: u32,
    pub fn_java_class_load: JavaClassLoadPtr,
    pub unk7: u32,
    pub unk8: u32,
    pub fn_alloc: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct ExeInterfaceFunctions {
    pub unk1: u32,
    pub unk2: u32,
    pub fn_init: ExeInterfaceInitPtr,
    pub fn_get_default_dll: u32,
    pub fn_get_class: ExeInterfaceGetClassPtr,
    pub fn_unk2: u32,
    /// Tests whether an address is within the native Java class metadata region.
    pub fn_is_native_class_address: u32,
}

unsafe impl Sync for ExeInterfaceFunctions {}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct ExeInterface {
    pub ptr_functions: ExeInterfaceFunctionsPtr,
    pub ptr_name: StringPtr,
    pub unk1: u32,
    pub unk2: u32,
    pub unk3: u32,
    pub unk4: u32,
    pub unk5: u32,
    pub unk6: u32,
}

unsafe impl Sync for ExeInterface {}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WipiExe {
    pub ptr_exe_interface: ExeInterfacePtr,
    pub ptr_name: StringPtr,
    pub unk1: u32,
    pub unk2: u32,
    pub fn_unk1: u32,
    pub fn_init: WipiExeInitPtr,
    pub unk3: u32,
    pub unk4: u32,
    /// Visits static object references and interned strings through [`InitParam4::fn_visit_gc_root`].
    pub fn_visit_gc_roots: u32,
    pub unk5: u32,
}

unsafe impl Sync for WipiExe {}
