# Plons!

Run `cargo run --locked -p plons` from the workspace. Press Enter to start.
Use Up and Down to steer the wheel hubs along the timber, thread the bathtub's
centre between each pair of buoys, then lift or dive the glider against gravity.
The red and white lines mark the canal limits. Each course lasts eight seconds.

Press Space when the bell turns green. Aim for the centre of its zone:
each tick early or late costs 25 of the 1,000 available points. Stay within
46 pixels vertically and 18 ticks horizontally. A miss costs a retry.
Enter advances or retries; R restarts a live course. P or Escape pauses,
M toggles sound and Q quits. Losing focus pauses a run. The best completed
cup score lasts until you quit.

Run `bash scripts/verify.sh --package plons` for the rules, input and rendering
tests. `cargo run --locked -p plons -- --smoke` opens a short desktop run.
