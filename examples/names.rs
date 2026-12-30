//! Lists named buildings from the unpacked data: cargo run --example names DIR [words…]
use rvk::map::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let r = |f: &str| std::fs::read(format!("{}/{f}.bin", a[0])).unwrap(); let m = Map::load(&r("city"), &r("ground"), &r("far"));
    for (i, b) in m.b.iter().enumerate() { let s = format!("{} {}", b.name, b.adr).to_lowercase(); if b.name.is_empty() && a.len() < 2 || a.len() > 1 && !a[1..].iter().any(|w| s.contains(&w.to_lowercase())) { continue }
        let t = rvk::m::T { o: b.c.y(0.), ..rvk::m::T::yaw(-b.ang) }; let (mut lo, mut hi) = ((1e9f32, 1e9f32), (-1e9f32, -1e9f32)); for p in &b.r { let q = t.ip(p.y(0.)); lo = (lo.0.min(q.x), lo.1.min(q.z)); hi = (hi.0.max(q.x), hi.1.max(q.z)) }
        if std::env::var("POLY").is_ok() { println!("P{i} {}", b.r.iter().map(|p| format!("{:.1},{:.1}", p.x, p.y)).collect::<Vec<_>>().join(" ")) }
        println!("{i}|{}|{}|{:?}|lev{} h{:.0}|{:.0},{:.0}|{:.0}x{:.0} a{:.0} n{}|y{:.0}|d{:.2}{}|ang{:.2}", b.name, b.adr, b.kind, b.lev, b.h, b.c.x, b.c.y, hi.0 - lo.0, hi.1 - lo.1, b.area, b.r.len(), b.y0, b.dmg, if b.flat { "F" } else { "" }, b.ang) }
}
