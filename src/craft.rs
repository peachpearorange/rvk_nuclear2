//! Taking things apart, putting them together, cooking, brewing, weapon upgrades, robots and trade.
use crate::{audio::Snd, beast::{self, Sp}, game::*, item::*, itemmod, m::*, mob::*, player::*};
/// bench: 0 workbench 1 robot bench 2 armour stand 3 chemistry 4 fire
pub struct Rec { pub out: u16, pub n: u32, pub bench: u8, pub perk: &'static str, pub lv: u8, pub need: Vec<(u16, u32)> }
const RECS: &str = "
0|jarnror|1||stal:3
0|hnuajarn|1||stal:2 ledur:1
0|bukhnifur|1||stal:2 vidur:1
0|brauds|1||stal:2 tau:1
0|sleggja|1|brynsmidur:1|stal:6 vidur:2
0|oxi|1||stal:3 vidur:2 lim:1
0|flensari|1|brynsmidur:1|stal:4 vidur:2 ledur:1
0|heimabyssa|1||jarnror:1 vidur:1 gormur:1 skrufur:2
0|naglabyssa|1||stal:3 gormur:2 plast:2 rafras:1
0|tvihleypa|1|byssusmidur:1|jarnror:2 vidur:2 gormur:2 skrufur:3
0|kindabyssa|1|byssusmidur:1|jarnror:1 vidur:3 gormur:1 skrufur:3 stal:2
0|pumpa|1|byssusmidur:2|jarnror:2 vidur:2 gormur:3 skrufur:4 stal:3
0|hridskota|1|byssusmidur:2|stal:8 gormur:4 skrufur:6 plast:3
0|arasarriffill|1|byssusmidur:3|stal:9 al:4 gormur:4 skrufur:6 plast:4
0|skutulbyssa|1|byssusmidur:2|stal:7 gormur:4 gummi:3 vidur:2
0|rakettuvarpa|1|byssusmidur:4|stal:10 al:5 rafras:3 skrufur:8
0|leysibyssa|1|leysismidur:1|rafras:5 kristall:2 leidsla:4 plast:3 rafhlada:1
0|leysiriffill|1|leysismidur:2|rafras:8 kristall:4 leidsla:6 al:4 rafhlada:2
0|glerskeri|1|leysismidur:2|rafras:6 kristall:3 leidsla:4 stal:4
0|sk9|12||pudur:2 bly:1 stal:1
0|sk44|6||pudur:2 bly:2 stal:1
0|hagl|6||pudur:2 bly:1 pappir:2
0|sk308|5|byssusmidur:1|pudur:3 bly:1 stal:1
0|sk556|15|byssusmidur:2|pudur:3 bly:2 stal:1
0|naglar|20||stal:1
0|sella|10|leysismidur:1|rafhlada:1 leidsla:1 kopar:1
0|skutull|3||stal:2
0|handsprengja|1|sprengjugerd:1|stal:2 pudur:3 gormur:1
0|rorasprengja|1|sprengjugerd:1|jarnror:1 pudur:2 leidsla:1
0|bensinsprengja|1||glerflaska:1 oliubrusi:1 tau:1
0|gjoskusprengja|1|sprengjugerd:2|al:2 rafras:2 rafhlada:1
0|flugeldur|1|sprengjugerd:2|al:2 pudur:4 plast:1
0|harnal|4||stal:1
0|spelka|1||vidur:1 tau:1
0|klyfjataska|1||ledur:3 tau:3 stal:1
0|vetlingar|1||tau:2
2|ledurbrynja|1||ledur:5 tau:2 skrufur:2
2|dekkjabrynja|1||gummi:5 leidsla:2 tau:2
2|jarnbrynja|1|brynsmidur:2|stal:9 ledur:3 skrufur:5
2|skotvesti|1|brynsmidur:3|al:4 keramik:6 tau:5
2|geislagalli|1|brynsmidur:2|bly:6 gummi:4 plast:4 gler:1
2|vinnuhjalmur|1||plast:3
2|stalhjalmur|1|brynsmidur:1|stal:3 ledur:1
2|sudugrima|1||stal:2 gler:1
2|gasgrima|1|brynsmidur:1|gummi:2 gler:1 plast:1
2|vikingahjalmur|1|brynsmidur:1|stal:3 bein:2
2|pottlok|1||pottur:1 tau:1
2|burdaras|1|brynsmidur:4|stal:20 al:10 rafras:10 skrufur:14 olia:4 kjarnasella:1
2|sjukrabrynja|1|brynsmidur:4|stal:14 al:14 rafras:12 skrufur:12 olia:4 kjarnasella:1
3|sprauta|1|efnafraedi:1|gler:1 syklalyf:1 brennivin:1
3|jodtoflur|2||sapa:1 syra:1
3|geislaskol|1|efnafraedi:1|vatn:1 jodtoflur:2 plast:1
3|syklalyf|1|efnafraedi:1|rugbraud:1 syra:1 vatn:1
3|sarabindi|2||tau:2 brennivin:1
3|plastur|2||lim:1 tau:1
3|spitt|2|efnafraedi:1|syra:1 kaffi:1 aburdur:1
3|kokain|1|efnafraedi:2|syra:2 brennivin:1 aburdur:2
3|morfin|1|efnafraedi:2|syra:1 brennivin:1 svefntoflur:1
3|bruggid|2||rofa:2 vatn:1
3|pudur|3||aburdur:1 syra:1
3|olia|1||minkakjot_hratt:1
3|lim|1||bein:2 vatn:1
4|kindakjot|1||kindakjot_hratt:1
4|mavakjot|1||mavakjot_hratt:1
4|krabbakjot|1||krabbakjot_hratt:1
4|minkakjot|1||minkakjot_hratt:1
4|plokkfiskur|2||fiskur_hrar:1 kartafla:1
4|kjotsupa|2||kindakjot_hratt:1 kartafla:1 rofa:1 vatn:1
4|vatn|1||skitugt_vatn:1
4|dosavatn2|1||dosavatn:1
4|flatkaka|3|kokkur:1|rofa:1 vatn:1
4|kleina|4|kokkur:1|egg:1 kartafla:1 olia:1
4|kaffi|1||vatn:1 bokin:1
";
pub fn recipes() -> &'static Vec<Rec> { static mut R: Option<Vec<Rec>> = None; unsafe { if R.is_none() { R = Some(RECS.lines().filter(|l| l.len() > 3).map(|l| { let a: Vec<&'static str> = l.split('|').collect(); let (perk, lv) = a[3].split_once(':').unwrap_or(("", "0")); let need = a[4].split_whitespace().map(|x| { let (i, n) = x.split_once(':').unwrap(); (id(i), n.parse().unwrap()) }).collect(); Rec { out: id(a[1]), n: a[2].parse().unwrap(), bench: a[0].parse().unwrap(), perk, lv: lv.parse().unwrap(), need } }).collect()) } R.as_ref().unwrap() } }
/// upgrades: flag, name key, perk level, what it takes
pub const MODS: [(u8, &str, u8, &str); 5] = [(itemmod::SCOPE, "sjonauki", 3, "gler:2 al:2 skrufur:2"), (itemmod::BARREL, "hlaup", 3, "stal:4 skrufur:2 olia:1"), (itemmod::STOCK, "skefti", 1, "vidur:3 gummi:1 skrufur:2"), (itemmod::MAG, "magasin", 2, "stal:3 gormur:2"), (itemmod::SILENCER, "hljoddeyfir", 2, "stal:2 gummi:2 olia:1")];
pub fn needs(s: &str) -> Vec<(u16, u32)> { s.split_whitespace().map(|x| { let (i, n) = x.split_once(':').unwrap(); (id(i), n.parse().unwrap()) }).collect() }
/// chassis for the robot bench: species, perk level, parts
pub const BOTS: [(Sp, u8, &str); 5] = [(Sp::Bakfaer, 1, "stal:8 gummi:4 rafras:3 leidsla:3 rafhlada:1"), (Sp::Snot, 1, "al:6 plast:5 rafras:4 gormur:4 rafhlada:1"), (Sp::Bara, 2, "stal:9 kopar:4 rafras:4 straujarn:1 rafhlada:2"), (Sp::Umsjon, 2, "stal:8 plast:4 rafras:6 kristall:2 rafhlada:2"), (Sp::Gleraugu, 3, "al:9 stal:8 rafras:8 kristall:4 kjarnasella:1")];
pub const PLATES: [(&str, &str, &str); 4] = [("brynjustandur", "vorn", "stal:8 skrufur:6"), ("verkfaeri", "skadi", "stal:4 gormur:3 rafras:2"), ("lif", "lif", "al:6 olia:2 skrufur:4"), ("hlaup", "hradi", "gummi:3 olia:2 gormur:3")];
impl Game {
    /// a component can come loose or still sit in junk the player carries
    pub fn have(&self, i: u16) -> u32 { self.p.count(i) + if it(i).cat == Cat::Efni { self.p.inv.iter().filter(|s| it(s.i).cat == Cat::Drasl).map(|s| it(s.i).parts.iter().filter(|p| p.0 == i).map(|p| p.1 as u32 * s.n).sum::<u32>()).sum() } else { 0 } }
    pub fn can(&self, need: &[(u16, u32)]) -> bool { need.iter().all(|(i, n)| self.have(*i) >= *n) }
    pub fn spend(&mut self, need: &[(u16, u32)]) { for (i, n) in need { while self.p.count(*i) < *n { let Some(s) = self.p.inv.iter().find(|s| it(s.i).cat == Cat::Drasl && it(s.i).parts.iter().any(|p| p.0 == *i)).copied() else { break }; self.scrap(s, false) } self.p.take(*i, *n); } }
    pub fn scrap(&mut self, s: Slot, loud: bool) { let t = it(s.i); if t.parts.is_empty() { return } if s.k != 0 || t.cat == Cat::Vopn { if let Some(x) = self.p.inv.iter().position(|q| q.i == s.i && q.k == s.k) { self.p.inv[x].n -= 1; self.p.clean() } } else if !self.p.take(s.i, 1) { return } let ex = self.p.pk("hirdusemi"); for (i, n) in &t.parts { let mut n = *n as u32; if matches!(it(*i).id, "skrufur" | "rafras" | "kristall" | "gormur") { n += ex as u32 } self.p.give(*i, n); if loud { self.note(*i, n as i32) } } if loud { self.snd(Snd::Clang, None, 0.4, 1.3) } }
    pub fn craft(&mut self, k: usize) { let r = &recipes()[k]; if !self.can(&r.need) || self.p.pk(r.perk) < r.lv as f32 && r.lv > 0 { self.snd(Snd::Dry, None, 0.5, 1.); return } self.spend(&r.need); let n = r.n + if it(r.out).cat == Cat::Skot { self.p.pk("radagodur") as u32 * r.n / 4 } else if r.bench == 4 { (self.p.pk("kokkur") > 1.) as u32 } else { 0 }; self.p.give(r.out, n); self.note(r.out, n as i32); self.gain(2 + r.need.len() as i32); self.snd(match r.bench { 4 => Snd::Drink, 3 => Snd::Splash, _ => Snd::Clang }, None, 0.6, 1.) }
    pub fn upgrade(&mut self, s: Slot, m: usize) { let (f, _, lv, need) = MODS[m]; let need = needs(need); let laser = it(s.i).s("teg") == "leysir"; let have = self.p.pk(if laser { "leysismidur" } else { "byssusmidur" }); if have < if laser { lv.min(2) } else { lv } as f32 && s.k & f == 0 { self.snd(Snd::Dry, None, 0.5, 1.); return } if s.k & f != 0 { self.modset(s, s.k & !f); for (i, n) in needs(MODS[m].3) { self.p.give(i, n / 2) } } else { if !self.can(&need) { self.snd(Snd::Dry, None, 0.5, 1.); return } self.spend(&need); self.modset(s, s.k | f); self.gain(6) } self.snd(Snd::Clang, None, 0.6, 1.1) }
    fn modset(&mut self, s: Slot, k: u8) { self.p.sync(); if let Some(x) = self.p.inv.iter_mut().find(|q| q.i == s.i && q.k == s.k) { x.k = k; let x = *x; if self.p.wep.is_some_and(|w| w.i == s.i && w.k == s.k) { self.p.wep = Some(x) } } }
    pub fn robot(&mut self, k: usize, plate: usize) { let (sp, lv, need) = BOTS[k]; let mut need = needs(need); need.extend(needs(PLATES[plate].2)); if self.p.pk("velasmidur") < lv as f32 || !self.can(&need) { self.snd(Snd::Dry, None, 0.5, 1.); return } self.spend(&need); for m in &mut self.mobs { if m.fol && beast::def(m.k).robot { m.fol = false; m.st = St::Idle } } let nid = self.newid(); let p = self.p.pos + T::yaw(self.p.yaw).z * 1.6; let mut m = Mob::new(nid, sp, Fac::You, p, self.p.yaw + PI, nid * 31); m.fol = true; m.st = St::Follow; let pk = 1. + 0.2 * self.p.pk("velasmidur"); m.mhp *= 1.6 * pk; match plate { 0 => m.arm += 22., 2 => m.mhp *= 1.6, _ => {} } m.hp = m.mhp; m.tint = [[1.25, 1.1, 0.7], [1.3, 0.8, 0.7], [0.8, 1.2, 0.8], [0.8, 0.95, 1.3]][plate]; m.src = 1 << 58 | nid as u64; self.mobs.push(m); self.gain(40); self.snd(Snd::Robot, None, 0.8, 1.); self.voice(22) }
    // ---- trade
    pub fn shop_open(&mut self, who: &'static str) { let l = match who { "solla" => "stal vidur skrufur gormur leidsla rafhlada limband hamar tong sk9 naglar vatn plokkfiskur klyfjataska harnal kveikjari", "vignir" => "hass spitt kokain svefntoflur morfin brennivin sapa bjor", "magga" | "asta" => "lopapeysa ulpa jakkafot kjoll sundskyla derhufa hardfiskur kleina spilastokkur skautar regnkapa tau", "jorunn" => "hnakkur kindakjot reidhjalmur reidbuxur skyr klyfjataska kindabyssa sk308 burdarrod", "steina" | "adda" | "irma" => "sprauta plastur sarabindi spelka jodtoflur geislaskol syklalyf morfin", "gunni" | "fjola" => "hridskota pumpa sk556 hagl skotvesti sella leysibyssa handsprengja kjarnasella", "birta" | "nanna" | "joi" | "toti" => "fiskur_hrar plokkfiskur hardfiskur sjohattur sjogalli skutulbyssa skutull flensari vatn", "runa" => "lopapeysa tau ledur ledurbrynja kjotsupa kindakjot kartafla vetlingar", "raggi" | "bjarni" => "egg kleina kartafla rofa kjotsupa lopahufa", "guðny" | "gudny" | "kristin" => "rafras utvarp disklingur kaffi leidsla sella rafhlada", "solvi" => "hagl sk9 sk44 bruggid kindakjot minkakjot sleggja oxi", _ => "vatn flatkaka hardfiskur bjor sk9 hagl naglar plastur harnal skrufur kaffi" }; let r = Rng::new(hash(self.day as u32 * 77 + who.len() as u32 * 31 + who.bytes().map(|b| b as u32).sum::<u32>())); let key = who; if !self.shops.contains_key(key) || self.shops[key].0 != self.day as i32 { let v: Vec<(u16, u32)> = l.split_whitespace().filter(|_| r.p(0.86)).map(|i| { let i = id(i); let t = it(i); (i, match t.cat { Cat::Skot => 10 + r.n(30) as u32, Cat::Efni => 3 + r.n(8) as u32, Cat::Vopn | Cat::Fot => 1, _ => 1 + r.n(4) as u32 }) }).collect(); self.shops.insert(key, (self.day as i32, v, 250 + r.n(400) as u32)); } self.talk_end(); self.shop = Some(who); self.kub_open(crate::menu::Pg::Shop) }
    pub fn buyp(&self, i: u16) -> u32 { let k = 1.7 - 0.13 * self.p.pk("malglatt") - if self.p.tired > 75. { -0.1 } else { 0. }; ((it(i).price as f32 * k).round() as u32).max(1) } pub fn sellp(&self, i: u16) -> u32 { (it(i).price as f32 * (0.38 + 0.08 * self.p.pk("malglatt"))).round() as u32 }
    pub fn buy(&mut self, k: usize) { let Some(w) = self.shop else { return }; let Some(&(i, n)) = self.shops[w].1.get(k) else { return }; let p = self.buyp(i); if n == 0 || self.p.count(id("timi")) < p { self.snd(Snd::Dry, None, 0.5, 1.); return } self.p.take(id("timi"), p); self.p.give(i, 1); let s = self.shops.get_mut(w).unwrap(); s.1[k].1 -= 1; s.2 += p; s.1.retain(|x| x.1 > 0); self.snd(Snd::Coins, None, 0.5, 1.) }
    pub fn sell(&mut self, s: Slot) { let Some(w) = self.shop else { return }; let p = self.sellp(s.i); let sh = self.shops.get_mut(w).unwrap(); if p == 0 || sh.2 < p || it(s.i).has("verk") || it(s.i).id == "timi" { self.snd(Snd::Dry, None, 0.5, 1.); return } sh.2 -= p; if let Some(x) = sh.1.iter_mut().find(|x| x.0 == s.i) { x.1 += 1 } else { sh.1.push((s.i, 1)) } if let Some(x) = self.p.inv.iter_mut().find(|q| q.i == s.i && q.k == s.k) { x.n -= 1 } self.p.clean(); self.p.give(id("timi"), p); self.snd(Snd::Coins, None, 0.5, 1.) }
}
#[cfg(test)] mod tests { use super::*; #[test] fn recipes_name_real_things() { for l in RECS.lines().filter(|l| l.len() > 3) { let a: Vec<&str> = l.split('|').collect(); assert!(db().ix.contains_key(a[1]), "{}", a[1]); for x in a[4].split_whitespace() { assert!(db().ix.contains_key(x.split_once(':').unwrap().0), "{x}") } if let Some((p, _)) = a[3].split_once(':') { assert!(perks().iter().any(|q| q.id == p), "{p}") } } for m in MODS { for x in m.3.split_whitespace() { assert!(db().ix.contains_key(x.split_once(':').unwrap().0)) } } for b in BOTS { for x in b.2.split_whitespace() { assert!(db().ix.contains_key(x.split_once(':').unwrap().0)) } } } }
