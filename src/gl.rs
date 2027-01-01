//! The bridge to the browser. Everything the game asks of JavaScript is declared here (see web/main.js).
#![allow(clippy::too_many_arguments)]
macro_rules! js { ($(fn $n:ident($($a:ident: $t:ty),*) $(-> $r:ty)?;)*) => {
    #[cfg(target_arch = "wasm32")] #[link(wasm_import_module = "env")] unsafe extern "C" { $(pub fn $n($($a: $t),*) $(-> $r)?;)* }
    #[cfg(not(target_arch = "wasm32"))] pub mod stub { $(#[allow(unused)] pub unsafe fn $n($($a: $t),*) $(-> $r)? { $( <$r>::default() )? })* }
    #[cfg(not(target_arch = "wasm32"))] pub use stub::*;
} }
js! {
    fn js_log(p: *const u8, n: usize); fn js_now() -> f64; fn js_wall() -> f64;
    fn js_store(k: *const u8, kn: usize, p: *const u8, n: usize); fn js_load(k: *const u8, kn: usize, p: *mut u8, cap: usize) -> i32;
    fn js_ui(what: i32, a: i32); fn js_note(p: *const u8, n: usize) -> i32;
    fn js_glyph(font: i32, ch: u32, px: i32, out: *mut u8, met: *mut f32) -> i32;
    fn g_prog(v: *const u8, vn: usize, f: *const u8, fn_: usize) -> i32; fn g_ready(p: i32) -> i32; fn g_use(p: i32); fn g_uloc(p: i32, n: *const u8, l: usize) -> i32;
    fn g_u1i(l: i32, v: i32); fn g_u1f(l: i32, v: f32); fn g_u4f(l: i32, a: f32, b: f32, c: f32, d: f32); fn g_u4fv(l: i32, p: *const f32, n: usize); fn g_um4(l: i32, p: *const f32);
    fn g_buf() -> i32; fn g_buf_data(t: i32, b: i32, p: *const u8, n: usize, dynamic: i32); fn g_buf_sub(t: i32, b: i32, off: usize, p: *const u8, n: usize); fn g_buf_del(b: i32);
    fn g_vao() -> i32; fn g_vao_bind(v: i32); fn g_vao_del(v: i32); fn g_attr(i: i32, n: i32, ty: i32, norm: i32, stride: i32, off: i32, div: i32); fn g_attr_off(i: i32); fn g_attr4(i: i32, a: f32, b: f32, c: f32, d: f32); fn g_buf_bind(t: i32, b: i32);
    fn g_tex() -> i32; fn g_tex_del(t: i32); fn g_tex_bind(unit: i32, target: i32, t: i32); fn g_tex_store(target: i32, levels: i32, fmt: i32, w: i32, h: i32, d: i32); fn g_tex_sub(target: i32, lvl: i32, x: i32, y: i32, z: i32, w: i32, h: i32, fmt: i32, ty: i32, p: *const u8, n: usize); fn g_tex_par(target: i32, k: i32, v: i32); fn g_mip(target: i32);
    fn g_fbo() -> i32; fn g_fbo_bind(target: i32, f: i32); fn g_fbo_tex(att: i32, target: i32, t: i32, lvl: i32); fn g_fbo_layer(att: i32, t: i32, lvl: i32, layer: i32); fn g_rbo(samples: i32, fmt: i32, w: i32, h: i32) -> i32; fn g_rbo_del(r: i32); fn g_fbo_rbo(att: i32, r: i32); fn g_blit(w: i32, h: i32, w2: i32, h2: i32, mask: i32, filter: i32); fn g_drawbufs(n: i32); fn g_fbo_ok() -> i32;
    fn g_draw(mode: i32, n: i32, off: i32); fn g_draw_inst(mode: i32, n: i32, off: i32, c: i32); fn g_draw_arr(mode: i32, first: i32, n: i32);
    fn g_on(c: i32); fn g_off(c: i32); fn g_blend(s: i32, d: i32); fn g_depth(f: i32, w: i32); fn g_cull(m: i32); fn g_view(x: i32, y: i32, w: i32, h: i32); fn g_clear(m: i32, r: f32, g: f32, b: f32, a: f32); fn g_color(m: i32); fn g_poff(a: f32, b: f32); fn g_scis(x: i32, y: i32, w: i32, h: i32);
    fn a_song(id: i32, k: i32, from: f32, len: f32); fn a_buf(id: i32, p: *const f32, n: usize, rate: f32, ch: i32); fn a_play(id: i32, gain: f32, rate: f32, x: f32, y: f32, z: f32, pos: i32, looped: i32, lp: f32, bus: i32) -> i32; fn a_set(v: i32, gain: f32, rate: f32, x: f32, y: f32, z: f32, lp: f32); fn a_stop(v: i32, fade: f32); fn a_ear(x: f32, y: f32, z: f32, fx: f32, fy: f32, fz: f32); fn a_bus(b: i32, gain: f32, lp: f32); fn a_verb(wet: f32);
}
pub fn log(s: &str) { unsafe { js_log(s.as_ptr(), s.len()) } #[cfg(not(target_arch = "wasm32"))] println!("{s}"); }
#[macro_export] macro_rules! log { ($($a:tt)*) => { $crate::gl::log(&format!($($a)*)) } }
/// a line for the play log (web/dagbok.js); it is dropped unless the player has said yes. Tells whether it is kept
pub fn note(s: &str) -> bool { unsafe { js_note(s.as_ptr(), s.len()) != 0 } }
pub fn now() -> f64 { unsafe { js_now() } }
pub fn store(k: &str, v: &str) { unsafe { js_store(k.as_ptr(), k.len(), v.as_ptr(), v.len()) } }
pub fn load(k: &str) -> Option<String> {
    let mut b = vec![0u8; 1 << 20]; let n = unsafe { js_load(k.as_ptr(), k.len(), b.as_mut_ptr(), b.len()) };
    if n <= 0 { None } else { b.truncate(n as usize); String::from_utf8(b).ok() }
}
pub const TEX2D: i32 = 0x0DE1; pub const TEX2DA: i32 = 0x8C1A; pub const LINEAR: i32 = 0x2601; pub const NEAREST: i32 = 0x2600; pub const LINMIP: i32 = 0x2703; pub const REPEAT: i32 = 0x2901; pub const CLAMP: i32 = 0x812F;
pub const RGBA: i32 = 0x1908; pub const RED: i32 = 0x1903; pub const U8: i32 = 0x1401; pub const F32: i32 = 0x1406; pub const RGBA8: i32 = 0x8058; pub const R8: i32 = 0x8229; pub const RGBA16F: i32 = 0x881A; pub const R11G11B10: i32 = 0x8C3A; pub const DEPTH24: i32 = 0x81A6; pub const DEPTH32F: i32 = 0x8CAC; pub const DEPTH16: i32 = 0x81A5; pub const SRGB8A8: i32 = 0x8C43; pub const R32F: i32 = 0x822E;
pub const TRI: i32 = 4; pub const LINES: i32 = 1; pub const DEPTH_TEST: i32 = 0x0B71; pub const BLEND: i32 = 0x0BE2; pub const CULL: i32 = 0x0B44; pub const POFF: i32 = 0x8037; pub const A2C: i32 = 0x809E; pub const SCISSOR: i32 = 0x0C11;
pub const COLOR0: i32 = 0x8CE0; pub const DEPTH_ATT: i32 = 0x8D00; pub const FB: i32 = 0x8D40; pub const FB_READ: i32 = 0x8CA8; pub const FB_DRAW: i32 = 0x8CA9; pub const VBO: i32 = 0x8892; pub const IBO: i32 = 0x8893;
pub const SRC_A: i32 = 0x0302; pub const INV_SRC_A: i32 = 0x0303; pub const ONE: i32 = 1; pub const ZERO: i32 = 0; pub const LESS: i32 = 0x201; pub const LEQUAL: i32 = 0x203; pub const ALWAYS: i32 = 0x207; pub const FRONT: i32 = 0x404; pub const BACK: i32 = 0x405;
