# Second Hand

Run `cargo run --locked -p second-hand` from the workspace with the
[desktop prerequisites](../../README.md#quick-start). This is a single-player
keyboard game. Finish five days with at least $150 after rent. Your best
closing balance lasts until you quit. There are no save files.

Press Enter to open. Use Left/Right to choose a standard or rush contract
and Enter to accept. Each morning brings a fixed new case. Rush pays more
but leaves fewer turns. Even with five successful deliveries, you'll need
at least two rush fees to reach the target. Reading and browsing are free.

1. Follow the customer's clue. Left/Right highlights a part and explains its
   role. Space inspects it for one turn. Rechecking a known part is free.
2. Cycle procedures with W. S attempts the selected service on the inspected
   fault for one turn. A correct repair uses $10 in supplies. Listen for
   the tick or look for the rate display. A stopped watch may have two faults.
3. Up shortens the active hairspring length to gain 5 seconds per day.
   Down lengthens it to lose 5. Each adjustment takes one turn. Aim for zero.
4. Enter delivers a regulated watch. The final turn settles automatically.
   L gives up the job. Unfinished work earns nothing. Rent is $20 each day;
   below $10 after rent, the shop closes.

P or Escape pauses and resumes. Losing focus pauses. M toggles sound,
R resets the week, Q quits. Enter after the result returns to the title.

The animated movement is a schematic of a hand-wound lever watch. Wheel
sizes, speeds, faults, costs and regulator steps are simplified for play.
It omits winding gears, bridges and intermediate wheels. Real diagnosis
and adjustment require measurements and specialist tools.

For a bounded first repair without a window:
`cargo run --locked -p second-hand --no-default-features -- --smoke`.
