#![allow(non_snake_case)]
//! RVK Nuclear. A single-threaded game that runs in a browser; see CLAUDE.md for a map of the code.
#![allow(clippy::too_many_arguments, clippy::needless_range_loop, clippy::type_complexity, clippy::missing_safety_doc, dead_code)]
pub mod m; #[macro_use] pub mod gl; pub mod mesh; pub mod gfx; pub mod map; pub mod phys; pub mod bld; pub mod land; pub mod props; pub mod item; pub mod itemmod; pub mod cloth; pub mod chara; pub mod beast; pub mod vault; pub mod bank; pub mod stad; pub mod svipur; mod dreki; pub mod skuta; mod dagbok; pub mod fit; pub mod street; pub mod face; pub mod weather; pub mod world; pub mod player; pub mod mob; pub mod lysa; pub mod fx; pub mod combat; pub mod audio; pub mod quest; pub mod camp; pub mod craft; pub mod menu; pub mod ui; pub mod intro; pub mod save; pub mod text; pub mod game;
use game::Game;
static mut G: Option<Box<Game>> = None; static mut DATA: [Vec<u8>; 3] = [vec![], vec![], vec![]]; static mut KEYB: [u8; 64] = [0; 64];
fn g() -> Option<&'static mut Game> { unsafe { G.as_deref_mut() } }
#[unsafe(no_mangle)] pub extern "C" fn alloc(n: usize) -> *mut u8 { let mut v = Vec::<u8>::with_capacity(n); let p = v.as_mut_ptr(); std::mem::forget(v); p }
#[unsafe(no_mangle)] pub unsafe extern "C" fn data(i: usize, p: *mut u8, n: usize) { DATA[i] = Vec::from_raw_parts(p, n, n) }
#[unsafe(no_mangle)] pub unsafe extern "C" fn init(w: i32, h: i32, q: i32) { std::panic::set_hook(Box::new(|i| { log!("PANIC {i}"); gl::note(&format!("PANIC {i}")); })); let d = std::mem::take(&mut DATA); G = Some(Box::new(Game::new(&d[0], &d[1], &d[2], w, h, q))) }
#[unsafe(no_mangle)] pub extern "C" fn frame(dt: f32, w: i32, h: i32) { if let Some(g) = g() { g.frame(dt, w, h) } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn cmd(p: *mut u8, n: usize) { let s = String::from_utf8_lossy(&Vec::from_raw_parts(p, n, n)).to_string(); if let Some(g) = g() { for c in s.split(';') { g.cmd(c.trim()) } } }
#[unsafe(no_mangle)] pub unsafe extern "C" fn scratch() -> *mut u8 { KEYB.as_mut_ptr() }
#[unsafe(no_mangle)] pub unsafe extern "C" fn key(n: usize, down: i32) { let s = String::from_utf8_lossy(&KEYB[..n.min(64)]).to_string(); if let Some(g) = g() { g.key(&s, down != 0) } }
#[unsafe(no_mangle)] pub extern "C" fn mouse(b: i32, down: i32) { if let Some(g) = g() { g.mouse(b, down != 0) } }
#[unsafe(no_mangle)] pub extern "C" fn motion(x: f32, y: f32) { if let Some(g) = g() { g.motion(x, y) } }
#[unsafe(no_mangle)] pub extern "C" fn wheel(d: f32) { if let Some(g) = g() { g.wheel(d) } }
#[unsafe(no_mangle)] pub extern "C" fn blur() { if let Some(g) = g() { g.keys.clear() } }
#[unsafe(no_mangle)] pub extern "C" fn locked(v: i32) { if let Some(g) = g() { g.lock(v != 0) } }
