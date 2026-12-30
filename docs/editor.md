# Visual scene editor

[Launch](#launch) · [Properties](#entity-properties) · [Assets](#assets) ·
[Reload](#automatic-reload) · [UI](#visual-ui-authoring) · [Widget events](#typed-widget-payloads) ·
[Scripts](#visual-scripting) · [World](#procedural-world-graph) ·
[Timeline](#cinematic-timeline) · [Play](#play-in-editor) · [Controls](#runtime-rebinding)

See the [feature guide](features.md) to use authored content in a game or
select runtime features independently of the editor.

The editor uses [scalable text](../crates/vonk-text/README.md#scalable-fonts)
for the 32 px Vonk header and 24 px scene title. Both labels use bundled
Abel Regular and stay cached across redraws. Compact controls use bitmap text.

## Visual UI authoring

Open **UI** in the scene footer. Try the [sample menu](../crates/vonk-core/examples/editor/ui.json)
with the first command, or export the design panel with the second:

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/ui.json
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/ui.json target/ui.ppm --ui
```

1. Choose Label, Button, Slider or Text, then click the 560 × 480 canvas.
   Click to select the topmost widget. Tab and Shift+Tab cycle through
   overlapping widgets in placement order.
2. Drag in Free mode. Releasing commits one move. Escape cancels a draft
   or exits the panel. Losing focus also cancels a drag or caption draft.
3. Click the caption to append text or use Backspace. Enter applies it.
   Use the left and right halves of the size and slider controls to decrease
   or increase values. Delete removes the selection.
4. Row divides the width equally and Column divides the height equally,
   with eight-pixel gaps. Switching back to Free restores saved positions.
5. Q undoes, W redoes, S saves the scene and L reloads. Exit with Escape
   and choose Play to see the overlay on the scene.

The optional root `ui` component stores up to eight widgets with single-line
captions of up to 32 characters. Slider values range from 0 to 100. The
inspector edits the initial values.

### Gameplay callbacks

Open [the lift scene](../crates/vonk-core/examples/editor/scripted.json).
In **UI**, place a button and click **Root event** until it shows **Run**.
Place a second button and choose **Reset**. Save, leave the panel and start
Play. Releasing inside the first button raises the lift; the second resets it.
The selector cycles through events on the root script and Off. A missing
event appears in gold and has no script effect. Labels are static. Existing
scenes omit the optional `event` string and keep their passive controls.

Bound sliders trigger on value changes. Bound text fields accept typing
after a click and submit on Enter. Play captures each slider percentage or
submitted string immediately, so later edits cannot change queued values.
Buttons send `Trigger`. Events share the 64-entry
input queue with gameplay taps and run in arrival order before `Tick` at
the next 100 ms update. Pause and focus loss cancel capture and pending
commands. Script failure discards the attempted world update and pauses
Play. Stopping discards runtime edits.

### Typed widget payloads

In the root graph, connect the event to **Slider** to copy the incoming
percentage (0–100) into an integer register. Connect that node to **Write**
to drive a coordinate. For a text submission, connect **Text EQ** to a
**Branch**. Click the lower half of Text EQ to edit the comparison string.
Enter applies the edit and Escape cancels it. Matching is case-sensitive
and compares the full string, including whitespace and Unicode. Use
**Variable** to cycle compatible output registers.

`script::dispatch_with_payload` accepts `&Payload::Slider(75)` or
`&Payload::Text("Launch".into())`. The JSON equivalents are `{"Slider":75}`
and `{"Text":"Launch"}`. Text is limited to 32 Unicode scalar values with
no control characters. Values are scoped to one invocation. Graphs store
the operations, comparison literals and register results. Saving a scene
does not save the queue or user submissions.

Existing graphs can ignore payloads. **Run Event**, keyboard events and
`script::dispatch` supply `Trigger`. Reaching a typed node with the wrong
payload fails the invocation. In Play this rolls back every world change
from the tick, clears pending inputs and pauses. Widget drafts remain visible.

## Automatic reload

In the desktop scene view the editor checks the scene and referenced local
models every 100 ms. After 150 ms without an observed change it imports the
candidate scene and models together and renders a GPU preview before swapping
them in. Watching pauses during play, drags and panel editing. Open or reload
to discover unrelated additions to the asset browser.

If a model or scene is invalid or missing, the last valid scene stays visible.
Repair or restore the file to trigger another attempt. The editor also watches
missing models referenced by a proposed scene. A model-only reload preserves
edits and history. External scene changes conflict with unsaved edits; use L
to confirm discarding them. A successful external scene replacement starts
fresh history. Polling reads file contents synchronously, so large projects
can experience frame delays.

## Procedural world graph

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/world.json
```

Click **World** at the bottom of the scene editor. On an existing scene
without a recipe, choose **Create world**. The graph lives on the root
entity. A generated terrain replaces its placeholder box; assigned meshes
and descendants stay in the scene. The terrain follows the root transform
in scene, timeline and play views.

1. Select a node on the left or use Up/Down. Change **Seed** or **Value**
   with the left and right halves of the control. Left/Right also changes
   the selected value. The GPU preview updates after each edit.
2. **Noise** creates four octaves of seeded Perlin noise. **Island** sets
   the radius of a radial falloff. **Mix** blends A toward B by the selected
   percentage. **Terrace** rounds the input to steps per height unit.
3. Use **+ Noise**, **+ Island**, **+ Mix** or **+ Terrace** to append an
   operation and make it the output. Mix starts with the previous output
   and selected node as inputs. Terrace uses the selection. Cycle **Input A**
   or **Input B** among earlier nodes to change links. **Set output** marks
   the selected node with **OUT**. Unused nodes remain editable.
4. **+ Join X** places the selected field after the current output along
   X. **+ Join Z** appends it along Z. Match heights for X joins and widths
   for Z joins. Select the join and adjust **Value** to blend 1–16 grid
   intervals on each side of the shared edge. Input cycling skips links
   that would invalidate the graph. Use **Prev** and **Next** to page
   through eight nodes at a time. Input numbers refer to the whole graph.
5. **Remove last** deletes the final node. Removing the only node detaches
   the graph. Use Q/W for undo/redo, S to save, L to reload and Escape
   to return to the scene. Save a copy of the fixture before experimenting
   if you want to keep its original seed.

The [sample scene](../crates/vonk-core/examples/editor/world.json) stores
the version-one recipe under `world`, using zero-based indices. The panel
displays one-based node numbers. Adding a join or a ninth node upgrades
the recipe to version 2. Save a copy first for older editors. Version 2
supports 64 nodes and up to 4×4 connected 65×65 fields (257×257 samples).
The [archipelago](../crates/vonk-core/examples/editor/archipelago.json)
uses 13 nodes to assemble four fields. The preview fits the longest map
axis to the scene and preserves the aspect ratio. Colors indicate elevation, with the
display height clamped to −0.15 through 1 before scaling. Blue areas are
terrain shading. Use [water simulation](../crates/vonk-core/README.md#water-simulation)
separately for waves.

Export to a new file without opening a desktop window:

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/world.json target/world-preview.ppm --world
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/archipelago.json target/archipelago-preview.ppm --world
```

The export checks JSON round-trip heights, reports how many pixels change
at the next seed and verifies exact restored pixels. A graph whose output
does not depend on noise can legitimately report zero changes.

## Play in editor

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/scripted.json
```

Select **Lift** and click **Play** beside **Timeline**. Play builds an
independent ECS world from the current document, including unsaved edits.
The selected node receives gameplay input. Children follow their parents.

| Default control | During play |
|---|---|
| Left / Right, Up / Down | Move along local X or Z. Hold to repeat. |
| Space / R | Dispatch `Run` / `Reset` once per press if the selected graph handles it. |
| P or Pause / Resume | Freeze or resume the simulation. Losing focus also pauses. |
| Enter or Step | Advance one tick while paused, including queued input. |
| Escape or Stop | Discard the runtime world and return to editing. |

### Runtime rebinding

Open **Controls** in the scene footer or the play sidebar. During play this
pauses the simulation and clears queued input. Select **Primary** or
**Alternate** for movement, Run or Reset. Press a key, secondary mouse
button or controller button, move a stick past halfway, or squeeze a
trigger. Return below one quarter to release. Stick directions act as
separate digital buttons. Holding both bindings activates the action once
and keeps it held until both are released. **Clear** removes the alternate.

If another action uses the control, release and repeat to confirm a swap.
An empty alternate can take a control only if the other action keeps a
binding. Moving a primary promotes its alternate. Escape or focus loss
cancels capture.
Escape outside capture discards the draft. Left click, P, Enter and Escape
remain available for the editor.

**Defaults** resets the draft. **Save** applies all six actions together.
Press P to resume the same runtime world. The editor stores a versioned
profile beside the scene (`scripted.json` → `scripted.controls.json`).
Version 1 profiles keep their primary bindings and start with empty
alternates. Saving writes version 2. Back up the file before saving if
you also use an older editor.
Scene undo and save do not affect it. If the file changed externally,
reopen Controls before saving. Invalid JSON or duplicate bindings fall
back to defaults until repaired; files over 4 KiB must be fixed on disk.
Controller IDs may change after reconnection. Capture the button again
if the device receives a new ID.

### Simulation ticks

At 10 ticks per second the preview applies input, then invokes each `Tick`
graph in scene order. Up to 64 presses queue between ticks. Pause and resume
clear pending input and fractional time. Script errors discard the failed
tick and pause the preview. Editing, saving and undo shortcuts are inactive
during play. The preview runs scene graphs and movement; it does not launch
a separate game binary or run the cinematic timeline.

To render a six-panel comparison without opening a window, supply a new
output filename and `--play` (requires a graphics adapter):

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/scripted.json target/play-editor.ppm --play
```

Read each row left to right: edit, play, pause, step, resume and stop.
The export checks for a frozen pause, visible movement and exact restoration
of the initial editor frame.

## Cinematic timeline

Open the [solar mobile](../crates/vonk-core/examples/editor/cinematic.json)
and click **Timeline** at the bottom left:

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/cinematic.json
```

Space toggles play and pause. R stops and rewinds. **Loop** wraps playback.
Drag the ruler to scrub, use Left/Right for 50 ms steps or **Next key**
for an exact key time. Gold marks show events, mint diamonds show keys
for the selected channel and the white line shows the playhead.

1. Select a camera channel or use **Prev entity** and **Next entity** to
   choose a transform target. Up/Down cycles channels.
2. Press Enter or **Add key** to capture the displayed value. **Value −**
   and **Value +** insert or adjust a key. **Curve** changes interpolation
   from that key onward. **Delete key** removes the current key.
3. **Toggle mark** adds a named cue or removes the first one at that time.
   The editor displays cues as playback crosses them. Runtime callers use
   the names returned by `Player::advance` to trigger their own actions.
4. Q/W undo and redo. S saves to the open file, L reloads and Escape
   returns to the static scene. Preview leaves the underlying pose intact.

New timelines last four seconds. Edit `duration` (milliseconds) and marker
names in the root `timeline` component for custom timing. The version-one
format uses a single orthographic camera with yaw, pitch, zoom and pan.
Entity tracks refer to zero-based preorder indices. Remap them if you
reorder nodes externally. Translation is local, angles are unwrapped degrees,
and scale and zoom use percentages. Each axis interpolates independently.
Parents compose before children. Missing channels use the scene's authored
values or the default camera.

To render a clean 560×480 PPM sequence at 20 fps, supply a **new**
directory. Exports are limited to 60 seconds. Use `--timeline` with
a new file path instead for one editor screenshot.

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/cinematic.json target/solar-frames --cinematic
```

## Entity properties

In scene mode press Tab or click the selected name in the inspector.
Edit the name, drag a slider or use Left/Right for one-unit changes.
Use Tab and Shift+Tab or Down and Up to traverse controls. Scroll with
the wheel to reach scale. Enter on the name or Apply commits one undoable
change. Escape or Cancel discards the draft. Save the scene with S after
applying. Names accept up to 128 characters; the bitmap preview displays
uppercase glyphs and the scene retains the entered case.

Render the form without a window to a new file:

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/village.json target/properties.ppm --properties
```

## Launch

Run from the workspace root with a native graphics adapter and the
[desktop prerequisites](../README.md#build-from-source):

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- scene.json
```

An absent file starts a copy of the [village](../crates/vonk-core/examples/village.json).
The editor writes only on Save. Pass an existing scene path to edit that file.
A second path exports one PPM preview without opening a window. The output path
must be new.

## Visual scripting

Open the [lift scene](../crates/vonk-core/examples/editor/scripted.json):

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/scripted.json
```

Select **Lift**, then **Edit Graph**. Press Enter to run the selected
event, defaulting to `Run` when an operation is selected. Each run reads
the lift's local Y coordinate into V0. If it is below three the graph adds
one, otherwise it sets V0 to zero. Write applies the result to the lift.
Select the `Reset` event and press Enter to return to zero immediately.
Choose **Back to Scene** to inspect the lift and its passenger.
Undo restores the position and variables together. Save stores the graph,
layout, variables and resulting transform inside the entity's scene entry.
Append `target/graph.ppm --graph` to the launch command to export the panel
to a new file.

### Build a graph

1. Select an entity and open **Edit Graph**. Click **Event**, **Read**,
   **Add** and **Write** in order. New graphs start with two signed integer
   registers (V0 and V1) and one boolean (V2). Read and Write default to Y.
2. Click the mint output on Event, then click Read. Connect Read to Add
   and Add to Write the same way. An empty destination disconnects a link;
   right-click cancels a pending connection. Drag a card to move it.
3. Select a card. **Minus/Plus** or the arrow keys change its literal,
   axis or event name (`Run` and `Reset`). **Variable** or Space cycles
   compatible register slots. Delete removes a node and its incoming links.
4. **Less** stores an integer comparison in V2. **Branch** follows mint
   for true and red for false. Missing links end execution. Use Enter or
   **Run Event** to execute. The graph panel shares Save, Load, Undo and
   Redo with the scene.

### Runtime contract

Enable `scripting`, register `script::Graph` as `script` and `[i32; 3]` as
`position`, and call `script::dispatch(&mut world, entity, "Run")` at a
simulation boundary. The caller chooses when events fire. An absent position
reads as zero and is created on the first successful write. The runtime
validates types, event names and flow links before executing. A missing event,
overflow or execution beyond 256 instructions leaves the entity unchanged.

`Graph::encode` and `Graph::decode` handle standalone version-one JSON up to
256 KiB. A graph supports 256 nodes and 64 variables. The fixed-size editor
offers 16 placement slots and displays the first three variables. Runtime
events may have additional names. Component operations cover local position.

## Mesh gallery

Try the [gallery](../crates/vonk-core/examples/editor/gallery.json) with two
bundled textured meshes:

```sh
cargo run --locked -p vonk-core --no-default-features --features editor --example editor -- crates/vonk-core/examples/editor/gallery.json
```

| Action | Controls |
| --- | --- |
| Select a node | Click visible geometry, click its hierarchy row or use Up and Down |
| Assign a mesh | Click an asset; use the arrows to change pages. Box removes the assignment |
| Orbit / pan | Drag with the right / middle mouse button. R also steps the orbit |
| Zoom in / out | M / P |
| Reset the view | Enter |
| Drag an axis | Select a move, rotation or scale field, then drag a colored square |
| Select a local axis | Click an inspector field or press Space to cycle |
| Change a value | Left and Right or Decrease and Increase |
| Undo / redo | Q / W or the toolbar |
| Save / reload | S / L or the toolbar |
| Quit | Escape or close the window |

Red, green and blue handles control X, Y and Z. Drag along the handle
direction in 24-pixel steps. Release to commit one edit. Handles follow
the parent frame. The camera and selection stay local to the editor.
Nodes without a mesh use boxes. Parent transforms affect descendants.
Gray values are defaults. Editing a field creates its component if absent.
Undo restores the original component, including absence. History retains
128 edits. A new edit clears redo. Reload resets selection and history.
Repeat reload or quit to confirm discarding unsaved edits.

## Assets

Put trusted [static models](3d.md#import-a-lit-model) directly in `assets/`
beside the scene. Open or reload to rescan. The browser lists regular
`.gltf` and `.glb` files by name, five entries per page. Each file must
be self-contained and at most 64 MiB. Decoded images and GPU resources
can require more memory. Names beginning with `@` are reserved for bundled
assets. The editor displays every imported primitive in mesh space.
Keep the assets folder with the JSON file when moving a project.

## Scene format

The [editor state](../crates/vonk-core/examples/editor/state.rs) registers
these optional components with the [prefab registry](../crates/vonk-prefab/README.md).

| Component | JSON value | Default | Step |
| --- | --- | --- | --- |
| `name` | String, read-only | Unnamed | |
| `mesh` | Asset filename, `@canopy.gltf` or `@metal.gltf` | Box | |
| `position` | Three signed 32-bit integers | `[0,0,0]` | 1 unit |
| `rotation` | Three signed 16-bit integers | `[0,0,0]` | 15 degrees |
| `scale` | Three positive unsigned 16-bit integers | `[100,100,100]` | 10 percentage points |

Local transforms apply scale, rotations around X, Y and Z in that order,
then translation. The editor accepts up to 512 nodes within the scene
document's 8 MiB limit. It validates a fresh ECS world before replacing
the current scene. Unknown components and invalid files fail without
changing the active document. Save checks the original file bytes under
the storage lock and refuses to overwrite a conflicting edit.

## Verification

```sh
bash scripts/verify.sh --package vonk-core --features editor --test editor
SDL_VIDEODRIVER=dummy SDL_AUDIODRIVER=dummy cargo test --locked -p vonk-core --no-default-features --features editor --test editor -- --include-ignored
```

The second command requires a GPU. It checks that editing changes the
viewport and undo restores the original frame, then presents both frames
through the dummy desktop driver.
