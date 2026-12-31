# Tools

- `build.sh` builds the game into `./site`.
- `shot.js OUT "commands" …` renders single frames in a headless Chromium with software GL. The commands are those of `Game::cmd` in `src/game.rs`, for example
  `node tools/shot.js a.jpg "hour 12;sky .5;play;at hlemmur 0 0;load"`. `bench` prints the time the game's own code takes per frame (not the graphics card's).
  Useful for looking closer: `dbg 1` shows only the soft shadows in corners, `dbg 2` only the sun's; `flat N` goes to the N-th flattened house; `arm ITEM` hands everyone near a weapon and `mad` sets them on you; `pos` prints where you are, how fast, what you tread on and what music plays; `look HEADING PITCH` turns you; `pan X Z` moves the map in the menu; `grid N` prints ground heights around you every N metres; `who` lists people near and whom they fight; `horse` lists horses; `limb I HP` hurts a limb; `say` makes those near speak; `all` lists everyone, `items` the quest things around and whether there is room to stand by them; `ride SPEED FRAMES` rushes ahead and prints how long frames took; `sounds` makes every sound at once instead of a little per frame.
- `WAV=DIR cargo test --release sounds` writes every sound to DIR.
- `play.js DIR` goes through the start of the game as a player would, with the page's own frame loop, and saves six pictures. Run it after touching `web/main.js`.
- `check_text.py` looks for mistakes in `text/`; `quests.py` walks through every quest and answer and fails if a stage can't be reached.
- `bake.py RAW` makes `data/*.bin`. RAW holds
  - `osm/*.json`: Overpass answers (`out geom`) for buildings, streets, land use, water, shops and statues for the city from Grótta to Breiðholt, with the heath and hills around only as far ground;
  - `lukr/*.json`: the city's survey, fetched with `lukr.py RAW` (houses with floor area, volume and year; plots; lamp posts; hydrants). Without it `bake.py` estimates heights and leaves the rest out;
  - `dem_city.png`, `dem_far.png`: terrarium tiles from `elevation-tiles-prod`, stitched, each with a `.txt` holding zoom, first tile x and y, and the tile counts;
  - `sat.png`: an aerial mosaic with a `.txt` in the same form, used only for average roof colours.
