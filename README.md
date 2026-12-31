# RVK Nuclear

A first-person game in the ruins of Reykjavík: wander, scavenge, craft, talk, survive. All text in the game is Icelandic.
**Play it in the browser: https://peachpearorange.github.io/rvk_nuclear2/**

Written in Rust without an engine or any dependency, compiled to WebAssembly, drawn with WebGL2, on one thread.

## Play

W A S D walk, Shift sprint, Space jump or climb, C sneak, E use or talk, Q take all, F torch, left mouse fire or strike, right mouse aim or block,
R reload (hold to put the weapon away), G grenade, V tell a companion to wait or follow, T wait, Tab Kubbur (the menu), M map, J quests,
1–9 favourites (press the number on a thing in Kubbur to choose it), mouse wheel in lists. Sleep in a bed or on a mattress to save.

## Build

    rustup target add wasm32-unknown-unknown
    bash tools/build.sh          # writes ./site
    python3 -m http.server -d site

`cargo test` checks quests, recipes and talk; `python3 tools/check_text.py` and `python3 tools/quests.py` check the texts and that every quest can be finished.
See `CLAUDE.md` for a map of the code and `tools/README.md` for the map data.

## Sources

- Buildings, streets, paths, shops, statues and shoreline: © OpenStreetMap contributors, [ODbL](https://www.openstreetmap.org/copyright). `data/city.bin` is derived from it and under the same licence.
- Heights, storeys and years of houses, lamp posts, hydrants and plot boundaries: Reykjavíkurborg, the public map service behind [Borgarvefsjá](https://borgarvefsja.reykjavik.is).
- Ground heights: [Terrain Tiles](https://registry.opendata.aws/terrain-tiles/), which for Iceland build on ArcticDEM (Polar Geospatial Center, University of Minnesota).
- Average roof colours were read from Esri World Imagery; no pictures are included.
- Fonts: Barlow Condensed, VT323, Caveat, Alfa Slab One (SIL Open Font License 1.1) and Permanent Marker (Apache 2.0); licences beside the files in `web/fonts`.
- Models, textures, music and sounds are all made by the code in `src`.
