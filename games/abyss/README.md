# Abyss

Bring the gold ring at 1592 m back to daylight. Launch with `cargo run --locked -p abyss`.
Pass `-- --seed 17` for another trench, or `-- --smoke` for a short demonstration with no record writes.

Enter launches or retries. Steer with the arrows. Collect cyan diamonds, then go up through the surface to bank them.
At dry dock use left/right to select an upgrade, Space to buy and Enter to launch.
P or Escape pauses, M toggles audio, R resets the whole expedition and Q quits.

Watch for patrolling fish, dashes across flashing red lines, stationary stingers and red pressure strips near deep walls.
Keep enough oxygen for the climb. Running out of air or hull loses that dive's cargo.
Retry keeps credits and equipment. Your best total banked in one expedition lives in `ABYSS_HOME/best`
(default `~/.abyss/best`). See [design](DESIGN.md) for the rules.
