# Engine evidence by capability

[Showcase route](../games/vonk-showcase/README.md#drive): `drive_replays_across_quality_and_brakes_on_the_pier` checks the CPU replay; `motion_and_waterfront_resume_and_rewind` checks GPU pixels on reset. `world_particles_obey_scene_depth_camera_and_replay` in [GPU tests](../crates/vonk-render/src/gpu.test.rs) checks foreground occlusion. On Apple M4 Max the tick-150 Drive desktop smoke presented 800×500 and the mono device consumed 4,800 samples.

[Feature guide](features.md) · [Verification commands](workspace.md#feature-verification)

The [roadmap](engine-roadmap.md) summarizes six phases. The original section 6
list was unavailable for comparison. These 52 **local checks** split the
summary into independently inspectable behaviors. Their numbers are local;
the original wording, grouping and one-to-one coverage remain unverified.

Paths are relative to `crates/vonk-`. Unless specified, `owner/module` means
`owner/src/module.rs` and its sibling `module.test.rs`. `editor` means
`core/examples/editor/` with `core/tests/editor.rs`. Test names below are
searchable fragments. This is a source inventory; GPU and feature-gated
cases require separate runs. Each row states only what the check establishes.

| ID | Capability | Implementation | Regression evidence and remaining scope |
|---:|---|---|---|
| 1 | Component inspection | prefab/document | `inspect_edit_and_restore` checks independent instances |
| 2 | Serialized scene hierarchy | editor/state | `hierarchy_and_reflected_edits` round-trips edits |
| 3 | Prefab instantiation | prefab/lib | `nested_templates_attach` checks parent selection |
| 4 | Asset handles | asset/catalog | `handles_keep_their_name` across reload |
| 5 | Dependency invalidation | asset/catalog | `reload_propagates_through_a_diamond` includes rollback |
| 6 | Plugin registration | ecs/schedule | core/tests/plugins `plugin_runs_on_minimal_ecs` |
| 7 | Worker tasks | ecs/tasks | core/tests/plugins `worker_results_enter` checks visibility |
| 8 | Runtime bindings | input/lib, window/desktop, editor/controls | `dummy_desktop`, `axis_aliases_migrate_swap_persist`, `live_controls_pause_capture`; two bindings per action, digital axis directions |
| 9 | GPU meshes and depth | render/gpu | `indexed_depth_and_readback` offscreen |
| 10 | Texture shaders | render/gpu, render/model | `gpu_samples_texture_and_lights_normals` |
| 11 | PBR materials | render/model | `pbr_import_preserves_channel_order` |
| 12 | Light response | render/model | `pbr_shadow_removes_only_direct_light` |
| 13 | Shadow maps | render/gpu | `shared_shadows_follow_instances` |
| 14 | Instanced draws | render/gpu | core/vegetation `two_instanced_batches_match` |
| 15 | Fog | render/gpu | `hdr_retains_highlights` checks distance and zero density |
| 16 | HDR and post-processing | render/gpu | `hdr_retains_highlights` covers bloom and occlusion |
| 17 | glTF and GLB | render/model | `json_and_binary_preserve_albedo` and `rejects_truncated` |
| 18 | Sky lighting | core/environment | `clock_wraps_and_sun` checks sun direction; sky pixels need demo |
| 19 | Entity inspector | editor/properties | `properties_form_applies_one` checks apply and cancel |
| 20 | Asset browser | editor/assets | `asset_browser_validates_assignments` |
| 21 | Picking and transforms | editor/view | `picking_uses_visible_depth` checks rotation and scale |
| 22 | Undo and redo | editor/state | `imported_geometry_picking_camera_and_gizmo_history` |
| 23 | Play isolation | editor/play | `play_routes_controls_and_restores` |
| 24 | File watching | asset/catalog, editor/state | `automatic_reload_preserves_pixels`; synchronous, scene view |
| 25 | Retained UI | ui/widgets | `narrow_form_stacks`, `unicode_caret_tab_capture` |
| 26 | Widget authoring | editor/designer | `visual_ui_placement_edit_drag`; eight widgets, fixed canvas |
| 27 | Widget gameplay events | editor/play, core/script | `widget_callbacks_follow_tick_order`, `designer_binds_root_event`, `typed_payloads_round_trip`, `widget_payloads_snapshot_each_change`, `graph_panel_authors_payload_nodes`; integer sliders and exact text comparisons |
| 28 | Scalable text | text/scalable | `antialiased_labels_scale_clip`; no complex shaping or wrapping |
| 29 | Rigid bodies and constraints | physics/rigid | `hinge_swings_to_both_limits` |
| 30 | Character motion | physics/character | `low_step_requires_clearance`, `jump_clips_ceiling` |
| 31 | Skeletal animation | render/skin | `bind_pose_hierarchy_slerp_and_crossfade` |
| 32 | Inverse kinematics | render/skin | `ik_tracks_target_on_both_pole_sides` |
| 33 | Navigation mesh | pathfinding/navigation | `stacked_floors_and_corner_only_neighbors` |
| 34 | Agent behavior | pathfinding/navigation | core/tests/navigation `scheduled_agents_split` |
| 35 | Spatial audio | audio/stereo | `listener_motion_orientation_and_bus_gain` |
| 36 | Gameplay abilities | core/ability | `target_damage_and_overlapping_slow` |
| 37 | Particle emitters | particle/lib, render/gpu | `emitter_pixels_match_reference`, `world_emission_uses_the_replay_schedule`, `world_particles_obey_scene_depth_camera_and_replay`; linear motion, opaque scene depth, no transparency sorting |
| 38 | Streaming and eviction | core/streaming | `eviction_drops_payloads` checks regeneration |
| 39 | Terrain LOD | core/streaming | `mixed_detail_edges_share_exact_positions` |
| 40 | Weather and daylight | core/environment | `weather_retargets_continuously` across midnight |
| 41 | Object LOD | render/hlod | `generated_proxies_follow_geometry`, `regenerated_proxy_fades_without_holes`, `complementary_transition_keeps_coverage`; generated planar fans and authored proxies |
| 42 | Vegetation | core/vegetation, render/gpu | `signed_cells_survive_lod_changes`, `smooth_fades_preserve_coverage`, `instance_masks_vary_within_one_draw`, `shared_shadows_follow_instances`; 64 camera and shadow coverage ranks |
| 43 | Water and buoyancy | core/water | `moving_shore_wets_and_drains`, `floating_body_displaces_water`, `light_prism_does_not_launch`, `gpu_wave_changes`; vertical 3×3 buoy footprints |
| 44 | Procedural graphs | core/procedural, core/streaming, editor/world | `joined_fields_share_edges`, `larger_graphs_validate_shape_limits`, `world_panel_pages_and_joins_fields`, `graph_chunks_match_full_map`, `graph_stream_reuses_gpu_chunks`; 64 nodes, up to 4×4 fields |
| 45 | Dedicated server and transport | session/multiplayer | `lost_ack_and_pending_tail_recover` |
| 46 | Prediction and correction | session/multiplayer | `correction_replays_unconfirmed_commands` |
| 47 | ECS replication | core/replication | `component_deltas_converge_after_loss`, `dedicated_server_and_two_clients`, `failed_capture_can_retry`; periodic full images ≤1 MiB |
| 48 | Rollback | session/rollback | `repeated_delayed_inputs_converge`; retained history |
| 49 | Visual scripting | core/script, editor | `author_wire_edit_run_and_save` |
| 50 | Cinematics | core/timeline | `playback_markers_cross_seams`, editor `timeline_authoring` |
| 51 | CPU, GPU and memory profiling | debug/profile, render/gpu | `nested_scopes_keep_results`; GPU pass and resource coverage limited |
| 52 | Cooking and packaging | render/gpu, render/cooked_skin, asset/package | `cooked_surface_round_trips`, `compressed_archive_is_deterministic`, `importer_free_multi_primitive`, `cooked_rig_preserves_clips`, `cooked_multi_material_frames_match`; one mesh and rig per VSKN |
