# RVK Nuclear: map of the code

One crate, no dependencies, one thread. `web/main.js` is the glue (WebGL2, input, sound buffers); the game calls it through `extern "C"`.
Long lines are normal here. Everything the player reads is Icelandic and lives in `text/` (rules and world in `text/bible.md`); the code asks for it by id.

| file | what |
|---|---|
| `m.rs` | vectors, transforms `T`, random numbers, noise, polygons |
| `mesh.rs` `gfx.rs` `gl.rs` `sh/` | mesh builder and materials (`mat`), renderer, shaders |
| `map.rs` | loads `data/`, the blast (`explode`), crater, rubble, ground surfaces |
| `bld.rs` `fit.rs` | plan of a building, breaking it so that what stands is held up, meshes; furniture and doors |
| `land.rs` | well-known buildings made by hand (`NAMES`), known facades (`DRESS`) |
| `street.rs` `camp.rs` | statues, crossings, cars, plants; settlements, raider bases, cellar workshops. `rampar 0 80` walks up every ramp in camps 0 to 79 and names those that cannot be walked; `rum N DIST` shows the guest bed of camp N |
| `props.rs` `item.rs` `itemmod.rs` `cloth.rs` | models of things, items, weapon parts, clothes and armour |
| `face.rs` `chara.rs` `beast.rs` | faces from sliders, body and poses, animals, monsters and robots |
| `bank.rs` `vault.rs` | the vault under the central bank: lift house, rooms, lift, story flags, where the machines may go (`Nav`); the machines who live there (`Vit`). `?do=salur` starts inside |
| `stad.rs` `data/stadir.txt` | seven places under the ground, drawn as plans in letters (one cell a letter; what each letter is stands in `build`): the bar Núllið, sewer, fights in Laugardalshöll, old prison, hospital cellar, rope tunnel, chapel. `WAYS` are the ways in. Their people, switches and fights are here too. `stadur ID`, `reitur X Z HEADING PITCH` (to a cell), `leid N DIST` (a way in from outside), `tala WHO`, `verur`, `fella` (win the fight), `gildi FLAG`, `nu EFFECTS` |
| `svipur.rs` | small unmarked scenes above ground with a note (`vi_N`); `places` chooses their spots before the streets are furnished. `svipur N DIST` |
| `dreki.rs` | the five reactor-driven scrap tanks (words in `text/drekar.txt`): street network, gun, atomic shells, things run over (`World::press`) and houses shot at (`World::bite`). `dreki allir`, then `dreki naer N 50`, `dreki til N 12`, `dreki hus`, `dreki skot` |
| `lysa.rs` | the irradiated who shine (`Sp::Lysa`, "Geislamaður"): one body from starved to swollen, glow (in `lit.frag`), radiation, burst. They sleep in some `nests`. `spawn lysa N DIST SWOLLEN`, `lysa N POSE DIST SWOLLEN` (indoors), `saera 90` (hurt the nearest), `lysur`, `lysutal` |
| `skuta.rs` | rental scooters along the pavements: charge (batteries with Q, a generator or windmill near by, a nuclear cell), riding, `Player::ride == SKUT`. `skuta BAT` puts one in front (over 1 = nuclear cell), `skutur` lists them, `timi H` lets hours pass, `ferd X Z` is fast travel |
| `phys.rs` | boxes, walking, rays |
| `player.rs` `mob.rs` `combat.rs` `fx.rs` | the player, everyone else, fighting, particles and marks |
| `quest.rs` `craft.rs` `menu.rs` `ui.rs` | quests and talk (in `text/kall.txt`, `kallad_ID`: an urgent person waves and calls, `Game::hail_step`; `visa_ID`, `ordromur_ID`: what a neighbour tells of a person or place within about a kilometre, `Game::point_out`, all of it with `visad`); `Game::goals` finds where the tracked quest leads, drawn in the world by `goal_draw` and told by `mark QUEST`, crafting, Kubbur, everything on screen |
| `intro.rs` `weather.rs` `audio.rs` `save.rs` | title and film, weather, all sound and music, saving |
| `dagbok.rs` `web/dagbok.js` | the play log: lines noted with `gl::note`, sent only if the player has said yes; N writes a comment with a picture and `see()`. Kept by `tools/dagbok_server.sh` on the server, read with `tools/dagbok.py`. `tp x y z heading pitch` goes to a line of it. Off with `?manual`, on with `?dagbok` |
| `tools/song/` `web/music/` | music made ahead of time for recorded instruments (FluidR3 soundfont): `SOFT=.62 play.py mine.json recorded OUT 60 0` is `reid.mp3`; `fight.py 1 OUT` is `bardagi.mp3` (from `OUT_game.wav`, with 0.2 s before and after the lap); `songs.py vals\|natt\|krain\|gata\|bossa OUT` are `vals` (settlements), `nott` (night), `krain` (shops, hotels), `gata` (on foot), `bossa` (vault, offices); `Audio::want` fetches them, `Game::outdoors` and the lines at `here` choose. What the player likes: a clear, warm tune over soft playing, not mood alone.  Needs fluidsynth, numpy, scipy, soundfile, mido |
| `world.rs` `game.rs` | streaming, the frame, test commands (`cmd`) |

- x east, y up, z south, metres; `map::ll(lat, lon)`. The camera looks along +z and x points left. Heading h (0 = north) is yaw = PI − h.
- Use `sst` instead of `smoothstep` in shaders; edges may run backwards.
- A frame has 8 ms. New things are made a little at a time: `World::stream` for the city, `Heads::work` for faces. Check with `bench`.
- `node tools/agent.js serve DIR`, then `node tools/agent.js "go m12; press E"`: the game in words (`text.rs`), for a player without a screen.
- Before a push: `cargo test`, `python3 tools/check_text.py`, `python3 tools/quests.py`, `bash tools/build.sh`.
