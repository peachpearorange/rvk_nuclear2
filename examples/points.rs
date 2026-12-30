//! Lists points of one kind: cargo run --example points DIR KIND
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let r = |f: &str| std::fs::read(format!("{}/{f}.bin", a[0])).unwrap(); let m = rvk::map::Map::load(&r("city"), &r("ground"), &r("far")); for p in m.pts.iter().filter(|p| p.k.to_string() == a[1]) { println!("{}\t{:.0},{:.0}", p.name, p.p.x, p.p.y) } }
