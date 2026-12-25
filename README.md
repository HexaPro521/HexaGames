# HexaGames

Six games in one app, for Windows and the browser. No ads, no account, nothing is sent anywhere.

| Game | How to play |
|---|---|
| Chess | Click or drag the pieces. Against the computer on three levels, or for two players on one screen |
| Solitaire | Click a card to send it to a fitting place, or drag it. Space turns the stock; one or three cards at a time |
| Sudoku | Arrow keys and numbers, or the buttons below. N switches to small numbers. Every puzzle has exactly one solution |
| Mines | Click opens, the right button (or F) sets flags. A click on a number with all its flags opens the rest around it |
| 2048 | Arrow keys, WASD or swiping |
| Snake | Arrow keys, WASD or swiping. Space pauses |

Ctrl+Z takes a move back in chess, solitaire, sudoku and 2048. Esc goes to the list, F11 fills the screen.

Games, scores and best times are kept by themselves: on Windows in `%APPDATA%\HexaGames\games.json`, on the website
in the browser. A game of snake is not kept after closing.

## Build and test

    cargo run --release
    cargo test
    ./web/build.sh
