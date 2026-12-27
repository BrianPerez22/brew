#![allow(dead_code, non_camel_case_types)]

use std::ffi::{c_char, c_double, c_int, c_uint, c_void};

pub type Gboolean = c_int;
pub type Gpointer = *mut c_void;
pub type GClosureNotify = Option<unsafe extern "C" fn(Gpointer, *mut c_void)>;
pub type GCallback = unsafe extern "C" fn();

pub type GtkApplication = c_void;
pub type GtkWindow = c_void;
pub type GtkWidget = c_void;
pub type GtkDrawingArea = c_void;
pub type GtkNative = c_void;
pub type GtkCssProvider = c_void;
pub type GtkStyleProvider = c_void;
pub type GdkDisplay = c_void;
pub type GdkSurface = c_void;
pub type GdkFrameClock = c_void;
pub type GApplication = c_void;

pub type CairoT = c_void;
pub type CairoSurfaceT = c_void;
pub type CairoPatternT = c_void;
pub type CairoRegionT = c_void;

pub type GtkDrawingAreaDrawFunc =
    Option<unsafe extern "C" fn(*mut GtkDrawingArea, *mut CairoT, c_int, c_int, Gpointer)>;
pub type GtkTickCallback =
    Option<unsafe extern "C" fn(*mut GtkWidget, *mut GdkFrameClock, Gpointer) -> Gboolean>;
pub type GDestroyNotify = Option<unsafe extern "C" fn(Gpointer)>;

pub const GTK_LAYER_SHELL_LAYER_BOTTOM: c_int = 1;
pub const GTK_LAYER_SHELL_LAYER_OVERLAY: c_int = 3;

pub const GTK_LAYER_SHELL_EDGE_LEFT: c_int = 0;
pub const GTK_LAYER_SHELL_EDGE_RIGHT: c_int = 1;
pub const GTK_LAYER_SHELL_EDGE_TOP: c_int = 2;
pub const GTK_LAYER_SHELL_EDGE_BOTTOM: c_int = 3;

pub const GTK_LAYER_SHELL_KEYBOARD_MODE_NONE: c_int = 0;
pub const GTK_STYLE_PROVIDER_PRIORITY_APPLICATION: c_uint = 600;

pub const CAIRO_FORMAT_ARGB32: c_int = 0;
pub const CAIRO_OPERATOR_OVER: c_int = 2;
pub const CAIRO_OPERATOR_ATOP: c_int = 5;
pub const CAIRO_OPERATOR_SOFT_LIGHT: c_int = 21;
pub const CAIRO_OPERATOR_OVERLAY: c_int = 15;
pub const CAIRO_OPERATOR_MULTIPLY: c_int = 14;
pub const CAIRO_EXTEND_REPEAT: c_int = 1;
pub const CAIRO_LINE_CAP_ROUND: c_int = 1;
pub const CAIRO_LINE_JOIN_ROUND: c_int = 1;
pub const CAIRO_FONT_SLANT_NORMAL: c_int = 0;
pub const CAIRO_FONT_WEIGHT_BOLD: c_int = 1;

#[link(name = "gtk4-layer-shell")]
extern "C" {
    pub fn gtk_layer_init_for_window(window: *mut GtkWindow);
    pub fn gtk_layer_set_namespace(window: *mut GtkWindow, name_space: *const c_char);
    pub fn gtk_layer_set_layer(window: *mut GtkWindow, layer: c_int);
    pub fn gtk_layer_set_anchor(window: *mut GtkWindow, edge: c_int, anchor_to_edge: Gboolean);
    pub fn gtk_layer_set_margin(window: *mut GtkWindow, edge: c_int, margin_size: c_int);
    pub fn gtk_layer_set_exclusive_zone(window: *mut GtkWindow, exclusive_zone: c_int);
    pub fn gtk_layer_set_keyboard_mode(window: *mut GtkWindow, mode: c_int);
}

#[link(name = "gtk-4")]
extern "C" {
    pub fn gtk_application_new(application_id: *const c_char, flags: c_int) -> *mut GtkApplication;
    pub fn gtk_application_window_new(application: *mut GtkApplication) -> *mut GtkWidget;
    pub fn gtk_window_set_child(window: *mut GtkWindow, child: *mut GtkWidget);
    pub fn gtk_window_set_default_size(window: *mut GtkWindow, width: c_int, height: c_int);
    pub fn gtk_window_present(window: *mut GtkWindow);
    pub fn gtk_window_set_title(window: *mut GtkWindow, title: *const c_char);
    pub fn gtk_window_set_decorated(window: *mut GtkWindow, setting: Gboolean);

    pub fn gtk_drawing_area_new() -> *mut GtkWidget;
    pub fn gtk_drawing_area_set_draw_func(
        self_: *mut GtkDrawingArea,
        draw_func: GtkDrawingAreaDrawFunc,
        user_data: Gpointer,
        destroy: GDestroyNotify,
    );

    pub fn gtk_widget_add_tick_callback(
        widget: *mut GtkWidget,
        callback: GtkTickCallback,
        user_data: Gpointer,
        notify: GDestroyNotify,
    ) -> c_uint;
    pub fn gtk_widget_queue_draw(widget: *mut GtkWidget);
    pub fn gtk_widget_get_width(widget: *mut GtkWidget) -> c_int;
    pub fn gtk_widget_get_height(widget: *mut GtkWidget) -> c_int;
    pub fn gtk_widget_get_native(widget: *mut GtkWidget) -> *mut GtkNative;
    pub fn gtk_widget_get_display(widget: *mut GtkWidget) -> *mut GdkDisplay;

    pub fn gtk_native_get_surface(self_: *mut GtkNative) -> *mut GdkSurface;
    pub fn gdk_surface_set_input_region(surface: *mut GdkSurface, region: *mut CairoRegionT);
    pub fn gdk_frame_clock_get_frame_time(self_: *mut GdkFrameClock) -> i64;
    pub fn gdk_display_get_monitors(self_: *mut GdkDisplay) -> *mut c_void;
    pub fn gdk_monitor_get_scale(monitor: Gpointer) -> f64;
    pub fn gdk_monitor_get_geometry(monitor: *mut c_void, geometry: *mut GdkRectangle);

    pub fn gtk_css_provider_new() -> *mut GtkCssProvider;
    pub fn gtk_css_provider_load_from_string(provider: *mut GtkCssProvider, string: *const c_char);
    pub fn gtk_style_context_add_provider_for_display(
        display: *mut GdkDisplay,
        provider: *mut GtkStyleProvider,
        priority: c_uint,
    );
}

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct GdkRectangle {
    pub x: c_int,
    pub y: c_int,
    pub width: c_int,
    pub height: c_int,
}

#[link(name = "gio-2.0")]
extern "C" {
    pub fn g_application_run(
        application: *mut GApplication,
        argc: c_int,
        argv: *mut *mut c_char,
    ) -> c_int;
    pub fn g_list_model_get_item(list: *mut c_void, position: c_uint) -> *mut c_void;
}

#[link(name = "gobject-2.0")]
extern "C" {
    pub fn g_signal_connect_data(
        instance: Gpointer,
        detailed_signal: *const c_char,
        c_handler: GCallback,
        data: Gpointer,
        destroy_data: GClosureNotify,
        connect_flags: c_int,
    ) -> usize;
    pub fn g_object_unref(object: Gpointer);
}

#[link(name = "cairo")]
extern "C" {
    pub fn cairo_region_create() -> *mut CairoRegionT;
    pub fn cairo_region_destroy(region: *mut CairoRegionT);

    pub fn cairo_image_surface_create_for_data(
        data: *mut u8,
        format: c_int,
        width: c_int,
        height: c_int,
        stride: c_int,
    ) -> *mut CairoSurfaceT;
    pub fn cairo_surface_destroy(surface: *mut CairoSurfaceT);
    pub fn cairo_pattern_create_for_surface(surface: *mut CairoSurfaceT) -> *mut CairoPatternT;
    pub fn cairo_pattern_set_extend(pattern: *mut CairoPatternT, extend: c_int);
    pub fn cairo_pattern_create_linear(
        x0: c_double,
        y0: c_double,
        x1: c_double,
        y1: c_double,
    ) -> *mut CairoPatternT;
    pub fn cairo_pattern_create_radial(
        cx0: c_double,
        cy0: c_double,
        radius0: c_double,
        cx1: c_double,
        cy1: c_double,
        radius1: c_double,
    ) -> *mut CairoPatternT;
    pub fn cairo_pattern_add_color_stop_rgba(
        pattern: *mut CairoPatternT,
        offset: c_double,
        r: c_double,
        g: c_double,
        b: c_double,
        a: c_double,
    );
    pub fn cairo_pattern_destroy(pattern: *mut CairoPatternT);

    pub fn cairo_save(cr: *mut CairoT);
    pub fn cairo_restore(cr: *mut CairoT);
    pub fn cairo_translate(cr: *mut CairoT, tx: c_double, ty: c_double);
    pub fn cairo_scale(cr: *mut CairoT, sx: c_double, sy: c_double);
    pub fn cairo_rotate(cr: *mut CairoT, angle: c_double);

    pub fn cairo_push_group(cr: *mut CairoT);
    pub fn cairo_pop_group_to_source(cr: *mut CairoT);
    pub fn cairo_set_operator(cr: *mut CairoT, op: c_int);
    pub fn cairo_set_source(cr: *mut CairoT, source: *mut CairoPatternT);
    pub fn cairo_set_source_rgba(
        cr: *mut CairoT,
        r: c_double,
        g: c_double,
        b: c_double,
        a: c_double,
    );
    pub fn cairo_set_line_width(cr: *mut CairoT, width: c_double);
    pub fn cairo_set_line_cap(cr: *mut CairoT, line_cap: c_int);
    pub fn cairo_set_line_join(cr: *mut CairoT, line_join: c_int);

    pub fn cairo_new_path(cr: *mut CairoT);
    pub fn cairo_move_to(cr: *mut CairoT, x: c_double, y: c_double);
    pub fn cairo_line_to(cr: *mut CairoT, x: c_double, y: c_double);
    pub fn cairo_curve_to(
        cr: *mut CairoT,
        x1: c_double,
        y1: c_double,
        x2: c_double,
        y2: c_double,
        x3: c_double,
        y3: c_double,
    );
    pub fn cairo_arc(
        cr: *mut CairoT,
        xc: c_double,
        yc: c_double,
        radius: c_double,
        angle1: c_double,
        angle2: c_double,
    );
    pub fn cairo_close_path(cr: *mut CairoT);

    pub fn cairo_fill(cr: *mut CairoT);
    pub fn cairo_fill_preserve(cr: *mut CairoT);
    pub fn cairo_stroke(cr: *mut CairoT);
    pub fn cairo_paint(cr: *mut CairoT);
    pub fn cairo_paint_with_alpha(cr: *mut CairoT, alpha: c_double);
    pub fn cairo_rectangle(
        cr: *mut CairoT,
        x: c_double,
        y: c_double,
        width: c_double,
        height: c_double,
    );
    pub fn cairo_clip(cr: *mut CairoT);
    pub fn cairo_select_font_face(
        cr: *mut CairoT,
        family: *const c_char,
        slant: c_int,
        weight: c_int,
    );
    pub fn cairo_set_font_size(cr: *mut CairoT, size: c_double);
    pub fn cairo_show_text(cr: *mut CairoT, utf8: *const c_char);
}

extern "C" {
    pub fn gtk_gesture_drag_new() -> Gpointer;
    pub fn gtk_gesture_click_new() -> Gpointer;
    pub fn gtk_widget_add_controller(widget: *mut GtkWidget, controller: Gpointer);
    pub fn cairo_region_union_rectangle(r: *mut CairoRegionT, rect: *const GdkRectangle) -> c_int;
}

#[link(name = "glib-2.0")]
extern "C" {
    pub fn g_date_time_new_now_local() -> Gpointer;
    pub fn g_date_time_get_month(time: Gpointer) -> c_int;
    pub fn g_date_time_unref(time: Gpointer);
}
extern "C" {
    pub fn gtk_widget_set_opacity(widget: *mut GtkWidget, opacity: c_double);
    pub fn gtk_widget_set_visible(widget: *mut GtkWidget, visible: Gboolean);
    pub fn g_timeout_add(
        ms: u32,
        cb: unsafe extern "C" fn(Gpointer) -> Gboolean,
        data: Gpointer,
    ) -> u32;
}

extern "C" {
    pub fn gtk_layer_set_monitor(window: Gpointer, monitor: Gpointer);
    pub fn gtk_layer_get_monitor(window: Gpointer) -> Gpointer;
    pub fn g_list_model_get_n_items(list: Gpointer) -> u32;
    pub fn gtk_window_destroy(window: Gpointer);
    pub fn gdk_display_get_default() -> Gpointer;
    pub fn g_get_monotonic_time() -> i64;
}
