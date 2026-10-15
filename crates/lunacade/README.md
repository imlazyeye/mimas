# lunacade

lunacade is a fantasy console for [mimas](https://mim.as): a small imaginary machine with a 256 by 144 screen, 16 colors, a d-pad, four buttons, Start and a mouse. Its games are mimas programs called carts. This crate plays a cart in a window, or on a web page when it's built for wasm.

The [lunacade chapter](https://mim.as/introduction/lunacade.html) of the book covers carts and the API they call, and the example carts can be played and edited in the browser at [mim.as/lunacade](https://mim.as/lunacade/). Like the rest of mimas, lunacade is young and has rough edges.

## Playing a cart

A cart is a folder with one script, the modules it uses and an optional `sprites.txt`.

```sh
cargo install lunacade
lunacade path/to/cart
```

From a checkout of the repository, `cargo run --example swarm` plays one of the example carts, and `web/demo.sh examples/swarm` serves it as a web page.

## Embedding

`play` opens a window for a cart. A host with its own front end loads a `Machine` and drives it through a `Player`, which takes the keys, the mouse and the time that has passed:

```rust
use lunacade::{Cart, FRAME, Machine, Player};

let cart = Cart::from_dir("path/to/cart".as_ref()).unwrap();
let mut player = Player::new(Machine::load(&cart, 0).unwrap());
player.key("KeyZ", true);
player.advance(FRAME);
let screen = player.machine.screen();
```
