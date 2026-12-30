# Tidewick

Grow a small town on a river bend into a city of 240 residents. Earn a
city charter by supporting that population with a balanced or profitable
monthly budget. Press Enter after winning to keep building. A negative
treasury at month end ends the run.

## Play

Install the [desktop prerequisites](../../README.md#build-from-source).
From the workspace root:

```sh
cargo run --locked -p tidewick
```

Press Enter or click to start. Try adding a home beside the existing road,
then a shop and factory. Follow the growth limits on the right. Extend the
street east and use the road tool on water to build a bridge.

| Action | Controls |
|---|---|
| Select a tool | Click the sidebar or cycle with W |
| Place | Click the map or use arrows and Space |
| Demolish without refund | Right-click or use Clear |
| Pause or resume | P or Escape. Losing focus pauses play. |
| Toggle normal and 4× speed | S |
| Mute effects | M |
| Start over / quit | R / Q |

## How growth works

Roads must connect to the mint marker at the west gate. Buildings need
an adjacent connected road. A red badge marks a disconnected site.
Diagonal contact does not connect roads or buildings.

| Tool | Price | Effect |
|---|---:|---|
| Road / bridge | 8 / 40 | Connects sites. Costs 1 per month. |
| Homes | 20 | Houses 24 residents. |
| Shops | 32 | Adds 20 jobs and serves 80 residents. |
| Factory | 45 | Adds 40 jobs. |
| Power | 90 | Supplies 12 units. Costs 8 per month. |
| Park | 28 | Adds recreation for 80 residents. Costs 3 per month. |

The lowest of housing, jobs, shop coverage and recreation limits growth.
The town starts with recreation for 80. Each connected home, shop or
factory needs one power unit. A shortage reduces capacity proportionally.
Upkeep still applies to disconnected infrastructure.

Every six seconds at normal speed, the town collects one cash per two
supported residents, pays upkeep, then gains or loses up to 12 residents
toward capacity. Underfunded expansion can bankrupt a growing town.
The map is fixed. Runs stay in memory and restarting clears the town.

## Checks

```sh
cargo test --locked -p tidewick
cargo run --locked -p tidewick --no-default-features -- --smoke
cargo run --locked -p tidewick --no-default-features -- --preview target/tidewick.ppm
```

The smoke check starts a game, extends the road and advances one month.
It also runs a separate scripted town to the charter goal. The preview
writes that town as an RGB image without opening a window.
