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
    BadFormat = -6,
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

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICKnlInterface {
    pub printk: TargetPtr,
    pub sprintk: TargetPtr,
    pub get_exec_names: TargetPtr,
    pub execute: TargetPtr,
    pub mexecute: TargetPtr,
    pub load: TargetPtr,
    pub mload: TargetPtr,
    pub exit: TargetPtr,
    pub program_stop: TargetPtr,
    pub get_cur_program_id: TargetPtr,
    pub get_parent_program_id: TargetPtr,
    pub get_app_manager_id: TargetPtr,
    pub get_program_info: TargetPtr,
    pub get_access_level: TargetPtr,
    pub get_program_name: TargetPtr,
    pub create_shared_buf: TargetPtr,
    pub destroy_shared_buf: TargetPtr,
    pub get_shared_buf: TargetPtr,
    pub get_shared_buf_size: TargetPtr,
    pub resize_shared_buf: TargetPtr,
    pub alloc: TargetPtr,
    pub calloc: TargetPtr,
    pub free: TargetPtr,
    pub get_total_memory: TargetPtr,
    pub get_free_memory: TargetPtr,
    pub def_timer: TargetPtr,
    pub set_timer: TargetPtr,
    pub unset_timer: TargetPtr,
    pub current_time: TargetPtr,
    pub get_system_property: TargetPtr,
    pub set_system_property: TargetPtr,
    pub get_resource_id: TargetPtr,
    pub get_resource: TargetPtr,
    pub reserved1: TargetPtr,
    pub reserved2: TargetPtr,
    pub reserved3: TargetPtr,
    pub reserved4: TargetPtr,
    pub reserved5: TargetPtr,
    pub reserved6: TargetPtr,
    pub reserved7: TargetPtr,
    pub reserved8: TargetPtr,
    pub reserved9: TargetPtr,
    pub reserved10: TargetPtr,
    pub reserved11: TargetPtr,
    pub send_message: TargetPtr,
    pub set_timer_ex: TargetPtr,
    pub get_system_state: TargetPtr,
    pub create_system_progress_bar: TargetPtr,
    pub set_system_progress_bar: TargetPtr,
    pub destroy_system_progress_bar: TargetPtr,
    pub execute_ex: TargetPtr,
    pub get_proc_address: TargetPtr,
    pub unload: TargetPtr,
    pub create_sys_message_box: TargetPtr,
    pub destroy_sys_message_box: TargetPtr,
    pub get_program_id_list: TargetPtr,
    pub get_program_info2: TargetPtr,
    pub reserved12: TargetPtr,
    pub reserved13: TargetPtr,
    pub create_app_private_area: TargetPtr,
    pub get_app_private_area: TargetPtr,
    pub create_lib_private_area: TargetPtr,
    pub get_lib_private_area: TargetPtr,
    pub get_platform_version: TargetPtr,
    pub get_token: TargetPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICGraphicsInterface {
    pub get_image_property: TargetPtr,
    pub get_image_framebuffer: TargetPtr,
    pub get_screen_framebuffer: TargetPtr,
    pub destroy_offscreen_framebuffer: TargetPtr,
    pub create_offscreen_framebuffer: TargetPtr,
    pub init_context: TargetPtr,
    pub set_context: TargetPtr,
    pub get_context: TargetPtr,
    pub put_pixel: TargetPtr,
    pub draw_line: TargetPtr,
    pub draw_rect: TargetPtr,
    pub fill_rect: TargetPtr,
    pub copy_frame_buffer: TargetPtr,
    pub draw_image: TargetPtr,
    pub copy_area: TargetPtr,
    pub draw_arc: TargetPtr,
    pub fill_arc: TargetPtr,
    pub draw_string: TargetPtr,
    pub draw_unicode_string: TargetPtr,
    pub get_rgb_pixels: TargetPtr,
    pub set_rgb_pixels: TargetPtr,
    pub flush_lcd: TargetPtr,
    pub get_pixel_from_rgb: TargetPtr,
    pub get_rgb_from_pixel: TargetPtr,
    pub get_display_info: TargetPtr,
    pub repaint: TargetPtr,
    pub get_font: TargetPtr,
    pub get_font_height: TargetPtr,
    pub get_font_ascent: TargetPtr,
    pub get_font_descent: TargetPtr,
    pub get_string_width: TargetPtr,
    pub get_unicode_string_width: TargetPtr,
    pub create_image: TargetPtr,
    pub destroy_image: TargetPtr,
    pub decode_next_image: TargetPtr,
    pub encode_image: TargetPtr,
    pub post_event: TargetPtr,
    pub handle_input: TargetPtr,
    pub set_current_mode: TargetPtr,
    pub get_current_mode: TargetPtr,
    pub get_support_mode_count: TargetPtr,
    pub get_supported_modes: TargetPtr,
    pub fill_polygon: TargetPtr,
    pub draw_polygon: TargetPtr,
    pub show_annunciator: TargetPtr,
    pub get_annunciator_info: TargetPtr,
    pub set_annunciator_icon: TargetPtr,
    pub get_idle_help_line_info: TargetPtr,
    pub show_help_line: TargetPtr,
    pub get_char_glyph: TargetPtr,
    pub create_image_ex: TargetPtr,
    pub hide_help_line: TargetPtr,
    pub set_clone_screen_framebuffer: TargetPtr,
    pub get_font_ex: TargetPtr,
    pub get_font_lists: TargetPtr,
    pub get_font_info: TargetPtr,
    pub set_font_help_line: TargetPtr,
    pub get_font_help_line: TargetPtr,
    pub encode_image_ex: TargetPtr,
    pub get_image_info: TargetPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICDatabaseInterface {
    pub open_data_base: TargetPtr,
    pub close_data_base: TargetPtr,
    pub delete_data_base: TargetPtr,
    pub insert_record: TargetPtr,
    pub select_record: TargetPtr,
    pub update_record: TargetPtr,
    pub delete_record: TargetPtr,
    pub list_records: TargetPtr,
    pub sort_records: TargetPtr,
    pub get_access_mode: TargetPtr,
    pub get_number_of_records: TargetPtr,
    pub get_record_size: TargetPtr,
    pub list_data_bases: TargetPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_os = "none"), derive(Pod, Zeroable))]
pub struct WIPICSerialInterface {
    pub open: TargetPtr,
    pub write: TargetPtr,
    pub read: TargetPtr,
    pub set_read_cb: TargetPtr,
    pub set_write_cb: TargetPtr,
    pub close: TargetPtr,
}
