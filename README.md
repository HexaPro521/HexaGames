# HexaGames

Sixteen games in one app, for Windows and the browser. No ads, no account, nothing is sent anywhere.

| Game | How to play |
|---|---|
| Chess | Click or drag the pieces. Against the computer on three levels, or for two players on one screen |
| Solitaire | Click a card to send it to a fitting place, or drag it. Space turns the stock; one or three cards at a time |
| Mahjong | Take away two equal tiles that are open to the left or right and have nothing on them. Three piles, every game can be won; Hint and Shuffle help |
| Sudoku | Arrow keys and numbers, or the buttons below. N switches to small numbers. Every puzzle has exactly one solution |
| Guess the word | Five letters, six tries. A new word every day, the same for everybody, and as many others as you like |
| Picture puzzle | The numbers are the runs of filled squares in each line. Click or draw to fill, the right button (or X) sets crosses. Three sizes, never a need to guess |
| Mines | Click opens, the right button (or F) sets flags. A click on a number with all its flags opens the rest around it |
| Colour tubes | Click a tube, then the one to pour into. Water goes onto its own colour or into an empty tube. Three sizes, every game can be solved |
| Sliding tiles | Click a tile in line with the hole, use the arrow keys or swipe. Three sizes |
| Lamps | A click switches a lamp and its neighbours. Switch all off. Three sizes, with hints |
| 2048 | Arrow keys, WASD or swiping |
| Rolling rock | In 3D: roll over the hills, faster down and slower up, and knock down trees, stones, fences and more. Energy is the size of the rock: it has no limit, but always wears off. Large rocks break huts, towers, pyramids and castles; go around what has a red sign. Things break into pieces that stay and can be pushed. The way leads through six biomes: meadow, autumn forest, desert, snow, jungle and volcano. Hold the arrow keys or A and D to steer, Space jumps, P pauses. On a phone: hold a finger where the rock should go, flick up to jump |
| Drift race | In 3D, against up to 128 bots, over 1 to 20 laps. 24 tracks in twelve biomes, from 1 to 7 km long, all open from the start, with ramps to jump from. Make your own maps: drag the points of the road, choose a biome, hills, width and a size up to 2.4 km, and set ramps and boost strips. Six cups of four races each, a list of results after every race, and a ghost that shows your best run. Four kinds of cars in eight colours. Your car gets a little faster each second and slows down in curves. Hold the drift in a curve, which costs less speed, and let go for a boost. You can steer in the air. Hard hits turn cars, throw them over, and leave dents and sparks. Shove others aside when you are faster, or throw them over with a boost. Settings: easy, medium or hard bots, laps, number of bots, drift, boosts and crashes on or off, rain or snow, the tracks backwards, and obstacles such as cones, barrels and boulders. Arrow keys or WASD drive, Space drifts, P pauses. On a phone: buttons on the screen, several at once. Best times and own maps are kept. In the map builder the road goes up and down, ramps come in five sizes, and boosters in three kinds (strip, gate and jump pad) with five speeds, as many as you like. Bots are easy, medium, hard, extreme or insane. *One crash and out*: who crashes is out, and the last one on the road wins. *Slide, no flips*: crashed cars spin and slide instead of turning over, and take every car they hit with them. On a phone, steer with arrows or by turning the phone, with the gas always on or on a button. |
| Snake | Arrow keys, WASD or swiping. Space pauses |
| Blocks | Arrow keys move and turn, Space drops, P pauses. On a phone: wipe to move, tap to turn, flick down to drop |
| Four in a row | Click a column, or use the arrow keys. Against the computer on three levels, or for two players |

Ctrl+Z takes a move back in chess, solitaire, mahjong, sudoku, picture puzzles, 2048 and four in a row. Esc goes to the list, F11 fills the screen.

Sudoku and picture puzzles have a **puzzle of the day** under New game, the same for everybody. Like the word of the day, it
counts how many days in a row you solved.

Sounds can be turned off in the menu.

Games, scores and best times are kept by themselves: on Windows in `%APPDATA%\HexaGames\games.json`, on the website
in the browser. Games of snake, the rolling rock and the race are not kept after closing.

## Build and test

    cargo run --release
    cargo test
    ./web/build.sh

## Licence

HexaGames is free and open source under the [BSD Zero Clause License](LICENSE): use it, change it, share it or sell it, for any
purpose. Naming the author is welcome, but not needed. Libraries and fonts by other people keep their own licences, which are
in [THIRD-PARTY.txt](THIRD-PARTY.txt); pass that file on with the app.
